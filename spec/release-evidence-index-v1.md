# Release evidence index v1

Status: frozen normative specification for Ketline 1.0

## Schema

The index schema is `ketline.release-evidence-index.v1`. The detached signature
record schema is `ketline.release-signature.v1`.

The index contains release identity, compiler identity, claim boundary, proof
obligations P1 through P6, linked evidence reports, normative files, and exact
SHA-256 hashes.

## Canonical encoding

The index and signature record use UTF-8 JSON with sorted keys, two-space
indentation, and one final newline. Arrays retain their declared order.

## Signature

The release index uses a detached Ed25519 signature. The signature record
contains the algorithm, signed-file path, index hash, public-key path,
public-key hash, and Base64 signature.

The public key is part of the tagged source tree. The Git tag binds that key to
the published repository state. The private key is not stored in the repository.

## Verification

The verifier must:

1. Reject an unknown index or signature schema.
2. Check the index and public-key hashes.
3. Verify the Ed25519 signature.
4. Reject unsafe or missing paths.
5. Recompute every linked report and normative-file hash.
6. Require `passed` status and the recorded schema for every evidence artifact.
7. Require claim records P1 through P6 and verify that each linked report is in
   the artifact list.

Changed index bytes, signature bytes, or linked artifact bytes must fail closed.
