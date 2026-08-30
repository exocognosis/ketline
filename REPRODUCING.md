# Reproduce the Ketline 1.1 candidate proof reports

Use Python 3.12, OpenSSL 3, and the Rust toolchain that
`rust-toolchain.toml` selects.

Run these commands from the repository root:

```sh
python3.12 -m venv .venv
. .venv/bin/activate
python -m pip install -r requirements-validation.lock
python tools/reproduce_release_1_1.py --output-dir build/reproduction
```

The final command checks the compiler, the two lockfiles, all tests, scale
limits, diagnostics, KIR semantics, two runtime paths, two estimator models,
the five-workflow comparison, the published estimate baseline, evidence
verification, determinism, and tamper rejection.

Verify the signed release index after the proof command:

```sh
python tools/validate_release_index.py \
  --index release/ketline-1.1.0-candidate-evidence-index.json \
  --signature release/ketline-1.1.0-candidate-evidence-index.sig.json \
  --public-key release/ketline-release-v2-public.pem
```

The command writes `build/reproduction/reproduction-report.json`. Each report
record includes its SHA-256 hash. The environment report records the compiler,
Python, Rust, operating system, machine, installed Python distributions, and
lockfile hashes.

Delete `.venv` and `build/reproduction` before a clean reproduction run.

This command proves the local candidate state. It does not complete the
independent-developer or exact-commit hosted publication gates.
