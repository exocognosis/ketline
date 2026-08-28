# Phase 0 report

Date: 2026-08-28

## Decision

Gate 0 passes with a reduced scope. Build Ketline as a research compiler
prototype. Do not present it as a proven replacement for current quantum
languages.

## Evidence summary

### Qiskit

Qiskit provides circuit construction, control flow, backend targeting, and
transpilation. Its documented model centers on circuit objects and compiler
passes. The reviewed documentation did not identify a linear source type system
or source-level resource contracts.

Source: [IBM Qiskit circuit documentation](https://quantum.cloud.ibm.com/docs/en/api/qiskit/2.3/circuit)

### Q# and Microsoft resource estimation

Q# provides scoped qubit allocation, measurement, reset, operations, and
adjoint or controlled specializations. Q# requires released qubits to be in the
zero state, but its documentation states that the compiler does not enforce
this condition. Microsoft provides a separate resource estimator with hardware,
error-correction, and error-budget models.

Sources:

- [Q# quantum memory management](https://learn.microsoft.com/en-us/azure/quantum/user-guide/language/statements/quantummemorymanagement)
- [Microsoft resource estimator](https://learn.microsoft.com/en-us/azure/quantum/overview-resources-estimator)

### Guppy

Guppy already implements compiler-enforced linear qubit ownership. It rejects
copying, leaks, and use after destructive measurement. It also supports hybrid
control flow. Ketline must not claim these properties as new.

Sources:

- [Guppy ownership and linear types](https://docs.quantinuum.com/guppy/language_guide/ownership.html)
- [Guppy control flow](https://docs.quantinuum.com/guppy/language_guide/control_flow.html)

### Silq

Silq published high-level quantum semantics and safe automatic uncomputation.
Ketline will defer automatic uncomputation until it can expose the resource-cost
effect of each transformation.

Source: [Silq paper](https://files.sri.inf.ethz.ch/website/papers/pldi20-silq.pdf)

### CUDA-Q

CUDA-Q defines quantum types, hybrid kernels, control flow, and structural
resource counting. Its C++ qudit type is non-copyable. Ketline must compare its
contract failures with CUDA-Q resource reports, not only with Qiskit.

Sources:

- [CUDA-Q quantum types](https://nvidia.github.io/cuda-quantum/latest/specification/cudaq/types.html)
- [CUDA-Q Python resource API](https://nvidia.github.io/cuda-quantum/latest/api/languages/python_api.html)

### OpenQASM 3 and QIR

OpenQASM 3 represents gates, measurement, classical control, timing, and
hardware-facing programs. QIR represents quantum programs through LLVM-based
profiles and instruction sets. These formats solve interchange and execution
problems. They do not replace Ketline's proposed source checks.

Sources:

- [OpenQASM 3.1 specification](https://openqasm.com/versions/3.1/index.html)
- [QIR instruction set](https://github.com/qir-alliance/qir-spec/blob/main/specification/Instruction_Set.md)
- [QIR Base Profile](https://github.com/qir-alliance/qir-spec/blob/main/specification/profiles/Base_Profile.md)

## Confirmed non-novel components

- Linear qubit ownership
- Use-after-measurement rejection
- Hybrid measurement-dependent control flow
- Automatic uncomputation as a general language concept
- Structural gate and qubit counts
- Fault-tolerant resource estimation
- OpenQASM and QIR lowering

## Ketline experiment

The prototype will combine:

1. Linear qubit ownership checks.
2. Declared operation effects.
3. Source resource contracts.
4. Exact structural reports.
5. Clearly labeled model estimates.
6. Deterministic OpenQASM 3 output.

The evaluation plan will determine whether this combination has practical
value.

## Restrictions

- No claim of formal soundness in version 0.1.
- No claim of fault-tolerant execution.
- No automatic uncomputation in version 0.1.
- No hardware-independent latency guarantee.
- No new simulator.
