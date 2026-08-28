# Ketline

Ketline is a proposed quantum programming language. It will test a specific
design thesis:

> A quantum language can detect invalid qubit use and expose fault-tolerant
> resource costs before it sends a program to a quantum backend.

Ketline is not yet an implemented language. This repository contains the plan
and the initial design constraints.

## Proposed language properties

- Linear qubit ownership
- Explicit measurement and reset effects
- Safe temporary-qubit cleanup
- Error and resource contracts
- Logical-qubit and fault-tolerance models
- Hardware-independent source programs
- OpenQASM 3 output for the first executable release
- Quantum Intermediate Representation (QIR) output after the first release

These properties are hypotheses until the research and evaluation gates confirm
them.

## Project documents

- [PLAN.md](PLAN.md): ordered execution plan and release gates
- [Project charter](docs/project-charter.md): purpose, scope, and non-goals
- [Prior-art study](docs/prior-art-study.md): comparison method and open questions
- [Language design](docs/language-design.md): proposed semantics and example syntax
- [Compiler architecture](docs/compiler-architecture.md): components and data flow
- [Evaluation plan](docs/evaluation-plan.md): benchmarks and acceptance criteria
- [Risks and decisions](docs/risks-and-decisions.md): risks, mitigations, and decisions
- [Project status](STATUS.md): current proof state and next actions

## Initial success condition

Version 0.1 succeeds only if it:

1. Rejects invalid qubit ownership and effect use at compile time.
2. Compiles valid programs to OpenQASM 3.
3. Runs the generated programs through at least one existing simulator.
4. Produces reproducible resource reports for the benchmark suite.
5. Shows a measurable benefit over direct circuit construction for at least one
   selected use case.

## Current boundary

The project does not claim that Ketline is novel, safe, or useful yet. The
Phase 0 study must compare the proposal with Qiskit, Q#, Guppy, Silq, CUDA-Q,
OpenQASM 3, and QIR.
