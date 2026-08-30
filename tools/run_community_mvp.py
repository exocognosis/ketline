#!/usr/bin/env python3
"""Run the Ketline 1.1 quantum-community demonstrations."""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
DEMOS = ["26-phase-estimation", "27-grover-two-qubit", "28-repetition-code-correction"]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(name: str, command: list[str], output: Path) -> dict[str, object]:
    result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
    if result.returncode != 0:
        raise RuntimeError(f"{name} failed\n{result.stdout}\n{result.stderr}")
    if not output.is_file():
        raise RuntimeError(f"{name} did not create {output}")
    value = json.loads(output.read_text())
    if value.get("status") != "passed":
        raise RuntimeError(f"{name} did not report passed status")
    return {"name": name, "status": "passed", "report": str(output), "sha256": sha256(output)}


def validate(output_dir: Path) -> dict[str, object]:
    output_dir.mkdir(parents=True, exist_ok=True)
    python = sys.executable
    records = []
    backends = output_dir / "cross-backend-report.json"
    comparison = output_dir / "community-comparison-report.json"
    baseline = output_dir / "estimate-baseline-validation-report.json"
    records.append(run("cross-backend", [python, "tools/validate_backends.py", "--output", str(backends)], backends))
    records.append(run("community-comparison", [python, "tools/validate_community_comparison.py", "--output", str(comparison)], comparison))
    records.append(run("estimate-baseline", [python, "tools/validate_estimate_baseline.py", "--output", str(baseline)], baseline))
    evidence_paths = []
    for demo in DEMOS:
        output = output_dir / f"{demo}-evidence.json"
        estimate_args = {
            "26-phase-estimation": ["--policy", "policies/qdk-phase-estimation-v1.json"],
            "27-grover-two-qubit": ["--policy", "policies/qdk-grover-two-qubit-v1.json"],
            "28-repetition-code-correction": ["--no-estimate"],
        }[demo]
        records.append(
            run(
                f"{demo}-evidence",
                [
                    python,
                    "tools/build_evidence.py",
                    f"examples/{demo}.ket",
                    *estimate_args,
                    "--profile",
                    "profiles/qir-runner-adaptive-v1.json",
                    "--runtime-result",
                    str(backends),
                    "--output",
                    str(output),
                ],
                output,
            )
        )
        evidence_paths.append(output)
    verification = output_dir / "community-evidence-verification-report.json"
    records.append(
        run(
            "community-evidence-verification",
            [python, "tools/verify_evidence.py", *map(str, evidence_paths), "--output", str(verification)],
            verification,
        )
    )
    return {
        "schema": "ketline.community-mvp-validation.v1",
        "status": "passed",
        "milestone": "1.1.0",
        "demonstrations": [f"examples/{name}.ket" for name in DEMOS],
        "commands": records,
        "external_reproduction": {
            "status": "pending",
            "procedure": "docs/external-reproduction.md",
            "reason": "An implementer cannot self-certify an independent reproduction.",
        },
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=ROOT / "build/community-mvp-report.json")
    parser.add_argument("--output-dir", type=Path, default=ROOT / "build/community-mvp")
    args = parser.parse_args()
    report = validate(args.output_dir.resolve())
    args.output.parent.mkdir(parents=True, exist_ok=True)
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
