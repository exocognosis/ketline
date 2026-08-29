#!/usr/bin/env python3
"""Validate the frozen Ketline 1.0 reference-program manifest."""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "tests/conformance-manifest-v1.json"
CARGO = ROOT / "compiler/Cargo.toml"


def resources(source: Path) -> dict[str, object]:
    result = subprocess.run(
        ["cargo", "run", "-q", "--manifest-path", str(CARGO), "-p", "ketline-cli", "--", "resources", str(source)],
        cwd=ROOT, capture_output=True, text=True, check=True,
    )
    return json.loads(result.stdout)


def validate() -> dict[str, object]:
    manifest = json.loads(MANIFEST.read_text())
    if manifest.get("schema") != "ketline.conformance-manifest.v1" or manifest.get("version") != "1.0.0":
        raise AssertionError("unsupported conformance manifest")
    programs = manifest.get("programs")
    if not isinstance(programs, list) or len(programs) != 25:
        raise AssertionError("the frozen manifest must contain 25 programs")
    actual_sources = sorted(path.name for path in (ROOT / "examples").glob("*.ket"))
    manifest_sources = sorted(program["source"] for program in programs)
    if actual_sources != manifest_sources:
        raise AssertionError("manifest and example source sets differ")
    fields = manifest["resource_fields"]
    profile_sets = manifest["profile_sets"]
    cases = []
    tags = set()
    for program in programs:
        source = ROOT / "examples" / program["source"]
        report = resources(source)
        observed = [report["structural"][field] for field in fields]
        if observed != program["resources"]:
            raise AssertionError(f"{source.name} resources changed: {observed}")
        profiles = profile_sets.get(program["profile_set"])
        if not profiles or any(not (ROOT / profile).is_file() for profile in profiles):
            raise AssertionError(f"{source.name} has an invalid profile set")
        if not program["inputs"] or not program["expected_semantics"] or not program["acceptance"]:
            raise AssertionError(f"{source.name} has an incomplete acceptance record")
        tags.update(program["tags"])
        cases.append(
            {
                "source": source.name,
                "source_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
                "profile_set": program["profile_set"],
                "resources": dict(zip(fields, observed, strict=True)),
                "status": "passed",
            }
        )
    required_tags = {"bell", "teleportation", "reset", "phase", "bounded_loop", "move", "borrow", "logical", "estimator", "adaptive_control"}
    if not required_tags.issubset(tags):
        raise AssertionError(f"reference tags are missing: {sorted(required_tags - tags)}")
    return {
        "schema": "ketline.reference-suite-validation.v1",
        "status": "passed",
        "manifest": "tests/conformance-manifest-v1.json",
        "manifest_sha256": hashlib.sha256(MANIFEST.read_bytes()).hexdigest(),
        "program_count": len(cases),
        "required_tags": sorted(required_tags),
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
