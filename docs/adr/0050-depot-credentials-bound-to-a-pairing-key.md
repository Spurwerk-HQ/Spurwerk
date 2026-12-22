# ADR-0050 — Bind Depot credentials to a key per pairing with DPoP

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-22.

- **Status:** Proposed. Requested for review before implementation. No approval of a
  new D7 data category, a cryptographic library, a key store or a connection.
- **Date:** 2026-12-21
- **Deciders:** @greluc
- **Related:** [O-94](../open-points.md) · O-87 · R-COL-11 to R-COL-13 · R-SEC-1 to
  R-SEC-4 · ADR-0015 · ADR-0029 · ADR-0046 · [draft profile](../spec/depot/0.1.0-draft.2/authorisation.md)

## Context

The public client ID identifies a build. It cannot prove which installation is
making a request. In the bearer draft, someone with a copied access credential can
use it until expiry or revocation. Rotation detects a spent renewal credential
when it is presented again. It cannot prove who made the first request.

We want a copy of a credential alone to be insufficient. This does not address
a compromised client able to use its signing key, deception during user approval
or a compromised service. Keep direct hybrid TLS, the device code flow, grant
checks and review at explicit save.

## Decision

On 21 December 2026 @greluc chose DPoP as the target for both builds.
Prefer hardware protection and evaluate protected software keys too.
On 22 December 2026 @greluc required [a fresh proof on revocation](../spec/depot/0.1.0-draft.2/authorisation.md#device-revocation)
from both builds in the isolated trial. Keep revocation through the
authenticated Depot page available after key loss.
This ADR remains proposed pending the implementation and data-flow decisions
under O-94. The bearer examples are for offline review only. Before publication
both projects must agree on and verify the same mandatory profile.

1. Before pairing, generate a fresh asymmetric signing key for this user, installation,
   origin and inventory. Keep the private part in the user's protected secret store.
   Prefer a non-exportable key. Require an explicit platform review of any software
   fallback. If protection is unavailable, refuse persistence. Never include the key
   in a Project, Collection, export, backup or log. The headless service holds the
   key. Its console never receives it.
2. **Bind the initial attempt.** As a Depot-specific extension, require a proof on
   the device request. After verification, retain the public key thumbprint with
   the attempt. Require that key when polling, including the exchange that issues
   credentials. Reject a substituted key before consuming the approval. RFC 9449
   §10 addresses authorisation codes. It does not specify this device extension.
   Review the extension for interoperability and downgrade resistance before use.
3. Bind access and rotating renewal credentials to the same thumbprint. Require
   a fresh proof at the token endpoint, inventory resources and, as a second
   profile extension, revocation. Use token type and authorisation scheme
   `DPoP` for resource access. Never fall back to bearer on a bound grant.
   Keep the authenticated Depot page available for revocation after loss of a key.
4. **Verify before acting.** Accept one proof in the `DPoP` header. Verify the
   `dpop+jwt` type, an explicitly allowed asymmetric algorithm, public-only JWK,
   signature and key binding. Do not fetch a key or certificate by URL. Compare
   `htm` and `htu` with the actual method and target under RFC 9449 §4.3.
   Check `ath` against the access credential on every protected resource call.
   Reject malformed, stale, future or repeated proofs under a documented clock
   tolerance. Require a fresh server nonce on challenge. Keep nonce state separate
   for authorisation and resource servers. Bound retries and never follow a redirect.
5. Check and reserve the pair of key thumbprint and proof ID atomically across
   Depot workers for the full acceptance window. Bound this store. Fail closed if
   it cannot record a proof. A retry uses a fresh proof for the same approved
   operation, revision and bytes. A repeated proof is a different condition from
   a fresh proof carrying a spent renewal credential. The latter revokes the grant.
6. On disconnect, loss, restore or key replacement, retire the grant and key.
   Pair again and reconcile before sending pending work. Do not relabel an
   existing bearer credential or transfer an approval to a new key.

## Consequences

- D7 would carry a public key, proof ID, issue time, signing algorithm, signature,
  method, target URI, nonce and, where required, an access-token hash. A key can
  correlate requests. Use it for one pairing only. Exclude credentials, public
  keys, proofs, thumbprints and nonces from logs and reports. Update the D7 row
  and Depot's data-flow register only with explicit approval. Add no discovery,
  third-party destination or verifier fetch.
- DPoP does not cover the query or body. Keep TLS, origin and query checks,
  ownership checks, file digests, preconditions, explicit save and idempotency
  independent. The proof does not give a new grant or increase permissions.
- Compare platform key protection, signing cost per file chunk, clock drift,
  server restarts and replay storage under load. Select the algorithm, proof
  limits, nonce and clock policy, key protection and reviewed implementations
  before adoption. The hybrid TLS exchange does not make a signature quantum-safe.
- Before enabling the profile, version the specification, OpenAPI description,
  schema, error and nonce responses, migration and validators in Spurwerk.
  Require a fresh pairing for any incompatible pre-release.

### Platform comparison for O-94

Documentation review on 21 December 2026. These are candidates for the
[platform matrix](../plan/03-requirements.md), with no measured device results.
A store that returns secret bytes and a provider that signs through a handle
give different protection. Only the latter can keep a private key out of the
application while it signs. Neither prevents an attacker controlling the
authorised process from asking it to sign.

| Build and platform | Candidate and limit | Evidence needed before selection |
|---|---|---|
| Windows 11, x86-64 and arm64 | [CNG signing](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptsignhash) with the [TPM provider](https://learn.microsoft.com/en-us/windows/security/hardware-security/tpm/how-windows-uses-the-tpm) can use a restricted key by handle. [User DPAPI](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) protects stored bytes and the process can decrypt them. | Probe provider, algorithm and export policy on both architectures. Test silent signing, locked sessions, missing TPM, key deletion and user changes. |
| macOS 26, Apple silicon | Apple documents the [Secure Enclave](https://support.apple.com/en-ca/guide/security/sec59b0b31ff/web) and [P-256 signing](https://developer.apple.com/documentation/cryptokit/secureenclave/p256/signing/privatekey). A Keychain entry alone does not demonstrate hardware signing. | Test key reference recovery after restart, application identity after update, locked Keychain and signing without an interactive prompt. Verify packaged and portable builds under the project's signing policy. |
| Linux native packages and desktop AppImage, x86-64 and arm64 | [Secret Service](https://specifications.freedesktop.org/secret-service/latest/description.html) can deliver a secret in a login session. Unlocking may require a prompt. This interface provides no signing handle. | Compare protected software signing with a separately reviewed hardware provider. Exercise locked and absent keyrings and a restart without a graphical session. AppImage has no headless build. |
| Linux Flatpak, both architectures | The [Secret portal v2](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Secret.html) returns an application secret. It could protect separately generated keys. Never use that shared value as the pairing key. | Test portal and backend availability, denial, reinstall and headless restart in the sandbox. Prove isolation between pairings without wider access. |

**Direction for the trials.** Prefer a signing handle where available. To
cover Linux, evaluate a separately approved software key per pairing protected
by the operating system. Copying both the unwrapped key and the credentials
would defeat this protection. Making hardware mandatory before these trials
could exclude supported installations. ADR-0029's confirmed Linux file option
for credentials does not approve keeping a signing key beside them.

In both builds, try signing before requesting a code. When the store is locked,
pause and allow local recovery. With no approved storage, consider a fresh
session-only pairing or refuse pairing. Never fall back silently. After permanent
loss, revoke in Depot and pair again. On a portable move, neither copy the key
nor assume that its reference still works. Check for orphaned keys on removal
against ADR-0015. The headless service alone must sign every scheduled read
and every file chunk without a graphical prompt. Measure latency and throughput
on each target before deciding O-94.

### Acceptance cases for O-94

The [offline decision cases](../spec/depot/0.1.0-draft.2/authorisation-checks.md#sender-binding-decision-cases)
exercise the distinction between proof replay and reuse of a spent credential.
Use synthetic grants in separate roots. Run each case on desktop and headless,
including after a service restart. Use no physical railway equipment.

| Case | Expected result |
|---|---|
| A copied credential without its original key, another pairing's key, a bearer downgrade or a changed device polling key | Refuse before issuing credentials, returning an item or writing stock. |
| Duplicate header, private key material, disallowed algorithm, wrong method, target, key or access-token hash | Refuse without any network key lookup. |
| Stale proof, future issue time, wrong nonce, repeated proof on two workers or full replay store | Reject invalid proofs. At most one concurrent copy succeeds. No bypass during restart. |
| Lost reply after a stock change | Require a fresh proof and return the same authorised receipt. One movement and one audit event. |
| Fresh proof with a spent renewal credential | Revoke only its grant immediately. A second installation continues to work. |
| Missing key, loss of protected storage or restored backup | No silent downgrade. Revoke through Depot and require fresh pairing. |

## Alternatives considered

- **Short-lived bearer credentials with renewal rotation.** Simpler for portable
  installations. The current draft leaves a window for use of a copied credential.
- **Mutual TLS.** Also constrains the sender. Requires client certificate provisioning,
  renewal and removal across desktop, portable and headless installations.
- **A shared client secret.** Every public installation would contain the same material.
  It cannot identify an individual installation.

## Sources

Checked on 21 December 2026. [RFC 9449 §§4–11](https://www.rfc-editor.org/rfc/rfc9449.html#section-4)
defines DPoP. [RFC 7638](https://www.rfc-editor.org/rfc/rfc7638.html) covers key
thumbprints. [RFC 8628 §3](https://www.rfc-editor.org/rfc/rfc8628.html#section-3)
describes the device flow. [RFC 9700 §4.14](https://www.rfc-editor.org/rfc/rfc9700.html#section-4.14)
covers renewal credentials and replay.
