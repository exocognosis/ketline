# Ketline 0.6 specification

Status: executable research subset

Ketline 0.6 includes all Ketline 0.5 source and KIR rules. It adds versioned
estimated-resource policies and a second QDK model profile.

## Estimate enforcement

The compiler applies an estimated-resource policy after the selected estimator
creates a report. It applies the policy before a runtime executes the program.
The compiler rejects unknown required values and values above an approved
limit.

Ketline 0.6 supports these estimated limits:

- Physical qubits.
- Runtime in nanoseconds.
- Estimated error.

The policy rules and diagnostics are in `estimated-resource-policy-v1.md`.

## Estimator models

The release contains two versioned Microsoft QDK `qdk.qre` model profiles:

- `qdk-gate-based-reference` version 1.0.0.
- `qdk-gate-based-conservative` version 1.0.0.

Both models use `GateBased`, `SurfaceCode`, and `RoundBasedFactory`. They use
different physical error and timing assumptions. They are two parameter
profiles for one estimator. They are not independent estimator engines.

The QDK adapter sorts output rows in a defined order. It records source, KIR,
QIR, model, adapter, and package data. It also records warnings and unknown
values.

## Evidence

Ketline 0.6 emits `ketline.evidence-report.v5`. When a policy is selected, the
report includes:

- The policy path, definition, and SHA-256 hash.
- The estimator-report SHA-256 hash.
- The selected estimate and its classification.
- One ordered decision for each estimated resource.
- A pass record that hashes the estimate input and decision output.

A selected QIR profile does not require an extra OpenQASM artifact when the
program contains modeled logical qubits. The report records the OpenQASM
artifact as null in this case.

## Acceptance gate

- All three limits pass below and at the limit.
- All three limits fail above the limit before execution output is created.
- A missing estimate fails closed.
- An unknown policy schema fails closed.
- A model mismatch fails closed.
- Both checked-in models estimate the same source program.
- Ten runs per model produce identical estimate-report and decision hashes.
- Existing compiler, KIR, profile, and cross-backend tests pass.
