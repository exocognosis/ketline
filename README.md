# Ketline

Ketline is an assurance-oriented quantum programming language for
resource-constrained, backend-profiled, and auditable quantum programs.

> Quantum programs with enforceable contracts and verifiable compilation
> evidence.

Ketline checks qubit use, resource limits, operation effects, and backend
requirements before output generation. It emits OpenQASM 3 or Quantum
Intermediate Representation (QIR). It records verifiable evidence for each
material compilation decision.

Ketline complements Qiskit, Q#, Cirq, CUDA-Q, OpenQASM, quantum simulators,
runtimes, and hardware services. It does not replace them. Existing tools can
consume the standards-based output that Ketline generates.

Ketline 1.1 is a quantum-community MVP candidate for this product thesis:

1. Find defined quantum-program errors before output generation.
2. Make fault-tolerant resource estimates reproducible.
3. Stop programs that exceed an approved resource budget.
4. Preserve tested program meaning across declared backend paths.
5. Make compilation decisions auditable through verifiable evidence.

Version 1.1 implements a Rust compiler, linear qubit checks, declared effects,
source resource contracts, the Ketline intermediate representation (KIR),
OpenQASM 3 output, QIR output, evidence reports, and Microsoft QDK resource
estimation. KIR 1.1 has deterministic JSON, compatibility rules, source spans,
and an executable ownership and effect model. Typed operations, non-recursive
calls, fixed collections, and bounded loops expand before analysis. Versioned
backend profiles reject unsupported KIR requirements before output generation.
Versioned resource policies reject estimates above approved physical-qubit,
runtime, and error limits before execution.
Evidence-report v8 records runtime results and supports deterministic
verification against local artifacts.
Version 1.1 freezes 28 valid programs, 50 negative programs, 16 structural
resource contracts, two backend profiles, two estimator models, the language
specification, and the report schemas. A signed release index links claims P1
through P8 to their checked evidence.

Version 1.1 adds numeric rotations, controlled Pauli operations, adjoint gates,
and bounded Boolean measurement conditions. Phase estimation, two-qubit Grover
search, and repetition-code correction run through OpenQASM 3 on Qiskit Aer and
QIR on QIR Runner. Direct comparison fixtures cover Qiskit, Q#, Guppy, and
OpenQASM 3.

## Proposed language properties

- Linear qubit ownership
- Explicit measurement and reset effects
- Safe temporary-qubit cleanup
- Error and resource contracts
- Logical-qubit and fault-tolerance models
- Hardware-independent source programs
- OpenQASM 3 and Quantum Intermediate Representation (QIR) output
- Hash-linked compiler and estimator evidence

These properties are hypotheses until the research and evaluation gates confirm
them.

## Project documents

- [Source of truth](SOT.md): final capabilities, proof obligations, and 1.0 gate
- [PLAN.md](PLAN.md): ordered execution plan and release gates
- [Project charter](docs/project-charter.md): purpose, scope, and non-goals
- [Quantum-community MVP](docs/quantum-community-mvp.md): version 1.1
  publication strategy and acceptance gate
- [Prior-art study](docs/prior-art-study.md): comparison method and open questions
- [Language design](docs/language-design.md): proposed semantics and example syntax
- [Compiler architecture](docs/compiler-architecture.md): components and data flow
- [Evaluation plan](docs/evaluation-plan.md): benchmarks and acceptance criteria
- [Risks and decisions](docs/risks-and-decisions.md): risks, mitigations, and decisions
- [Project status](STATUS.md): current proof state and next actions
- [Version 0.2 specification](spec/ketline-0.2.md): source and output rules
- [Version 0.3 specification](spec/ketline-0.3.md): profiled build and evidence rules
- [Version 0.4 specification](spec/ketline-0.4.md): KIR and semantic-model rules
- [Version 0.5 specification](spec/ketline-0.5.md): operations and source-expansion rules
- [Version 0.6 specification](spec/ketline-0.6.md): estimated-resource enforcement
- [Version 0.7 specification](spec/ketline-0.7.md): evidence verification and runtime results
- [Version 0.8 specification](spec/ketline-0.8.md): scale, diagnostics, and reproduction
- [Version 1.0 specification](spec/ketline-1.0.md): frozen language and compiler subset
- [Version 1.1 specification](spec/ketline-1.1.md): rotations, modifiers, and Boolean conditions
- [Reproduction command](REPRODUCING.md): pinned local proof procedure
- [Evidence report v7](spec/evidence-report-v7.md): frozen report schema, hashing, and diagnostics
- [Evidence report v8](spec/evidence-report-v8.md): KIR 1.1 evidence and verifier rules
- [Release evidence index v1](spec/release-evidence-index-v1.md): claim links and Ed25519 signature
- [Estimated resource policy v1](spec/estimated-resource-policy-v1.md): policy schema and diagnostics
- [KIR 1.0 specification](spec/kir-1.0.md): schema, compatibility, and semantics
- [KIR 1.1 specification](spec/kir-1.1.md): gate parameters and Boolean branch values
- [Backend profile v1](spec/backend-profile-v1.md): capability schema and diagnostics
- [Benchmark report](docs/benchmark-report.md): Qiskit comparison and simulation
- [Known limitations](docs/known-limitations.md): unsupported features and proof boundaries
- [Version 0.7 evidence verification](reports/0.7.0/evidence-verification-report.json): valid report checks
- [Version 0.7 evidence determinism](reports/0.7.0/evidence-determinism-report.json): ten identical builds
- [Version 0.7 tamper validation](reports/0.7.0/evidence-tamper-validation-report.json): changed artifact checks
- [Version 0.8 reproduction](reports/0.8.0/reproduction-report.json): complete clean-environment gate
- [Version 0.8 scale report](reports/0.8.0/scale-validation-report.json): minimum capacity and resource use
- [Version 0.8 diagnostic report](reports/0.8.0/diagnostic-validation-report.json): fifty stable-code checks
- [Version 0.8 semantic report](reports/0.8.0/semantic-model-validation-report.json): full negative-suite classification
- [Version 0.8 cross-backend report](reports/0.8.0/cross-backend-report.json): twenty-four physical programs
- [Version 1.0 reproduction](reports/1.0.0/reproduction-report.json): complete clean-environment proof command
- [Version 1.0 release-index verification](reports/1.0.0/release-index-verification-report.json): signature and linked hashes
- [Version 1.0 release-index tamper validation](reports/1.0.0/release-index-tamper-validation-report.json): changed index, signature, and artifact checks
- [Version 1.0 release verification](release/README.md): signed index verification
- [Version 1.1 candidate reproduction](reports/1.1.0/reproduction-report.json): 23 local proof gates
- [Version 1.1 community comparison](reports/1.1.0/community-comparison-report.json): five workflow paths
- [Version 1.1 estimate baseline](reports/1.1.0/estimate-baseline-validation-report.json): QDK and published analytic lower bound
- [Version 1.1 candidate index](release/ketline-1.1.0-candidate-evidence-index.json): signed claims P1 through P8
- [Five-minute quick start](docs/quickstart-5-minutes.md): installation and demonstration command
- [Candidate paper](paper/ketline-1.1-community-mvp.md): contribution, comparison, estimates, and limits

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

Check calls, fixed collections, and bounded loops:

```sh
./compiler/target/release/ketline check examples/11-operation-calls.ket
./compiler/target/release/ketline check examples/13-array-loop.ket
```

Generate OpenQASM 3:

```sh
./compiler/target/release/ketline build examples/01-bell-pair.ket \
  --profile profiles/qiskit-aer-openqasm3-v1.json
```

Generate QIR:

```sh
./compiler/target/release/ketline build examples/01-bell-pair.ket \
  --emit qir --profile profiles/qir-runner-adaptive-v1.json \
  --output build/bell.ll
```

Generate and validate KIR 1.1:

```sh
./compiler/target/release/ketline build examples/01-bell-pair.ket \
  --emit kir --output build/bell.kir.json
./compiler/target/release/ketline validate-kir build/bell.kir.json
```

Generate a structural resource report:

```sh
./compiler/target/release/ketline resources examples/01-bell-pair.ket
```

Install the pinned backend and estimator packages:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements-validation.lock
```

Run the Microsoft QDK resource estimator. The script applies the stricter of
the model limit and the source `logical_error` target.

```sh
.venv/bin/python tools/estimate_qdk.py examples/03-logical-x.ket
```

Enforce the reference estimated-resource policy:

```sh
.venv/bin/python tools/estimate_qdk.py examples/03-logical-x.ket \
  --output build/logical-x-estimate.json
./compiler/target/release/ketline enforce-estimate \
  build/logical-x-estimate.json --policy policies/qdk-reference-v1.json
```

Run ten estimates for each checked-in model and compare their hashes:

```sh
.venv/bin/python tools/validate_estimates.py
```

Validate OpenQASM 3 on Qiskit Aer and QIR on QIR Runner:

```sh
.venv/bin/python tools/validate_backends.py
```

Build one hash-linked evidence report:

```sh
.venv/bin/python tools/build_evidence.py examples/03-logical-x.ket \
  --profile profiles/qdk-qre-qir-v1.json \
  --output build/logical-x-evidence.json
```

Build complete Bell evidence with runtime results:

```sh
.venv/bin/python tools/validate_backends.py \
  --output build/cross-backend-report.json
.venv/bin/python tools/build_evidence.py examples/01-bell-pair.ket \
  --policy policies/qdk-bell-reference-v1.json \
  --profile profiles/qir-runner-adaptive-v1.json \
  --runtime-result build/cross-backend-report.json \
  --output build/bell-evidence.json
```

Verify the report:

```sh
./compiler/target/release/ketline verify-evidence build/bell-evidence.json
```

Run all version 1.1 candidate proof gates with one command:

```sh
.venv/bin/python tools/reproduce_release_1_1.py --output-dir build/reproduction
```

## Initial success condition

The version 1.0 research demonstration:

1. Rejects invalid qubit ownership and effect use at compile time.
2. Compiles valid programs to OpenQASM 3 and QIR 1.0.
3. Runs generated programs on Qiskit Aer and QIR Runner.
4. Produces reproducible resource reports for the benchmark suite.
5. Rejects fifty negative conformance programs with stable codes and source locations.
6. Records source, KIR, OpenQASM, QIR, model, and estimator hashes.
7. Rejects backend capability mismatches before output generation.
8. Serializes KIR 1.0 and checks its ownership and effect transitions.
9. Records the input and output hash of each compiler pass.
10. Checks typed non-recursive calls and qubit ownership transfers.
11. Expands fixed collections and bounded loops before resource analysis.
12. Enforces three estimated-resource limits with stable diagnostics.
13. Reproduces QDK estimates under two versioned model profiles.
14. Records policy hashes and all estimate decisions in evidence-report v5.
15. Records runtime-result hashes and execution settings in evidence-report v6.
16. Reconstructs reports and rejects nine changed artifact classes.
17. Compiles the required 32-operation, 1,024-element, 1,024-qubit, and
    100,000-instruction scale programs.
18. Classifies all fifty negative programs by compiler or KIR validation layer.
19. Reproduces all local proof reports from two pinned dependency locks with one
    command.
20. Enforces 16 structural resource contracts across 48 boundary checks.
21. Freezes the 25-program semantic and resource manifest.
22. Signs the release evidence index with Ed25519 and rejects changed index,
    signature, or artifact bytes.

The checked-in reports record the exact validation results.

## Current boundary

The project does not claim formal soundness, research novelty, or
fault-tolerant hardware execution. QDK results are estimates under the recorded
model parameters. The Phase 0 study found that several proposed
features already exist in Guppy, Silq, Q#, CUDA-Q, OpenQASM 3, and QIR. Ketline
tests their integration with source resource contracts. The repository uses
the Apache License, Version 2.0. See [LICENSE.md](LICENSE.md).
