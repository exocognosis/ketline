# Compiler architecture

## Proposed data flow

```text
Ketline source
    -> lexer and parser
    -> module abstract syntax tree
    -> static call inlining and loop unrolling
    -> expanded abstract syntax tree
    -> name and type resolution
    -> typed abstract syntax tree
    -> ownership and effect analysis
    -> Ketline intermediate representation (KIR)
    -> resource analysis
    -> backend capability validation
    -> OpenQASM 3 lowering -> Qiskit Aer
    -> QIR 1.0 lowering -> QIR Runner or QDK estimator
    -> evidence report
```

## Components

### Front end

Responsibilities:

- Parse source text.
- Preserve source locations.
- Resolve names and types.
- Produce stable diagnostics.
- Reject syntax and type errors.

### Ownership checker

Responsibilities:

- Assign one owner to each linear value.
- Track moves and borrows.
- Join ownership states at branches.
- Reject leaks and invalid reuse.
- Produce a trace that explains each rejected transition.

### Source expander

Responsibilities:

- Resolve one entry operation and all reachable helpers.
- Reject unknown, recursive, or invalid calls.
- Check scalar parameter and return boundaries.
- Inline calls with deterministic local names.
- Resolve fixed collection indexes.
- Unroll bounded loops before resource analysis.
- Record operation, call, loop, and collection counts.

### Effect checker

Responsibilities:

- Calculate local effects.
- Validate declared operation effects.
- Track measurement and reset boundaries.
- Restrict classical control to supported forms.

### KIR

KIR must preserve:

- Quantum and classical value identity
- Ownership transitions
- Operation effects
- Structured control flow
- Source locations
- Resource annotations
- Target-independent logical operations

KIR must not contain Python objects or provider-specific job objects.

KIR 1.0 uses deterministic JSON. It records allocation, release, output,
effects, contracts, logical models, structured branches, and source spans. The
reader rejects unknown major versions and unsupported record shapes.

### Reference semantic model

Responsibilities:

- Execute KIR ownership and known-zero transitions.
- Check measurement, reset, and release behavior.
- Join structured branch states.
- Infer effects and compare them with declarations.
- Return stable semantic diagnostic codes.

The model does not simulate quantum amplitudes.

### Resource analyzer

Responsibilities:

- Calculate exact structural counts from KIR.
- Apply a named and versioned target model.
- Apply a named and versioned error model.
- Classify each output as exact, estimated, bounded, or unknown.
- Emit machine-readable and human-readable reports.

### OpenQASM 3 backend

Responsibilities:

- Lower supported KIR instructions.
- Reject unsupported operations before output generation.
- Preserve required control flow and measurement dependencies.
- Produce deterministic output.
- Attach compiler and model metadata outside executable statements when needed.

### QIR backend

Responsibilities:

- Lower physical and modeled logical qubits to fixed QIR handles.
- Emit QIR 1.0 adaptive-profile LLVM text.
- Preserve measurement-dependent control flow.
- Emit deterministic result records and module metadata.

### Evidence generator

Responsibilities:

- Hash source, canonical KIR, OpenQASM 3, QIR, model, and estimator data.
- Record each compiler pass in execution order.
- Record each pass input hash and output hash.
- Record each resource-contract value, limit, source location, and decision.
- Reject an estimator report when its source, QIR, or model hash differs.

### Backend capability validator

Responsibilities:

- Derive gate, measurement, reset, adaptive-control, and logical-qubit
  requirements from KIR.
- Compare each requirement with a versioned backend profile.
- Reject unknown profiles and unsupported requirements before emission.
- Produce deterministic capability decisions for the evidence report.

## Proposed repository structure after Gate 0

```text
Ketline/
  README.md
  PLAN.md
  STATUS.md
  docs/
  examples/
  compiler/
    Cargo.toml
    crates/
      ketline-cli/
      ketline-parser/
      ketline-types/
      ketline-kir/
      ketline-analysis/
      ketline-openqasm/
  spec/
  tests/
    conform/
    reject/
    snapshots/
    integration/
  models/
  tools/
```

Do not create this implementation structure until Gate 0 passes.

## Interface proposal

```text
ketline check program.ket
ketline build program.ket --emit openqasm3 --profile profile.json
ketline resources program.ket
ketline evidence program.ket --profile profile.json --model model.json --estimator-report estimate.json
```

Each command must support structured output for tests and automation.

## Reproducibility requirements

- Pin compiler and model versions in generated reports.
- Use stable ordering in diagnostics and generated output.
- Require an explicit seed for stochastic compiler passes.
- Store target data separately from language source.
- Record all assumptions that affect resource estimates.

## Security and correctness boundary

The compiler can prove only the properties defined by its static model. It
cannot prove hardware availability, calibration quality, physical error rates,
or algorithm usefulness. User-facing output must keep this boundary explicit.
