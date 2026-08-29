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
- Added ten valid examples and twenty-six negative conformance programs.
- Added deterministic QIR 1.0 adaptive-profile output.
- Executed all ten QIR examples with QIR Runner 0.9.6.
- Defined cross-backend semantic conformance tests for nine physical examples.
- Passed 4,096-shot Qiskit Aer and QIR Runner comparisons.
- Added evidence reports with source, KIR, OpenQASM, QIR, model, and estimator
  SHA-256 hashes.
- Added ordered compiler-pass records and resource-contract decisions.
- Added versioned Qiskit Aer, QIR Runner, and QDK estimator profiles.
- Added fail-closed KIR capability validation before output generation.
- Added stable backend diagnostics `B010` through `B017`.
- Added profile hashes and ordered capability decisions to evidence reports.
- Replaced the toy model with Microsoft QDK `qdk.qre` 1.31.0 integration.
- Applied the source logical-error target to QDK estimates.
- Added a continuous-integration workflow for formatting, linting, tests, and
  simulation.

## Current state

- Planning: complete through version 0.3
- Prior-art validation: conditional pass
- Language specification: executable draft
- Compiler: version 0.3 prototype implemented
- Runtime integration: Qiskit Aer and QIR Runner conformance passed
- Resource estimation: QDK integration passed with pinned model inputs
- Backend capability validation: Qiskit Aer and QIR Runner profiles passed
- Audit evidence: profile hash and capability decisions implemented
- Hardware validation: not started and not required for version 0.3
- Hosted continuous integration: blocked before job start by the GitHub account
  billing state

## Next action

Define KIR 1.0 versioning and compatibility rules. Then define an executable
semantic model for ownership and effects.

## Proof state

Ketline is a tested research compiler prototype. The tests support the listed
compiler checks, backend behavior, report integrity checks, and QDK integration.
They do not prove formal soundness, hardware fault tolerance, or production
readiness.

The first GitHub Actions run, `33197265450`, started no steps. GitHub reported
that the account was locked because of a billing issue. The same commands passed
locally before publication.
