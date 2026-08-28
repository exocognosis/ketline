# Project charter

## Problem

Current quantum programming systems expose circuits, gates, or host-language
objects. Some systems enforce quantum ownership. Some systems support automatic
cleanup or resource estimation. Ketline will test whether one small semantic
core can connect these concerns and make invalid programs fail before execution.

## Product thesis

Ketline source code should describe logical intent and required constraints.
The compiler should manage lower-level circuit details when it can do so without
changing program meaning.

The thesis has four parts:

1. The type system can track qubit ownership and lifetime.
2. The effect system can track unitary, measurement, reset, and classical work.
3. Resource contracts can expose costs and reject impossible requests.
4. A portable intermediate form can keep the source independent from one
   vendor.

Phase 0 must test whether this combination provides a distinct contribution.

## Target users

Version 0.1 targets:

- Quantum algorithm researchers who need explicit resource information
- Compiler researchers who need testable quantum semantics
- Software engineers who need compile-time diagnostics for qubit misuse

Version 0.1 does not target first-time programming instruction or production
hardware operations.

## Version 0.1 use cases

### Bell pair

Test allocation, unitary effects, ownership transfer, measurement, and basic
resource counts.

### Quantum teleportation

Test entanglement, measurement, classical feedback, branch behavior, and qubit
state transitions.

### Logical operation

Test logical-qubit declarations, an error model, an error target, and resource
estimation assumptions.

## Scope

Version 0.1 includes:

- A standalone source format
- Static types
- Linear qubit ownership
- A small effect system
- Bounded control flow
- OpenQASM 3 output
- Simulator execution through an existing tool
- Reproducible resource reports

## Non-goals

Version 0.1 does not include:

- A new quantum simulator
- A new quantum hardware service
- A general-purpose classical language
- Automatic proof of algorithm correctness
- Automatic discovery of quantum algorithms
- Complete physical noise simulation
- Unrestricted recursion or dynamic allocation
- Pulse programming
- A package registry
- A graphical development environment

## Principles

- Put semantic rules before syntax preferences.
- Make resource assumptions visible.
- Fail at compile time when a static check is possible.
- Keep hardware-specific data outside the source program when possible.
- Preserve an explicit path from source to generated instructions.
- Distinguish exact results, estimates, assumptions, and unknown values.
- Prefer a small complete core to a large partial language.

## Governance for the discovery phase

Use short architecture decision records for material choices. Each record must
state the decision, evidence, alternatives, consequences, and review condition.

Do not select a license, governance body, or compatibility promise until Gate 0
passes.
