# Ketline 0.8 scale and reproduction specification

Status: executable research draft

## Scope

Version 0.8 adds proof gates. It does not add source syntax or KIR operations.

## Conformance capacity

The checked suite contains:

- 25 valid source programs.
- 50 negative source programs.
- 24 physical programs that compile and run on Qiskit Aer and QIR Runner.
- One logical program for the two QDK estimator profiles.

Each negative program declares its expected stable diagnostic code. The
diagnostic gate requires a one-based source location, a nonempty message, and
identical diagnostic output across two checks.

## Semantic classification

The semantic-model gate classifies all 50 negative programs.

- `kir_semantic_model` means the error has an equivalent KIR ownership or
  effect state.
- `kir_structural_validation` means KIR rejects the structure before semantic
  execution.
- `compiler_frontend_only` means the error exists only in parsing, names,
  types, calls, contracts, profiles, or source linearity.

The gate does not map a front-end-only error to an unrelated KIR state.

## Scale programs

The scale gate generates and compiles four programs:

- 32 named operations in one module.
- One fixed collection with 1,024 elements.
- 1,024 live physical qubits.
- At least 100,000 KIR instructions.

The 100,000-instruction build must finish in 30 seconds and use no more than 2
GiB of peak resident memory on the recorded reference system. Each generated
program must produce the same KIR hash across two builds.

## Pinned reproduction

`requirements-validation.lock` pins all Python validation distributions.
`compiler/Cargo.lock` pins Rust dependencies. The environment report records
both lockfile hashes and all installed Python versions.

Run this command after installation:

```sh
python tools/reproduce_release.py --output-dir build/reproduction
```

The command runs formatting, linting, Rust tests, scale validation, diagnostic
validation, semantic classification, KIR validation, both runtime paths, both
estimator profiles, evidence verification, evidence determinism, and evidence
tamper rejection.

## Compatibility

Version 0.8 keeps Ketline source syntax, KIR 1.0, backend-profile v1,
estimated-resource-policy v1, and evidence-report v6 unchanged. It adds these
report schemas:

- `ketline.scale-validation.v1`
- `ketline.diagnostic-validation.v1`
- `ketline.semantic-model-validation.v1`
- `ketline.environment-validation.v1`
- `ketline.release-reproduction.v1`
