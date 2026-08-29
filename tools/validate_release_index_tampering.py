#!/usr/bin/env python3
"""Prove fail-closed behavior for release-index tampering."""

from __future__ import annotations

import argparse
import base64
import json
import shutil
import tempfile
from pathlib import Path

from validate_release_index import verify


ROOT = Path(__file__).resolve().parents[1]


def copy_release_tree(destination: Path, index: Path, signature: Path, public_key: Path) -> tuple[Path, Path, Path]:
    value = json.loads(index.read_text())
    paths = [record["path"] for record in [*value["artifacts"], *value["normative_files"]]]
    paths.extend([str(index.relative_to(ROOT)), str(signature.relative_to(ROOT)), str(public_key.relative_to(ROOT))])
    for relative in paths:
        target = destination / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / relative, target)
    return destination / index.relative_to(ROOT), destination / signature.relative_to(ROOT), destination / public_key.relative_to(ROOT)


def expect_failure(root: Path, index: Path, signature: Path, public_key: Path) -> None:
    try:
        verify(root, index, signature, public_key)
    except (AssertionError, json.JSONDecodeError):
        return
    raise AssertionError("tampered release data passed verification")


def validate(index: Path, signature: Path, public_key: Path) -> dict[str, object]:
    verify(ROOT, index, signature, public_key)
    cases = []
    for name in ["index", "signature", "artifact"]:
        with tempfile.TemporaryDirectory(prefix=f"ketline-release-{name}-") as directory_name:
            root = Path(directory_name)
            copied_index, copied_signature, copied_key = copy_release_tree(root, index, signature, public_key)
            if name == "index":
                copied_index.write_bytes(copied_index.read_bytes() + b" ")
            elif name == "signature":
                value = json.loads(copied_signature.read_text())
                raw = bytearray(base64.b64decode(value["signature_base64"]))
                raw[0] ^= 1
                value["signature_base64"] = base64.b64encode(raw).decode("ascii")
                copied_signature.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")
            else:
                value = json.loads(copied_index.read_text())
                artifact = root / value["artifacts"][0]["path"]
                artifact.write_bytes(artifact.read_bytes() + b" ")
            expect_failure(root, copied_index, copied_signature, copied_key)
            cases.append({"changed": name, "status": "passed"})
    return {
        "schema": "ketline.release-index-tamper-validation.v1",
        "status": "passed",
        "cases": cases,
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--index", type=Path, required=True)
    parser.add_argument("--signature", type=Path, required=True)
    parser.add_argument("--public-key", type=Path, required=True)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = validate(args.index.resolve(), args.signature.resolve(), args.public_key.resolve())
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
