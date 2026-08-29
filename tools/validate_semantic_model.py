#!/usr/bin/env python3
"""Classify all negative programs and compare applicable cases with KIR 1.0."""

from __future__ import annotations

import argparse
import json
import subprocess
import tempfile
from pathlib import Path

from validate_diagnostics import ROOT, expected, run_case


MANIFEST = ROOT / "compiler/Cargo.toml"
REJECT = ROOT / "tests/reject"
MODEL_CODES = {
    "Q002": "S001",
    "Q004": "S001",
    "Q005": "S002",
    "Q006": "S003",
    "E001": "S004",
}
STRUCTURAL_CODES = {"Q003": "K004"}


def span() -> dict[str, int]:
    return {"line": 1, "column": 1}


def program(operations: list[dict[str, object]], effects: list[str], qubits: int, bits: int = 0) -> dict[str, object]:
    return {
        "schema": "ketline.kir.v1",
        "version": {"major": 1, "minor": 0},
        "name": "semantic_fixture",
        "declared_effects": effects,
        "resource_contracts": [],
        "logical_error_target": None,
        "qubit_count": qubits,
        "bit_count": bits,
        "logical_models": {},
        "operations": operations,
        "outputs": [],
    }


def fixtures() -> dict[str, tuple[dict[str, object], str]]:
    source = span()
    allocate = {"op": "allocate", "qubit": 0, "logical_model": None, "source": source}
    return {
        "Q002": (
            program(
                [allocate, {"op": "measure", "qubit": 0, "bit": 0, "source": source}, {"op": "reset", "qubit": 0, "source": source}],
                ["measure", "reset"], 1, 1,
            ),
            "S001",
        ),
        "Q004": (program([allocate], [], 1), "S001"),
        "Q005": (
            program([allocate, {"op": "gate", "gate": "x", "qubits": [0], "source": source}, {"op": "release", "qubit": 0, "source": source}], ["unitary"], 1),
            "S002",
        ),
        "Q006": (
            program(
                [
                    allocate,
                    {"op": "allocate", "qubit": 1, "logical_model": None, "source": source},
                    {"op": "measure", "qubit": 0, "bit": 0, "source": source},
                    {"op": "if", "condition": 0, "then_branch": [{"op": "release", "qubit": 1, "source": source}], "else_branch": [], "source": source},
                ],
                ["measure", "classical"], 2, 1,
            ),
            "S003",
        ),
        "E001": (
            program([allocate, {"op": "gate", "gate": "x", "qubits": [0], "source": source}, {"op": "reset", "qubit": 0, "source": source}, {"op": "release", "qubit": 0, "source": source}], ["reset"], 1),
            "S004",
        ),
        "Q003": (
            program([allocate, {"op": "gate", "gate": "cx", "qubits": [0, 0], "source": source}, {"op": "reset", "qubit": 0, "source": source}, {"op": "release", "qubit": 0, "source": source}], ["unitary", "reset"], 1),
            "K004",
        ),
    }


def validate_fixture(path: Path, value: dict[str, object], expected_code: str) -> None:
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")
    result = subprocess.run(
        ["cargo", "run", "-q", "--manifest-path", str(MANIFEST), "-p", "ketline-cli", "--", "validate-kir", str(path)],
        cwd=ROOT, capture_output=True, text=True, check=False,
    )
    if result.returncode == 0 or f"error[{expected_code}]" not in result.stderr:
        raise AssertionError(f"fixture expected {expected_code}, got {result.stderr.strip()}")


def validate() -> dict[str, object]:
    sources = sorted(REJECT.glob("*.ket"))
    if len(sources) != 50:
        raise AssertionError(f"expected 50 negative programs, found {len(sources)}")
    compiler_cases = {case["source"]: case for case in (run_case(source) for source in sources)}
    fixture_values = fixtures()
    with tempfile.TemporaryDirectory(prefix="ketline-semantics-") as directory:
        temporary = Path(directory)
        for source_code, (value, expected_code) in fixture_values.items():
            validate_fixture(temporary / f"{source_code}.kir.json", value, expected_code)

    cases = []
    for source in sources:
        source_code, _ = expected(source)
        if source_code in MODEL_CODES:
            layer = "kir_semantic_model"
            comparison_code = MODEL_CODES[source_code]
        elif source_code in STRUCTURAL_CODES:
            layer = "kir_structural_validation"
            comparison_code = STRUCTURAL_CODES[source_code]
        else:
            layer = "compiler_frontend_only"
            comparison_code = None
        cases.append(
            {
                "source": source.name,
                "compiler_code": source_code,
                "classification": layer,
                "kir_comparison_code": comparison_code,
                "compiler_status": compiler_cases[source.name]["status"],
                "status": "passed",
            }
        )
    counts = {name: sum(case["classification"] == name for case in cases) for name in ["kir_semantic_model", "kir_structural_validation", "compiler_frontend_only"]}
    return {
        "schema": "ketline.semantic-model-validation.v1",
        "status": "passed",
        "negative_programs": 50,
        "classified_programs": len(cases),
        "classification_counts": counts,
        "tested_kir_state_classes": sorted(fixture_values),
        "scope": "KIR comparisons apply only when the source error has an equivalent KIR state. Parser, name, type, contract, profile, and linear-copy errors remain compiler-front-end checks.",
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
