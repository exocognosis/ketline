# Ketline 1.0 language and compiler specification

Status: frozen normative specification

Release: 1.0.0

## Purpose and claim boundary

Ketline 1.0 is a quantum-language research demonstration. It tests source-level
ownership, lifecycle, effect, resource, backend-capability, portability, and
audit-evidence rules on a fixed language subset.

It does not claim formal soundness, hardware fault tolerance, quantum advantage,
research novelty, or unrestricted backend portability.

## Source program

A UTF-8 source file contains one operation or multiple named operations. A
multi-operation file has exactly one `entry operation`. Operation calls are
non-recursive and statically inlined.

Parameters and returns use `Qubit` or `Bit`. A physical allocation creates a
`Qubit`. A logical allocation creates a `Qubit` with a required model annotation
and logical-error target. The compiler records this distinction in KIR.

Measurement consumes a `Qubit` and creates a copyable `Bit`. A `Bit` represents
the backend measurement result in the 1.0 subset.

## Ownership and lifecycle

One variable owns each qubit. Assignment cannot copy a qubit. Typed calls can
borrow a qubit for the call or transfer ownership through a returned qubit.

The lifecycle is:

```text
allocated -> available -> gate borrow -> available
                       -> moved
                       -> measured
                       -> reset -> available
                       -> released
```

Measurement and release consume ownership. Release requires compiler-known
zero state. Each branch join must preserve compatible values and ownership.

## Effects

Ketline 1.0 declares and checks these operation effects:

- `unitary`
- `measure`
- `reset`
- `classical`

Allocation and release are checked lifecycle transitions. They are not escaping
operation effects because a valid operation must consume every local qubit.

## Quantum operations

The frozen portable gate basis is:

- `h`, `x`, `z`
- `s`, `t`
- `cx`, `cz`
- destructive measurement
- reset
- measurement-dependent `if` and `else`

Ketline 1.0 does not decompose gates. A profile that lacks one required gate
causes a compile error before output generation.

## Classical and bounded computation

The runtime classical type is `Bit`. It supports copying, output, and one-bit
`if` conditions.

Compile-time unsigned integers support fixed collection lengths, fixed indexes,
and end-exclusive bounded-loop ranges. Each collection and loop limit is at most
1,024. Runtime integer arithmetic and Boolean expressions are outside 1.0.

## Structural resource contracts

`requires` supports inclusive limits for:

- `qubits`, `physical_qubits`, `logical_qubits`, and `temp_qubits`
- `depth`, `gates`, `measurements`, `resets`, and `branches`
- `h_gates`, `x_gates`, `z_gates`, `s_gates`, `t_gates`, `cx_gates`, and
  `cz_gates`

Exact values and conservative depth bounds fail before emission when they
exceed a source limit. An unknown resource name fails closed.

Estimated resource policies separately limit physical qubits, runtime, and
logical error after estimation and before execution.

## Compiler passes

The compiler performs these ordered functions:

1. Lex and parse the module.
2. Resolve operations and names.
3. Expand calls, fixed collections, and bounded loops.
4. Check types, ownership, lifecycle, effects, and branch joins.
5. Calculate structural resources and evaluate source contracts.
6. Lower to KIR 1.0.
7. Compare KIR requirements with the selected backend profile.
8. Emit OpenQASM 3 or QIR.
9. Record evidence hashes, decisions, external steps, and results.

Each material pass records its version, input hash, output hash, status, and
decisions in evidence-report v7.

## Frozen interfaces

- KIR: `ketline.kir.v1`, version 1.0.
- Backend profile: `ketline.backend-profile.v1`.
- Estimated resource policy: `ketline.estimated-resource-policy.v1`.
- Evidence report: `ketline.evidence-report.v7`.
- Release index: `ketline.release-evidence-index.v1`.

Schema compatibility rules are normative in their separate specifications.

## Commands and adapters

The Rust command provides `check`, `build`, `resources`, `enforce-estimate`,
`validate-kir`, `evidence`, `verify-evidence`, `conformance`, and machine-readable
`version` functions.

`tools/validate_backends.py` is the pinned `run` adapter. It requires the frozen
seed and shot count and executes both runtime paths. `tools/estimate_qdk.py` is
the pinned estimator adapter. `tools/reproduce_release.py` is the complete proof
command.

## Conformance

`tests/conformance-manifest-v1.json` freezes 25 valid programs. Each record
defines inputs, expected semantics, structural resources, supported profile set,
acceptance criteria, and coverage tags.

The negative suite contains 50 programs. Each program declares one stable
diagnostic expectation. The semantic validation report states which errors map
to KIR semantics, KIR structure, or front-end-only rules.

## Unproved properties

The executable KIR model tests ownership, measurement, reset, release, effects,
and branch joins. It does not simulate amplitudes. The release has no
machine-checked proof of compiler soundness, lowering correctness, or equivalence
for all possible source programs.
