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
- Added twenty-five valid examples and fifty negative conformance programs.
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
- Added versioned estimated-resource policies for physical qubits, runtime, and
  estimated error.
- Added fail-closed diagnostics `R010` through `R016` for policy, estimate, and
  model failures.
- Added a conservative QDK model profile and bound both policies to exact model
  hashes.
- Added ten-run, two-model estimate and policy-decision validation.
- Added policy hashes, selected estimates, and ordered decisions to
  evidence-report v5.
- Added evidence-report v6 with canonical embedded-report hashes.
- Added runtime-result hashes, backend versions, seeds, shots, and execution
  pass records.
- Added `ketline verify-evidence` with stable diagnostics `V010` through `V020`.
- Added independent report reconstruction and nine artifact-class tamper tests.
- Added an explicit warning when an evidence build has no runtime result.
- Added full negative-suite semantic-layer classification.
- Added deterministic diagnostic code, location, and message checks.
- Passed the 32-operation, 1,024-element, 1,024-qubit, and 100,000-instruction
  scale floors.
- Added a complete pinned Python validation lock and environment report.
- Added one command that reproduces all version 0.8 local proof reports.
- Froze the Ketline 1.0 language, KIR, profile, policy, evidence, conformance,
  and release-index specifications.
- Added 16 structural resource contracts and passed 48 boundary checks.
- Added approved backend capacity limits and capacity decisions.
- Added machine-readable version and conformance commands.
- Added the 25-program reference manifest with inputs, semantics, resources,
  profiles, and acceptance criteria.
- Added a full 50-program comparison with the direct Qiskit workflow.
- Added an Ed25519-signed release evidence index and fail-closed verifier.
- Selected an all-rights-reserved evaluation license for source and artifacts.
- Defined Ketline as an assurance-oriented quantum programming language that
  complements existing quantum tools.
- Defined the proposed version 1.1 quantum-community MVP and publication gate.

## Current state

- Planning: complete through version 1.0; version 1.1 community MVP proposed
- Prior-art validation: conditional pass
- Language specification: executable draft
- Compiler: version 1.0 release candidate implemented
- Runtime integration: Qiskit Aer and QIR Runner conformance passed
- Resource estimation: QDK integration passed with pinned model inputs
- Backend capability validation: Qiskit Aer and QIR Runner profiles passed
- Audit evidence: v7 report verification, signed release index, and tamper checks passed
- Estimated-resource enforcement: three limits pass with fail-closed behavior
- Clean proof campaign: all 18 local gates passed
- Hardware validation: not started and not required for version 1.0

## Next action

Run the complete gate in hosted continuous integration. Create tag `v1.0.0`
only if the exact release commit passes. Then start the approved version 1.1
quantum-community MVP scope in `docs/quantum-community-mvp.md`.

## Proof state

Ketline is a tested research compiler demonstration. The tests support the listed
compiler checks, backend behavior, report integrity checks, and QDK integration.
They do not prove formal soundness, hardware fault tolerance, or production
readiness.
