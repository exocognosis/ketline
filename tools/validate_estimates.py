#!/usr/bin/env python3
"""Validate two QDK models, policy enforcement, and ten-run determinism."""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

from estimate_qdk import MANIFEST, ROOT, display_path, run_estimate, sha256


MODEL_POLICIES = [
    (
        ROOT / "models/qdk-gate-based-v1.json",
        ROOT / "policies/qdk-reference-v1.json",
    ),
    (
        ROOT / "models/qdk-gate-based-conservative-v1.json",
        ROOT / "policies/qdk-conservative-v1.json",
    ),
]


def encoded(value: object) -> str:
    return json.dumps(value, indent=2, sort_keys=True) + "\n"


def enforce_policy(estimate_path: Path, policy_path: Path) -> dict[str, object]:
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
            "enforce-estimate",
            str(estimate_path),
            "--policy",
            str(policy_path),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(result.stdout)


def validate(source: Path, repetitions: int) -> dict[str, object]:
    if repetitions < 1:
        raise ValueError("repetitions must be at least one")
    model_results = []
    common_source_hash = None
    common_kir_hash = None
    common_qir_hash = None

    with tempfile.TemporaryDirectory(prefix="ketline-estimate-validation-") as directory:
        estimate_path = Path(directory) / "estimate.json"
        for model_path, policy_path in MODEL_POLICIES:
            report_hashes = []
            decision_hashes = []
            first_report = None
            first_policy_report = None
            for _ in range(repetitions):
                report = run_estimate(source, model_path)
                estimate_path.write_text(encoded(report))
                policy_report = enforce_policy(estimate_path, policy_path)
                report_hashes.append(hashlib.sha256(encoded(report).encode()).hexdigest())
                decision_hashes.append(
                    hashlib.sha256(
                        json.dumps(
                            policy_report["decisions"],
                            sort_keys=True,
                            separators=(",", ":"),
                        ).encode()
                    ).hexdigest()
                )
                first_report = first_report or report
                first_policy_report = first_policy_report or policy_report

            assert first_report is not None
            assert first_policy_report is not None
            if len(set(report_hashes)) != 1:
                raise RuntimeError(f"estimate output changed for {display_path(model_path)}")
            if len(set(decision_hashes)) != 1:
                raise RuntimeError(f"policy decisions changed for {display_path(policy_path)}")

            source_hash = first_report["source"]["sha256"]
            kir_hash = first_report["kir"]["sha256"]
            qir_hash = first_report["qir"]["sha256"]
            common_source_hash = common_source_hash or source_hash
            common_kir_hash = common_kir_hash or kir_hash
            common_qir_hash = common_qir_hash or qir_hash
            if (source_hash, kir_hash, qir_hash) != (
                common_source_hash,
                common_kir_hash,
                common_qir_hash,
            ):
                raise RuntimeError("the two model runs did not use identical source, KIR, and QIR")

            model_results.append(
                {
                    "model": {
                        "path": display_path(model_path),
                        "sha256": first_report["model"]["sha256"],
                    },
                    "policy": {
                        "path": display_path(policy_path),
                        "sha256": sha256(policy_path.read_bytes()),
                    },
                    "estimate_report_sha256": report_hashes[0],
                    "decision_sha256": decision_hashes[0],
                    "selected_estimate": first_policy_report["selected_estimate"],
                    "all_report_hashes_identical": True,
                    "all_decisions_identical": True,
                }
            )

    return {
        "schema": "ketline.estimate-validation.v1",
        "status": "passed",
        "source": {"path": display_path(source), "sha256": common_source_hash},
        "kir": {"format": "ketline-kir-1.0", "sha256": common_kir_hash},
        "qir": {
            "format": "QIR 1.0 adaptive_profile textual LLVM IR",
            "sha256": common_qir_hash,
        },
        "repetitions_per_model": repetitions,
        "models": model_results,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path, nargs="?", default=ROOT / "examples/03-logical-x.ket")
    parser.add_argument("--repetitions", type=int, default=10)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = validate(args.source.resolve(), args.repetitions)
    output = encoded(report)
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(output)
    print(output, end="")


if __name__ == "__main__":
    main()
