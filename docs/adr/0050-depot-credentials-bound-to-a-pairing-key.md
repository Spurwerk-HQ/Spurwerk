# ADR-0050 — Bind Depot credentials to a key per pairing with DPoP

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-23 by @greluc
- **Date:** 2026-12-21, decided 2026-12-23
- **Deciders:** @greluc
- **Related:** O-94 · O-74 · O-87 · R-COL-11 to R-COL-13 · R-SEC-1 to R-SEC-4 · ADR-0015 ·
  ADR-0029 · ADR-0046 · [04](../plan/04-architecture.md) §2, §3.5, §9.3 D7 ·
  [draft profile](../spec/depot/0.1.0-draft.2/authorisation.md) ·
  [Sender binding for Depot credentials and ADR-0050 (O-94)](https://github.com/Spurwerk-HQ/Spurwerk/issues/217)

## Context

The public client ID identifies a build. It cannot prove which installation makes a request. With
bearer credentials, someone with a copied access credential can use it until expiry or revocation.
Rotation detects a spent renewal credential when it is presented again, but cannot prove who made
the first request. A copy of a credential alone must therefore be insufficient. On 2026-12-21
@greluc chose DPoP (RFC 9449) as the target for both builds.

Read at source on 2026-12-23:

- **Algorithms.** The IANA registry of JOSE algorithms recommends ES256, lists Ed25519 as optional
  and deprecates the name EdDSA. RFC 9964 (May 2026) registers ML-DSA. `aws-lc-rs` 1.20.0, approved
  in ADR-0046, generates, stores and signs with all three outside its `unstable` feature. A proof
  weighs about 0.6 kB with ES256 and, by our estimate, about 5.9 kB with ML-DSA-44, close to the
  8 kB at which nginx refuses a header field by default.
- **Hardware keys.** On Windows the crates that create a persisted TPM key through a safe interface
  are young (`hardware-enclave` 0.2.10, its repository created in April 2026). On macOS a Secure Enclave key in
  the Keychain needs entitlements that a build without Apple signing does not have (O-11); whether
  CryptoKit's own route works in such a build is not confirmed. On Linux the TPM needs membership in
  the group `tss`, and in the Flatpak the broad `--device=all`.
- **Time and replay.** RFC 9449 §11.1 asks for acceptance "on the order of seconds or minutes" and
  names no number. It allows the server's own time inside a nonce to replace the client's clock.
- **Device flow.** RFC 9449 does not cover the device authorisation grant.
  `draft-parecki-oauth-dpop-device-flow-01` (2026-12-18), an individual Internet-Draft, binds the
  device code to the key as rule 3 does.

## Decision

1. **DPoP only.** Both builds bind every Depot credential to a signing key with DPoP. Depot issues
   no bearer credential, and neither side falls back to one.
2. **One key per pairing.** Before it asks for a code, Spurwerk generates a P-256 key with
   `aws-lc-rs` for this user, installation, origin and inventory, and signs with ES256. The
   algorithm is fixed by the contract version and never negotiated; another one needs a new
   contract version and fresh pairing.
3. **Proof on every request.** Each request to Depot carries one fresh proof: the device request,
   every poll, renewal, revocation and every inventory request. Depot ties the attempt to the key of
   the device request and accepts only that key when polling, and binds the access and renewal
   credentials to it. The device request and revocation are extensions of our own contract.
4. **Key protection.** The key is a software key in `store-secrets`, protected with the credentials
   under ADR-0029 rule 6. On Linux without a keyring it goes into the same file that only the user
   can read, after the user confirms it; the confirmation says that whoever copies this file can
   use the pairing. Where rule 6 refuses persistent pairing, no key is stored. `store-secrets` signs
   for the adapter and never hands the key out, so a hardware key can take its place later. The
   headless service holds the key; its console never receives it. The key never enters a Project,
   the Collection, an export, a backup or a log.
5. **What Depot checks.** Depot verifies a proof under RFC 9449 §4.3 before it acts: exactly one
   proof, type, algorithm, a public key only, signature, method, target without query, nonce, the
   hash of the access credential on inventory requests, and the bound key. It fetches no key or
   certificate.
6. **Time by Depot's clock.** Depot always requires a nonce that it issued. The nonce is
   unpredictable, carries Depot's time and is valid for 60 seconds. The client's issue time may
   differ from Depot's clock by at most 5 minutes. Authorisation and inventory use separate nonces.
   Depot supplies a new one with its responses, and the client uses the latest.
7. **No proof twice.** The proof ID carries at least 96 random bits. Depot reserves the pair of key
   thumbprint and proof ID atomically across its workers until the nonce expires, for at most 1,000
   proofs per key and 10,000 in total. Keys without a pairing share at most 1,000 of these, so
   strangers cannot crowd out existing pairings. When its part is full, Depot answers 503 with
   `Retry-After` and carries nothing out. After a restart Depot refuses every earlier nonce unless
   it kept the proof IDs. A client signs at most 1,000 proofs in any 60 seconds and waits otherwise.
8. **Errors and retries.** An invalid proof gets `invalid_dpop_proof`. At the token endpoint a valid
   proof from another key gets `invalid_grant`. Both leave the approval, the attempt and the grant
   unchanged, and the client stops visibly. Only a nonce challenge (`use_dpop_nonce`) allows an
   automatic retry, at most twice per original request. A valid proof from the bound key with a
   spent renewal credential revokes the grant.
9. **Revocation.** Revocation needs a fresh proof from the original key: 400 for a missing, invalid
   or repeated proof, before the credential is looked up; an empty 200 for a valid proof, whatever
   the lookup finds. After loss of the key the user revokes the pairing in Depot.
10. **Admission.** Depot starts at most 20 pairing attempts in a rolling minute and holds at most
    100 open ones per server; beyond that it answers 429 or 503 as the contract says. A refused
    attempt reserves no proof.
11. **End of a key.** Disconnecting, key loss, a restore or a move to another computer ends the
    pairing. The user pairs again, and pending work is reconciled before it is sent. An existing
    bearer credential or approval is never moved to a key.

The limits of rules 6, 7 and 10 are starting values, as in ADR-0029 rule 12: M2 measures them, and a
change is a new contract version.

## Consequences

- **What it protects.** A credential that leaks from a log, a reverse proxy or Depot's side is
  useless without the key. Whoever can read the user's secret store or act as the user gets key and
  credential together; a software key does not prevent that, least of all in the Linux file. DPoP
  also does not cover the query or body, so TLS, permission checks, file digests, preconditions,
  explicit save and idempotency stay as they are.
- **D7 grows**, approved by @greluc on 2026-12-23: public key, proof ID, issue time, algorithm,
  signature, method, target address, nonce and the hash of the access credential, only to the
  confirmed Depot service. The key links the requests of one pairing, which the credential does
  already; a key per pairing keeps pairings apart. Proofs, keys, thumbprints and nonces stay out of
  logs and reports.
- After a pause longer than a minute, as between the scheduled reads, the first request usually
  costs a second round trip for a new nonce.
- The proof limit caps one pairing at about 16 requests a second on average, so about 16 MiB/s when
  files travel in pieces of 1 MiB.
- ES256 is not quantum-safe. A recorded proof is worthless after a minute, so this matters only once
  such a computer can forge signatures in use; rule 2 then allows a new algorithm.
- Contract 0.1.0-draft.2 still describes the bearer form for offline checks. The profile enters the
  specification, OpenAPI description, schemas, errors, validators and migration as a new contract
  version, which Spurwerk and Depot both verify before the first real connection.
- M2 checks what was not tried here (05, M2). A failed check returns to @greluc.

### Checks in M2

Run on the desktop and in the headless build, with synthetic grants in separate data roots and no
railway hardware. The macOS part waits for a Mac as in O-74.

| Area | Check |
|---|---|
| Key store on each platform and package | Sign before requesting a code, after a restart and after an update. Locked, absent and denied store, another operating-system user, reinstall. No key left behind after disconnecting and uninstalling (ADR-0015). Pairings in the Flatpak stay apart. |
| Headless service | Scheduled reads and every file piece are signed without a graphical prompt. |
| Copied credential without its key, key of another pairing, bearer request, changed key while polling | Refused before a credential is issued, an item returned or stock written. |
| Second proof header, private key material, other algorithm, wrong method, target, nonce, key or credential hash | Refused without fetching anything. |
| Expired nonce, issue time off by more than 5 minutes, one proof sent to two workers, restart, full store | At most one copy succeeds; nothing is carried out without a reservation; a flood from unpaired keys leaves existing pairings working. |
| Lost reply after a stock change | A fresh proof returns the same receipt: one movement, one audit event. |
| Spent renewal credential | With a fresh proof of the bound key it revokes only its grant; with another key it changes nothing. |
| Load | Signing time per file piece, round trips for nonces and the size of the proof store against the starting values. |

The [offline decision cases](../spec/depot/0.1.0-draft.2/authorisation-checks.md#sender-binding-decision-cases)
exercise the difference between a repeated proof and a spent credential.

## Alternatives considered

- **Short-lived bearer credentials with renewal rotation.** Simpler, but a copied credential works
  until it expires or is revoked.
- **Hardware keys before 1.0, with software as the fallback.** Would protect the key from being
  copied, but adds young or native third-party code and many test cases, and could not be tried on
  macOS. Reviewed again after 1.0.
- **Refusing to pair on Linux without a keyring.** Stricter, but the headless service of R-COL-13
  often runs without one.
- **ML-DSA-44.** Quantum-safe, but ten times the header size and out of reach of today's common
  hardware keys, for proofs that expire within a minute.
- **Ed25519.** Slightly smaller than ES256, no quantum safety either, and no TPM support confirmed.
- **The client's clock with ±30 seconds instead of a nonce.** Saves round trips, but locks out a
  client with a wrong clock and allows proofs made in advance.
- **`invalid_grant` for every failure while polling**, as the Internet-Draft asks. It hides the
  cause, and the draft can still change; RFC 9449 §5 names `invalid_dpop_proof`.
- **Mutual TLS.** Needs client certificates to be issued, renewed and removed for every installation.
- **A shared client secret.** Every public installation would contain the same secret.

## Sources

Checked on 2026-12-23: [RFC 9449](https://www.rfc-editor.org/rfc/rfc9449.html) §§4 to 9 and 11 ·
[RFC 9964](https://www.rfc-editor.org/rfc/rfc9964.html) ·
[draft-parecki-oauth-dpop-device-flow-01](https://www.ietf.org/archive/id/draft-parecki-oauth-dpop-device-flow-01.txt) §3 ·
[IANA JOSE registry](https://www.iana.org/assignments/jose/) ·
[`aws-lc-rs` 1.20.0](https://github.com/aws/aws-lc-rs/tree/v1.20.0) ·
[`hardware-enclave`](https://github.com/godaddy/hardware-enclave) ·
[Apple TN3137](https://developer.apple.com/documentation/technotes/tn3137-on-mac-keychains) ·
[tpm2-tss udev rules](https://github.com/tpm2-software/tpm2-tss/blob/master/dist/tpm-udev.rules) ·
[Flatpak sandbox permissions](https://github.com/flatpak/flatpak-docs/blob/master/docs/sandbox-permissions.rst) ·
[nginx header buffers](https://nginx.org/en/docs/http/ngx_http_core_module.html).
Checked on 2026-12-21: [RFC 7638](https://www.rfc-editor.org/rfc/rfc7638.html) on key thumbprints,
[RFC 8628 §3](https://www.rfc-editor.org/rfc/rfc8628.html#section-3) on the device flow and
[RFC 9700 §4.14](https://www.rfc-editor.org/rfc/rfc9700.html#section-4.14) on renewal credentials.
