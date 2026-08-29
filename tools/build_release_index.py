#!/usr/bin/env python3
"""Build the deterministic Ketline 1.0 release evidence index."""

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
    "cross-backend-report.json",
    "diagnostic-validation-report.json",
    "environment-validation-report.json",
    "estimate-validation-report.json",
    "evidence-determinism-report.json",
    "evidence-tamper-validation-report.json",
    "evidence-verification-report.json",
    "kir-validation-report.json",
    "logical-x-evidence.json",
    "reference-suite-validation-report.json",
    "scale-validation-report.json",
    "semantic-model-validation-report.json",
    "structural-contract-validation-report.json",
]

NORMATIVE_FILES = [
    "LICENSE.md",
    "SOT.md",
    "compiler/Cargo.lock",
    "requirements-validation.lock",
    "spec/backend-profile-v1.md",
    "spec/estimated-resource-policy-v1.md",
    "spec/evidence-report-v7.md",
    "spec/ketline-1.0.md",
    "spec/kir-1.0.md",
    "spec/release-evidence-index-v1.md",
    "tests/conformance-manifest-v1.json",
]

CLAIMS = [
    {
        "id": "P1",
        "claim": "Ketline rejects the frozen negative suite before output generation with stable diagnostics.",
        "reports": ["check-comparison-report.json", "diagnostic-validation-report.json", "reference-suite-validation-report.json"],
    },
    {
        "id": "P2",
        "claim": "Two pinned QDK models produce reproducible estimates and policy decisions.",
        "reports": ["environment-validation-report.json", "estimate-validation-report.json"],
    },
    {
        "id": "P3",
        "claim": "All supported structural and estimated resource limits pass boundary and fail-closed tests.",
        "reports": ["estimate-validation-report.json", "structural-contract-validation-report.json"],
    },
    {
        "id": "P4",
        "claim": "The frozen physical reference programs preserve tested semantics across two runtime paths.",
        "reports": ["cross-backend-report.json", "reference-suite-validation-report.json"],
    },
    {
        "id": "P5",
        "claim": "The independent verifier accepts valid evidence and rejects changed artifact classes.",
        "reports": ["bell-evidence.json", "logical-x-evidence.json", "evidence-verification-report.json", "evidence-tamper-validation-report.json"],
    },
    {
        "id": "P6",
        "claim": "The executable KIR model covers the tested ownership, lifecycle, effect, and branch-join states.",
        "reports": ["kir-validation-report.json", "semantic-model-validation-report.json"],
    },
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
        artifacts.append(
            {
                "path": str(path.relative_to(ROOT)),
                "schema": value.get("schema"),
                "sha256": sha256(path),
            }
        )
    normative = []
    for name in NORMATIVE_FILES:
        path = ROOT / name
        if not path.is_file():
            raise AssertionError(f"missing normative file: {name}")
        normative.append({"path": name, "sha256": sha256(path)})
    compiler_version = subprocess.run(
        ["cargo", "run", "-q", "--manifest-path", str(ROOT / "compiler/Cargo.toml"), "-p", "ketline-cli", "--", "version", "--json"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    )
    version = json.loads(compiler_version.stdout)
    if version.get("version") != "1.0.0":
        raise AssertionError("release index requires compiler version 1.0.0")
    report_paths = {Path(item["path"]).name for item in artifacts}
    for claim in CLAIMS:
        if not set(claim["reports"]).issubset(report_paths):
            raise AssertionError(f"claim {claim['id']} references a missing report")
    return {
        "schema": "ketline.release-evidence-index.v1",
        "release": {
            "id": "ketline-1.0.0",
            "version": "1.0.0",
            "date": "2026-08-29",
            "compiler": version,
        },
        "claim_boundary": "The index proves artifact integrity and links tested claims to evidence. It does not prove hardware fault tolerance, formal soundness, quantum advantage, or unrestricted portability.",
        "claims": CLAIMS,
        "artifacts": sorted(artifacts, key=lambda item: item["path"]),
        "normative_files": sorted(normative, key=lambda item: item["path"]),
        "status": "passed",
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--report-dir", type=Path, default=ROOT / "reports/1.0.0")
    parser.add_argument("--output", type=Path, default=ROOT / "release/ketline-1.0.0-evidence-index.json")
    args = parser.parse_args()
    value = build(args.report_dir.resolve())
    args.output.parent.mkdir(parents=True, exist_ok=True)
    encoded = json.dumps(value, indent=2, sort_keys=True) + "\n"
    args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
