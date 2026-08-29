#!/usr/bin/env python3
"""Validate the pinned Ketline release environment."""

from __future__ import annotations

import argparse
import hashlib
import importlib.metadata
import json
import platform
import re
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
PYTHON_LOCK = ROOT / "requirements-validation.lock"
CARGO_LOCK = ROOT / "compiler/Cargo.lock"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def locked_distributions() -> dict[str, str]:
    values = {}
    for line in PYTHON_LOCK.read_text().splitlines():
        if not line or line.startswith("#"):
            continue
        name, version = line.split("==", 1)
        values[name] = version
    return values


def validate() -> dict[str, object]:
    if sys.version_info[:2] != (3, 12):
        raise AssertionError(f"Python 3.12 is required, got {platform.python_version()}")
    distributions = []
    for name, expected in sorted(locked_distributions().items()):
        actual = importlib.metadata.version(name)
        if actual != expected:
            raise AssertionError(f"{name} requires {expected}, got {actual}")
        distributions.append({"name": name, "version": actual, "status": "passed"})
    compiler = subprocess.run(
        ["cargo", "run", "-q", "--manifest-path", str(ROOT / "compiler/Cargo.toml"), "-p", "ketline-cli", "--", "--version"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    ).stdout.strip()
    if not re.fullmatch(r"ketline \d+\.\d+\.\d+", compiler):
        raise AssertionError(f"unexpected compiler version: {compiler}")
    return {
        "schema": "ketline.environment-validation.v1",
        "status": "passed",
        "compiler_version": compiler,
        "python": platform.python_version(),
        "operating_system": platform.platform(),
        "machine": platform.machine(),
        "rustc": subprocess.run(["rustc", "--version"], capture_output=True, text=True, check=True).stdout.strip(),
        "cargo": subprocess.run(["cargo", "--version"], capture_output=True, text=True, check=True).stdout.strip(),
        "locks": {
            "python": {"path": "requirements-validation.lock", "sha256": sha256(PYTHON_LOCK)},
            "cargo": {"path": "compiler/Cargo.lock", "sha256": sha256(CARGO_LOCK)},
        },
        "python_distributions": distributions,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = validate()
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
