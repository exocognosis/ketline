# Known limitations

This document applies to the Ketline 1.0 research demonstration.

## Language limits

- One file can contain multiple operations and one entry operation.
- Parameters and returns support `Qubit` and `Bit` only.
- Calls are statically inlined. Recursion and runtime dispatch are not supported.
- Every helper operation must be reachable from the entry operation.
- Resource contracts and logical targets are supported on the entry operation only.
- Fixed collections cannot be passed as parameters or returned.
- One bounded loop can contain at most 1,024 iterations.
- The language has no structs, dynamic collections, modules across files, or
  packages.
- Classical values are measurement bits only.
- Classical expressions are not supported.
- An `if` condition must be one measured bit.
- The gate set is `h`, `x`, `z`, `s`, `t`, `cx`, and `cz`.
- Automatic uncomputation is not implemented.
- Borrow scopes are internal to one gate statement.
- Helper parameters use call-boundary type assertions. The compiler does not
  expose a generic type system.

## Ownership limits

- Measurement is always destructive and consumes the qubit.
- Release requires a compiler-known zero state.
- Any unitary gate removes known-zero information.
- The compiler does not prove that a general unitary returns a qubit to zero.
- Branch analysis supports compatible value sets and ownership states only.
- The implementation has not received a formal soundness proof.
- The executable model covers KIR ownership and effects. It does not simulate
  quantum amplitudes or replace a machine-checked proof.

## Resource limits

- Structural counts describe the Ketline source and lowered KIR.
- Branch gate counts include the instructions in both branches.
- Circuit depth is a conservative upper bound.
- Fault-tolerance estimates use Microsoft QDK `qdk.qre` 1.31.0.
- The two checked-in models select `GateBased`, `SurfaceCode`, and
  `RoundBasedFactory` parameters.
- The models are two parameter profiles for one QDK estimator. They are not
  independent estimator engines.
- Estimated-resource policies limit physical qubits, runtime, and error only.
- A policy selects the first row after deterministic estimate sorting.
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

- Diagnostics have stable codes and one-based locations but no rendered source excerpts.
- The compiler has no formatter or language server.
- The project has no package manager.
- KIR 1.0 has a compatibility policy. Other command JSON schemas do not yet
  have a complete compatibility policy.
- Module and expanded-AST hashes use compiler-version-specific canonical forms.
  They are deterministic within one recorded compiler version.
- Evidence verification uses the recorded compiler version's reconstruction
  rules. Version 1.0 verifies evidence-report v7 only.
- Individual evidence reports are not signed. The Ed25519-signed release index
  authenticates their exact hashes within the tagged repository state.
- The verifier checks recorded runtime data and artifact links. It does not
  rerun a quantum backend during verification.
- The project uses an all-rights-reserved evaluation license. It is not an
  open-source license.

## Claim boundary

The test results support these claims:

- The checked programs pass or fail with the recorded diagnostic codes.
- The twenty-four physical examples pass Qiskit Aer and QIR Runner conformance checks.
- The QDK estimator consumes Ketline QIR and honors the source error target.
- Evidence reports reject mismatched source, QIR, and model hashes.
- Unknown profiles and unsupported capabilities fail before output generation.
- Estimated-resource policies reject unknown or over-limit values before
  execution.
- Evidence-report v6 rejects changed local artifacts, embedded reports, and
  compiler decisions with stable verifier diagnostics.

The results do not support claims of formal correctness, fault tolerance,
quantum advantage, research novelty, production readiness, or hardware
portability.
