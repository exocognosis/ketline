# Ketline 1.1: contracts and compilation evidence for quantum programs

Rick Glenn

Candidate artifact, 2026-08-29

## Abstract

Ketline is a small quantum language that tests one integration claim. A source
program combines linear qubit use, declared effects, structural resource
contracts, backend capability checks, standards-based output, and hash-linked
compilation evidence. Ketline does not replace a quantum SDK, simulator,
runtime, or hardware service. Version 1.1 adds the minimum operations required
for phase estimation, two-qubit Grover search, and a three-qubit repetition-code
demonstration.

## Contribution boundary

Linear quantum types, adjoint operations, controlled operations, resource
estimation, OpenQASM 3, and QIR predate Ketline. Ketline tests whether their
bounded integration gives developers earlier policy failures and reproducible
audit evidence. This artifact does not establish novelty, formal soundness,
quantum advantage, or hardware fault tolerance.

## Language and compiler

The source language uses linear qubit ownership, four declared effects, bounded
calls and loops, and source resource limits. The compiler expands bounded source
forms, checks ownership and effects, calculates structural resources, lowers to
KIR 1.1, checks a selected backend profile, and emits OpenQASM 3 or QIR.

Version 1.1 adds numeric `rx`, `ry`, and `rz`; controlled Pauli operations;
adjoint gates; and bounded Boolean measurement conditions. Unsupported
modifiers and Boolean expressions fail before output generation.

## Demonstrations

The publication suite contains:

- One-bit phase estimation for a known eigenphase.
- One Grover iteration for the marked two-qubit state `11`.
- A three-data-qubit repetition code with one seeded bit flip and two syndrome
  measurements.

The conformance manifest fixes each program's expected outputs and structural
resources. The runtime test uses seeded Qiskit Aer and QIR Runner execution.
The QDK estimator processes phase estimation and Grover. QDK 1.31 does not
process the repetition demonstration's branching control flow. That report
therefore records runtime evidence without an estimator claim.

## Direct comparison

The comparison artifact represents the same three demonstrations in Ketline,
direct Qiskit, Q#, Guppy, and generated OpenQASM 3. It also seeds one operation
after destructive measurement. Ketline and Guppy reject that source model.
Qiskit, Q#, and OpenQASM 3 accept the operation sequence under their different
semantics. Acceptance does not identify an error in those workflows.

## Resource estimate method

Ketline sends QIR to the Microsoft QDK resource estimator with a versioned
model. The evidence records the source, KIR, QIR, model, estimator, and policy
hashes. A second check compares the QDK output with the published surface-code
rule of thumb from Fowler et al. The analytic result is a lower bound for one
rotated patch. It omits routing, lattice surgery, factories, and decoding.

The sensitivity matrix varies physical error rate and logical error target. It
records code distance, patch qubits, and a cycle-time lower bound. It does not
claim that the analytic result is equivalent to the QDK result.

## Evidence and verification

Evidence-report v8 records each compiler pass, structural contract decision,
backend capability decision, artifact hash, external model, estimate, policy,
and runtime result. The independent verifier reconstructs those values and
rejects changed artifact classes.

## Threats to validity

The demonstrations are small and deterministic. Simulator agreement does not
prove hardware portability. The executable semantic model covers a tested
state space, not the full compiler. QDK estimates depend on recorded models.
The comparison uses different languages with different source semantics.

## Reproduction

Run `tools/reproduce_release_1_1.py` in the pinned Python 3.12 environment. The
signed release index will bind the final candidate commit to its reports. An
independent quantum developer must complete `docs/external-reproduction.md`
before community-publication status changes to ready.

## References

- A. Fowler et al., “Surface codes: Towards practical large-scale quantum
  computation,” Physical Review A 86, 032324 (2012),
  https://doi.org/10.1103/PhysRevA.86.032324.
- Microsoft, Quantum Development Kit and Quantum Resource Estimator,
  https://github.com/microsoft/qdk.
- OpenQASM 3 specification, https://openqasm.com/versions/3.0/.
- QIR specification, https://github.com/qir-alliance/qir-spec.
- Quantinuum, Guppy documentation, https://docs.quantinuum.com/guppy/.
