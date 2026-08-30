#!/usr/bin/env python3
"""Build one Ketline evidence report with a QDK estimate."""

from __future__ import annotations

import argparse
import json
import subprocess
import tempfile
from pathlib import Path

from estimate_qdk import ROOT, run_estimate


MANIFEST = ROOT / "compiler" / "Cargo.toml"


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("source", type=Path)
    parser.add_argument("--model", type=Path, default=ROOT / "models/qdk-gate-based-v1.json")
    parser.add_argument(
        "--policy", type=Path, default=ROOT / "policies/qdk-reference-v1.json"
    )
    parser.add_argument(
        "--profile",
        type=Path,
        default=ROOT / "profiles" / "qir-runner-adaptive-v1.json",
    )
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--runtime-result", type=Path)
    parser.add_argument(
        "--no-estimate",
        action="store_true",
        help="build runtime evidence without QDK estimate or estimate policy",
    )
    args = parser.parse_args()
    source = args.source.resolve()
    model = args.model.resolve()
    profile = args.profile.resolve()
    policy = args.policy.resolve()
    output = args.output.resolve()

    if args.no_estimate:
        command = [
            "cargo",
            "run",
            "-q",
            "--manifest-path",
            str(MANIFEST),
            "-p",
            "ketline-cli",
            "--",
            "evidence",
            str(source),
            "--profile",
            str(profile),
            "--output",
            str(output),
        ]
        if args.runtime_result:
            command.extend(["--runtime-result", str(args.runtime_result.resolve())])
        output.parent.mkdir(parents=True, exist_ok=True)
        subprocess.run(command, check=True)
        print(output)
        return

    estimate = run_estimate(source, model)
    with tempfile.TemporaryDirectory(prefix="ketline-evidence-") as directory:
        estimate_path = Path(directory) / "qdk-estimate.json"
        estimate_path.write_text(json.dumps(estimate, indent=2, sort_keys=True) + "\n")
        output.parent.mkdir(parents=True, exist_ok=True)
        command = [
                "cargo",
                "run",
                "-q",
                "--manifest-path",
                str(MANIFEST),
                "-p",
                "ketline-cli",
                "--",
                "evidence",
                str(source),
                "--model",
                str(model),
                "--profile",
                str(profile),
                "--estimator-report",
                str(estimate_path),
                "--policy",
                str(policy),
                "--output",
                str(output),
            ]
        if args.runtime_result:
            command.extend(["--runtime-result", str(args.runtime_result.resolve())])
        subprocess.run(
            command,
            check=True,
        )
    print(output)


if __name__ == "__main__":
    main()
