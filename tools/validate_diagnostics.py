#!/usr/bin/env python3
"""Validate stable codes, source locations, and deterministic diagnostics."""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "compiler/Cargo.toml"
REJECT = ROOT / "tests/reject"
PROFILE = ROOT / "profiles/qiskit-aer-openqasm3-v1.json"
DIAGNOSTIC = re.compile(r"error\[([A-Z]\d{3})\] at (\d+):(\d+): ([^\n]+)")


def command(source: Path, build: bool) -> list[str]:
    base = [
        "cargo",
        "run",
        "-q",
        "--manifest-path",
        str(MANIFEST),
        "-p",
        "ketline-cli",
        "--",
    ]
    if build:
        return base + [
            "build",
            str(source),
            "--emit",
            "openqasm3",
            "--profile",
            str(PROFILE),
        ]
    return base + ["check", str(source)]


def expected(source: Path) -> tuple[str, bool]:
    first = source.read_text().splitlines()[0]
    if first.startswith("// expect-build: "):
        return first.removeprefix("// expect-build: ").strip(), True
    if first.startswith("// expect: "):
        return first.removeprefix("// expect: ").strip(), False
    raise AssertionError(f"{source.name} has no expected diagnostic")


def run_case(source: Path) -> dict[str, object]:
    expected_code, build = expected(source)
    if build:
        profile_expectation = next(
            (
                line.removeprefix("// expect-profile: ").strip()
                for line in source.read_text().splitlines()
                if line.startswith("// expect-profile: ")
            ),
            None,
        )
        if profile_expectation:
            expected_code = profile_expectation
    results = [
        subprocess.run(
            command(source, build),
            cwd=ROOT,
            env=os.environ.copy(),
            capture_output=True,
            text=True,
            check=False,
        )
        for _ in range(2)
    ]
    if any(result.returncode == 0 for result in results):
        raise AssertionError(f"{source.name} did not fail")
    matches = [
        next(
            (match for match in DIAGNOSTIC.finditer(result.stderr) if match.group(1) == expected_code),
            None,
        )
        for result in results
    ]
    if any(match is None for match in matches):
        raise AssertionError(f"{source.name} has no structured diagnostic")
    first = matches[0]
    assert first is not None
    code, line, column, message = first.groups()
    if int(line) < 1 or int(column) < 1 or not message.strip():
        raise AssertionError(f"{source.name} has an invalid diagnostic location or message")
    if results[0].stderr != results[1].stderr:
        raise AssertionError(f"{source.name} diagnostic changed across repeated checks")
    if str(ROOT) in results[0].stderr:
        raise AssertionError(f"{source.name} diagnostic contains an absolute repository path")
    return {
        "source": source.name,
        "mode": "build" if build else "check",
        "expected_code": expected_code,
        "actual_code": code,
        "line": int(line),
        "column": int(column),
        "message": message,
        "deterministic_repetitions": 2,
        "status": "passed",
    }


def validate() -> dict[str, object]:
    sources = sorted(REJECT.glob("*.ket"))
    if len(sources) != 50:
        raise AssertionError(f"expected 50 negative programs, found {len(sources)}")
    cases = [run_case(source) for source in sources]
    return {
        "schema": "ketline.diagnostic-validation.v1",
        "status": "passed",
        "requirements": {
            "negative_programs": 50,
            "stable_code": True,
            "one_based_source_location": True,
            "nonempty_message": True,
            "deterministic_output": True,
            "no_absolute_repository_path": True,
        },
        "cases": cases,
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
