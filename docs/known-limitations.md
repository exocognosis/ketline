# Known limitations

This document applies to the Ketline 0.1 research prototype.

## Language limits

- One file contains one entry operation.
- Operations have no parameters or return values.
- The language has no operation calls.
- The language has no loops, recursion, arrays, structs, modules, or packages.
- Classical values are measurement bits only.
- Classical expressions are not supported.
- An `if` condition must be one measured bit.
- The gate set is `h`, `x`, `z`, `s`, `t`, `cx`, and `cz`.
- Automatic uncomputation is not implemented.
- Borrow scopes are internal to one gate statement.

## Ownership limits

- Measurement is always destructive and consumes the qubit.
- Release requires a compiler-known zero state.
- Any unitary gate removes known-zero information.
- The compiler does not prove that a general unitary returns a qubit to zero.
- Branch analysis supports compatible value sets and ownership states only.
- The implementation has not received a formal soundness proof.

## Resource limits

- Structural counts describe the Ketline source and lowered KIR.
- Branch gate counts include the instructions in both branches.
- Circuit depth is a conservative upper bound.
- The `toy-surface-v0` model exists only to test model plumbing.
- The report states the toy model formulas and every numeric parameter.
- The toy model is not a validated quantum error-correction estimate.
- Resource reports do not guarantee hardware availability or performance.

## Backend limits

- OpenQASM 3 output supports physical qubits only.
- QIR output is not implemented.
- OpenQASM output uses fixed registers.
- Pulse operations and timing are not implemented.
- Provider capability profiles are not implemented.
- The tests use Qiskit Aer. They do not include quantum hardware.

## Tooling limits

- Diagnostics have stable codes but limited source context.
- The compiler has no formatter or language server.
- The project has no package manager.
- The command-line interface emits JSON through a fixed schema without a
  compatibility commitment beyond version 0.1.
- The project license remains unresolved.
- The first hosted GitHub Actions job did not start because GitHub reported an
  account billing lock. Local formatting, lint, release tests, OpenQASM parsing,
  and simulation passed.

## Claim boundary

The test results support these claims:

- The checked programs pass or fail with the recorded diagnostic codes.
- The nine physical examples produce OpenQASM that Qiskit 2.5.2 can parse.
- The Bell-pair and teleportation examples pass the recorded Aer checks.

The results do not support claims of formal correctness, fault tolerance,
quantum advantage, research novelty, production readiness, or hardware
portability.
