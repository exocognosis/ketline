#!/usr/bin/env python3
"""Verify a Ketline evidence index, signature, and linked files."""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import subprocess
import tempfile
from pathlib import Path

from release_crypto import openssl_command


ROOT = Path(__file__).resolve().parents[1]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(root: Path, index_path: Path, signature_path: Path, public_key_path: Path) -> dict[str, object]:
    signature = json.loads(signature_path.read_text())
    if signature.get("schema") != "ketline.release-signature.v1" or signature.get("algorithm") != "Ed25519":
        raise AssertionError("unsupported release signature")
    if sha256(index_path) != signature.get("signed_sha256"):
        raise AssertionError("release index hash mismatch")
    if sha256(public_key_path) != signature.get("public_key_sha256"):
        raise AssertionError("release public-key hash mismatch")
    try:
        raw_signature = base64.b64decode(signature["signature_base64"], validate=True)
    except (KeyError, ValueError) as error:
        raise AssertionError("invalid release signature encoding") from error
    with tempfile.TemporaryDirectory(prefix="ketline-verify-index-") as directory:
        signature_file = Path(directory) / "signature.bin"
        signature_file.write_bytes(raw_signature)
        result = subprocess.run(
            [openssl_command(), "pkeyutl", "-verify", "-pubin", "-inkey", str(public_key_path), "-rawin", "-in", str(index_path), "-sigfile", str(signature_file)],
            capture_output=True, text=True, check=False,
        )
        if result.returncode != 0:
            raise AssertionError("Ed25519 release signature verification failed")
    index = json.loads(index_path.read_text())
    if index.get("schema") != "ketline.release-evidence-index.v1" or index.get("status") != "passed":
        raise AssertionError("unsupported or failed release index")
    release = index.get("release", {})
    release_version = release.get("version")
    if release_version not in {"1.0.0", "1.1.0"} or release.get("compiler", {}).get("version") != release_version:
        raise AssertionError("release or compiler version mismatch")
    artifacts = index.get("artifacts", [])
    normative = index.get("normative_files", [])
    artifact_names = set()
    checked = []
    for record in [*artifacts, *normative]:
        relative = record.get("path")
        if not isinstance(relative, str) or Path(relative).is_absolute() or ".." in Path(relative).parts:
            raise AssertionError("release index contains an unsafe path")
        path = root / relative
        if not path.is_file() or sha256(path) != record.get("sha256"):
            raise AssertionError(f"release file hash mismatch: {relative}")
        if record in artifacts:
            value = json.loads(path.read_text())
            if value.get("schema") != record.get("schema") or value.get("status") != "passed":
                raise AssertionError(f"release artifact schema or status mismatch: {relative}")
            artifact_names.add(Path(relative).name)
        checked.append(relative)
    claims = index.get("claims", [])
    expected_claims = [f"P{index}" for index in range(1, len(claims) + 1)]
    if len(claims) < 6 or [claim.get("id") for claim in claims] != expected_claims:
        raise AssertionError("release claims are incomplete or out of order")
    for claim in claims:
        if not set(claim.get("reports", [])).issubset(artifact_names):
            raise AssertionError(f"claim {claim.get('id')} references an unindexed report")
    return {
        "schema": "ketline.release-index-verification.v1",
        "status": "passed",
        "release": release_version,
        "signature_algorithm": "Ed25519",
        "public_key_sha256": signature["public_key_sha256"],
        "index_sha256": signature["signed_sha256"],
        "claim_count": len(claims),
        "checked_file_count": len(checked),
        "checked_files": sorted(checked),
    }


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--index", type=Path, required=True)
    parser.add_argument("--signature", type=Path, required=True)
    parser.add_argument("--public-key", type=Path, required=True)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = verify(args.root.resolve(), args.index.resolve(), args.signature.resolve(), args.public_key.resolve())
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(encoded)
    print(encoded, end="")


if __name__ == "__main__":
    main()
