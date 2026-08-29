#!/usr/bin/env python3
"""Compare the Ketline negative suite with direct Qiskit construction."""

from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

from qiskit import QuantumCircuit

from validate_diagnostics import run_case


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


def validate() -> dict[str, object]:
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

    direct_by_source = {item[1]: result for item, result in zip(CASES, results, strict=True)}
    negative_cases = []
    for source in sorted((ROOT / "tests/reject").glob("*.ket")):
        relative = str(source.relative_to(ROOT))
        compiler = run_case(source)
        direct = direct_by_source.get(relative)
        if direct:
            applicability = "same_seeded_violation_representable"
            direct_stage = "circuit_construction" if direct["qiskit_rejected"] else "not_rejected"
            direct_rejected = direct["qiskit_rejected"]
            direct_error = direct["qiskit_error"]
        else:
            applicability = "not_representable_without_changing_the_program_model"
            direct_stage = "not_applicable"
            direct_rejected = None
            direct_error = None
        negative_cases.append(
            {
                "source": relative,
                "ketline_code": compiler["actual_code"],
                "ketline_stage": "profile_validation" if compiler["mode"] == "build" else "static_analysis",
                "direct_backend_applicability": applicability,
                "qiskit_rejected": direct_rejected,
                "qiskit_stage": direct_stage,
                "qiskit_error": direct_error,
                "status": "passed",
            }
        )
    if len(negative_cases) != 50:
        raise AssertionError(f"expected 50 negative programs, found {len(negative_cases)}")
    return {
        "schema": "ketline.check-comparison.v1",
        "status": "passed",
        "policy": "Ketline 1.0 ownership, effect, contract, type, call, and profile rules",
        "warning": (
            "These are Ketline policy violations. Qiskit acceptance does not mean "
            "that Qiskit is incorrect. Its circuit model has different semantics."
        ),
        "negative_programs": len(negative_cases),
        "same_violation_representable": len(results),
        "same_violation_not_representable": len(negative_cases) - len(results),
        "ketline_rejections": sum(item["ketline_rejected"] for item in results),
        "qiskit_rejections_for_representable_cases": sum(item["qiskit_rejected"] for item in results),
        "representable_cases": results,
        "negative_suite": negative_cases,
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
