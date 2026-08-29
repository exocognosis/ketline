# Estimated resource policy v1

Status: frozen normative specification for Ketline 1.0

## Purpose

An estimated resource policy defines approved limits for one estimator model.
Ketline applies the policy after estimation and before execution.

## Schema

The schema identifier is `ketline.estimated-resource-policy.v1`.

Each policy contains these fields:

- `id`: stable policy identifier.
- `version`: policy version.
- `estimator.package`: required estimator package.
- `estimator.interface`: required estimator interface.
- `estimator.model_sha256`: required model file hash.
- `selection`: estimate-row selection rule. Version 1 supports `first`.
- `unknown_value`: unknown-value rule. Version 1 requires `reject`.
- `limits.physical_qubits`: maximum estimated physical qubits.
- `limits.runtime_ns`: maximum estimated runtime in nanoseconds.
- `limits.error`: maximum estimated error from 0 through 1.

The QDK adapter sorts estimate rows by physical qubits, runtime, and error. The
`first` rule selects row zero after this sort.

All three limits are inclusive. A value equal to its limit passes.

## Enforcement

Run:

```text
ketline enforce-estimate ESTIMATE --policy POLICY
```

The command verifies the estimator status, package, interface, and model hash.
It then checks the selected estimate against all three limits. The command does
not create an output report when a check fails.

The passed report schema is
`ketline.estimated-resource-policy-report.v1`. It includes the policy hash,
estimator-report hash, selected estimate, and three ordered decisions.

## Stable diagnostics

| Code | Condition |
|---|---|
| `R010` | The policy option or policy file is missing. |
| `R011` | The policy JSON, schema, or value is invalid or unsupported. |
| `R012` | A required estimate is missing, null, or not numeric. |
| `R013` | Estimated physical qubits exceed the policy limit. |
| `R014` | Estimated runtime exceeds the policy limit. |
| `R015` | Estimated error exceeds the policy limit. |
| `R016` | Estimator status, identity, or model hash does not match the policy. |

## Compatibility

Ketline 0.6 accepts only schema v1. It rejects unknown schemas. A policy change
requires a new policy version and produces a new policy hash.

## Evidence

Evidence-report v5 includes the full passed policy report. It adds the
`estimated_resource_policy` compiler-pass record. This record links the
estimator-report hash to the resource-decision hash.
