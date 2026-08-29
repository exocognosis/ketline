#!/usr/bin/env python3
"""Compile, parse, and simulate the Ketline physical reference programs."""

from __future__ import annotations

import argparse
import json
import subprocess
import tempfile
from pathlib import Path

from qiskit import qasm3
from qiskit_aer import AerSimulator


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler" / "Cargo.toml"
EXAMPLES = ROOT / "examples"
PROFILE = ROOT / "profiles" / "qiskit-aer-openqasm3-v1.json"
LOGICAL_EXAMPLE = "03-logical-x.ket"
SHOTS = 4096
SEED = 4271


def compile_program(source: Path, output: Path) -> None:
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
            "--profile",
            str(PROFILE),
            "--output",
            str(output),
        ],
        check=True,
        capture_output=True,
        text=True,
    )


def validate() -> dict[str, object]:
    physical_sources = sorted(
        path for path in EXAMPLES.glob("*.ket") if path.name != LOGICAL_EXAMPLE
    )
    parsed: list[dict[str, object]] = []
    circuits = {}
    with tempfile.TemporaryDirectory(prefix="ketline-validation-") as directory:
        output_directory = Path(directory)
        for source in physical_sources:
            output = output_directory / f"{source.stem}.qasm"
            compile_program(source, output)
            circuit = qasm3.load(output)
            circuits[source.name] = circuit
            parsed.append(
                {
                    "source": source.name,
                    "qubits": circuit.num_qubits,
                    "classical_bits": circuit.num_clbits,
                    "operations": dict(circuit.count_ops()),
                }
            )

        backend = AerSimulator(seed_simulator=SEED)
        bell_counts = backend.run(
            circuits["01-bell-pair.ket"], shots=SHOTS
        ).result().get_counts()
        invalid_bell = sorted(set(bell_counts) - {"00", "11"})
        if invalid_bell:
            raise AssertionError(f"Bell pair produced invalid outcomes: {invalid_bell}")
        balance = bell_counts.get("00", 0) / SHOTS
        if not 0.45 <= balance <= 0.55:
            raise AssertionError(f"Bell pair balance {balance:.6f} is outside tolerance")

        teleport_counts = backend.run(
            circuits["02-teleportation.ket"], shots=SHOTS
        ).result().get_counts()
        wrong_teleport = sum(
            count for bits, count in teleport_counts.items() if not bits.startswith("1")
        )
        if wrong_teleport:
            raise AssertionError(
                f"Teleportation returned {wrong_teleport} incorrect output shots"
            )

    return {
        "schema": "ketline.validation-report.v0",
        "status": "passed",
        "qiskit_version": __import__("qiskit").__version__,
        "qiskit_aer_version": __import__("qiskit_aer").__version__,
        "shots": SHOTS,
        "seed": SEED,
        "parsed_programs": parsed,
        "bell_pair": {
            "counts": bell_counts,
            "zero_fraction": balance,
            "allowed_outcomes": ["00", "11"],
            "tolerance": [0.45, 0.55],
        },
        "teleportation": {
            "counts": teleport_counts,
            "prepared_output": 1,
            "incorrect_output_shots": wrong_teleport,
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
