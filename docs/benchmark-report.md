# Initial benchmark report

Date: 2026-08-28

## Purpose

Test the Ketline 0.1 claim against direct Qiskit circuit construction. This is a
design benchmark. It is not a general comparison of the two systems.

## Reference behavior

The Ketline and Qiskit Bell-pair programs use two qubits, one Hadamard gate, one
controlled-NOT gate, and two measurements.

The Ketline and Qiskit teleportation programs use three qubits, mid-circuit
measurements, two classically controlled corrections, and one final
measurement.

Qiskit 2.5.2 parsed all nine physical OpenQASM outputs from Ketline. Aer 0.17.2
ran the two required behavior benchmarks with 4,096 shots and seed 4,271.

## Simulation results

| Benchmark | Criterion | Result |
|---|---|---|
| Bell pair | Only `00` and `11` | Passed |
| Bell pair | `00` fraction from 0.45 through 0.55 | 0.490966796875 |
| Teleportation | Prepared output `1` in all shots | 4,096 of 4,096 |

The generated validation report records exact counts and dependency versions.

## Policy-check comparison

The comparison seeded five violations of Ketline 0.1 policy:

- Duplicate gate operand
- Use after destructive measurement
- Unconsumed qubit
- Undeclared unitary effect
- Exceeded source qubit contract

Ketline rejected five of five cases. Direct Qiskit construction rejected the
duplicate gate operand. It accepted the other four circuits because its circuit
model does not use the same ownership, effect declaration, or source contract
rules.

This result demonstrates the intended static-check difference. It does not show
that Qiskit is incorrect. A gate after measurement can be valid in Qiskit's
circuit model. Ketline defines destructive measurement as a consuming operation.

## Measured benefit

For the selected policy, Ketline detected five of five seeded violations before
OpenQASM generation. Direct Qiskit construction detected one of five during
circuit construction. This satisfies the version 0.1 requirement for one
measured benefit.

The result does not establish general usability or productivity. That claim
requires a study with multiple users and programs.
