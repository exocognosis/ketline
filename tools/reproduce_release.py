#!/usr/bin/env python3
"""Run the Ketline 1.0 release proof command in one pinned environment."""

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
    environment = output_dir / "environment-validation-report.json"
    scale = output_dir / "scale-validation-report.json"
    diagnostics = output_dir / "diagnostic-validation-report.json"
    semantics = output_dir / "semantic-model-validation-report.json"
    contracts = output_dir / "structural-contract-validation-report.json"
    reference_suite = output_dir / "reference-suite-validation-report.json"
    check_comparison = output_dir / "check-comparison-report.json"
    kir = output_dir / "kir-validation-report.json"
    backends = output_dir / "cross-backend-report.json"
    estimates = output_dir / "estimate-validation-report.json"
    bell = output_dir / "bell-evidence.json"
    logical = output_dir / "logical-x-evidence.json"
    verification = output_dir / "evidence-verification-report.json"
    determinism = output_dir / "evidence-determinism-report.json"
    tamper = output_dir / "evidence-tamper-validation-report.json"

    records.append(run("environment", [python, "tools/validate_environment.py", "--output", str(environment)], environment))
    records.append(run("format", ["cargo", "fmt", "--manifest-path", str(MANIFEST), "--all", "--", "--check"]))
    records.append(run("clippy", ["cargo", "clippy", "--manifest-path", str(MANIFEST), "--workspace", "--all-targets", "--", "-D", "warnings"]))
    records.append(run("tests", ["cargo", "test", "--manifest-path", str(MANIFEST), "--workspace", "--", "--test-threads=1"]))
    for label, script, report in [
        ("scale", "tools/validate_scale.py", scale),
        ("diagnostics", "tools/validate_diagnostics.py", diagnostics),
        ("semantic-model", "tools/validate_semantic_model.py", semantics),
        ("structural-contracts", "tools/validate_resource_contracts.py", contracts),
        ("reference-suite", "tools/validate_reference_suite.py", reference_suite),
        ("check-comparison", "tools/compare_checks.py", check_comparison),
        ("kir", "tools/validate_kir.py", kir),
        ("cross-backend", "tools/validate_backends.py", backends),
        ("estimates", "tools/validate_estimates.py", estimates),
    ]:
        records.append(run(label, [python, script, "--output", str(report)], report))
    records.append(run("bell-evidence", [python, "tools/build_evidence.py", "examples/01-bell-pair.ket", "--policy", "policies/qdk-bell-reference-v1.json", "--profile", "profiles/qir-runner-adaptive-v1.json", "--runtime-result", str(backends), "--output", str(bell)], bell))
    records.append(run("logical-evidence", [python, "tools/build_evidence.py", "examples/03-logical-x.ket", "--profile", "profiles/qdk-qre-qir-v1.json", "--output", str(logical)], logical))
    records.append(run("evidence-verification", [python, "tools/verify_evidence.py", str(bell), str(logical), "--output", str(verification)], verification))
    records.append(run("evidence-determinism", [python, "tools/validate_evidence_determinism.py", "--runtime-result", str(backends), "--output", str(determinism)], determinism))
    records.append(run("evidence-tamper", [python, "tools/validate_evidence_tampering.py", str(bell), "--output", str(tamper)], tamper))
    return {
        "schema": "ketline.release-reproduction.v1",
        "status": "passed",
        "milestone": "1.0.0",
        "command_count": len(records),
        "commands": records,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output-dir", type=Path, default=ROOT / "build/reproduction")
    args = parser.parse_args()
    report = validate(args.output_dir.resolve())
    output = args.output_dir.resolve() / "reproduction-report.json"
    output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps(report, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
