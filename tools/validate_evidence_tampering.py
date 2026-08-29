#!/usr/bin/env python3
"""Check that the evidence verifier rejects changed artifact classes."""

from __future__ import annotations

import argparse
import copy
import hashlib
import json
import re
import subprocess
import tempfile
from pathlib import Path
from typing import Callable

from estimate_qdk import MANIFEST, ROOT, display_path


CODE = re.compile(r"error\[(V\d{3})\]")


def cases() -> list[tuple[str, str, Callable[[dict[str, object]], None]]]:
    return [
        ("source", "V012", lambda value: value["source"].update(sha256="changed")),
        ("kir", "V013", lambda value: value["artifacts"]["kir"].update(sha256="changed")),
        ("output", "V014", lambda value: value["artifacts"]["qir"].update(sha256="changed")),
        ("profile", "V015", lambda value: value["backend_profile"]["definition"].update(version="changed")),
        ("model", "V016", lambda value: value["model"]["report"].update(version="changed")),
        ("estimator", "V017", lambda value: value["estimator"]["report"]["estimates"][0].update(error=0.5)),
        ("policy", "V018", lambda value: value["estimated_resource_policy"]["decisions"][0].update(actual=1)),
        ("runtime_result", "V019", lambda value: value["runtime_result"]["report"]["programs"][0]["qir_runner_counts"].update({"00": 1})),
        ("compiler_pass", "V020", lambda value: value["passes"][0].update(name="changed")),
    ]


def validate(evidence_path: Path) -> dict[str, object]:
    contents = evidence_path.read_bytes()
    original = json.loads(contents)
    results = []
    with tempfile.TemporaryDirectory(prefix="ketline-evidence-tamper-") as directory:
        changed_path = Path(directory) / "changed-evidence.json"
        for name, expected_code, change in cases():
            changed = copy.deepcopy(original)
            change(changed)
            changed_path.write_text(json.dumps(changed, indent=2, sort_keys=True) + "\n")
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
                    "verify-evidence",
                    str(changed_path),
                ],
                cwd=ROOT,
                capture_output=True,
                text=True,
            )
            match = CODE.search(result.stderr)
            actual_code = match.group(1) if match else None
            if result.returncode == 0 or actual_code != expected_code:
                raise AssertionError(
                    f"{name} expected {expected_code}, got {actual_code}: {result.stderr}"
                )
            results.append(
                {
                    "artifact_class": name,
                    "expected_code": expected_code,
                    "actual_code": actual_code,
                    "status": "passed",
                }
            )
    return {
        "schema": "ketline.evidence-tamper-validation.v1",
        "status": "passed",
        "evidence": {
            "path": display_path(evidence_path),
            "sha256": hashlib.sha256(contents).hexdigest(),
        },
        "cases": results,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("evidence", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = validate(args.evidence.resolve())
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
