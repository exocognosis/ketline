#!/usr/bin/env python3
"""Sign a Ketline release index with an Ed25519 private key."""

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


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--index", type=Path, required=True)
    parser.add_argument("--private-key", type=Path, required=True)
    parser.add_argument("--public-key", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="ketline-sign-") as directory:
        raw_signature = Path(directory) / "signature.bin"
        subprocess.run(
            [openssl_command(), "pkeyutl", "-sign", "-rawin", "-inkey", str(args.private_key), "-in", str(args.index), "-out", str(raw_signature)],
            check=True, capture_output=True, text=True,
        )
        signature = base64.b64encode(raw_signature.read_bytes()).decode("ascii")
    record = {
        "schema": "ketline.release-signature.v1",
        "algorithm": "Ed25519",
        "signed_file": str(args.index.resolve().relative_to(ROOT)),
        "signed_sha256": sha256(args.index),
        "public_key": str(args.public_key.resolve().relative_to(ROOT)),
        "public_key_sha256": sha256(args.public_key),
        "signature_base64": signature,
    }
    args.output.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n")
    print(json.dumps(record, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
