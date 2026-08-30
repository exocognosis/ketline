# Ketline language and compiler specification 1.1

Status: version 1.1 candidate

Release: 1.1.0

Date: 2026-08-29

This specification extends Ketline 1.0. Rules not changed here remain as
defined in `spec/ketline-1.0.md`.

## Gates

Ketline 1.1 adds `y`, `sdg`, `tdg`, `cy`, `rx`, `ry`, and `rz`.

Rotation syntax is:

```text
rx(angle, qubit);
ry(angle, qubit);
rz(angle, qubit);
```

An angle is a finite decimal number. The compiler stores its canonical decimal
text in KIR. Ketline 1.1 does not define symbolic parameters.

## Controlled modifier

`controlled x(a, b)`, `controlled y(a, b)`, and `controlled z(a, b)` lower to
`cx`, `cy`, and `cz`. The first operand is the control. The second operand is
the target. Other controlled forms fail with diagnostic `P011`.

## Adjoint modifier

`adjoint` accepts self-adjoint gates, `s`, `sdg`, `t`, `tdg`, and rotations.
The compiler exchanges `s` with `sdg`, exchanges `t` with `tdg`, and negates a
rotation angle. Unsupported forms fail with `P011`.

## Boolean conditions

An adaptive branch can use these forms:

```text
if bit { ... }
if not bit { ... }
if bit == true { ... }
if bit == false { ... }
```

Ketline 1.1 does not define general Boolean algebra. Invalid comparisons fail
with `P012`.

## Compatibility

- The source additions are backward compatible with Ketline 1.0 source.
- The compiler emits KIR 1.1.
- KIR 1.0 input remains accepted.
- KIR minor versions greater than 1 fail closed with `K001`.
- Evidence uses `ketline.evidence-report.v8`.
- Backend profiles must approve KIR minor 1 and each required gate.

## Required demonstrations

- `examples/26-phase-estimation.ket`
- `examples/27-grover-two-qubit.ket`
- `examples/28-repetition-code-correction.ket`

The version 1.1 conformance manifest defines their resources and semantics.
