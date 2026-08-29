# Ketline 0.3 specification

Status: executable research draft

Ketline 0.3 keeps the source semantics and output rules from Ketline 0.2. It
adds mandatory backend profiles to compiler output and evidence commands.

## Profiled build

`ketline build` requires `--profile FILE`. The compiler lowers the checked
source to KIR. It validates the KIR requirements against the profile before it
calls an output emitter.

An unsupported requirement causes one stable `B010` through `B017` diagnostic.
The compiler must not create the requested output file after this failure.

## Profiled evidence

`ketline evidence` requires `--profile FILE`. It emits
`ketline.evidence-report.v2` with:

- The backend profile path and SHA-256 hash.
- The parsed profile definition.
- One ordered decision for output format and every required KIR capability.
- A `backend_capability_validation` compiler-pass record.

The report status is `passed` only after every capability decision passes or is
not required.

## Compatibility

The compiler accepts only `ketline.backend-profile.v1`. An unknown schema fails
closed. Profile version changes do not change Ketline source meaning. They can
change whether one backend approves a program.
