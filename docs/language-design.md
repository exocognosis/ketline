# Proposed language design

This document defines a design hypothesis. It is not a stable specification.

## Executable version 0.5 subset

Version 0.5 supports multiple operations in one file, one `entry operation`,
typed `Qubit` and `Bit` parameters and returns, non-recursive calls, fixed
collections, and end-exclusive bounded loops. The compiler inlines calls and
unrolls loops before ownership and resource analysis.

See `spec/ketline-0.5.md` for the executable grammar, limits, and diagnostic
codes.

## Semantic units

### Qubit

`Qubit` is a linear resource. A program cannot copy it. A function must return,
measure, reset and release, or explicitly transfer each owned qubit.

### Bit

`Bit` is a classical value. A program can copy it.

### Result

`Result` represents a measurement result before conversion to an ordinary
classical value. The exact distinction between `Result` and `Bit` is a Phase 1
decision.

### LogicalQubit

`LogicalQubit<Model>` represents an encoded qubit under a named resource model.
It does not claim that a backend created a fault-tolerant qubit. The compiler
must attach the model and assumptions to each report.

## Ownership states

A qubit can have one of these compiler states:

- `available`: the current scope owns and can use the qubit
- `borrowed`: a called operation can use but cannot consume the qubit
- `moved`: ownership moved to another scope or return value
- `measured`: measurement consumed the prior coherent state
- `released`: the program cannot use the qubit again

The specification must define valid transitions. All other transitions must
cause a compile error.

## Effects

Version 0.1 proposes four effects:

- `unitary`: preserves coherent quantum information
- `measure`: produces a measurement result and changes qubit state
- `reset`: prepares a known state after an irreversible operation
- `classical`: performs bounded classical computation

An operation declaration must expose effects that its callers need to know.
The compiler can infer local gate effects. Phase 1 must decide which function
effects require explicit declarations.

## Resource contracts

A resource contract can constrain:

- Logical qubits
- Temporary qubits
- Circuit depth
- Named gate counts
- Measurement count
- Target logical error
- Execution latency when a target provides a timing model

The compiler must state whether a value is exact, estimated, bounded, or
unknown.

## Illustrative syntax

The syntax below exists to test the semantics. It can change.

```text
operation bell_pair() -> (Qubit, Qubit)
    effects(unitary)
    requires(temp_qubits <= 0)
{
    let a = allocate();
    let b = allocate();

    h(&a);
    cx(&a, &b);

    return (move a, move b);
}
```

Measurement must make the state change visible:

```text
operation sample(q: Qubit) -> Bit
    effects(measure)
{
    let result = measure(move q);
    return bit(result);
}
```

A logical operation can declare a target without claiming that the target is
achievable:

```text
operation protected_x(q: LogicalQubit<surface_code>) -> LogicalQubit<surface_code>
    target(logical_error <= 1e-9)
{
    x(&q);
    return move q;
}
```

## Required compile errors

Version 0.1 must reject:

- Qubit copy
- Qubit used as two parameters in one operation
- Use after move
- Use after destructive measurement
- Qubit that leaves scope without an approved terminal action
- Branches that return incompatible ownership states
- An undeclared effect that escapes an operation
- An unsupported target capability
- A resource contract that the selected model proves impossible

## Open semantic questions

- Should a unitary gate borrow or consume and return a qubit?
- When can the compiler insert uncomputation?
- How does automatic cleanup affect resource-contract predictability?
- Should measurement consume a qubit or return a measured-qubit type?
- How should mixed states appear in the type system?
- Which forms of classical feedback remain portable?
- Can logical-qubit models share one source-level interface?
- What is the minimum formal model needed for sound ownership checks?

Phase 1 must answer these questions before the grammar becomes stable.
