"""Locate an OpenSSL 3 command with Ed25519 support."""

from __future__ import annotations

import shutil
import subprocess
from pathlib import Path


def openssl_command() -> str:
    candidates = [
        shutil.which("openssl"),
        "/opt/homebrew/opt/openssl@3/bin/openssl",
        "/opt/homebrew/bin/openssl",
        "/usr/local/opt/openssl@3/bin/openssl",
    ]
    for candidate in candidates:
        if not candidate or not Path(candidate).is_file():
            continue
        result = subprocess.run(
            [candidate, "version"], capture_output=True, text=True, check=False
        )
        if result.returncode == 0 and result.stdout.startswith("OpenSSL 3."):
            return candidate
    raise RuntimeError("OpenSSL 3 with Ed25519 support is required")
