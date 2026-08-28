# Prior-art study

## Purpose

This study must determine whether Ketline needs to be a new language. It must
also identify which parts should reuse existing standards and tools.

## Systems in scope

- Qiskit
- Q#
- Guppy
- Silq
- CUDA-Q
- OpenQASM 3
- Quantum Intermediate Representation (QIR)

Add another system only when it directly affects a Ketline design claim.

## Comparison matrix

Complete each cell with a source reference and a tested example. Do not use a
check mark without evidence.

| Capability | Qiskit | Q# | Guppy | Silq | CUDA-Q | OpenQASM 3 | QIR | Ketline need |
|---|---|---|---|---|---|---|---|---|
| Linear qubit ownership | Research | Research | Research | Research | Research | Research | Research | Decide |
| Use-after-measurement check | Research | Research | Research | Research | Research | Research | Research | Decide |
| Automatic uncomputation | Research | Research | Research | Research | Research | Research | Research | Decide |
| Explicit effect system | Research | Research | Research | Research | Research | Research | Research | Decide |
| Mid-circuit classical feedback | Research | Research | Research | Research | Research | Research | Research | Decide |
| Logical-qubit abstraction | Research | Research | Research | Research | Research | Research | Research | Decide |
| Fault-tolerant resource estimate | Research | Research | Research | Research | Research | Research | Research | Decide |
| Error and resource contracts | Research | Research | Research | Research | Research | Research | Research | Decide |
| Portable output | Research | Research | Research | Research | Research | Research | Research | Decide |
| Formal semantics | Research | Research | Research | Research | Research | Research | Research | Decide |

## Primary questions

1. Can a library implement the Ketline checks without new language semantics?
2. Does an existing language already combine the required checks?
3. Does automatic uncomputation preserve predictable resource reporting?
4. Can OpenQASM 3 represent all required version 0.1 behavior?
5. Which resource values can the compiler calculate exactly?
6. Which resource values require a target and error model?
7. What meaning must remain stable when the compiler changes targets?
8. Is a standalone language more useful than a typed embedded language?

## Required experiments

For each reference program:

1. Write the smallest clear implementation in each applicable system.
2. Introduce one ownership error.
3. Introduce one effect error.
4. Request or calculate resource information.
5. Record when the system detects each error.
6. Record which assumptions affect each resource value.
7. Record the generated or submitted execution form.

## Evidence rules

- Use official specifications, official documentation, and research papers.
- Record the tested version and test date.
- Separate documented behavior from observed behavior.
- Preserve test inputs and outputs in the repository.
- Mark unavailable or unsupported cases. Do not infer a result.

## Initial references

- [IBM Qiskit transpilation](https://quantum.cloud.ibm.com/docs/en/guides/transpile)
- [Q# overview](https://learn.microsoft.com/en-us/azure/quantum/qsharp-overview)
- [Guppy ownership and linear types](https://docs.quantinuum.com/guppy/language_guide/ownership.html)
- [Silq paper](https://files.sri.inf.ethz.ch/website/papers/pldi20-silq.pdf)
- [CUDA-Q specification](https://nvidia.github.io/cuda-quantum/latest/specification/index.html)
- [OpenQASM 3 specification](https://openqasm.com/versions/3.0/intro.html)
- [QIR specification](https://github.com/qir-alliance/qir-spec/blob/main/specification/README.md)

## Exit artifact

Produce a short report with one of these outcomes:

- Build Ketline as a standalone language.
- Build Ketline as an embedded language.
- Build only the checker or resource-contract component.
- Stop because existing systems already solve the selected problem.
