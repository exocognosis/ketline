# Ketline status

Status date: 2026-08-29

## Done

- Selected the working name Ketline.
- Defined the initial project thesis.
- Defined the project scope and non-goals.
- Created the phase plan and release gates.
- Proposed the language core and compiler architecture.
- Defined the first evaluation method.
- Completed the Phase 0 prior-art gate with a reduced contribution claim.
- Implemented the Rust parser, static analyzer, and command-line interface.
- Implemented qubit ownership, effect, and resource-contract checks.
- Implemented the Ketline intermediate representation and OpenQASM 3 output.
- Added thirteen valid examples and forty-one negative conformance programs.
- Added deterministic QIR 1.0 adaptive-profile output.
- Executed twelve physical QIR examples with QIR Runner 0.9.6.
- Defined cross-backend semantic conformance tests for twelve physical examples.
- Passed 4,096-shot Qiskit Aer and QIR Runner comparisons.
- Added evidence reports with source, KIR, OpenQASM, QIR, model, and estimator
  SHA-256 hashes.
- Added ordered compiler-pass records and resource-contract decisions.
- Added versioned Qiskit Aer, QIR Runner, and QDK estimator profiles.
- Added fail-closed KIR capability validation before output generation.
- Added stable backend diagnostics `B010` through `B018`.
- Added profile hashes and ordered capability decisions to evidence reports.
- Replaced the toy model with Microsoft QDK `qdk.qre` 1.31.0 integration.
- Applied the source logical-error target to QDK estimates.
- Added a continuous-integration workflow for formatting, linting, tests, and
  simulation.
- Froze deterministic JSON serialization and compatibility rules for KIR 1.0.
- Added KIR source spans, effects, contracts, logical models, and lifecycle
  operations.
- Added an executable KIR ownership and effect model.
- Added KIR parse, round-trip, version, validation, and determinism tests.
- Added input and output SHA-256 hashes to every compiler-pass record.
- Added typed `Qubit` and `Bit` operation parameters and return values.
- Added non-recursive operation calls with static inlining.
- Added qubit ownership transfer for returned qubits.
- Added fixed collections and compile-time checked indexes.
- Added bounded loops with a 1,024-iteration limit and static unrolling.
- Added source-expansion decisions and hashes to evidence-report v4.
- Added call, qubit-return, and fixed-collection loop examples.

## Current state

- Planning: complete through version 0.5
- Prior-art validation: conditional pass
- Language specification: executable draft
- Compiler: version 0.5 prototype implemented
- Runtime integration: Qiskit Aer and QIR Runner conformance passed
- Resource estimation: QDK integration passed with pinned model inputs
- Backend capability validation: Qiskit Aer and QIR Runner profiles passed
- Audit evidence: pass hashes, profile hash, and capability decisions implemented
- Hardware validation: not started and not required for version 0.5

## Next action

Add estimated-resource policies and a second versioned estimator model for
version 0.6.

## Proof state

Ketline is a tested research compiler prototype. The tests support the listed
compiler checks, backend behavior, report integrity checks, and QDK integration.
They do not prove formal soundness, hardware fault tolerance, or production
readiness.
