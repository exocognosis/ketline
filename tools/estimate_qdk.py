#!/usr/bin/env python3
"""Estimate a Ketline program with the Microsoft QDK resource estimator."""

from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import json
import subprocess
import tempfile
from pathlib import Path

from qdk.qre import estimate
from qdk.qre.application import QIRApplication
from qdk.qre.models import GateBased, RoundBasedFactory, SurfaceCode


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler" / "Cargo.toml"
QDK_PROFILE = ROOT / "profiles" / "qdk-qre-qir-v1.json"
ADAPTER_VERSION = "1.0.0"


def sha256(contents: bytes) -> str:
    return hashlib.sha256(contents).hexdigest()


def display_path(path: Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)


def compile_qir(source: Path, output: Path) -> None:
    subprocess.run(
        [
            "cargo",
            "run",
            "-q",
            "--manifest-path",
            str(MANIFEST),
            "-p",
            "ketline-cli",
            "--",
            "build",
            str(source),
            "--emit",
            "qir",
            "--profile",
            str(QDK_PROFILE),
            "--output",
            str(output),
        ],
        check=True,
        capture_output=True,
        text=True,
    )


def compile_kir(source: Path, output: Path) -> None:
    subprocess.run(
        [
            "cargo",
            "run",
            "-q",
            "--manifest-path",
            str(MANIFEST),
            "-p",
            "ketline-cli",
            "--",
            "build",
            str(source),
            "--emit",
            "kir",
            "--output",
            str(output),
        ],
        check=True,
        capture_output=True,
        text=True,
    )


def read_resource_report(source: Path) -> dict[str, object]:
    result = subprocess.run(
        [
            "cargo",
            "run",
            "-q",
            "--manifest-path",
            str(MANIFEST),
            "-p",
            "ketline-cli",
            "--",
            "resources",
            str(source),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(result.stdout)


def run_estimate(source: Path, model_path: Path) -> dict[str, object]:
    model_bytes = model_path.read_bytes()
    model = json.loads(model_bytes)
    installed_qdk = importlib.metadata.version("qdk")
    if model["qdk_version"] != installed_qdk:
        raise ValueError(
            f"the model requires qdk {model['qdk_version']}, but {installed_qdk} is installed"
        )
    architecture = model["architecture"]
    if architecture["kind"] != "GateBased":
        raise ValueError("the model architecture must be GateBased")
    if model["error_correction"]["kind"] != "SurfaceCode":
        raise ValueError("the error-correction model must be SurfaceCode")
    if model["factory"]["kind"] != "RoundBasedFactory":
        raise ValueError("the factory model must be RoundBasedFactory")
    resource_report = read_resource_report(source)
    source_target = resource_report["logical_error_target"]
    configured_max_error = float(model["max_error"])
    effective_max_error = (
        min(configured_max_error, float(source_target))
        if source_target is not None
        else configured_max_error
    )

    with tempfile.TemporaryDirectory(prefix="ketline-qdk-") as directory:
        qir_path = Path(directory) / f"{source.stem}.ll"
        kir_path = Path(directory) / f"{source.stem}.kir.json"
        compile_qir(source, qir_path)
        compile_kir(source, kir_path)
        qir_bytes = qir_path.read_bytes()
        kir_bytes = kir_path.read_bytes()

    app = QIRApplication(qir_bytes.decode("utf-8"))
    target = GateBased(
        error_rate=float(architecture["error_rate"]),
        gate_time=int(architecture["gate_time_ns"]),
        measurement_time=int(architecture["measurement_time_ns"]),
    )
    isa_query = SurfaceCode.q() * RoundBasedFactory.q()
    table = estimate(
        app,
        target,
        isa_query=isa_query,
        max_error=effective_max_error,
    )
    estimates = [
        {
            "error": float(entry.error),
            "physical_qubits": int(entry.qubits),
            "runtime_ns": int(entry.runtime),
        }
        for entry in table
    ]
    estimates.sort(key=lambda item: (item["physical_qubits"], item["runtime_ns"], item["error"]))
    if not estimates:
        raise RuntimeError("the QDK estimator returned no estimates")

    return {
        "schema": "ketline.qdk-estimate.v1",
        "status": "passed",
        "source": {
            "path": display_path(source),
            "sha256": sha256(source.read_bytes()),
        },
        "qir": {
            "format": "QIR 1.0 adaptive_profile textual LLVM IR",
            "sha256": sha256(qir_bytes),
        },
        "kir": {
            "format": "ketline-kir-1.1",
            "sha256": sha256(kir_bytes),
        },
        "backend_profile": {
            "path": display_path(QDK_PROFILE),
            "sha256": sha256(QDK_PROFILE.read_bytes()),
        },
        "model": {
            "path": display_path(model_path),
            "sha256": sha256(model_bytes),
            "parameters": model,
        },
        "estimator": {
            "package": "qdk",
            "version": installed_qdk,
            "interface": "qdk.qre",
            "adapter": "tools/estimate_qdk.py",
            "adapter_version": ADAPTER_VERSION,
            "configured_max_error": configured_max_error,
            "source_logical_error_target": source_target,
            "effective_max_error": effective_max_error,
        },
        "estimates": estimates,
        "warnings": [],
        "unknown_values": [],
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path)
    parser.add_argument(
        "--model", type=Path, default=ROOT / "models" / "qdk-gate-based-v1.json"
    )
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = run_estimate(args.source.resolve(), args.model.resolve())
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
