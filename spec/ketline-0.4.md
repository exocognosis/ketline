# Ketline 0.4 specification

Status: implemented research prototype

Ketline 0.4 freezes KIR 1.0 and adds an executable ownership and effect model.
It does not change Ketline source syntax or backend output semantics.

## Compiler functions

`ketline build FILE --emit kir` writes deterministic KIR 1.0 JSON. This build
does not require a backend profile because KIR is target-independent.

`ketline validate-kir FILE` parses KIR, validates its structure, and executes
the reference semantic model. It fails before backend emission.

OpenQASM 3 and QIR builds continue to require a backend profile.

## Evidence report

Ketline 0.4 emits `ketline.evidence-report.v3`. Each compiler-pass record
contains an input artifact name, input SHA-256 hash, output artifact name,
output SHA-256 hash, and result. The KIR artifact format is
`ketline-kir-1.0`.

## Acceptance gate

- All ten valid examples serialize and parse without information loss.
- The reference model accepts all ten compiler-approved examples.
- An unknown KIR major version fails with `K001`.
- A compatible minor version loads.
- An invalid value index fails with `K003`.
- An unsafe release fails in the reference model.
- Ten repeated KIR builds produce identical bytes.
- Existing compiler, profile, and cross-backend tests still pass.
