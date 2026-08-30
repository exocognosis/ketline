# Ketline execution plan

## Execution status

Phases 0 through 11 completed through the version 0.6 research prototype on
2026-08-29. The release remains a research release. It does not make formal
soundness or fault-tolerant hardware claims.

## Objective

Build and test a small fault-tolerance-first quantum language. The compiler
must check qubit ownership and operation effects. It must also report resource
costs and compile valid programs to an existing quantum execution format.

Do not build a complete general-purpose language in version 0.1.

## Work rules

1. Complete each phase gate before work starts on the next phase.
2. Keep all claims tied to tests, specifications, or cited prior work.
3. Treat source syntax as replaceable until the semantic model is stable.
4. Use existing simulators and backends. Do not build a simulator in version
   0.1.
5. Record material design changes in `docs/risks-and-decisions.md` or a later
   architecture decision record.
6. Reject a feature when it does not support a selected use case or a release
   criterion.

## Phase 0: Problem and prior-art validation

Estimated effort: 1 to 2 weeks.

### Tasks

- Select three reference programs:
  - Bell-pair preparation
  - Quantum teleportation with classical feedback
  - One logical operation under a named error-correction model
- Implement or collect equivalent versions in the systems under review.
- Complete the comparison matrix in `docs/prior-art-study.md`.
- Identify which gaps require language semantics instead of library functions.
- Write one falsifiable Ketline contribution statement.
- Decide whether a standalone language is justified.

### Gate 0

Proceed only if all conditions are true:

- At least one important gap remains after the prior-art comparison.
- A compiler can test or enforce the proposed improvement.
- The improvement applies to at least two reference programs.
- The improvement does not require new quantum hardware.

If the gate fails, convert Ketline into a library, compiler plug-in, or research
prototype. Do not continue only to preserve the original language idea.

## Phase 1: Semantic core

Estimated effort: 1 to 2 weeks.

### Tasks

- Define the values `Qubit`, `Bit`, `Result`, and fixed-size collections.
- Define ownership, borrowing, movement, measurement, reset, and release.
- Define the operation effects `unitary`, `measure`, `reset`, and `classical`.
- Define temporary-qubit allocation and cleanup.
- Define bounded conditions and bounded loops.
- Define error and resource contract syntax.
- Write valid and invalid examples for every rule.
- Assign a stable diagnostic code to each compile-time error class.

### Gate 1

- The specification resolves every example without an implementation-specific
  exception.
- Each invalid example maps to one primary diagnostic.
- The core does not require unrestricted classical computation.

## Phase 2: Front end

Estimated effort: 2 weeks.

### Tasks

- Select the implementation language. Rust is the default candidate.
- Implement the lexer and parser.
- Create a typed abstract syntax tree.
- Implement source spans and deterministic diagnostics.
- Add a formatter only after the grammar stabilizes.
- Add parser snapshot tests and malformed-input tests.

### Gate 2

- All reference programs parse.
- Malformed programs fail without a compiler crash.
- Diagnostics identify a source location and a corrective action.

## Phase 3: Ownership and effect checker

Estimated effort: 2 to 3 weeks.

### Tasks

- Track the state and owner of each qubit.
- Reject copying, double use, use after measurement, and unapproved discard.
- Validate operation effects across function calls.
- Validate temporary-qubit cleanup.
- Build a control-flow representation for branch checks.
- Add positive and negative conformance tests.

### Gate 3

- The compiler rejects every required negative ownership test.
- The compiler accepts every valid equivalent program.
- The checks give the same result on repeated runs.
- No check depends on simulator behavior.

## Phase 4: Lowering and execution

Estimated effort: 2 to 3 weeks.

### Tasks

- Define the Ketline intermediate representation (KIR).
- Lower the typed syntax tree to KIR.
- Apply explicit cleanup and control-flow transformations.
- Emit OpenQASM 3.
- Execute output through one existing simulator.
- Compare output behavior with a direct Qiskit implementation.
- Keep QIR output behind a later milestone.

### Gate 4

- All executable reference programs compile to valid OpenQASM 3.
- Simulator results match the defined statistical tolerance.
- Generated files are reproducible for the same compiler inputs.

## Phase 5: Resource contracts

Estimated effort: 2 to 3 weeks.

### Tasks

- Define a versioned target capability model.
- Report logical qubits, temporary qubits, gate counts, measurement count, and
  circuit depth.
- Add configurable physical error and logical error assumptions.
- Report assumptions with each estimate.
- Reject resource contracts that the selected model cannot satisfy.
- Distinguish exact counts from estimates and upper bounds.

### Gate 5

- Each report states its model, assumptions, units, and uncertainty class.
- Exact counts match the generated intermediate representation.
- Estimated values are reproducible from checked-in inputs.
- The compiler never presents an estimate as a hardware guarantee.

## Phase 6: Version 0.1 release candidate

Estimated effort: 1 to 2 weeks.

### Required deliverables

- Language specification
- Command-line compiler
- OpenQASM 3 emitter
- Resource report command
- Ten valid example programs
- At least twenty negative conformance tests
- Three benchmark comparisons
- Installation and use instructions
- Known-limitations document
- Versioned test results

### Release gate

Release version 0.1 only when all acceptance criteria in
`docs/evaluation-plan.md` pass.

## Phase 7: Version 0.2 backend and evidence work

Status: complete on 2026-08-28.

### Tasks

- Emit deterministic QIR 1.0 adaptive-profile LLVM text.
- Execute QIR with QIR Runner as the second backend.
- Compare QIR Runner and Qiskit Aer output distributions.
- Add hash-linked evidence and compiler-decision records.
- Replace the toy estimator with Microsoft QDK `qdk.qre`.
- Apply the source logical-error target to QDK estimates.

### Gate 7

- All ten examples emit QIR and execute with QIR Runner.
- Nine physical examples pass cross-backend conformance.
- Evidence tests cover all required hashes and decisions.
- QDK consumes Ketline QIR and returns a reproducible estimate.

Gate 7 passed locally.

## Phase 8: Version 0.3 backend capability profiles

Status: complete on 2026-08-29.

### Tasks

- Define versioned Qiskit Aer and QIR Runner profiles.
- Derive backend requirements from KIR.
- Reject unsupported capabilities before emission.
- Add stable backend diagnostic codes.
- Record profile hashes and capability decisions in evidence reports.
- Preserve cross-backend conformance behavior.

### Gate 8

- All nine physical programs validate against both execution profiles.
- Gate, reset, measurement, adaptive-control, and logical-qubit negative tests
  return the intended diagnostics.
- Unknown profiles fail before output generation.
- Repeated validations produce identical hashes and ordered decisions.
- The cross-backend suite passes with the selected profiles.

Gate 8 passed locally.

## Long-term work after version 0.5

Consider these items only after the release gate:

- Logical-qubit standard library
- Multiple error-correction models
- Hardware-provider adapters
- Language server and editor integration
- Package management
- Formal semantics and machine-checked proofs
- Distributed quantum operations
- Pulse-level control

The post-0.5 work list is not authorized release scope. Each item requires a new
design decision and test gate.

## Phase 9: Version 0.4 KIR and semantic model

Status: complete on 2026-08-29.

### Tasks

- Freeze deterministic JSON serialization for KIR 1.0.
- Define major and minor compatibility rules.
- Preserve lifecycle operations, effects, contracts, logical models, and source
  spans in KIR.
- Add KIR parsing and fail-closed validation.
- Add an executable ownership, effect, release, and branch-join model.
- Record compiler-pass input and output hashes.

### Gate 9

- All ten examples round trip through KIR 1.0.
- The reference model accepts all ten examples.
- Unknown major versions and invalid references fail with stable codes.
- A compatible minor version loads.
- Ten repeated KIR builds are byte-identical.
- The existing compiler and backend-profile tests pass.

Gate 9 passed locally.

## Phase 10: Version 0.5 source expansion

Status: complete on 2026-08-29.

### Tasks

- Add typed `Qubit` and `Bit` parameters and returns.
- Add non-recursive calls and static inlining.
- Add returned-qubit ownership transfer.
- Add fixed collections and compile-time index checks.
- Add bounded loops and static unrolling.
- Record source-expansion decisions in evidence reports.

### Gate 10

- Thirteen valid examples pass static analysis and KIR validation.
- Forty-one negative programs return their expected codes.
- Ten repeated feature builds produce identical KIR and QIR.
- Twelve physical programs pass Qiskit Aer and QIR Runner conformance.
- Evidence-report v4 records source-expansion hashes and decisions.
- The QDK estimator gate still passes.

Gate 10 passed locally.

## Phase 11: Version 0.6 estimated-resource policies

Status: complete on 2026-08-29.

### Tasks

- Define estimated physical-qubit, runtime, and error limits.
- Bind each policy to an exact estimator-model hash.
- Reject missing estimate values and model mismatches.
- Add a second versioned QDK model profile.
- Record policy hashes and all decisions in evidence-report v5.
- Validate ten repeated estimates for both models.

### Gate 11

- Values below and equal to each limit pass.
- Values above each limit fail before execution output is created.
- Unknown required values and unknown policy schemas fail closed.
- Both models estimate the same unchanged logical-X program.
- Ten runs per model produce identical report and decision hashes.
- Existing compiler and cross-backend gates pass.

Gate 11 passed locally.

## Phase 12: Version 0.7 evidence verification

Status: complete on 2026-08-29.

### Tasks

- Define evidence-report v6.
- Add canonical hashes for embedded estimator and runtime JSON.
- Link runtime source, OpenQASM 3, and QIR hashes.
- Record backends, seed, shots, and runtime-result hashes.
- Add an independent report-reconstruction verifier.
- Add stable verifier diagnostics and tamper tests.

### Gate 12

- Complete Bell evidence verifies with all external data present.
- Logical evidence verifies with an explicit missing-runtime warning.
- Ten repeated complete reports are byte-identical.
- Nine changed artifact classes fail with their intended diagnostic codes.
- Unknown evidence and estimator schemas fail closed.
- Existing compiler and cross-backend gates pass.

Gate 12 passed locally.

## Phase 13: Version 0.8 scale and reproduction gates

Status: complete on 2026-08-29.

### Tasks

- Expand the valid suite to 25 programs and the negative suite to 50 programs.
- Classify all negative programs by compiler, KIR structure, or KIR semantics.
- Add diagnostic code, source-location, message, and determinism checks.
- Add the 32-operation, 1,024-element, 1,024-qubit, and 100,000-instruction
  scale programs.
- Pin the complete Python validation environment.
- Add one command that reproduces all local release proof reports.

### Gate 13

- All 25 valid and 50 negative conformance programs pass their intended checks.
- All 50 negative programs have an explicit semantic-layer classification.
- The instruction stress program stays below 30 seconds and 2 GiB on the
  recorded reference system.
- Generated scale KIR is byte-identical across repeated builds.
- A pinned environment reproduces compiler, runtime, estimator, and evidence
  reports with one command.
- Existing compiler, cross-backend, estimator, and evidence gates pass.

Gate 13 passed locally.

## Phase 14: Version 1.0 frozen release

Status: local gate complete on 2026-08-29. Hosted gate pending.

### Tasks

- Freeze the 1.0 language and compiler subset.
- Add every remaining structural resource boundary.
- Freeze the 25-program reference manifest.
- Compare the full negative suite with the direct backend workflow.
- Add backend capacity declarations and decisions.
- Define evidence-report v7 and the release-index schema.
- Create an Ed25519 release key outside the repository.
- Sign and verify the claim-linked release evidence index.
- Run the complete proof command in a new pinned environment.
- Require hosted continuous integration on the exact release commit.

### Gate 14

- All local release reports have `passed` status.
- The signed index covers P1 through P6 and all normative files.
- Changed index, signature, and artifact bytes fail verification.
- The exact release commit passes hosted continuous integration.
- Tag `v1.0.0` points to that exact commit.

## Immediate backlog

1. Keep the signed release index current after normative documentation changes.
2. Require the hosted continuous-integration gate to pass.
3. Create and push tag `v1.0.0` for that exact commit.

## Phase 15: Quantum-community MVP 1.1

1. Add numeric rotations, controlled Pauli operations, adjoint operations, and
   bounded Boolean measurement conditions. Complete.
2. Add phase-estimation, Grover, and repetition-code demonstrations. Complete.
3. Run the demonstrations through Qiskit Aer and QIR Runner. Complete locally.
4. Compare equivalent programs in Qiskit, Q#, Guppy, and OpenQASM 3. Complete
   locally.
5. Compare QDK output with a published surface-code analytic baseline. Complete
   locally with explicit lower-bound limits.
6. Add Apache-2.0 licensing, community files, binary jobs, a container build,
   a quick start, and a paper. Complete.
7. Obtain one independent quantum-developer reproduction. Pending external
   reviewer.
8. Pass the exact candidate commit in hosted validation and bind the signed
   version 1.1 evidence index. Pending publication commit.
4. Start Phase 15 only after its scope and license decision are approved.

## Phase 15: Version 1.1 quantum-community MVP

Status: proposed on 2026-08-29.

### Tasks

- Add quantum Fourier transform or phase-estimation, Grover-search, and small
  error-correction or logical-qubit demonstrations.
- Add only the rotations, controlled modifiers, adjoint modifiers, and bounded
  classical expressions required by those demonstrations.
- Run a direct comparison with applicable Qiskit, Q#, Guppy, and OpenQASM 3
  workflows.
- Compare at least one resource estimate with an independent published baseline
  or second estimator.
- Add macOS and Linux release packages, a container path, and a five-minute
  quick start.
- Add citation, contribution, security, conduct, issue, and language-change
  files.
- Select a community-use license with repository-owner approval.
- Complete one independent reproduction by an external quantum developer.
- Publish a short technical paper with the release evidence.

### Gate 15

- All three non-toy demonstrations pass their declared acceptance criteria.
- Each language addition has parser-through-backend and evidence coverage.
- The comparison study records favorable and unfavorable results.
- At least one estimate has an independent comparison and sensitivity analysis.
- A clean system and one external developer reproduce the publication artifact.
- The approved license permits the intended community use.
- Local and hosted checks pass on the exact version 1.1 release commit.
- The paper and signed evidence index identify that exact commit.

The detailed scope is in `docs/quantum-community-mvp.md`.
