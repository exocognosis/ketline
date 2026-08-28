# Ketline 0.2 specification

Status: executable research draft

Ketline 0.2 keeps the source grammar, ownership rules, effects, contracts, and
diagnostic rules from [Ketline 0.1](ketline-0.1.md). It adds the output and
evidence rules in this document.

## QIR output

`ketline build FILE --emit qir` emits textual LLVM intermediate representation
that conforms to QIR 1.0 `adaptive_profile`.

The backend uses fixed integer qubit and result handles. It supports the Ketline
gate set, reset, measurement, output records, and measurement-dependent `if`
and `else` control flow. The same source and compiler version must produce the
same QIR bytes.

The QIR backend can lower a modeled logical allocation for estimator input. It
does not claim that QIR Runner executes an error-corrected logical qubit.

## OpenQASM 3 output

`ketline build FILE --emit openqasm3` keeps the Ketline 0.1 OpenQASM behavior.
This backend supports physical qubits only.

## Structural resource report

`ketline resources FILE` emits `ketline.resource-report.v1`. The report includes
the source logical-error target when the source defines one. Exact counts remain
separate from the conservative depth upper bound.

## QDK estimate

`tools/estimate_qdk.py` compiles Ketline source to QIR and invokes Microsoft QDK
`qdk.qre`. The estimator uses the stricter value from these inputs:

- The model `max_error` value.
- The source `target(logical_error <= value)` value.

The report records the QDK version, model parameters, source hash, QIR hash, and
estimate values. An estimate is not a hardware guarantee.

## Evidence report

`ketline evidence` emits `ketline.evidence-report.v1`. The report contains:

- Compiler name and version.
- Source SHA-256 hash.
- Canonical KIR SHA-256 hash.
- OpenQASM 3 and QIR SHA-256 hashes.
- Model and estimator-report SHA-256 hashes.
- Ordered compiler-pass records.
- Resource-contract values, limits, source locations, and decisions.

The command rejects an estimator report when its source, QIR, or model hash does
not match the current compilation.

## Cross-backend conformance

The conformance suite executes physical programs through two paths:

1. OpenQASM 3 to Qiskit Aer.
2. QIR 1.0 to QIR Runner.

For measured programs, the suite compares normalized output distributions. It
requires total variation distance at or below 0.08 with 4,096 shots and seed
4,271. It also checks exact Bell-state and teleportation properties.
