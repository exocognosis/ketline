#!/usr/bin/env python3
"""Verify one or more Ketline evidence reports."""

from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

from estimate_qdk import MANIFEST, ROOT, display_path


def verify(path: Path) -> dict[str, object]:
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
            str(path),
        ],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(result.stdout)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("reports", type=Path, nargs="+")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    results = []
    for path in args.reports:
        absolute = path.resolve()
        results.append(
            {
                "path": display_path(absolute),
                "verification": verify(absolute),
            }
        )
    report = {
        "schema": "ketline.evidence-verification-suite.v1",
        "status": "passed",
        "reports": results,
    }
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
