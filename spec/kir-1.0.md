# Ketline intermediate representation 1.0

Status: frozen normative specification for Ketline 1.0

## Format

KIR 1.0 uses UTF-8 JSON. The top-level `schema` value is
`ketline.kir.v1`. The `version` object contains numeric `major` and `minor`
fields.

The serializer must use deterministic field order, two-space indentation, and
one final newline. Arrays retain program order. Maps use ascending key order.

## Program record

The program record contains:

- Operation name.
- Declared effects.
- Resource contracts and their source spans.
- Optional logical-error target.
- Qubit and bit counts.
- Logical-qubit model assignments.
- Ordered operations.
- Named outputs.

Each source span contains a one-based line and column.

## Operations

KIR 1.0 defines these operation tags:

- `allocate`
- `gate`
- `measure`
- `reset`
- `release`
- `output`
- `if`

An `if` record contains a condition bit and ordered `then_branch` and
`else_branch` arrays. KIR uses integer indexes for qubits and bits.

Allocation and release records preserve ownership transitions. Backend
emitters can omit these records when a target uses fixed qubit handles.

## Validation

The reader validates the schema, major version, effects, gates, arity, unique
gate arguments, value indexes, and output names. It returns these codes:

| Code | Condition |
|---|---|
| `K001` | Unsupported major version |
| `K002` | Invalid JSON, invalid schema, or invalid record shape |
| `K003` | Qubit or bit index outside the declared range |
| `K004` | Invalid effect, gate, arity, duplicate argument, or duplicate output |

## Compatibility

A reader must reject an unknown major version. A reader can load a later minor
version when all records use fields and instructions that the reader knows.
A minor version must not change the meaning of an existing field or
instruction. A new required field, a changed transition, or a changed
instruction meaning requires a new major version.

The Ketline 0.4 reader accepts any minor value with the KIR 1 record shape. It
rejects unknown fields. This rule fails closed when a later minor version uses
an extension that the reader does not know.

## Reference semantics

The executable model tracks each qubit as `available` or consumed. It also
tracks whether an available qubit is known to be zero. A gate removes
known-zero information. Measurement consumes the qubit and defines a bit.
Reset restores known-zero information. Release requires a known-zero qubit and
consumes it.

Both branches start with the same input state. A branch join requires the same
value set and availability state. The joined known-zero value is true only when
it is true in both branches. The model forms the union of branch effects.

The model returns these codes:

| Code | Condition |
|---|---|
| `S001` | Invalid ownership, lifecycle, bit, or terminal state |
| `S002` | Release of a qubit that is not known to be zero |
| `S003` | Incompatible branch state |
| `S004` | Inferred effect is not declared |

The model defines ownership and effect transitions. It does not simulate
quantum amplitudes. It does not prove compiler soundness.
