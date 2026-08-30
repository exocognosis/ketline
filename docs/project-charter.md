# Project charter

## Product definition

Ketline is an assurance-oriented quantum programming language for
resource-constrained, backend-profiled, and auditable quantum programs.

It checks qubit ownership, lifecycle, effects, resource limits, and backend
requirements before output generation. It emits OpenQASM 3 or Quantum
Intermediate Representation (QIR). It records hash-linked evidence for compiler
passes, decisions, models, and outputs.

## Problem

Quantum developers often express a program in one tool, discover lifecycle or
backend problems later in the workflow, estimate fault-tolerant resources in a
separate process, and record compilation decisions with separate procedures.

Ketline tests whether one small language pipeline can connect these controls
without replacing existing execution tools.

## Product thesis

Ketline must demonstrate five results:

1. Find defined quantum-program errors before output generation.
2. Make fault-tolerant resource estimates reproducible.
3. Prevent a program from exceeding an approved resource budget.
4. Preserve tested program meaning across supported backend paths.
5. Produce evidence that an independent reviewer can audit.

## How Ketline works

The compiler performs this sequence:

1. Parse Ketline source and declared contracts.
2. Check types, qubit ownership, lifecycle, effects, and branch joins.
3. Calculate structural resources and enforce source budgets.
4. Lower the program to Ketline Intermediate Representation (KIR).
5. Compare KIR requirements with a selected backend profile.
6. Emit OpenQASM 3 or QIR for an existing runtime or tool.
7. Run a model-labeled resource estimator when requested.
8. Enforce estimated-resource policies before execution.
9. Record and verify hashes, passes, decisions, models, outputs, and results.

## Audience

The primary users are:

- Quantum compiler engineers.
- Fault-tolerant algorithm researchers.
- Quantum programming-language researchers.
- Backend integration engineers.
- Research teams with approved resource limits.
- Independent reviewers who reproduce or audit quantum results.

Ketline does not initially target first-time programming instruction or general
production hardware operation.

## Audience value

- Algorithm developers get earlier lifecycle and effect diagnostics.
- Fault-tolerance researchers get model-labeled, reproducible estimates.
- Backend engineers get explicit capability requirements.
- Research leads get enforceable resource budgets.
- Reviewers get hash-linked compilation evidence.
- Tool developers get deterministic KIR, OpenQASM 3, QIR, and evidence
  interfaces.

## Relationship to existing tools

Ketline does not replace Qiskit, Q#, Cirq, CUDA-Q, OpenQASM, a simulator, a
runtime, or a hardware service. Ketline creates a checked contract boundary
before execution and an evidence boundary after compilation. Existing tools
consume its standards-based output.

## Scope

The current implemented scope includes:

- A standalone quantum source format.
- Static types and linear qubit ownership.
- Declared operation effects.
- Bounded calls, collections, loops, and adaptive branches.
- Structural and estimated resource contracts.
- Versioned backend capability profiles.
- Deterministic KIR 1.0.
- OpenQASM 3 and QIR output.
- Qiskit Aer and QIR Runner validation paths.
- Microsoft QDK resource-estimator integration.
- Hash-linked evidence and signed release indexes.

## Non-goals

Ketline does not aim to provide:

- A replacement for another quantum language or software development kit.
- A new quantum simulator or hardware service.
- A general-purpose classical language.
- Post-quantum cryptography implementation.
- Automatic proof of algorithm correctness.
- Automatic discovery of quantum algorithms.
- Complete physical noise simulation.
- Unrestricted recursion or dynamic allocation.
- Pulse programming.
- Unrestricted backend portability.

## Principles

- Put semantic rules before syntax preferences.
- Make resource assumptions visible.
- Fail before emission when a static check is possible.
- Keep backend-specific data outside source programs when possible.
- Preserve an explicit path from source to generated instructions.
- Distinguish exact results, estimates, assumptions, and unknown values.
- Prefer a small complete core to a large partial language.
- Preserve unfavorable comparison and validation results.

## Community publication target

Version 1.1 is the proposed quantum-community MVP. Its bounded scope and
acceptance gate are in `docs/quantum-community-mvp.md`.
