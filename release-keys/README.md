# Release keys

The public keys with which the files of a release are checked (R-SEC-6, O-46). Every file of a
release has a Sigstore bundle beside it, named after it with `.sigstore.json`. The release notes
name the commands.

| Key | SHA-256 of the file | Valid |
|---|---|---|
| [`cosign.pub`](cosign.pub) | `bd0b90c2af3d50267304ac994b13a6b00287e3cccb2f62c493ddf322df161a37` | since 2026-12-25 |

[`SECURITY.md`](../SECURITY.md) names the same fingerprint. The private key lies offline with @greluc
and as a secret in the protected environment `release`, which only the signing job sees.

The key changes only when it may have leaked or is lost. The replaced one then stays here under a
name of its own with the end of its validity, so that older releases can still be checked.
