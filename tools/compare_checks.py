#!/usr/bin/env python3
"""Compare selected Ketline policy checks with direct Qiskit construction."""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

from qiskit import QuantumCircuit


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler" / "Cargo.toml"


def ketline_rejects(relative_path: str) -> tuple[bool, str]:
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
            "check",
            str(ROOT / relative_path),
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    code = result.stderr.split("error[", 1)[-1].split("]", 1)[0]
    return result.returncode != 0, code


def qiskit_duplicate_operand() -> bool:
    circuit = QuantumCircuit(1)
    circuit.cx(0, 0)
    return False


def qiskit_use_after_measurement() -> bool:
    circuit = QuantumCircuit(1, 1)
    circuit.measure(0, 0)
    circuit.x(0)
    return False


def qiskit_unconsumed_qubit() -> bool:
    circuit = QuantumCircuit(1)
    circuit.h(0)
    return False


def qiskit_undeclared_effect() -> bool:
    circuit = QuantumCircuit(1)
    circuit.h(0)
    return False


def qiskit_source_resource_contract() -> bool:
    circuit = QuantumCircuit(2)
    circuit.h(0)
    circuit.h(1)
    return False


CASES = [
    (
        "duplicate gate operand",
        "tests/reject/03-duplicate-gate-argument.ket",
        qiskit_duplicate_operand,
    ),
    (
        "use after destructive measurement",
        "tests/reject/04-use-after-measure.ket",
        qiskit_use_after_measurement,
    ),
    (
        "unconsumed qubit",
        "tests/reject/06-leaked-qubit.ket",
        qiskit_unconsumed_qubit,
    ),
    (
        "undeclared unitary effect",
        "tests/reject/11-missing-unitary-effect.ket",
        qiskit_undeclared_effect,
    ),
    (
        "source qubit contract",
        "tests/reject/15-qubit-contract.ket",
        qiskit_source_resource_contract,
    ),
]


def qiskit_rejects(function) -> tuple[bool, str | None]:
    try:
        function()
    except Exception as error:  # The exact Qiskit error class is report data.
        return True, type(error).__name__
    return False, None


def main() -> None:
    results = []
    for name, ketline_path, qiskit_function in CASES:
        ketline_rejected, ketline_code = ketline_rejects(ketline_path)
        qiskit_rejected, qiskit_error = qiskit_rejects(qiskit_function)
        results.append(
            {
                "case": name,
                "ketline_rejected": ketline_rejected,
                "ketline_code": ketline_code,
                "qiskit_rejected": qiskit_rejected,
                "qiskit_error": qiskit_error,
            }
        )

    report = {
        "schema": "ketline.check-comparison.v0",
        "policy": "Ketline 0.1 ownership, effect, and contract rules",
        "warning": (
            "These are Ketline policy violations. Qiskit acceptance does not mean "
            "that Qiskit is incorrect. Its circuit model has different semantics."
        ),
        "ketline_rejections": sum(item["ketline_rejected"] for item in results),
        "qiskit_rejections": sum(item["qiskit_rejected"] for item in results),
        "cases": results,
    }
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
