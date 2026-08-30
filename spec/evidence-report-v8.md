# Ketline evidence report v8

The schema identifier is `ketline.evidence-report.v8`.

Version 8 keeps all required fields, hashing rules, pass records, capability
decisions, resource decisions, runtime bindings, and verifier diagnostics from
evidence-report v7.

Version 8 records compiler version 1.1.0 and hashes KIR 1.1 artifacts. KIR 1.1
includes canonical gate parameters and explicit false-branch conditions. These
values affect the KIR, output, compiler-pass, capability-decision, and evidence
hashes.

A v8 verifier rejects a different evidence schema with `V010`. It reconstructs
the source, KIR, OpenQASM 3, QIR, profile decisions, resource decisions, and
external evidence before it reports `passed`.
