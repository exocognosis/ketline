#!/usr/bin/env python3
"""Run the Ketline 1.1 candidate proof command."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler/Cargo.toml"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(label: str, command: list[str], output: Path | None = None) -> dict[str, object]:
    print(f"[{label}]", file=sys.stderr, flush=True)
    result = subprocess.run(command, cwd=ROOT, env=os.environ.copy(), capture_output=True, text=True, check=False)
    if result.returncode != 0:
        raise RuntimeError(f"{label} failed\n{result.stdout}\n{result.stderr}")
    record: dict[str, object] = {"name": label, "status": "passed"}
    if output:
        if not output.is_file():
            raise RuntimeError(f"{label} did not create {output}")
        record["report"] = str(output.relative_to(ROOT)) if output.is_relative_to(ROOT) else output.name
        record["report_sha256"] = sha256(output)
    return record


def validate(output_dir: Path) -> dict[str, object]:
    output_dir.mkdir(parents=True, exist_ok=True)
    python = sys.executable
    records = []
    reports = {
        name: output_dir / f"{name}-report.json"
        for name in [
            "environment-validation", "scale-validation", "diagnostic-validation",
            "semantic-model-validation", "structural-contract-validation",
            "reference-suite-validation", "check-comparison", "kir-validation",
            "cross-backend", "estimate-validation", "community-comparison",
            "estimate-baseline-validation", "evidence-verification",
            "evidence-determinism", "evidence-tamper-validation",
        ]
    }
    commands = [
        ("environment", "tools/validate_environment.py", reports["environment-validation"]),
        ("scale", "tools/validate_scale.py", reports["scale-validation"]),
        ("diagnostics", "tools/validate_diagnostics.py", reports["diagnostic-validation"]),
        ("semantic-model", "tools/validate_semantic_model.py", reports["semantic-model-validation"]),
        ("structural-contracts", "tools/validate_resource_contracts.py", reports["structural-contract-validation"]),
        ("reference-suite", "tools/validate_reference_suite.py", reports["reference-suite-validation"]),
        ("check-comparison", "tools/compare_checks.py", reports["check-comparison"]),
        ("kir", "tools/validate_kir.py", reports["kir-validation"]),
        ("cross-backend", "tools/validate_backends.py", reports["cross-backend"]),
        ("estimates", "tools/validate_estimates.py", reports["estimate-validation"]),
        ("community-comparison", "tools/validate_community_comparison.py", reports["community-comparison"]),
        ("estimate-baseline", "tools/validate_estimate_baseline.py", reports["estimate-baseline-validation"]),
    ]
    records.append(run("format", ["cargo", "fmt", "--manifest-path", str(MANIFEST), "--all", "--", "--check"]))
    records.append(run("clippy", ["cargo", "clippy", "--manifest-path", str(MANIFEST), "--workspace", "--all-targets", "--", "-D", "warnings"]))
    records.append(run("tests", ["cargo", "test", "--manifest-path", str(MANIFEST), "--workspace", "--", "--test-threads=1"]))
    for label, script, output in commands:
        records.append(run(label, [python, script, "--output", str(output)], output))

    evidence = []
    evidence_cases = [
        ("bell-evidence", "examples/01-bell-pair.ket", ["--policy", "policies/qdk-bell-reference-v1.json"]),
        ("logical-x-evidence", "examples/03-logical-x.ket", []),
        ("phase-estimation-evidence", "examples/26-phase-estimation.ket", ["--policy", "policies/qdk-phase-estimation-v1.json"]),
        ("grover-two-qubit-evidence", "examples/27-grover-two-qubit.ket", ["--policy", "policies/qdk-grover-two-qubit-v1.json"]),
        ("repetition-code-correction-evidence", "examples/28-repetition-code-correction.ket", ["--no-estimate"]),
    ]
    for name, source, extra in evidence_cases:
        output = output_dir / f"{name}.json"
        command = [python, "tools/build_evidence.py", source, *extra, "--profile", "profiles/qir-runner-adaptive-v1.json"]
        if source != "examples/03-logical-x.ket":
            command.extend(["--runtime-result", str(reports["cross-backend"])])
        else:
            command[command.index("profiles/qir-runner-adaptive-v1.json")] = "profiles/qdk-qre-qir-v1.json"
        command.extend(["--output", str(output)])
        records.append(run(name, command, output))
        evidence.append(output)

    records.append(run("evidence-verification", [python, "tools/verify_evidence.py", *map(str, evidence), "--output", str(reports["evidence-verification"])], reports["evidence-verification"]))
    records.append(run("evidence-determinism", [python, "tools/validate_evidence_determinism.py", "--runtime-result", str(reports["cross-backend"]), "--output", str(reports["evidence-determinism"])], reports["evidence-determinism"]))
    records.append(run("evidence-tamper", [python, "tools/validate_evidence_tampering.py", str(evidence[0]), "--output", str(reports["evidence-tamper-validation"])], reports["evidence-tamper-validation"]))
    return {
        "schema": "ketline.release-reproduction.v1",
        "status": "passed",
        "milestone": "1.1.0",
        "command_count": len(records),
        "commands": records,
        "publication_gate": {
            "local_candidate_proof": "passed",
            "independent_reproduction": "pending",
            "exact_commit_hosted_gate": "pending",
        },
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output-dir", type=Path, default=ROOT / "build/reproduction-1.1")
    args = parser.parse_args()
    report = validate(args.output_dir.resolve())
    output = args.output_dir.resolve() / "reproduction-report.json"
    output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
