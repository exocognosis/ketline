# Ketline 0.7 specification

Status: executable research subset

Ketline 0.7 includes all Ketline 0.6 language, KIR, backend-profile, and
resource-policy rules. It adds evidence-report v6 and evidence verification.

## New command

```text
ketline verify-evidence REPORT
```

The command produces machine-readable verification output. It fails closed for
unknown schemas, missing required data, changed artifacts, failed external
reports, and changed compiler decisions.

## Runtime evidence

`ketline evidence` accepts `--runtime-result FILE`. The runtime report must
contain a passed entry for the selected source. Source and output hashes must
match the compiler artifacts.

The report records the runtime-report hash, backends, seed, shots, and a
runtime-execution pass.

## Acceptance gate

- A complete evidence report verifies successfully.
- Ten repeated complete evidence builds produce identical bytes.
- The verifier rejects changed source, KIR, output, profile, model, estimator,
  policy, runtime result, and compiler-pass data.
- Unknown evidence and estimator schemas fail closed.
- Evidence reports without execution record an explicit warning.
- Existing compiler, KIR, policy, estimator, and cross-backend gates pass.
