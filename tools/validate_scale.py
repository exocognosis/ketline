#!/usr/bin/env python3
"""Build the Ketline 1.0 minimum scale programs and record resource use."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import platform
import subprocess
import tempfile
import time
from pathlib import Path

import psutil


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler/Cargo.toml"
TIME_LIMIT_SECONDS = 30.0
MEMORY_LIMIT_BYTES = 2 * 1024**3


def target_dir() -> Path:
    configured = os.environ.get("CARGO_TARGET_DIR")
    if configured:
        path = Path(configured)
        return path if path.is_absolute() else ROOT / path
    return ROOT / "compiler/target"


def build_compiler() -> Path:
    subprocess.run(
        ["cargo", "build", "-q", "--manifest-path", str(MANIFEST), "-p", "ketline-cli"],
        cwd=ROOT,
        check=True,
    )
    binary = target_dir() / "debug" / ("ketline.exe" if os.name == "nt" else "ketline")
    if not binary.is_file():
        raise AssertionError(f"compiler binary is missing: {binary}")
    return binary


def named_operations_source() -> str:
    helpers = "\n\n".join(
        f"operation helper_{index}(q: Qubit) effects(unitary) {{\n    x(q);\n}}"
        for index in range(31)
    )
    calls = "\n".join(f"    helper_{index}(q);" for index in range(31))
    return f"{helpers}\n\nentry operation named_operations effects(unitary, reset) {{\n    let q = allocate();\n{calls}\n    reset(q);\n    release(q);\n}}\n"


def collection_source(name: str) -> str:
    return f"entry operation {name} {{\n    let qs = allocate_array(1024);\n    for i in 0..1024 {{\n        release(qs[i]);\n    }}\n}}\n"


def instruction_source() -> str:
    calls = "\n".join("    pulse(q);" for _ in range(98))
    return f"operation pulse(q: Qubit) effects(unitary) {{\n    for i in 0..1024 {{\n        x(q);\n    }}\n}}\n\nentry operation instruction_scale effects(unitary, reset) {{\n    let q = allocate();\n{calls}\n    reset(q);\n    release(q);\n}}\n"


def peak_run(command: list[str]) -> tuple[subprocess.CompletedProcess[str], float, int]:
    started = time.perf_counter()
    process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    peak = 0
    monitored = psutil.Process(process.pid)
    while process.poll() is None:
        try:
            processes = [monitored, *monitored.children(recursive=True)]
            peak = max(peak, sum(item.memory_info().rss for item in processes if item.is_running()))
        except (psutil.NoSuchProcess, psutil.AccessDenied):
            pass
        time.sleep(0.01)
    stdout, stderr = process.communicate()
    elapsed = time.perf_counter() - started
    result = subprocess.CompletedProcess(command, process.returncode, stdout, stderr)
    return result, elapsed, peak


def operation_count(operations: list[dict[str, object]]) -> int:
    count = 0
    for operation in operations:
        count += 1
        if operation.get("op") == "if":
            count += operation_count(operation["then_branch"])
            count += operation_count(operation["else_branch"])
    return count


def build_case(binary: Path, directory: Path, name: str, source_text: str) -> dict[str, object]:
    source = directory / f"{name}.ket"
    source.write_text(source_text)
    hashes = []
    elapsed = 0.0
    peak = 0
    value: dict[str, object] = {}
    for repetition in range(2):
        output = directory / f"{name}-{repetition}.kir.json"
        result, current_elapsed, current_peak = peak_run(
            [str(binary), "build", str(source), "--emit", "kir", "--output", str(output)]
        )
        if result.returncode != 0:
            raise AssertionError(f"{name} failed: {result.stderr.strip()}")
        if repetition == 0:
            elapsed = current_elapsed
            peak = current_peak
            value = json.loads(output.read_text())
        hashes.append(hashlib.sha256(output.read_bytes()).hexdigest())
    if len(set(hashes)) != 1:
        raise AssertionError(f"{name} KIR changed across repeated builds")
    return {
        "name": name,
        "source_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
        "kir_sha256": hashes[0],
        "deterministic_repetitions": 2,
        "source_bytes": source.stat().st_size,
        "qubits": value["qubit_count"],
        "kir_instructions": operation_count(value["operations"]),
        "elapsed_seconds": round(elapsed, 6),
        "peak_memory_bytes": peak,
        "status": "passed",
    }


def validate() -> dict[str, object]:
    binary = build_compiler()
    with tempfile.TemporaryDirectory(prefix="ketline-scale-") as directory_name:
        directory = Path(directory_name)
        cases = [
            build_case(binary, directory, "named_operations", named_operations_source()),
            build_case(binary, directory, "fixed_collection", collection_source("fixed_collection")),
            build_case(binary, directory, "qubit_scale", collection_source("qubit_scale")),
            build_case(binary, directory, "instruction_scale", instruction_source()),
        ]
    by_name = {case["name"]: case for case in cases}
    requirements = {
        "named_operations": 32,
        "fixed_collection_elements": 1024,
        "qubits": 1024,
        "kir_instructions": 100000,
        "time_limit_seconds": TIME_LIMIT_SECONDS,
        "memory_limit_bytes": MEMORY_LIMIT_BYTES,
    }
    if named_operations_source().count("operation ") != requirements["named_operations"]:
        raise AssertionError("named-operation source does not contain 32 operations")
    if by_name["fixed_collection"]["qubits"] < requirements["fixed_collection_elements"]:
        raise AssertionError("fixed-collection scale floor failed")
    if by_name["qubit_scale"]["qubits"] < requirements["qubits"]:
        raise AssertionError("qubit scale floor failed")
    if by_name["instruction_scale"]["kir_instructions"] < requirements["kir_instructions"]:
        raise AssertionError("KIR instruction scale floor failed")
    stress = by_name["instruction_scale"]
    if stress["elapsed_seconds"] > TIME_LIMIT_SECONDS:
        raise AssertionError("instruction scale exceeded the time limit")
    if stress["peak_memory_bytes"] > MEMORY_LIMIT_BYTES:
        raise AssertionError("instruction scale exceeded the memory limit")
    return {
        "schema": "ketline.scale-validation.v1",
        "status": "passed",
        "compiler_version": subprocess.run([str(binary), "--version"], capture_output=True, text=True, check=True).stdout.strip(),
        "reference_system": {
            "processor": platform.processor() or platform.machine(),
            "machine": platform.machine(),
            "operating_system": platform.platform(),
            "python": platform.python_version(),
        },
        "requirements": requirements,
        "cases": cases,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = validate()
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
