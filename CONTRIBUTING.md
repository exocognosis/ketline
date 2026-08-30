# Contributing to Ketline

Ketline accepts focused bug reports, conformance cases, documentation fixes,
and language-change proposals.

## Before you start

1. Read [SOT.md](SOT.md).
2. Read [the language-change process](docs/language-change-process.md).
3. Search existing issues.
4. Open an issue before a change adds syntax, changes KIR, or changes a proof
   obligation.

## Development checks

Use Rust stable and Python 3.12. Run:

```sh
cargo fmt --manifest-path compiler/Cargo.toml --all -- --check
cargo clippy --manifest-path compiler/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path compiler/Cargo.toml --workspace
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements-validation.lock
.venv/bin/python tools/reproduce_release_1_1.py --output-dir build/reproduction
```

Do not change generated evidence by hand. State the tested operating system,
tool versions, and commands in the pull request.

## Required coverage

A language change must add positive and negative tests. It must also define KIR,
profile, output, evidence, and compatibility effects.

All contributions use the Apache License, Version 2.0.
