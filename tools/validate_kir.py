#!/usr/bin/env python3
"""Validate KIR 1.1 serialization, compatibility, and semantic checks."""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler/Cargo.toml"
EXAMPLES = ROOT / "examples"


def ketline(*args: str, check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "run",
            "-q",
            "--manifest-path",
            str(MANIFEST),
            "-p",
            "ketline-cli",
            "--",
            *args,
        ],
        check=check,
        capture_output=True,
        text=True,
        cwd=ROOT,
    )


def write_json(path: Path, value: object) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def expect_code(path: Path, code: str) -> None:
    result = ketline("validate-kir", str(path), check=False)
    if result.returncode == 0 or code not in result.stderr:
        raise AssertionError(f"expected {code}, got {result.stderr.strip()}")


def validate() -> dict[str, object]:
    programs: list[dict[str, str]] = []
    with tempfile.TemporaryDirectory(prefix="ketline-kir-") as directory:
        temporary = Path(directory)
        for source in sorted(EXAMPLES.glob("*.ket")):
            output = temporary / f"{source.stem}.kir.json"
            ketline("build", str(source), "--emit", "kir", "--output", str(output))
            value = json.loads(output.read_text())
            if value["schema"] != "ketline.kir.v1" or value["version"] != {
                "major": 1,
                "minor": 1,
            }:
                raise AssertionError(f"{source.name} has an invalid KIR header")
            ketline("validate-kir", str(output))
            programs.append(
                {
                    "source": source.name,
                    "source_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
                    "kir_sha256": hashlib.sha256(output.read_bytes()).hexdigest(),
                    "status": "passed",
                }
            )

        deterministic_programs: list[dict[str, object]] = []
        for name in [
            "01-bell-pair.ket",
            "11-operation-calls.ket",
            "12-qubit-return.ket",
            "13-array-loop.ket",
        ]:
            source = EXAMPLES / name
            repeat_hashes: list[str] = []
            for index in range(10):
                output = temporary / f"repeat-{source.stem}-{index}.kir.json"
                ketline("build", str(source), "--emit", "kir", "--output", str(output))
                repeat_hashes.append(hashlib.sha256(output.read_bytes()).hexdigest())
            if len(set(repeat_hashes)) != 1:
                raise AssertionError(f"repeated KIR builds differ for {name}")
            deterministic_programs.append(
                {
                    "source": name,
                    "repetitions": 10,
                    "kir_sha256": repeat_hashes[0],
                    "status": "passed",
                }
            )

        baseline_path = temporary / "01-bell-pair.kir.json"
        baseline = json.loads(baseline_path.read_text())

        unknown_major = json.loads(json.dumps(baseline))
        unknown_major["version"]["major"] = 2
        unknown_major_path = temporary / "unknown-major.kir.json"
        write_json(unknown_major_path, unknown_major)
        expect_code(unknown_major_path, "K001")

        compatible_minor = json.loads(json.dumps(baseline))
        compatible_minor["version"]["minor"] = 0
        compatible_minor_path = temporary / "compatible-minor.kir.json"
        write_json(compatible_minor_path, compatible_minor)
        ketline("validate-kir", str(compatible_minor_path))

        unknown_minor = json.loads(json.dumps(baseline))
        unknown_minor["version"]["minor"] = 2
        unknown_minor_path = temporary / "unknown-minor.kir.json"
        write_json(unknown_minor_path, unknown_minor)
        expect_code(unknown_minor_path, "K001")

        invalid_reference = json.loads(json.dumps(baseline))
        invalid_reference["operations"].append(
            {
                "op": "reset",
                "qubit": invalid_reference["qubit_count"],
                "source": {"line": 1, "column": 1},
            }
        )
        invalid_reference_path = temporary / "invalid-reference.kir.json"
        write_json(invalid_reference_path, invalid_reference)
        expect_code(invalid_reference_path, "K003")

        release_path = temporary / "04-reset-release.kir.json"
        unsafe_release = json.loads(release_path.read_text())
        unsafe_release["operations"] = [
            operation
            for operation in unsafe_release["operations"]
            if operation["op"] != "reset"
        ]
        unsafe_release_path = temporary / "unsafe-release.kir.json"
        write_json(unsafe_release_path, unsafe_release)
        expect_code(unsafe_release_path, "S002")

    return {
        "schema": "ketline.kir-validation.v1",
        "status": "passed",
        "compiler_version": ketline("--version").stdout.strip(),
        "kir_version": "1.1",
        "programs": programs,
        "determinism": {"programs": deterministic_programs, "status": "passed"},
        "compatibility": {
            "unknown_major": {"expected_code": "K001", "status": "passed"},
            "compatible_minor": {"version": "1.0", "status": "passed"},
            "unknown_minor": {"version": "1.2", "expected_code": "K001", "status": "passed"},
            "invalid_reference": {"expected_code": "K003", "status": "passed"},
            "unsafe_release": {"expected_code": "S002", "status": "passed"},
        },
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
