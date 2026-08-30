# Ketline release verification

The repository contains the Ketline 1.0 index and the Ketline 1.1 candidate
index.

## Version 1.1 candidate

- `ketline-1.1.0-candidate-evidence-index.json`
- `ketline-1.1.0-candidate-evidence-index.sig.json`
- `ketline-release-v2-public.pem`

Run:

```sh
python tools/validate_release_index.py \
  --index release/ketline-1.1.0-candidate-evidence-index.json \
  --signature release/ketline-1.1.0-candidate-evidence-index.sig.json \
  --public-key release/ketline-release-v2-public.pem
```

The index states that independent reproduction and the exact-commit hosted gate
are pending.

## Version 1.0 historical index

The version 1.0 files are:

- `ketline-1.0.0-evidence-index.json`
- `ketline-1.0.0-evidence-index.sig.json`
- `ketline-release-v1-public.pem`

Run:

```sh
python tools/validate_release_index.py \
  --index release/ketline-1.0.0-evidence-index.json \
  --signature release/ketline-1.0.0-evidence-index.sig.json \
  --public-key release/ketline-release-v1-public.pem
```

The verifier checks the Ed25519 signature and every linked SHA-256 hash. Private
release keys are not in the repository.
