# Evaluation plan

## Evaluation objective

Determine whether Ketline detects useful errors, reduces required manual work,
and produces trustworthy resource information without preventing portable
execution.

## Benchmark programs

### B1: Bell pair

Required behavior:

- Allocate two qubits.
- Apply one Hadamard operation and one controlled-NOT operation.
- Measure both qubits.
- Produce correlated outcomes within a defined statistical tolerance.

### B2: Quantum teleportation

Required behavior:

- Prepare a source state and an entangled pair.
- Perform mid-circuit measurement.
- Apply classically controlled corrections.
- Preserve the expected output distribution within a defined tolerance.

### B3: Logical operation

Required behavior:

- Declare one logical qubit under a named model.
- Apply one logical operation.
- Request a target logical error.
- Produce a resource report with all assumptions.

The Phase 0 study must freeze exact input states, shot counts, tolerances, and
model versions.

## Negative conformance classes

The test suite must include at least these classes:

1. Copy a qubit.
2. Use a qubit after move.
3. Use one qubit twice in one gate.
4. Use a qubit after destructive measurement.
5. Leak a temporary qubit.
6. Return a qubit from only one branch.
7. Hide a measurement effect.
8. Reset without declaring the effect.
9. Use unsupported dynamic control.
10. Request an impossible resource bound.

Create at least two tests for each class.

## Measures

### Static detection

- Required negative tests rejected
- Valid tests accepted
- Primary diagnostic accuracy
- Diagnostic source-location accuracy

### Compiler output

- OpenQASM 3 validation result
- Deterministic output hash
- Generated operation counts
- Unsupported-feature rejection behavior

### Runtime behavior

- Simulator completion
- Output distribution against expected tolerance
- Behavior against an equivalent direct implementation

### Resource reporting

- Exact count agreement with KIR
- Model and assumption completeness
- Repeatability
- Clear classification of exact, estimated, bounded, and unknown values

### Usability

- Source lines for each benchmark
- Manual cleanup operations
- Number of errors found before simulation
- Time required to identify the cause of each seeded error

Usability results need more than one participant before they support a general
claim.

## Version 0.1 acceptance criteria

- 100 percent of required negative tests fail with the intended diagnostic.
- 100 percent of valid conformance tests compile.
- All executable benchmarks produce valid OpenQASM 3.
- Bell-pair and teleportation results meet their frozen statistical tolerances.
- Repeated builds with the same inputs produce identical output.
- Resource reports include every required assumption and classification.
- At least one benchmark shows a measured advantage over direct circuit code.
- No unresolved severity-one correctness defect remains.

## Claim policy

Permitted claims must match evidence:

- A conformance result supports a compiler-check claim.
- A simulator result supports a model-level behavior claim.
- A resource model supports an estimate under stated assumptions.
- A hardware run supports only the tested device, calibration period, and job.

Do not use simulator results as evidence of fault-tolerant hardware behavior.
