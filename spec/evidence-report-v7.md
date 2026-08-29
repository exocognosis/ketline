# Evidence report v7

Status: frozen normative specification for Ketline 1.0

## Schema

The schema identifier is `ketline.evidence-report.v7`.

Version 7 retains the version 6 hashing and independent reconstruction rules.
It adds the structural branch count to analysis data and pass hashes. It embeds
the version 1 backend profile, including approved capacities and unsupported
features.

## Required records

Each report contains:

- Compiler name and version.
- Source path and SHA-256 hash.
- Ordered compiler passes with versions, input hashes, output hashes, status,
  and material decisions.
- Source expansion counts.
- Structural resource values, classifications, and contract decisions.
- Backend profile definition, path, SHA-256 hash, and capability decisions.
- KIR, OpenQASM 3, and QIR hashes when applicable.
- Model, estimator, policy, and runtime data when supplied.
- Runtime backend versions, seed, shots, counts, and result hash when supplied.
- Final status and warnings.

## Hashing

Source, profile, model, policy, and artifact hashes use exact bytes. Embedded
JSON uses sorted keys, two-space indentation, and one final newline before
SHA-256 calculation.

## Verification

`ketline verify-evidence REPORT` reconstructs local compiler artifacts and
decisions. It rejects unsupported schemas, failed external status, missing
required data, changed local files, and mismatched embedded hashes with stable
`V010` through `V020` diagnostics.

The verifier supports v7 only. It fails closed for older or newer evidence
schemas.

## Boundary

Evidence-report v7 proves consistency between recorded inputs, compiler
decisions, outputs, external data, and hashes. It does not authenticate the
report. The signed release evidence index provides release-level authentication.
