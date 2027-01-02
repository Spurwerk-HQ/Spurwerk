# Security policy

Spurwerk is in early development: there is no release yet, so no version receives security fixes.
This policy applies to the plan and to the code on the main branch.

## Reporting a vulnerability

Do not report a vulnerability in a public issue, pull request or comment. Report it privately with
GitHub's [private vulnerability reporting](https://github.com/Spurwerk-HQ/Spurwerk/security/advisories/new)
("Report a vulnerability" on the repository's Security tab). Without a GitHub account, e-mail
[lucas.greuloch@gmail.com](mailto:lucas.greuloch@gmail.com) with the subject
*"Security report: Spurwerk"*. Include:

- what is affected: the document, the component, the version or the commit;
- what an attacker can do, and under which conditions;
- the steps to reproduce it, or a proof of concept;
- whether it can move trains, switch track power, damage hardware or hurt people near the layout.

The maintainer confirms receipt, keeps the report confidential while a fix is prepared, and agrees
with you when the vulnerability is made public. The fix is announced in the `Security` section of
the changelog.

A weakness in the published plan itself, such as a threat without a measure, is already public:
report it with the issue form "Problem in the documentation".

## Supported versions

From 1.0.0, only the latest minor version receives security fixes, as patch releases.
Pre-releases (`1.0.0-alpha.N`, `1.0.0-beta.N`, `1.0.0-rc.N`) receive none: a fix comes with the
next pre-release. Each release lists its fixes in the `Security` section of the changelog.

Every new parser and network service is reviewed for security in the milestone that builds
it, and the review is recorded in `docs/security-reviews/`. A vulnerability found in a review
is handled like a report: it stays a private security advisory until it is fixed.

## Release key

The files of a release are signed with the key in [`release-keys/`](release-keys/README.md). The
SHA-256 fingerprint of the file `cosign.pub` is:

```text
bd0b90c2af3d50267304ac994b13a6b00287e3cccb2f62c493ddf322df161a37
```

Do not trust a file whose signature does not match this key, and report it as above.

## Scope

Report privately anything that defeats a protection the plan sets, among them:

- a way for a file, a network client, an extension, a companion program, a theme or a language
  pack to delay, suppress or release the emergency stop, switch on track power or loosen a safety
  limit (R-SAFE-7 to R-SAFE-11, ADR-0011);
- crashes, memory exhaustion, decompression bombs or path traversal caused by files from others
  (R-SEC-2);
- access to a network service of Spurwerk without pairing, or a TLS connection that is not verified
  (R-SEC-4, R-SEC-5);
- data sent to a destination outside the data-flow inventory, or user names, host names or local
  paths in exported files (R-SEC-1, R-SEC-3);
- an extension or companion program that escapes the sandbox or reaches data and actions beyond
  the capabilities the user granted (R-SEC-9, R-SEC-10);
- release artefacts whose signature, SBOM or reproducible build can be forged or bypassed
  (R-SEC-6, R-SEC-12).

The threat model is in [`docs/plan/04-architecture.md`](docs/plan/04-architecture.md) §9.1.

A vulnerability in another project, such as JMRI, the firmware of a command station or a
dependency, goes to that project; tell us as well when it affects Spurwerk.
