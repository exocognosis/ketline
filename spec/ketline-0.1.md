# Ketline 0.1 draft specification

Status: executable research draft

## Program form

A version 0.1 file contains one entry operation:

```text
operation name
effects(unitary, measure, reset, classical)
requires(qubits <= 4, depth <= 20)
target(logical_error <= 1e-9)
{
    statements
}
```

`effects`, `requires`, and `target` are optional clauses. An operation must
declare every effect that its body uses. It can declare an unused effect.

## Values

### Physical qubit

`allocate()` creates one physical qubit in the known zero state. The variable
owns the qubit. The operation must consume the qubit with `measure` or release
it while it is in a known zero state.

### Logical qubit

`allocate_logical(model)` creates one modeled logical qubit. The model name is
metadata. It does not prove that a hardware backend implements the model.

An operation that allocates a logical qubit must declare a `logical_error`
target.

### Bit

`measure(q)` consumes `q` and produces a copyable classical bit.

## Statements

```text
let q = allocate();
let q = allocate_logical(surface_code);
let result = measure(q);
let invalid_copy = q;
h(q);
x(q);
z(q);
s(q);
t(q);
cx(control, target);
cz(control, target);
reset(q);
release(q);
output(result);
if result { statements } else { statements }
```

The direct qubit assignment form exists only to give a precise compile error.
It never copies a qubit.

## Ownership rules

1. Each qubit has one owner.
2. A gate borrows each qubit for the duration of the statement.
3. One gate cannot borrow the same qubit twice.
4. Measurement consumes a qubit.
5. Release consumes a qubit and requires a known zero state.
6. Reset keeps ownership and changes the state to known zero.
7. Each branch must preserve compatible ownership states.
8. A live qubit at operation exit is a leak.

Version 0.1 does not infer reversibility. A unitary operation other than an
empty sequence removes known-zero information.

## Effects

- Gates use the `unitary` effect.
- Measurement uses the `measure` effect.
- Reset uses the `reset` effect.
- Branching and output use the `classical` effect.
- Allocation and release do not add an operation effect.

## Contracts

Version 0.1 supports upper bounds for:

- `qubits`: maximum concurrent physical and logical qubits
- `depth`: conservative quantum-operation depth
- `gates`: structural gate statements
- `measurements`: measurement statements
- `temp_qubits`: maximum concurrent qubits

The compiler rejects a program when an exact structural value or conservative
bound exceeds its contract.

## Logical error target

`target(logical_error <= value)` records a maximum modeled logical error. A
resource model can use the value to calculate an estimate. The source clause is
not a hardware guarantee.

## Control flow

Version 0.1 supports `if` and optional `else`. The condition must be a measured
bit. Loops, recursion, operation parameters, and operation calls are deferred.

## Output

The OpenQASM 3 backend supports physical qubits. A program with logical qubits
can produce a resource report but cannot produce OpenQASM 3 in version 0.1.

## Diagnostic stability

Each rejected semantic class has a stable code. Message text can improve within
the 0.1 series, but the code must not change without a documented decision.
