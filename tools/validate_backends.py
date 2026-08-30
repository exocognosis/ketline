#!/usr/bin/env python3
"""Check Ketline program semantics on Qiskit Aer and QIR Runner."""

from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import json
import re
import subprocess
import tempfile
from collections import Counter
from pathlib import Path

import qirrunner
from qiskit import qasm3
from qiskit_aer import AerSimulator


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler" / "Cargo.toml"
EXAMPLES = ROOT / "examples"
QISKIT_PROFILE = ROOT / "profiles" / "qiskit-aer-openqasm3-v1.json"
QIR_PROFILE = ROOT / "profiles" / "qir-runner-adaptive-v1.json"
LOGICAL_EXAMPLE = "03-logical-x.ket"
SHOTS = 4096
SEED = 4271
TV_LIMIT = 0.08
RESULT = re.compile(r"OUTPUT\tRESULT\t([01])\t")


def compile_program(source: Path, emit: str, profile: Path, output: Path) -> None:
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
            emit,
            "--profile",
            str(profile),
            "--output",
            str(output),
        ],
        check=True,
        capture_output=True,
        text=True,
    )


def qir_counts(path: Path, shots: int) -> dict[str, int]:
    output: list[str] = []
    qirrunner.run(
        str(path), shots=shots, rng_seed=SEED, output_fn=lambda value: output.append(str(value))
    )
    records = [record for record in "\n".join(output).split("START") if "END" in record]
    counts = Counter("".join(RESULT.findall(record)) for record in records)
    if len(records) != shots:
        raise AssertionError(f"QIR Runner returned {len(records)} of {shots} shots")
    return dict(sorted(counts.items()))


def qiskit_counts(circuit, shots: int) -> dict[str, int]:
    result = AerSimulator(seed_simulator=SEED).run(circuit, shots=shots).result()
    if not circuit.num_clbits:
        return {}
    raw = result.get_counts()
    return dict(sorted((bits.replace(" ", "")[::-1], count) for bits, count in raw.items()))


def total_variation(left: dict[str, int], right: dict[str, int], shots: int) -> float:
    outcomes = set(left) | set(right)
    return 0.5 * sum(abs(left.get(key, 0) - right.get(key, 0)) / shots for key in outcomes)


def validate() -> dict[str, object]:
    qiskit_profile = json.loads(QISKIT_PROFILE.read_text())
    qir_profile = json.loads(QIR_PROFILE.read_text())
    for name, profile in [("qiskit", qiskit_profile), ("qirrunner", qir_profile)]:
        approved_shots = profile["capabilities"]["limits"]["shots"]
        if SHOTS > approved_shots:
            raise AssertionError(
                f"{name} profile approves {approved_shots} shots, but the suite requires {SHOTS}"
            )
    physical_sources = sorted(
        path for path in EXAMPLES.glob("*.ket") if path.name != LOGICAL_EXAMPLE
    )
    programs: list[dict[str, object]] = []
    with tempfile.TemporaryDirectory(prefix="ketline-backends-") as directory:
        outputs = Path(directory)
        for source in physical_sources:
            qasm_path = outputs / f"{source.stem}.qasm"
            qir_path = outputs / f"{source.stem}.ll"
            compile_program(source, "openqasm3", QISKIT_PROFILE, qasm_path)
            compile_program(source, "qir", QIR_PROFILE, qir_path)
            circuit = qasm3.load(qasm_path)

            shots = SHOTS if circuit.num_clbits else 1
            aer = qiskit_counts(circuit, shots)
            runner = qir_counts(qir_path, shots)
            distance = total_variation(aer, runner, shots) if circuit.num_clbits else None
            if distance is not None and distance > TV_LIMIT:
                raise AssertionError(
                    f"{source.name} total variation distance {distance:.6f} exceeds {TV_LIMIT}"
                )
            programs.append(
                {
                    "source": source.name,
                    "source_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
                    "openqasm3_sha256": hashlib.sha256(qasm_path.read_bytes()).hexdigest(),
                    "qir_sha256": hashlib.sha256(qir_path.read_bytes()).hexdigest(),
                    "classical_bits": circuit.num_clbits,
                    "shots": shots,
                    "qiskit_aer_counts": aer,
                    "qir_runner_counts": runner,
                    "total_variation_distance": distance,
                    "status": "passed",
                }
            )

    by_name = {program["source"]: program for program in programs}
    for backend in ("qiskit_aer_counts", "qir_runner_counts"):
        bell = by_name["01-bell-pair.ket"][backend]
        if set(bell) - {"00", "11"}:
            raise AssertionError(f"{backend} produced an invalid Bell outcome")
        zero_fraction = bell.get("00", 0) / SHOTS
        if not 0.45 <= zero_fraction <= 0.55:
            raise AssertionError(f"{backend} Bell balance is outside tolerance")
        teleport = by_name["02-teleportation.ket"][backend]
        if sum(count for bits, count in teleport.items() if bits[2] != "1"):
            raise AssertionError(f"{backend} produced an incorrect teleportation output")
        for source, expected in [
            ("26-phase-estimation.ket", "11"),
            ("27-grover-two-qubit.ket", "11"),
        ]:
            counts = by_name[source][backend]
            if counts != {expected: SHOTS}:
                raise AssertionError(f"{backend} produced an incorrect result for {source}")
        correction = by_name["28-repetition-code-correction.ket"][backend]
        if any(bits[-3:] != "111" for bits in correction):
            raise AssertionError(f"{backend} did not restore the repetition-code data bits")

    return {
        "schema": "ketline.cross-backend-conformance.v2",
        "status": "passed",
        "seed": SEED,
        "shots": SHOTS,
        "total_variation_limit": TV_LIMIT,
        "backends": {
            "qiskit": {
                "version": importlib.metadata.version("qiskit"),
                "profile": str(QISKIT_PROFILE.relative_to(ROOT)),
                "profile_sha256": hashlib.sha256(QISKIT_PROFILE.read_bytes()).hexdigest(),
                "approved_limits": qiskit_profile["capabilities"]["limits"],
                "shot_decision": {"required": SHOTS, "limit": qiskit_profile["capabilities"]["limits"]["shots"], "status": "passed"},
            },
            "qiskit-aer": {"version": importlib.metadata.version("qiskit-aer")},
            "qirrunner": {
                "version": importlib.metadata.version("qirrunner"),
                "profile": str(QIR_PROFILE.relative_to(ROOT)),
                "profile_sha256": hashlib.sha256(QIR_PROFILE.read_bytes()).hexdigest(),
                "approved_limits": qir_profile["capabilities"]["limits"],
                "shot_decision": {"required": SHOTS, "limit": qir_profile["capabilities"]["limits"]["shots"], "status": "passed"},
            },
        },
        "programs": programs,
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
