# Ketline release verification

The Ketline 1.0 release contains:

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

The verifier checks the Ed25519 signature and every linked SHA-256 hash. The
private release key is not in the repository.
