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

Version 0.5 runs twelve physical programs after KIR 1.0 capability validation.
The suite includes typed calls, a returned qubit, a four-qubit fixed
collection, and two unrolled loops. The Qiskit
Aer profile hash is `b0d132d565fe65f78ea50f208689bbbe5f89b8f45f9a2ac6a922b81de781a61a`.
The QIR Runner profile hash is
`e0c80552bb84bbc6f56ff7ea713c05cc0fd9e1522dcca1f4c6003299f9041dd7`.
All twelve physical programs passed both profile checks before execution. The
maximum TVD was `0.052001953125`, below the `0.08` limit.

| Version 0.5 benchmark | TVD | Result |
|---|---:|---|
| Operation calls | 0.0 | Passed |
| Fixed collection and bounded loops | 0.052001953125 | Passed |
| Maximum across twelve programs | 0.052001953125 | Passed |

## Fault-tolerance estimate

Microsoft QDK `qdk.qre` 1.31.0 consumed the QIR for `03-logical-x.ket`. The
source target is `1e-9`. The selected model uses a gate error rate of `1e-4`, a
100 ns gate time, and a 500 ns measurement time.

The estimator returned 966 physical qubits, 9,000 ns runtime, and estimated
error `1.8e-11`. These values are model outputs. They are not hardware results.

Version 0.6 adds a conservative model with a gate error rate of `1e-3`, a 200
ns gate time, and a 1,000 ns measurement time. It returned 3,462 physical
qubits, 34,000 ns runtime, and estimated error `1.8e-10` for the same source.

Both models ran ten times. Each model produced one identical estimate-report
hash and one identical policy-decision hash across its ten runs. The checked-in
policies passed at their inclusive physical-qubit and runtime limits. These are
model comparisons, not hardware measurements.

## Evidence verification

Version 0.7 builds one complete Bell report with source, KIR, OpenQASM 3, QIR,
profile, model, estimator, policy, and cross-backend runtime data. Ten repeated
builds produce identical report bytes.

The independent verification path reconstructs compiler artifacts, decisions,
and pass hashes. It accepts the complete Bell report and the two logical-X
estimate reports. The tamper suite changes nine artifact classes. All nine
changes fail with their intended `V012` through `V020` diagnostic codes.

This result proves consistency with the checked-in files and embedded hashes.
It does not authenticate the report author or rerun the backends.

## Version 0.8 scale and diagnostic results

Version 0.8 compiles 32 named operations, a 1,024-element fixed collection,
1,024 physical qubits, and 100,355 KIR instructions. The checked scale report
records elapsed time, peak resident memory, processor, operating system, and
compiler version. Each generated program produced one KIR hash across two
builds.

The diagnostic gate checks 50 negative programs. Each program failed with its
declared stable code and a one-based source location. Diagnostic output was
identical across two checks. The semantic report classifies every negative
program. It compares applicable ownership, release, branch, effect, and KIR
structure cases with the executable KIR model.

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

## Version 1.0 frozen proof campaign

The clean version 1.0 command passed 18 gates. Fifty Rust tests passed. The
frozen manifest contains 25 valid programs. The negative suite contains 50
programs. Sixteen structural resource kinds passed 48 below-limit, at-limit,
and above-limit boundary checks.

The 100,355-instruction stress build completed in `0.347819` seconds and used
47,153,152 bytes of peak resident memory on the recorded reference Mac. The 24
physical programs passed Qiskit Aer and QIR Runner. The maximum TVD remained
`0.052001953125`.

The signed release index links proof obligations P1 through P6 to exact report
hashes. Its verifier rejects changed index, signature, or linked artifact bytes.
