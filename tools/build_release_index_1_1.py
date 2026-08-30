#!/usr/bin/env python3
"""Build the deterministic Ketline 1.1 candidate evidence index."""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
REPORTS = [
    "bell-evidence.json",
    "check-comparison-report.json",
    "community-comparison-report.json",
    "cross-backend-report.json",
    "diagnostic-validation-report.json",
    "environment-validation-report.json",
    "estimate-baseline-validation-report.json",
    "estimate-validation-report.json",
    "evidence-determinism-report.json",
    "evidence-tamper-validation-report.json",
    "evidence-verification-report.json",
    "grover-two-qubit-evidence.json",
    "kir-validation-report.json",
    "logical-x-evidence.json",
    "phase-estimation-evidence.json",
    "reference-suite-validation-report.json",
    "repetition-code-correction-evidence.json",
    "reproduction-report.json",
    "scale-validation-report.json",
    "semantic-model-validation-report.json",
    "structural-contract-validation-report.json",
]
NORMATIVE_FILES = [
    ".github/workflows/ci.yml",
    ".github/workflows/release.yml",
    "CITATION.cff",
    "CODE_OF_CONDUCT.md",
    "CONTRIBUTING.md",
    "Dockerfile",
    "LICENSE.md",
    "NOTICE",
    "REPRODUCING.md",
    "SECURITY.md",
    "SOT.md",
    "comparisons/guppy_programs.py",
    "comparisons/guppy_use_after_measure.py",
    "comparisons/qsharp-programs.qs",
    "compiler/Cargo.lock",
    "docs/external-reproduction-template.md",
    "docs/external-reproduction.md",
    "docs/quickstart-5-minutes.md",
    "examples/26-phase-estimation.ket",
    "examples/27-grover-two-qubit.ket",
    "examples/28-repetition-code-correction.ket",
    "models/qdk-gate-based-conservative-v1.json",
    "models/qdk-gate-based-v1.json",
    "paper/ketline-1.1-community-mvp.md",
    "policies/qdk-grover-two-qubit-v1.json",
    "policies/qdk-phase-estimation-v1.json",
    "profiles/qdk-qre-qir-v1.json",
    "profiles/qir-runner-adaptive-v1.json",
    "profiles/qiskit-aer-openqasm3-v1.json",
    "requirements-validation.lock",
    "spec/backend-profile-v1.md",
    "spec/estimated-resource-policy-v1.md",
    "spec/evidence-report-v8.md",
    "spec/ketline-1.1.md",
    "spec/kir-1.1.md",
    "spec/release-evidence-index-v1.md",
    "tests/conformance-manifest-v1.json",
    "tools/reproduce_release_1_1.py",
    "tools/run_community_mvp.py",
    "tools/validate_community_comparison.py",
    "tools/validate_estimate_baseline.py",
]
CLAIMS = [
    {"id": "P1", "claim": "Ketline rejects the tested negative suite before output generation with stable diagnostics.", "reports": ["check-comparison-report.json", "diagnostic-validation-report.json"]},
    {"id": "P2", "claim": "Pinned QDK models produce reproducible estimates and policy decisions.", "reports": ["estimate-validation-report.json", "environment-validation-report.json"]},
    {"id": "P3", "claim": "Structural and estimated resource limits pass their defined boundary checks.", "reports": ["structural-contract-validation-report.json", "estimate-validation-report.json"]},
    {"id": "P4", "claim": "The 27 physical reference programs preserve their tested semantics across two runtime paths.", "reports": ["cross-backend-report.json", "reference-suite-validation-report.json"]},
    {"id": "P5", "claim": "Evidence-report v8 reconstructs valid reports and rejects changed artifact classes.", "reports": ["evidence-verification-report.json", "evidence-tamper-validation-report.json", "evidence-determinism-report.json"]},
    {"id": "P6", "claim": "The executable KIR model covers the tested ownership, lifecycle, effect, and branch states.", "reports": ["kir-validation-report.json", "semantic-model-validation-report.json"]},
    {"id": "P7", "claim": "Three version 1.1 demonstrations agree in Ketline, Qiskit, Q#, Guppy, OpenQASM 3, and QIR workflows for the tested outputs.", "reports": ["community-comparison-report.json", "phase-estimation-evidence.json", "grover-two-qubit-evidence.json", "repetition-code-correction-evidence.json"]},
    {"id": "P8", "claim": "The QDK estimate is compared with a published analytic surface-code lower bound and a sensitivity matrix.", "reports": ["estimate-baseline-validation-report.json", "logical-x-evidence.json"]},
]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def build(report_dir: Path) -> dict[str, object]:
    artifacts = []
    for name in REPORTS:
        path = report_dir / name
        value = json.loads(path.read_text())
        if value.get("status") != "passed":
            raise AssertionError(f"{path} does not have passed status")
        artifacts.append({"path": str(path.relative_to(ROOT)), "schema": value.get("schema"), "sha256": sha256(path)})
    normative = []
    for name in NORMATIVE_FILES:
        path = ROOT / name
        if not path.is_file():
            raise AssertionError(f"missing normative file: {name}")
        normative.append({"path": name, "sha256": sha256(path)})
    result = subprocess.run(
        ["cargo", "run", "-q", "--manifest-path", str(ROOT / "compiler/Cargo.toml"), "-p", "ketline-cli", "--", "version", "--json"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    compiler = json.loads(result.stdout)
    if compiler.get("version") != "1.1.0":
        raise AssertionError("the candidate index requires compiler version 1.1.0")
    artifact_names = {Path(item["path"]).name for item in artifacts}
    for claim in CLAIMS:
        if not set(claim["reports"]).issubset(artifact_names):
            raise AssertionError(f"claim {claim['id']} references a missing report")
    return {
        "schema": "ketline.release-evidence-index.v1",
        "release": {"id": "ketline-1.1.0-candidate", "version": "1.1.0", "date": "2026-08-29", "compiler": compiler},
        "publication_state": {"candidate_artifacts": "passed", "independent_reproduction": "pending", "exact_commit_hosted_gate": "pending"},
        "claim_boundary": "The index binds tested candidate artifacts. It does not certify independent reproduction, hardware fault tolerance, formal soundness, quantum advantage, or unrestricted portability.",
        "claims": CLAIMS,
        "artifacts": sorted(artifacts, key=lambda item: item["path"]),
        "normative_files": sorted(normative, key=lambda item: item["path"]),
        "status": "passed",
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--report-dir", type=Path, default=ROOT / "reports/1.1.0")
    parser.add_argument("--output", type=Path, default=ROOT / "release/ketline-1.1.0-candidate-evidence-index.json")
    args = parser.parse_args()
    value = build(args.report_dir.resolve())
    args.output.parent.mkdir(parents=True, exist_ok=True)
    encoded = json.dumps(value, indent=2, sort_keys=True) + "\n"
    args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
