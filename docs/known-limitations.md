# Known limitations

This document applies to the Ketline 0.3 research prototype.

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
- Fault-tolerance estimates use Microsoft QDK `qdk.qre` 1.31.0.
- The checked-in model selects `GateBased`, `SurfaceCode`, and
  `RoundBasedFactory` parameters.
- The QDK integration is tested. Its estimates are not hardware measurements.
- Resource reports do not guarantee hardware availability or performance.

## Backend limits

- OpenQASM 3 output supports physical qubits only.
- QIR output targets QIR 1.0 `adaptive_profile` only.
- QIR output uses fixed qubit and result handles.
- OpenQASM output uses fixed registers.
- Pulse operations and timing are not implemented.
- Capability profiles cover Qiskit Aer, QIR Runner, and QDK estimation only.
- Profiles do not yet define numeric backend capacity limits.
- The tests use Qiskit Aer and QIR Runner. They do not include quantum hardware.

## Tooling limits

- Diagnostics have stable codes but limited source context.
- The compiler has no formatter or language server.
- The project has no package manager.
- The command-line interface emits JSON through a fixed schema without a
  compatibility commitment beyond version 0.3.
- The project license remains unresolved.
- The first hosted GitHub Actions job did not start because GitHub reported an
  account billing lock. Local formatting, lint, release tests, OpenQASM parsing,
  and simulation passed.

## Claim boundary

The test results support these claims:

- The checked programs pass or fail with the recorded diagnostic codes.
- The nine physical examples pass Qiskit Aer and QIR Runner conformance checks.
- The QDK estimator consumes Ketline QIR and honors the source error target.
- Evidence reports reject mismatched source, QIR, and model hashes.
- Unknown profiles and unsupported capabilities fail before output generation.

The results do not support claims of formal correctness, fault tolerance,
quantum advantage, research novelty, production readiness, or hardware
portability.
