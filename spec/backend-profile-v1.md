# Ketline backend profile version 1

Status: executable Ketline 0.4 specification

## Purpose

A backend profile records the capabilities that one output and runtime path
approves. The compiler validates KIR requirements against the profile before it
emits output.

## Schema

The required schema identifier is `ketline.backend-profile.v1`.

Each profile contains:

- `id`: stable profile identifier.
- `version`: profile-data version.
- `runtime.name` and `runtime.version`: intended consumer.
- `kir.major` and `kir.max_minor`: supported KIR version range.
- `output.format` and `output.profile`: required output format.
- `capabilities.gates`: supported KIR gates.
- `capabilities.measurement`: measurement support.
- `capabilities.reset`: reset support.
- `capabilities.adaptive_control`: measurement-dependent control support.
- `capabilities.logical_qubits`: logical-qubit rule.

The logical-qubit rule has these values:

- `unsupported`: reject a program with a modeled logical qubit.
- `estimator_only`: permit a logical qubit only as estimator input.
- `native`: permit a logical qubit as a native runtime capability.

Ketline 0.4 defines `native` for schema completeness. The checked-in profiles
do not claim native logical-qubit execution.

## Validation

The compiler derives KIR requirements before output generation. It records a
decision for:

- Output format.
- KIR version.
- Each required gate.
- Measurement.
- Reset.
- Adaptive control.
- Logical qubits.

The compiler rejects an absent profile, an unsupported schema, an output-format
mismatch, or an unsupported capability. Unknown values fail closed.

## Stable diagnostics

| Code | Meaning |
|---|---|
| `B010` | Profile is absent or cannot be read. |
| `B011` | Profile JSON, schema, version, or logical rule is invalid. |
| `B012` | Profile output format does not match requested output. |
| `B013` | Profile does not support a required gate. |
| `B014` | Profile does not support reset. |
| `B015` | Profile does not support measurement. |
| `B016` | Profile does not support adaptive control. |
| `B017` | Profile does not support the program logical-qubit requirement. |
| `B018` | Profile does not support the KIR version. |

## Evidence

The evidence report records the full profile, its SHA-256 hash, and every
capability decision. Repeated validation of the same KIR and profile must
produce the same ordered decisions and profile hash.
