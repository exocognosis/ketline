# Ketline status

Status date: 2026-08-28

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
- Replaced the toy model with Microsoft QDK `qdk.qre` 1.31.0 integration.
- Applied the source logical-error target to QDK estimates.
- Added a continuous-integration workflow for formatting, linting, tests, and
  simulation.

## Current state

- Planning: complete through version 0.2
- Prior-art validation: conditional pass
- Language specification: executable draft
- Compiler: version 0.2 prototype implemented
- Runtime integration: Qiskit Aer and QIR Runner conformance passed
- Resource estimation: QDK integration passed with pinned model inputs
- Audit evidence: hash and decision report implemented
- Hardware validation: not started and not required for version 0.1
- Hosted continuous integration: blocked before job start by the GitHub account
  billing state

## Next action

Define a backend capability profile. Then reject unsupported QIR or OpenQASM
features before emission.

## Proof state

Ketline is a tested research compiler prototype. The tests support the listed
compiler checks, backend behavior, report integrity checks, and QDK integration.
They do not prove formal soundness, hardware fault tolerance, or production
readiness.

The first GitHub Actions run, `33197265450`, started no steps. GitHub reported
that the account was locked because of a billing issue. The same commands passed
locally before publication.
