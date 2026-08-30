# Five-minute quick start

## Requirements

Install Rust stable, Python 3.12, and Git.

## Build and check

```sh
git clone https://github.com/exocognosis/ketline.git
cd ketline
cargo build --manifest-path compiler/Cargo.toml --release
./compiler/target/release/ketline check examples/26-phase-estimation.ket
```

The check must return `check passed`.

## Generate both output forms

```sh
mkdir -p build
./compiler/target/release/ketline build examples/26-phase-estimation.ket \
  --profile profiles/qiskit-aer-openqasm3-v1.json \
  --output build/phase-estimation.qasm
./compiler/target/release/ketline build examples/26-phase-estimation.ket \
  --emit qir --profile profiles/qir-runner-adaptive-v1.json \
  --output build/phase-estimation.ll
```

## Run the community demonstrations

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements-validation.lock
.venv/bin/python tools/run_community_mvp.py --output build/community-mvp-report.json
```

The final JSON field must be `"status": "passed"`.

## See an early rejection

```sh
./compiler/target/release/ketline check tests/reject/04-use-after-measure.ket
```

Ketline must return diagnostic `Q003` before it generates output.
