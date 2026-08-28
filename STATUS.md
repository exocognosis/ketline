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
- Added the illustrative logical resource model and labeled estimate report.
- Parsed all nine physical examples with Qiskit 2.5.2.
- Passed Bell-pair and teleportation simulation checks with Aer 0.17.2.
- Added a continuous-integration workflow for formatting, linting, tests, and
  simulation.

## Current state

- Planning: complete for version 0.1
- Prior-art validation: conditional pass
- Language specification: executable draft
- Compiler: version 0.1 prototype implemented
- Runtime integration: Qiskit OpenQASM import and Aer simulation passed
- Hardware validation: not started and not required for version 0.1
- Hosted continuous integration: blocked before job start by the GitHub account
  billing state

## Next action

Review the version 0.1 design and decide whether to continue with formal
semantics, QIR output, or an embedded-language experiment.

## Proof state

Ketline is a tested research compiler prototype. The tests support the listed
compiler checks and simulator behavior only. They do not prove that the language
is novel, formally sound, fault tolerant, or suitable for production use.

The first GitHub Actions run, `33197265450`, started no steps. GitHub reported
that the account was locked because of a billing issue. The same commands passed
locally before publication.
