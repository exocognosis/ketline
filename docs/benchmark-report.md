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

## Cross-backend results

Version 0.2 executes the nine physical examples on Qiskit Aer 0.17.2 and QIR
Runner 0.9.6. Each statistical test uses 4,096 shots and seed 4,271. The test
compares normalized output distributions with total variation distance (TVD).
The acceptance limit is 0.08.

| Benchmark | TVD | Result |
|---|---:|---|
| Bell pair | 0.008544921875 | Passed |
| Teleportation | 0.02783203125 | Passed |
| Maximum across measured examples | 0.02783203125 | Passed |

Both backends produced only `00` and `11` for the Bell program. Both backends
produced final result `1` for every teleportation shot.

Version 0.3 repeats this suite after KIR capability validation. The Qiskit Aer
profile hash is `c7b2a4f94f16a23e45c2cc2b763a91545d4e3830523797deb232fa7ee99ef4a5`.
The QIR Runner profile hash is
`d2bde023afc3f67d74d56d241b0b67cbd8203a8f30394ea72f613ce2eb1ef969`.
All nine physical programs passed both profile checks before execution. The
statistical results and maximum TVD did not change.

## Fault-tolerance estimate

Microsoft QDK `qdk.qre` 1.31.0 consumed the QIR for `03-logical-x.ket`. The
source target is `1e-9`. The selected model uses a gate error rate of `1e-4`, a
100 ns gate time, and a 500 ns measurement time.

The estimator returned 966 physical qubits, 9,000 ns runtime, and estimated
error `1.8e-11`. These values are model outputs. They are not hardware results.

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
