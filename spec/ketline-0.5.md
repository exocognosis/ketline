# Ketline 0.5 specification

Status: implemented research prototype

Ketline 0.5 adds typed operation boundaries and compile-time source expansion.
It preserves KIR 1.0 and the existing backend output rules.

## Modules and entry operation

A source file can contain multiple operations. A file with multiple operations
must declare one entry operation:

```text
operation flip(q: Qubit) effects(unitary) {
    x(q);
}

entry operation main effects(unitary) {
    let q = allocate();
    flip(q);
    reset(q);
    release(q);
}
```

The entry operation cannot have parameters or a return type. Every other
operation must be reachable from the entry operation in version 0.5.

## Parameters, returns, and calls

Parameters and return values use `Qubit` or `Bit`. A return type follows `->`.
A return must be the final top-level statement.

Calls are non-recursive. The compiler checks the operation name, argument
count, argument types, return shape, parameter names, and declared helper
effects before expansion.

A call with no return value uses this form:

```text
flip(q);
```

A call with a return value uses this form:

```text
let result = sample(q);
```

A returned qubit transfers ownership to the target name. A returned bit is
copied to the target name.

The compiler statically inlines calls. KIR and backend output do not contain a
runtime call stack.

## Fixed collections

`allocate_array(N)` creates a fixed collection of `N` qubits. `collect(...)`
creates a fixed collection of existing qubit or bit references. `N` must be in
`1..=1024`.

```text
let qs = allocate_array(4);
let bits = collect(b0, b1, b2, b3);
```

An index must be an integer literal or the variable of a bounded loop. The
compiler resolves every index before analysis. An out-of-range index fails with
`P008`.

## Bounded loops

A loop uses an end-exclusive integer range:

```text
for i in 0..4 {
    h(qs[i]);
}
```

The bounds must be compile-time nonnegative integers. One loop can contain at
most 1,024 iterations. The compiler unrolls the loop before ownership and
resource analysis. A zero-iteration loop is valid and emits no operations.

## Resource and effect rules

The compiler applies entry-operation contracts after it expands all reachable
calls and loops. Version 0.5 does not permit contracts or logical-error targets
on helper operations. Each helper must declare all effects that its body and
transitive calls use.

## Stable diagnostics

| Code | Condition |
|---|---|
| `C001` | Duplicate or unknown operation |
| `C002` | Direct or indirect recursion |
| `C003` | Call argument-count mismatch |
| `C004` | Return declaration or call-return mismatch |
| `C005` | Missing, duplicate, or invalid entry operation |
| `C006` | Contract or logical target on a helper operation |
| `C007` | Duplicate parameter or parameter shadowing |
| `C008` | Operation is not reachable from the entry operation |
| `P008` | Invalid collection or fixed index |
| `P009` | Invalid collection length or loop bound |
| `P010` | Unknown value type |

Existing ownership, type, effect, resource, KIR, and backend diagnostics remain
in effect after source expansion.

## Evidence report

Ketline 0.5 emits `ketline.evidence-report.v4`. The report adds the
`source_expansion` pass and records:

- Source operation count.
- Expanded call count.
- Expanded loop-iteration count.
- Fixed collection count.
- Static inlining and unrolling strategy.

`ketline resources` emits `ketline.resource-report.v2`. It records the same
source-expansion counts before the structural resource values.

## Acceptance gate

- Thirteen valid examples pass static analysis and KIR validation.
- Forty-one negative programs return their expected stable codes.
- Typed bit and qubit returns preserve ownership rules.
- Collection bounds and loop bounds fail before emission.
- Source expansion produces identical KIR and QIR across ten builds.
- Twelve physical programs pass both runtime paths.
- Existing KIR, profile, evidence, and estimator gates still pass.
