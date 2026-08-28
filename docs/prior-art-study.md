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

The matrix records documented behavior reviewed on 2026-08-28. `No evidence`
means that the reviewed primary sources did not document the capability. It does
not prove that the capability is absent.

| Capability | Qiskit | Q# | Guppy | Silq | CUDA-Q | OpenQASM 3 | QIR | Ketline decision |
|---|---|---|---|---|---|---|---|---|
| Linear qubit ownership | No evidence | Scoped allocation; release state is not compiler-enforced | Compiler-enforced linear types | Type-system support | Non-copyable C++ qudit; Python differs | No source ownership system | Profile restricts use after irreversible calls | Required, but not novel alone |
| Use-after-measurement check | No evidence | Runtime and scope rules | Compiler-enforced for destructive measurement | Type-system result | No evidence | Representation rule, not source check | Base Profile restriction | Required |
| Automatic uncomputation | No evidence | Adjoint operations; manual use | No general claim found | Safe automatic uncomputation | Adjoint operations | No | No | Deferred until cost behavior is defined |
| Explicit effect system | Circuit instructions | Operation characteristics, not the proposed four effects | Operation and ownership semantics | Type qualifiers | Kernel restrictions | Instructions expose effects | Attributes and profile rules | Small declared effect set |
| Mid-circuit classical feedback | Yes | Yes | Yes | Yes | Yes | Yes | Adaptive profiles | Required |
| Logical-qubit abstraction | No core evidence | Application and estimator models | User types and QEC programs | No reviewed evidence | QEC libraries | No | Can encode lowered operations | Model-backed declaration only |
| Fault-tolerant resource estimate | External tools | Microsoft estimator | No reviewed built-in estimator | No reviewed evidence | Structural resource counts | Input to external estimators | Input to external estimators | Reuse external models after prototype |
| Source resource contracts | No evidence | Error budget is estimator input | No evidence | No evidence | Counting API | No | Entry-point requirements, not source contracts | Primary experiment |
| Portable output | OpenQASM support | QIR and OpenQASM workflows | HUGR and toolchain integration | Research compiler | Quake and target backends | Hardware-facing language | LLVM-based interchange | OpenQASM 3 first; QIR later |
| Formal semantics | SDK behavior | Language specification | Type-system implementation | Published semantics | Language specification | Language specification | IR specification | Required for later soundness claim |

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

## Gate 0 result

Result: **conditional pass** on 2026-08-28.

Ketline will continue as a small research compiler prototype. It will not claim
that linear qubit ownership, automatic uncomputation, or fault-tolerant resource
estimation are new. The experiment will test one narrower contribution:

> Can one source program combine linear ownership, declared quantum effects,
> and enforceable resource contracts, with reproducible OpenQASM 3 output and
> explicit estimate assumptions?

This statement is falsifiable. The conformance and benchmark suites can test
it. The prototype will stop or change form if it cannot show a measured benefit
over existing circuit construction and analysis workflows.

The Gate 0 conditions pass as follows:

- The reviewed sources did not show the proposed integrated source-contract
  check.
- A compiler can enforce structural bounds and validate declared effects.
- Bell-pair, teleportation, and logical-operation examples exercise the check.
- The work uses existing simulators and does not require new hardware.

This gate does not establish research novelty. A publication claim would need a
broader literature review and independent review.
