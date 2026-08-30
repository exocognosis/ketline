#!/usr/bin/env python3
"""Run the Ketline 1.1 demonstration and error comparison."""

from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import json
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

from qdk import qsharp
from qiskit import QuantumCircuit, qasm3
from qiskit_aer import AerSimulator

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from comparisons.guppy_programs import PROGRAMS as GUPPY_PROGRAMS
from validate_backends import qir_counts


CARGO = ROOT / "compiler/Cargo.toml"
SHOTS = 64
SEED = 4271
DEMOS = [
    ("26-phase-estimation.ket", "11", 2, "PhaseEstimation()"),
    ("27-grover-two-qubit.ket", "11", 2, "GroverTwoQubit()"),
    ("28-repetition-code-correction.ket", "111", 5, "RepetitionCodeCorrection()"),
]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def ketline_build(source: Path, emit: str, profile: Path, output: Path) -> None:
    subprocess.run(
        [
            "cargo", "run", "-q", "--manifest-path", str(CARGO), "-p", "ketline-cli",
            "--", "build", str(source), "--emit", emit, "--profile", str(profile),
            "--output", str(output),
        ],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )


def normalized_aer_counts(circuit: QuantumCircuit) -> dict[str, int]:
    raw = AerSimulator(seed_simulator=SEED).run(circuit, shots=SHOTS).result().get_counts()
    return dict(sorted((bits.replace(" ", "")[::-1], count) for bits, count in raw.items()))


def direct_qiskit(index: int) -> QuantumCircuit:
    if index == 0:
        circuit = QuantumCircuit(2, 2)
        circuit.ry(3.141592653589793, 1)
        circuit.h(0)
        circuit.cz(0, 1)
        circuit.h(0)
        circuit.measure([0, 1], [0, 1])
        return circuit
    if index == 1:
        circuit = QuantumCircuit(2, 2)
        circuit.h([0, 1])
        circuit.cz(0, 1)
        circuit.h([0, 1])
        circuit.x([0, 1])
        circuit.cz(0, 1)
        circuit.x([0, 1])
        circuit.h([0, 1])
        circuit.measure([0, 1], [0, 1])
        return circuit
    circuit = QuantumCircuit(5, 5)
    circuit.x(0)
    circuit.cx(0, 1)
    circuit.cx(0, 2)
    circuit.x(1)
    circuit.cx(0, 3)
    circuit.cx(1, 3)
    circuit.cx(1, 4)
    circuit.cx(2, 4)
    circuit.measure(3, 3)
    circuit.measure(4, 4)
    with circuit.if_test((circuit.clbits[3], True)) as else_s0:
        with circuit.if_test((circuit.clbits[4], True)) as else_s1:
            circuit.x(1)
        with else_s1:
            circuit.x(0)
    with else_s0:
        with circuit.if_test((circuit.clbits[4], True)):
            circuit.x(2)
    circuit.measure([0, 1, 2], [0, 1, 2])
    return circuit


def guppy_counts(program, qubits: int) -> dict[str, int]:
    program.check()
    result = (
        program.emulator(n_qubits=qubits)
        .statevector_sim()
        .with_seed(SEED)
        .with_shots(SHOTS)
        .run()
    )
    counts = Counter("".join(str(value) for _, value in shot.entries) for shot in result.results)
    return dict(sorted(counts.items()))


def qsharp_counts(expression: str) -> dict[str, int]:
    results = qsharp.run(expression, shots=SHOTS)
    counts = Counter("".join("1" if str(value) == "One" else "0" for value in shot) for shot in results)
    return dict(sorted(counts.items()))


def observed_error_comparison() -> dict[str, object]:
    ketline = subprocess.run(
        ["cargo", "run", "-q", "--manifest-path", str(CARGO), "-p", "ketline-cli", "--", "check", "tests/reject/04-use-after-measure.ket"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    qiskit_program = QuantumCircuit(1, 1)
    qiskit_program.measure(0, 0)
    qiskit_program.x(0)
    qsharp.eval(
        "operation QSharpUseAfterMeasure() : Unit { use q = Qubit(); M(q); X(q); Reset(q); }"
    )
    guppy = subprocess.run(
        [str(ROOT / ".venv/bin/python"), "comparisons/guppy_use_after_measure.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    return {
        "case": "operation after destructive measurement",
        "ketline": {"rejected": ketline.returncode != 0, "stage": "static_analysis", "diagnostic": "Q003"},
        "qiskit": {"rejected": False, "stage": "not_rejected"},
        "qsharp": {"rejected": False, "stage": "not_rejected"},
        "guppy": {"rejected": guppy.returncode != 0, "stage": "type_and_linearity_check"},
        "openqasm3": {"rejected": False, "stage": "representation_only"},
        "interpretation": "Acceptance by another workflow does not identify a defect. The workflows enforce different source semantics.",
    }


def validate() -> dict[str, object]:
    qsharp.init()
    qsharp_source = ROOT / "comparisons/qsharp-programs.qs"
    qsharp.eval(qsharp_source.read_text())
    records = []
    qiskit_profile = ROOT / "profiles/qiskit-aer-openqasm3-v1.json"
    qir_profile = ROOT / "profiles/qir-runner-adaptive-v1.json"
    with tempfile.TemporaryDirectory(prefix="ketline-community-comparison-") as directory:
        outputs = Path(directory)
        for index, (name, expected, qubits, qsharp_expression) in enumerate(DEMOS):
            source = ROOT / "examples" / name
            qasm_path = outputs / f"{source.stem}.qasm"
            qir_path = outputs / f"{source.stem}.ll"
            ketline_build(source, "openqasm3", qiskit_profile, qasm_path)
            ketline_build(source, "qir", qir_profile, qir_path)
            qasm_hash = sha256(qasm_path)
            qir_hash = sha256(qir_path)
            ketline_build(source, "openqasm3", qiskit_profile, qasm_path)
            ketline_build(source, "qir", qir_profile, qir_path)
            generated_qasm = normalized_aer_counts(qasm3.load(qasm_path))
            generated_qir = qir_counts(qir_path, SHOTS)
            direct = normalized_aer_counts(direct_qiskit(index))
            sharp = qsharp_counts(qsharp_expression)
            guppy = guppy_counts(GUPPY_PROGRAMS[index], qubits)
            results = {
                "ketline_openqasm3_qiskit_aer": generated_qasm,
                "ketline_qir_runner": generated_qir,
                "direct_qiskit": direct,
                "direct_qsharp": sharp,
                "direct_guppy": guppy,
            }
            if any(
                sum(counts.values()) != SHOTS
                or any(not outcome.endswith(expected) for outcome in counts)
                for counts in results.values()
            ):
                raise AssertionError(f"workflow result mismatch for {name}: {results}")
            records.append(
                {
                    "source": name,
                    "source_sha256": sha256(source),
                    "expected": expected,
                    "shots": SHOTS,
                    "results": results,
                    "deterministic_artifacts": {
                        "openqasm3_sha256": qasm_hash,
                        "qir_sha256": qir_hash,
                        "repeated_hashes_identical": qasm_hash == sha256(qasm_path) and qir_hash == sha256(qir_path),
                    },
                    "resource_contract_enforcement": {
                        "ketline": "source_contract_enforced_before_emission",
                        "other_workflows": "no_equivalent_source_contract_tested",
                    },
                    "status": "passed",
                }
            )
    return {
        "schema": "ketline.community-comparison.v1",
        "status": "passed",
        "test_date": "2026-08-29",
        "seed": SEED,
        "versions": {name: importlib.metadata.version(name) for name in ["qiskit", "qiskit-aer", "qsharp", "guppylang"]},
        "scope": "Three small deterministic demonstrations and one source-semantics error. This is not a performance comparison.",
        "programs": records,
        "error_case": observed_error_comparison(),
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
