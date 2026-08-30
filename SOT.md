# Ketline source of truth

Status: normative product and proof target

Target: Ketline 1.0 research demonstration and proposed 1.1 community MVP

Last updated: 2026-08-29

## Authority

This file defines what Ketline must ultimately do and prove. It controls product
scope, capability priorities, acceptance gates, and permitted claims.

Use this priority when documents conflict:

1. `SOT.md` defines the final product and proof target.
2. A versioned specification defines language behavior for one release.
3. Conformance tests define executable examples of that behavior.
4. Evidence reports record what one compiler build or execution proved.
5. Plans and status files record sequence and progress.

Do not mark a capability complete only because code exists. Mark it complete
only when its acceptance evidence passes.

## Purpose

Ketline is an assurance-oriented quantum programming language for
resource-constrained, backend-profiled, and auditable quantum programs.

Ketline checks qubit use, resource limits, operation effects, and backend
requirements before output generation. It emits standard OpenQASM 3 or Quantum
Intermediate Representation (QIR). It records verifiable evidence for each
material compilation decision.

Ketline complements existing quantum software development kits, simulators,
runtimes, and hardware services. It does not replace them. Existing tools
consume the standards-based output that Ketline generates.

The primary audience is:

- Quantum compiler engineers.
- Fault-tolerant algorithm researchers.
- Quantum programming-language researchers.
- Backend integration engineers.
- Research teams that enforce approved resource limits.
- Independent reviewers who reproduce or audit quantum results.

Ketline provides these audience-specific values:

- An algorithm developer gets earlier qubit-lifecycle and effect diagnostics.
- A fault-tolerance researcher gets model-labeled, reproducible estimates.
- A backend engineer gets explicit capability requirements and fail-closed
  validation.
- A research lead gets enforceable structural and estimated resource budgets.
- A reviewer gets hash-linked compiler passes, decisions, models, and outputs.
- A tool developer gets deterministic KIR, OpenQASM 3, QIR, and evidence
  interfaces.

Ketline must demonstrate five results:

1. It finds defined quantum-program errors before output generation.
2. It makes fault-tolerant resource estimates reproducible.
3. It prevents a program from exceeding an approved resource budget.
4. It preserves defined program meaning across supported backends.
5. It produces evidence that an independent reviewer can audit.

These results are the Ketline product thesis. Features that do not support one
of these results are not part of the 1.0 release target.

The concise product statement is:

> Quantum programs with enforceable contracts and verifiable compilation
> evidence.

### Product boundary

Ketline does not aim to:

- Replace Qiskit, Q#, Cirq, CUDA-Q, OpenQASM, or another quantum language or
  software development kit.
- Provide a quantum simulator or quantum hardware service.
- Provide a general-purpose classical language.
- Implement post-quantum cryptography.
- Support every quantum algorithm, gate, or backend.
- Claim unrestricted portability or formal compiler correctness.

## Quantum-community publication target

Version 1.0 is the locally verified research foundation and release candidate.
Version 1.1 is the proposed quantum-community MVP.

Version 1.1 must add:

- Three non-toy demonstrations: quantum Fourier transform or phase estimation,
  Grover search, and a small error-correction or logical-qubit workflow.
- Only the rotations, controlled modifiers, adjoint modifiers, and bounded
  classical expressions required by those demonstrations.
- A direct, source-preserving comparison with applicable Qiskit, Q#, Guppy, and
  OpenQASM 3 workflows.
- An independent comparison for at least one resource estimate.
- macOS and Linux packages, a container path, and a five-minute quick start.
- Community citation, contribution, security, conduct, issue, and language
  proposal files.
- A repository-owner-approved community-use license.
- One external reproduction by a quantum developer who did not implement
  Ketline.
- A short technical paper that records prior art, results, limitations, and
  artifact hashes.

The detailed scope and acceptance gate are in
`docs/quantum-community-mvp.md`. That document cannot expand the product claim
or remove a proof boundary defined in this source of truth.

## Final claim

Ketline 1.0 can claim the following result after all release gates pass:

> For the specified language subset, Ketline rejects defined ownership, effect,
> resource, and backend-capability violations before emission. It produces
> deterministic OpenQASM 3 and QIR output for supported programs. It preserves
> tested semantics across two independent runtime paths. It produces
> reproducible, model-labeled resource estimates and hash-linked evidence.

This claim does not include formal correctness outside the specified subset,
hardware fault tolerance, quantum advantage, or unrestricted hardware
portability.

## Required language capabilities

### Program structure

Ketline 1.0 must support:

- Modules with multiple named operations.
- Typed operation parameters and return values.
- Operation calls without recursion.
- Explicit move and bounded borrow semantics for qubits.
- Fixed-size collections with compile-time-known sizes.
- Bounded loops with compile-time-known maximum iteration counts.
- Structured `if` and `else` control flow.
- Source locations for all semantic objects and diagnostics.

Ketline does not need unrestricted recursion, dynamic memory, or a
general-purpose classical runtime.

### Quantum values

The 1.0 type system must define:

- `Qubit` for one quantum-state owner.
- A required logical-model annotation for a modeled `Qubit`.
- `Bit` for a copyable backend measurement result and classical Boolean value.
- Fixed-size collections of supported value types.

The type system must reject:

- Qubit copies.
- Use after move, measurement, or release.
- Two mutable uses of one qubit in one operation.
- Qubits that leave scope without an approved terminal action.
- Incompatible ownership states at a control-flow join.
- Logical-qubit operations without a named model and logical-error target.

### Qubit lifecycle

The normative lifecycle is:

```text
allocated -> available -> borrowed -> available
                       -> moved
                       -> measured
                       -> reset -> available
                       -> released
```

The specification must define each transition. The compiler must reject all
other transitions. Measurement consumes coherent ownership unless a future
version defines a separate measured-qubit type.

### Effects

Ketline 1.0 must track these escaping operation effects:

- `unitary`
- `measure`
- `reset`
- `classical`

Allocation and release are lifecycle transitions. They do not escape a valid
operation because every local qubit must have a terminal action.

The compiler must infer local effects. Public operations must expose effects
that can change caller behavior or backend requirements. An undeclared escaping
effect must cause a compile error.

### Quantum operations

The required portable gate basis is:

- `h`, `x`, `z`
- `s`, `t`
- `cx`, `cz`
- Measurement and reset
- Measurement-dependent bounded classical control

A backend profile can support a smaller basis. Ketline 1.0 does not decompose
gates. The compiler must reject a program when the selected profile does not
support one required gate.

### Classical computation

The required classical subset is:

- Copyable measurement `Bit` values.
- One-bit conditions for bounded `if` and `else` control.
- Compile-time unsigned integers for collection sizes, fixed indexes, and
  bounded-loop ranges.
- Fixed-size indexing with a statically checked bound.

Runtime integer arithmetic, Boolean expressions, floating-point classical
runtime computation, dynamic allocation, file access, network access, and
unrestricted host-language calls are outside the 1.0 core.

## Required compiler capabilities

### Front end

The compiler must:

- Parse the complete 1.0 grammar.
- Resolve names and types.
- Preserve exact source spans.
- Produce stable diagnostic codes.
- Recover from independent source errors when recovery cannot change meaning.
- Never crash on a conformance-suite input.

### Semantic analysis

The compiler must perform these passes before emission:

1. Name resolution.
2. Type checking.
3. Ownership and lifecycle checking.
4. Effect inference and validation.
5. Bounded-control validation.
6. Structural resource analysis.
7. Resource-contract evaluation.
8. Backend-capability validation.

Each pass must record its version, input hash, output hash, result, and material
decisions in the evidence report.

### Ketline intermediate representation

Ketline intermediate representation (KIR) must be:

- Target-independent.
- Typed.
- Versioned.
- Deterministic.
- Able to represent ownership state, effects, structured control flow, source
  spans, resource annotations, and logical models.
- Free of provider client objects and runtime credentials.

KIR 1.0 needs a compatibility policy. A tool must reject an unsupported KIR
major version. A minor version must not change existing instruction meaning.

### Backend capability profiles

Each backend must have a versioned capability profile. A profile must declare:

- Supported KIR and output-format versions.
- Native and decomposable gates.
- Measurement, reset, and adaptive-control support.
- Static and dynamic qubit-management support.
- Result and classical-data limits.
- Maximum declared qubits, operations, depth, and shots when known.
- Logical-qubit and estimator support.
- Unsupported features.

The compiler must compare program requirements with the selected profile before
emission. It must fail closed when a required capability is unknown or absent.
The evidence report must include the profile hash and each capability decision.

### Output backends

Ketline 1.0 must support two output standards:

- OpenQASM 3 for circuit and adaptive-control workflows.
- QIR for LLVM-based execution and estimator workflows.

The same source program must not need provider-specific source changes when the
selected profiles support the same semantics. Backend-specific lowering is
permitted only when its transformation and semantic rule are recorded.

### Runtime adapters

The 1.0 proof suite must use at least two independently maintained runtime
paths:

1. OpenQASM 3 through Qiskit Aer or a compatible runtime.
2. QIR through QIR Runner or a compatible runtime.

A hardware adapter can extend this evidence. A hardware-portability claim needs
successful runs on the named hardware providers. Simulator results alone do not
support that claim.

## Resource contracts and estimates

### Structural resources

Ketline must calculate or bound:

- Physical and logical qubit allocations.
- Maximum concurrent qubits.
- Temporary qubits.
- Gate counts by gate type.
- Measurement and reset counts.
- Circuit depth.
- Bounded-loop expansion.
- Classical branch count.

Every value must use one classification:

- `exact`
- `upper_bound`
- `estimated`
- `unknown`

### Approved budgets

A source contract or approved build policy must be able to limit:

- Physical qubits.
- Logical qubits.
- Temporary qubits.
- Total gates and named gates.
- Measurements and resets.
- Depth.
- Estimated physical qubits.
- Estimated runtime.
- Estimated logical error.

The compiler must stop before emission when a proven exact value or upper bound
exceeds its limit. It must stop before execution when an estimate exceeds a
required estimate limit. It must fail closed when a required value is unknown.

### Fault-tolerant estimation

Ketline must use a maintained external estimator through a versioned adapter.
The 1.0 reference adapter is Microsoft QDK `qdk.qre`.

Each estimate must record:

- Source and KIR hashes.
- Estimator package and adapter versions.
- Architecture, error-correction, and factory models.
- All physical error, timing, and error-budget inputs.
- Source logical-error target.
- Effective error target used by the estimator.
- Physical-qubit, runtime, and error outputs.
- Warnings, unsupported instructions, and unknown values.

The 1.0 suite must use at least two versioned model profiles. One unchanged
source program must produce a reproducible result for both profiles.

## Evidence and audit requirements

Every auditable build must produce one machine-readable evidence report. The
report must contain:

- Compiler, schema, KIR, adapter, runtime, and model versions.
- Source, abstract syntax tree, KIR, output, profile, model, and runtime-result
  hashes.
- Ordered compiler-pass records.
- Ownership, effect, resource-contract, and capability decisions.
- Transformation records for decomposition and optimization.
- Selected backend, profile, seed, shot count, and execution settings.
- Structural resources and estimator outputs with classifications.
- Final status and all warnings.

An independent verifier must be able to recompute all local artifact hashes.
The verifier must reject missing data, hash mismatches, unsupported schema
versions, and failed estimator status.

The evidence report proves artifact consistency. It does not prove the truth of
physical-model assumptions.

## Required command functions

The 1.0 distribution must provide these functions. A pinned adapter tool can
provide a function that requires an external runtime.

```text
ketline check FILE
ketline build FILE --emit openqasm3|qir --profile PROFILE
ketline resources FILE --model MODEL --policy POLICY
ketline evidence FILE --model MODEL --profile PROFILE --output REPORT
ketline conformance --suite SUITE
ketline verify-evidence REPORT
ketline version --json
tools/validate_backends.py --output REPORT
```

All commands must support deterministic, machine-readable output. Commands that
use stochastic execution must require or record an explicit seed.

## Minimum 1.0 demonstration capacities

These values are acceptance-test floors. They are not language maximums.

| Area | Minimum capacity |
|---|---:|
| Named operations in one module | 32 |
| Fixed collection elements | 1,024 |
| Qubits in a compile-only stress program | 1,024 |
| KIR instructions in a compile-only stress program | 100,000 |
| Valid conformance programs | 25 |
| Negative conformance programs | 50 |
| Independent runtime paths | 2 |
| Output standards | 2 |
| Versioned estimator model profiles | 2 |
| Repeat builds for determinism evidence | 10 |
| Shots for frozen statistical benchmarks | 4,096 |

The compile-only stress test must finish in 30 seconds and use no more than 2
GiB of memory on the recorded reference system. A report must identify the
processor, operating system, compiler build, elapsed time, and peak memory.

## Required proof obligations

### P1: Earlier error detection

Ketline must reject every required negative conformance program before output
generation. Each rejection must have the intended diagnostic code and source
location. Equivalent valid programs must compile.

The proof report must compare the same seeded violations with the direct
backend workflow. The report must state which errors each workflow finds and at
which stage.

### P2: Reproducible fault-tolerant estimates

A clean environment must reproduce each checked-in estimate from the source,
lockfiles, model, and one documented command. Ten repeated runs must produce
identical source, KIR, model, and estimate-report hashes.

### P3: Enforced resource budgets

Every supported resource contract must have three boundary tests:

- A value below the limit passes.
- A value equal to the limit passes.
- A value above the limit fails before emission or execution.

A required contract with an unknown value must fail closed.

### P4: Cross-backend semantic preservation

The suite must execute the same source on the two required runtime paths. It
must include deterministic, probabilistic, reset, phase, entanglement,
measurement, and adaptive-control behavior.

Deterministic outputs must match exactly. Frozen probabilistic benchmarks must
use 4,096 shots, an explicit seed, and total variation distance at or below
0.08. Backend-specific source edits are not permitted.

### P5: Auditable evidence

The independent evidence verifier must accept every valid release report. It
must reject reports with changed source, KIR, output, model, profile, estimator,
or result data. The audit must identify the compiler pass or external step that
produced each artifact.

### P6: Semantic model consistency

The 1.0 specification must define an executable or mechanized core semantic
model for ownership, measurement, reset, release, effects, and branch joins.
The compiler conformance suite must test the implementation against this model.

A machine-checked proof is preferred. If it is not available, the release must
state the exact tested state space and the unproved properties.

## Reference programs

The final suite must include at least these programs:

- Bell-state preparation.
- Quantum teleportation with adaptive correction.
- Reset and safe release.
- Phase-sensitive interference.
- One bounded iterative algorithm.
- One multi-operation program with moves and borrows.
- One logical operation under two estimator models.
- One program that exceeds each supported resource budget.
- One program that a selected backend profile cannot support.

Each program needs defined inputs, expected semantics, resource expectations,
supported profiles, and acceptance criteria.

## Quality and release requirements

Ketline 1.0 requires:

- 100 percent pass rate for valid and negative conformance suites.
- No compiler crash on the release corpus.
- No unresolved severity-one correctness defect.
- Identical output hashes across ten repeated deterministic builds.
- Pinned compiler, Python, runtime, estimator, and model dependencies.
- A clean-environment reproduction guide.
- Versioned schemas and compatibility rules.
- A license decision for source and generated artifacts.
- A release evidence index that links each claim to its report.

Hosted continuous integration must run the complete gate before 1.0 release.
Local results alone are not sufficient for the final release gate.

## Explicit non-goals

Ketline 1.0 does not need:

- A new quantum simulator.
- A new quantum hardware service.
- A general-purpose classical language.
- Pulse-level programming.
- Automatic quantum-algorithm discovery.
- Proof that a quantum algorithm is useful or correct.
- Proof of quantum advantage.
- Proof that physical hardware satisfies a resource model.
- Unrestricted recursion or dynamic allocation.
- A graphical development environment.
- A public package registry.

These items require separate product decisions. They must not delay the 1.0
research demonstration.

## Current proof state

| Obligation | State on 2026-08-29 | Current evidence gap |
|---|---|---|
| P1: Earlier errors | Passed for frozen suite | Fifty negative programs fail with stable codes and source locations. Five equivalent direct Qiskit constructions record their detection stage. The other 45 cannot represent the same violation without changing the program model. |
| P2: Reproducible estimates | Passed locally | Two QDK model profiles pass ten-run determinism. The clean one-command gate records both lockfiles and the environment. |
| P3: Resource budgets | Passed for supported resources | Sixteen structural kinds pass 48 boundaries. Three estimated limits pass below, equal, above, and unknown-value checks. |
| P4: Backend semantics | Passed for frozen suite | The 25-program manifest freezes semantics and resources. Twenty-four physical programs pass Aer and QIR Runner with maximum TVD 0.052001953125. |
| P5: Audit evidence | Passed locally | Evidence-report v7, independent reconstruction, nine artifact tamper cases, and the Ed25519-signed claim index pass. |
| P6: Semantic consistency | Passed for tested state space | All fifty negative programs have an explicit layer classification. Fifteen map to tested KIR semantic states and one maps to KIR structural validation. No machine-checked soundness proof is claimed. |

Ketline 1.0 is a release candidate. Create the final `v1.0.0` tag only after the
exact candidate commit passes the complete hosted continuous-integration gate.

## Version 1.1 quantum-community MVP

Version 1.1 extends the frozen 1.0 subset with only the forms required by three
community demonstrations:

- Numeric `rx`, `ry`, and `rz` rotations.
- Controlled Pauli operations.
- Adjoint gates and rotations.
- `not` and Boolean equality for bounded measurement conditions.
- KIR 1.1 gate parameters and explicit Boolean branch values.
- Evidence-report v8.

The required demonstrations are one-bit phase estimation, two-qubit Grover
search, and three-qubit repetition-code correction. Each must pass OpenQASM 3
on Qiskit Aer and QIR on QIR Runner. Each must produce verifiable evidence.

The community artifact must also include a direct Qiskit, Q#, Guppy, and
OpenQASM 3 comparison; a published estimate baseline; a sensitivity matrix;
Apache-2.0 licensing; binary and container build paths; a five-minute guide;
community files; and a technical paper.

Version 1.1 is a candidate, not a community-publication release, until one
independent quantum developer completes the external reproduction procedure and
the exact commit passes the hosted release gate. An implementer cannot
self-certify the independent gate.

## Ordered roadmap

1. Version 0.3: backend capability profiles and fail-closed validation. Complete.
2. Version 0.4: KIR 1.0, compatibility rules, and core semantic model. Complete.
3. Version 0.5: operations, parameters, returns, calls, fixed collections, and
   bounded loops. Complete.
4. Version 0.6: full resource policies, two estimator models, and estimate
   enforcement. Complete.
5. Version 0.7: complete evidence schema, independent verifier, and runtime
   result hashes. Complete.
6. Version 0.8: scale tests, diagnostic quality, and clean-environment
   reproduction. Complete.
7. Version 1.0: frozen specification, full proof campaign, release evidence
   index, and hosted continuous integration. Local gate complete. Hosted gate
   pending.
8. Version 1.1: community demonstrations, minimum language additions, direct
   workflow comparison, estimate baseline, community distribution, and paper.
   Candidate implementation complete. Independent reproduction and exact-commit
   hosted validation pending.

Complete each gate before the next milestone adds syntax or tooling.

## Change control

A change to this file must include:

- The requirement that changes.
- The technical or product evidence for the change.
- The effect on proof obligations and release gates.
- The compatibility effect on source, KIR, schemas, and reports.
- The date of the decision.

Do not remove a proof obligation only because its implementation is difficult.

## Change record

### 2026-08-29: Version 0.8 proof-gate completion

- Requirement: minimum conformance capacities, scale floors, diagnostic
  quality, semantic consistency, and clean-environment reproduction.
- Evidence: version 0.8 scale, diagnostic, semantic-model, environment, runtime,
  estimator, and evidence reports.
- Proof effect: P1 passes its required capacity. P2 passes the local pinned
  reproduction gate. P4 has 24 physical cross-backend programs. P6 now
  classifies all 50 negative programs. Formal proof and release authentication
  remain open.
- Compatibility: source syntax, KIR 1.0, backend-profile v1,
  estimated-resource-policy v1, and evidence-report v6 do not change. Version
  0.8 adds five validation report schemas.

### 2026-08-29: Freeze the Ketline 1.0 research subset

- Requirement: freeze the smallest language subset that demonstrates the five
  Ketline product results.
- Evidence: the version 0.8 conformance, scale, backend, estimator, and evidence
  reports demonstrate the thesis without general classical arithmetic, a wider
  gate library, or embedded provider runtimes. The Phase 0 prior-art study also
  shows that feature breadth does not establish the Ketline contribution.
- Proof effect: proof obligations P1 through P6 do not change. Version 1.0 adds
  full structural-contract boundaries, a frozen reference manifest, profile
  capacities, evidence-report v7, and a signed release index.
- Compatibility: KIR remains version 1.0. Source syntax remains compatible with
  0.8. Resource-report v3 and evidence-report v7 add branch and capacity data.
  Backend-profile v1 adds required capacity and unsupported-feature fields.

Change an obligation only when evidence shows that it does not support the
Ketline purpose.
