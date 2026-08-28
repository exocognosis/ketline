# Ketline

Ketline is an executable quantum-language research prototype. It tests a
specific design thesis:

> A quantum language can detect invalid qubit use and expose fault-tolerant
> resource costs before it sends a program to a quantum backend.

Version 0.1 implements a Rust compiler, linear qubit checks, declared effects,
source resource contracts, a small intermediate representation, OpenQASM 3
output, and model-labeled resource reports.

## Proposed language properties

- Linear qubit ownership
- Explicit measurement and reset effects
- Safe temporary-qubit cleanup
- Error and resource contracts
- Logical-qubit and fault-tolerance models
- Hardware-independent source programs
- OpenQASM 3 output for the first executable release
- Quantum Intermediate Representation (QIR) output after the first release

These properties are hypotheses until the research and evaluation gates confirm
them.

## Project documents

- [PLAN.md](PLAN.md): ordered execution plan and release gates
- [Project charter](docs/project-charter.md): purpose, scope, and non-goals
- [Prior-art study](docs/prior-art-study.md): comparison method and open questions
- [Language design](docs/language-design.md): proposed semantics and example syntax
- [Compiler architecture](docs/compiler-architecture.md): components and data flow
- [Evaluation plan](docs/evaluation-plan.md): benchmarks and acceptance criteria
- [Risks and decisions](docs/risks-and-decisions.md): risks, mitigations, and decisions
- [Project status](STATUS.md): current proof state and next actions
- [Draft specification](spec/ketline-0.1.md): executable version 0.1 language
- [Benchmark report](docs/benchmark-report.md): Qiskit comparison and simulation
- [Known limitations](docs/known-limitations.md): unsupported features and proof boundaries

## Quick start

Build and test the compiler:

```sh
cargo build --manifest-path compiler/Cargo.toml --release
cargo test --manifest-path compiler/Cargo.toml --workspace
```

Check a program:

```sh
./compiler/target/release/ketline check examples/01-bell-pair.ket
```

Generate OpenQASM 3:

```sh
./compiler/target/release/ketline build examples/01-bell-pair.ket
```

Generate a structural resource report:

```sh
./compiler/target/release/ketline resources examples/01-bell-pair.ket
```

Run the illustrative logical resource model:

```sh
./compiler/target/release/ketline resources examples/03-logical-x.ket \
  --model models/toy-surface-v0.model
```

Validate generated OpenQASM and the two behavior benchmarks:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements-validation.txt
.venv/bin/python tools/validate_qasm.py
```

## Initial success condition

The version 0.1 prototype:

1. Rejects invalid qubit ownership and effect use at compile time.
2. Compiles valid programs to OpenQASM 3.
3. Runs the generated programs through at least one existing simulator.
4. Produces reproducible resource reports for the benchmark suite.
5. Detects five of five selected Ketline policy violations before emission.

The checked-in reports record the exact validation results.

## Current boundary

The project does not claim formal soundness, research novelty, or
fault-tolerant hardware execution. The Phase 0 study found that several proposed
features already exist in Guppy, Silq, Q#, CUDA-Q, OpenQASM 3, and QIR. Ketline
tests their integration with source resource contracts.
