# Evidence report v6

Status: normative for Ketline 0.7

## Purpose

Evidence-report v6 links compiler inputs, outputs, estimates, policies, and
runtime results. A separate verification path reproduces all local compiler
artifacts and decisions.

The schema identifier is `ketline.evidence-report.v6`.

## Required data

Each report contains:

- Compiler name and version.
- Source path and SHA-256 hash.
- Ordered compiler-pass records.
- Structural resource and capability decisions.
- Backend profile path, definition, and hash.
- KIR, OpenQASM 3, and QIR hashes when the outputs apply.
- Model, estimator, and policy evidence when estimation applies.
- Runtime-result evidence and execution settings when execution applies.
- Final status and warnings.

The report uses `null` for an external step that did not run. A missing runtime
result adds `runtime_result_not_provided` to `warnings`.

## External JSON hashing

Ketline hashes checked-in source, profile, model, and policy files as exact
bytes. It embeds generated estimator and runtime JSON. It serializes embedded
JSON with sorted keys, two-space indentation, and one final newline before it
calculates the SHA-256 hash.

This rule makes temporary generated reports independently reproducible from the
embedded value.

## Runtime result

The runtime report schema is `ketline.cross-backend-conformance.v2`. Ketline
requires a passed report and a passed program entry for the evidence source.
The entry must contain matching source, OpenQASM 3, and QIR hashes.

The evidence report records:

- The canonical runtime-report hash.
- Backend names and versions.
- Seed and shot count.
- The matching program result.
- A `runtime_execution` pass record.

## Verification command

Run:

```text
ketline verify-evidence REPORT
```

The verifier reads the local source, profile, model, and policy files. It
rebuilds KIR and supported outputs. It independently reconstructs compiler
decisions and pass hashes. It validates embedded estimator, policy, and runtime
links. It then compares the reconstructed report with the supplied report.

The command emits `ketline.evidence-verification.v1` after all checks pass.

## Stable diagnostics

| Code | Condition |
|---|---|
| `V010` | Evidence JSON, schema, or status is invalid or unsupported. |
| `V011` | A required evidence field is missing. |
| `V012` | Source data or its hash changed. |
| `V013` | KIR data or its hash changed. |
| `V014` | OpenQASM 3 or QIR data or its hash changed. |
| `V015` | Backend profile data or its hash changed. |
| `V016` | Estimator model data or its hash changed. |
| `V017` | Estimator data, status, schema, or artifact link changed. |
| `V018` | Resource policy data, hash, or decision changed. |
| `V019` | Runtime-result data, status, hash, or artifact link changed. |
| `V020` | Compiler pass, decision, setting, version, or metadata changed. |

## Trust boundary

The verifier proves consistency with the local files and embedded hashes. It
does not authenticate the report author. A release process must publish or sign
the complete evidence-report hash to detect a self-consistent replacement of
the report and its embedded data.

The verifier does not prove physical-model assumptions or hardware behavior.
