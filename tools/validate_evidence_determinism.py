#!/usr/bin/env python3
"""Build complete Bell evidence ten times and compare exact bytes."""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

from estimate_qdk import ROOT, display_path, sha256


def validate(runtime_result: Path, repetitions: int) -> dict[str, object]:
    if repetitions < 1:
        raise ValueError("repetitions must be at least one")
    hashes = []
    with tempfile.TemporaryDirectory(prefix="ketline-evidence-determinism-") as directory:
        evidence_path = Path(directory) / "complete-bell-evidence.json"
        for _ in range(repetitions):
            subprocess.run(
                [
                    sys.executable,
                    str(ROOT / "tools/build_evidence.py"),
                    str(ROOT / "examples/01-bell-pair.ket"),
                    "--policy",
                    str(ROOT / "policies/qdk-bell-reference-v1.json"),
                    "--profile",
                    str(ROOT / "profiles/qir-runner-adaptive-v1.json"),
                    "--runtime-result",
                    str(runtime_result),
                    "--output",
                    str(evidence_path),
                ],
                cwd=ROOT,
                check=True,
                capture_output=True,
                text=True,
            )
            hashes.append(hashlib.sha256(evidence_path.read_bytes()).hexdigest())
    if len(set(hashes)) != 1:
        raise RuntimeError("complete evidence bytes changed between builds")
    source = ROOT / "examples/01-bell-pair.ket"
    return {
        "schema": "ketline.evidence-determinism.v1",
        "status": "passed",
        "source": {"path": display_path(source), "sha256": sha256(source.read_bytes())},
        "runtime_result": {
            "path": display_path(runtime_result),
            "sha256": sha256(runtime_result.read_bytes()),
        },
        "repetitions": repetitions,
        "evidence_sha256": hashes[0],
        "all_hashes_identical": True,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--runtime-result", type=Path, required=True)
    parser.add_argument("--repetitions", type=int, default=10)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = validate(args.runtime_result.resolve(), args.repetitions)
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
