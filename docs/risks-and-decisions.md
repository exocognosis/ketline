# Risks and decisions

## Open decisions

| ID | Decision | Default | Required evidence | Decision point |
|---|---|---|---|---|
| D-001 | Standalone or embedded language | Standalone proposal | Phase 0 comparison | Gate 0 |
| D-002 | Compiler implementation language | Rust | Parser and analysis spike | Start of Phase 2 |
| D-003 | First execution format | OpenQASM 3 | Reference-program coverage | Gate 0 |
| D-004 | First QIR support | QIR 1.0 adaptive profile | Cross-backend tests | Completed in 0.2 |
| D-005 | Measurement type transition | Destructive `Qubit` to `Bit` | Semantic examples | Completed in 1.0 |
| D-006 | Automatic uncomputation | Restricted | Soundness and cost analysis | Gate 1 |
| D-007 | Error-correction model | Microsoft QDK `qdk.qre` | Pinned integration test | Completed in 0.2 |
| D-008 | Project license | All-rights-reserved evaluation license | Owner rights preserved | Completed in 1.0 |
| D-009 | Backend capability source | Versioned JSON profiles | Fail-closed conformance tests | Completed in 0.3 |
| D-010 | Estimated-resource policy | Versioned JSON bound to model hash | Boundary and determinism tests | Completed in 0.6 |
| D-011 | Evidence verification | Independent reconstruction path | Artifact tamper tests | Completed in 0.7 |

## Risk register

| ID | Risk | Effect | Mitigation | Trigger |
|---|---|---|---|---|
| R-001 | Existing language already covers the thesis | Ketline duplicates prior work | Run Gate 0 before compiler work | No distinct gap remains |
| R-002 | Scope becomes a general-purpose language | Version 0.1 does not finish | Enforce non-goals and bounded classical control | New features do not support a benchmark |
| R-003 | Automatic cleanup changes resource costs | Reports become unpredictable | Make transformations visible and compare before and after costs | Cleanup changes a contract result |
| R-004 | Resource estimates appear more certain than they are | Users make false hardware claims | Classify outputs and show all assumptions | A report omits model data |
| R-005 | Backend capability differs from specification | Valid source cannot run | Use capability profiles and fail before submission | Backend rejects generated output |
| R-006 | Linear checks reject useful programs | Language becomes impractical | Test equivalent valid patterns and scoped borrowing | Frequent workarounds appear |
| R-007 | Host integration dominates language design | Semantics become provider-specific | Keep KIR free from provider objects | Backend type enters semantic core |
| R-008 | Fault-tolerance scope lacks physical evidence | Project makes unsupported claims | Treat models as models and validate terminology | Documentation implies hardware proof |
| R-009 | Syntax work hides semantic gaps | Work appears complete without correctness | Freeze syntax only after Gate 1 | Formatter or editor work starts early |
| R-010 | Project name conflicts with an existing mark | Rename becomes costly | Perform package, domain, and trademark checks before release | Public release preparation starts |

## Initial decisions

### A-001: Documentation-first discovery

Decision: Complete the problem, semantic, and evaluation documents before the
production compiler.

Reason: The main risk is duplication or an unclear semantic contribution.

Review condition: Gate 0 passes.

### A-002: Reuse execution infrastructure

Decision: Use existing simulators and execution formats for version 0.1.

Reason: A new simulator does not test the language thesis.

Review condition: Existing tools cannot execute a required reference program.

### A-003: Separate estimates from guarantees

Decision: Every resource value must be labeled as exact, estimated, bounded, or
unknown.

Reason: Hardware and error-model assumptions can change the result.

Review condition: None. This is a permanent correctness rule unless the project
adopts a stronger verified model.

### A-004: Use QIR as the second backend format

Decision: Emit deterministic QIR 1.0 adaptive-profile LLVM text.

Reason: QIR Runner gives an execution path that is independent of the OpenQASM
and Qiskit path. Microsoft QDK also consumes this output for estimation.

Review condition: A required program needs another QIR profile.

### A-005: Replace the toy estimator

Decision: Use pinned Microsoft QDK `qdk.qre` packages and a versioned model.

Reason: A maintained estimator gives reproducible model inputs and traceable
version data. The integration applies the source logical-error target.

Review condition: The QDK interface or the selected model changes.

### A-006: Validate backend capabilities before emission

Decision: Compare KIR requirements with a versioned JSON profile before output
generation.

Reason: Output syntax alone does not prove that a runtime supports the required
gate, reset, measurement, adaptive-control, or logical-qubit semantics.

Review condition: KIR 1.0 adds a requirement that profile version 1 cannot
represent.

### A-007: Bind estimate policies to model hashes

Decision: Bind each estimated-resource policy to one exact model SHA-256 hash.

Reason: A model change can change every estimated value. The compiler must not
apply an approval limit to an unapproved model.

Review condition: A future policy schema supports an approved set of models.

### A-008: Reconstruct evidence independently

Decision: Verify evidence through separate reconstruction logic. Do not call
the evidence generator during verification.

Reason: A verifier must detect changed compiler decisions and pass hashes. A
second construction path reduces shared-failure risk.

Review condition: A machine-checked or separately distributed verifier replaces
the current implementation.
# Version 1.0 release decisions

## Frozen research subset

Decision date: 2026-08-29.

Ketline 1.0 freezes the tested seven-gate, `Qubit` and `Bit`, compile-time
bounded subset. General classical arithmetic, parameterized rotations, dynamic
allocation, and embedded provider runtimes do not support the five release
proof obligations. They remain outside 1.0.

This decision narrows feature breadth. It does not remove a proof obligation.

## License

Decision date: 2026-08-29.

Version 1.0 uses an all-rights-reserved evaluation license. This decision does
not grant redistribution or modification rights. The owner can select an
open-source license in a later explicit decision.

## Version 1.1 license change

Decision date: 2026-08-29.

Version 1.1 uses Apache License 2.0. The license permits community use,
modification, and distribution under its conditions. It includes explicit
patent-license terms. Version 1.0 evidence remains an historical artifact of
the earlier license decision.

## Release authentication

Decision date: 2026-08-29.

Version 1.0 signs the deterministic release evidence index with Ed25519. The
private key remains outside the repository. The tagged source tree contains the
public key. The verifier checks the signature and every linked hash.
