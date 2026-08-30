# Ketline quantum-community MVP

Status: implemented candidate; independent reproduction and exact-commit hosted gate pending

Date: 2026-08-29

## Publication objective

Publish Ketline to the quantum programming-language, compiler, backend, and
fault-tolerant resource-estimation communities as a tested research MVP.

Ketline is not a replacement for Qiskit, Q#, Cirq, CUDA-Q, OpenQASM, a quantum
simulator, or a hardware service. It adds an assurance boundary before
execution and an evidence boundary after compilation.

## Publication claim

The version 1.1 MVP must test this claim:

> Ketline combines qubit-lifecycle checks, operation-effect checks, enforceable
> resource contracts, backend capability profiles, standards-based output, and
> hash-linked compilation evidence in one executable quantum-language pipeline.

The publication must not claim that each individual feature is new. The
comparison study must test whether the integrated pipeline provides a useful
result.

## Strategic additions

### 1. Non-toy demonstrations

Add three end-to-end demonstrations:

1. Quantum Fourier transform or quantum phase estimation.
2. Grover search with a declared oracle boundary.
3. A small error-correction or modeled logical-qubit workflow.

Each demonstration must:

- Compile through KIR.
- Generate supported OpenQASM 3 and QIR output.
- Run on each compatible execution path.
- Enforce structural resource contracts.
- Produce a model-labeled resource estimate when applicable.
- Produce and verify a complete evidence report.

### 2. Minimum language additions

Add only features required by the demonstrations:

- Parameterized `rx`, `ry`, and `rz` rotations.
- Controlled operation modifiers.
- Adjoint or inverse operation modifiers.
- Classical Boolean expressions required for bounded adaptive control.

Every new feature must have parser, type, ownership, effect, KIR, profile,
emitter, evidence, positive, negative, and cross-backend tests.

### 3. Direct comparison study

Run the same selected programs and seeded errors through Ketline and applicable
workflows in Qiskit, Q#, Guppy, and OpenQASM 3.

Record:

- Whether the workflow represents the same program or error.
- Whether it rejects the error.
- The stage at which rejection occurs.
- Whether it enforces the same resource budget.
- Whether it checks backend requirements before output generation.
- Whether it records an auditable compilation decision.
- Whether repeated runs produce identical evidence.

Do not convert a non-representable case into a favorable comparison.

### 4. Resource-estimate validation

Compare at least one Ketline estimate with an independently published baseline
or a second estimator. Record all model differences and uncertainty.

Run a sensitivity matrix for:

- Physical error rate.
- Logical error target.
- Qubit technology or instruction model.
- Error-correction code and cycle time when the estimator exposes them.

### 5. Community distribution

Provide:

- Prebuilt macOS and Linux command-line binaries.
- A pinned container image or container build.
- A five-minute quick start.
- One command that runs the publication demonstrations.
- Expected successful and rejected outputs.
- `CITATION.cff`.
- `CONTRIBUTING.md`.
- `SECURITY.md`.
- `CODE_OF_CONDUCT.md`.
- Issue and language-change proposal templates.

The repository uses Apache License 2.0. The license includes explicit patent
terms.

### 6. Independent reproduction

Ask at least one quantum developer who did not implement Ketline to install the
release and run the publication demonstrations. Record:

- Installation time.
- Commands used.
- Passed and failed steps.
- Incorrect or confusing documentation.
- Comparison with the developer's existing workflow.

Preserve the original feedback and record each resulting change.

### 7. Technical paper

Publish a short paper with:

- The narrow contribution claim.
- Prior-art boundaries.
- Language and compiler design.
- Demonstration programs.
- Comparison method and results.
- Resource-estimate method and sensitivity results.
- Evidence format and verification method.
- Threats to validity and known limitations.
- Reproduction instructions and artifact hashes.

## Acceptance gate

Version 1.1 is ready for quantum-community publication only when:

- All three non-toy demonstrations pass their declared acceptance criteria.
- Each new language feature has complete compiler and conformance coverage.
- Both standards-based output paths pass applicable conformance tests.
- The comparison study publishes all favorable and unfavorable results.
- At least one estimate has an independent comparison.
- A clean system reproduces the complete publication artifact.
- One external quantum developer completes the reproduction procedure.
- The repository has an approved community-use license.
- Local and hosted release gates pass on the exact release commit.
- The paper and signed evidence index reference that exact commit.

## Deferred work

The MVP does not require:

- Pulse-level programming.
- A new simulator or hardware service.
- A package registry.
- A graphical development environment.
- Broad provider-specific APIs.
- Unrestricted recursion or dynamic allocation.
- Formal proof of full compiler correctness.
- Production hardware certification.

## Candidate implementation record

The version 1.1 candidate adds all three demonstrations and their minimum
language forms. It adds direct Qiskit, Q#, Guppy, OpenQASM 3, QIR Runner, and
Qiskit Aer comparison runs. It adds a QDK estimate comparison with a published
surface-code analytic baseline and a sensitivity matrix.

The repository also includes Apache-2.0 licensing, contribution and security
files, issue templates, a container build, binary release jobs, a five-minute
guide, an external reproduction procedure, and a candidate paper.

The implementer cannot approve the independent reproduction gate. The
publication status remains candidate until an independent quantum developer
completes the procedure and the exact commit passes the hosted gate.
