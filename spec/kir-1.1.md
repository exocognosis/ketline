# Ketline intermediate representation 1.1

KIR 1.1 uses schema `ketline.kir.v1` with version `{ "major": 1, "minor": 1 }`.
It extends KIR 1.0.

## Gate parameters

A gate operation can contain `parameters`, an ordered array of canonical
decimal strings. `rx`, `ry`, and `rz` require one finite parameter. Other KIR
1.1 gates require no parameter.

KIR 1.1 gates are `h`, `x`, `y`, `z`, `s`, `sdg`, `t`, `tdg`, `rx`, `ry`,
`rz`, `cx`, `cy`, and `cz`.

## Branch value

An `if` operation can contain Boolean field `expected`. The default is `true`
for KIR 1.0 compatibility. The selected branch runs when the measured bit
equals `expected`.

## Compatibility

A KIR 1.1 reader accepts minor version 0 or 1. It rejects a larger minor version
with `K001`. Unknown fields, gates, parameter forms, and effects fail closed.
Canonical JSON and source-span rules remain unchanged from KIR 1.0.
