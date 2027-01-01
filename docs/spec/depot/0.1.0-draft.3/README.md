# Spurwerk Depot inventory exchange 0.1.0-draft.3

> **Doc type:** Living spec — offline pre-release draft. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[OpenAPI](openapi.json) · [Device forms and replies](authorisation.json) ·
[Decoded proof](proof.json) · [Inventory](exchange.json) · [Offline checks](checks.md) ·
[Standard input](stdin-check.md) ·
[Operation comparison](surface.md) · [Proof structure tests](proof-shape.md) · [Proof input tests](proof-input.md) ·
[Receipt checks](raw-receipts.md) ·
[Upload progress](upload-progress.md) · [Upload checks](raw-uploads.md) · [Shared fields](receipt-fields.md) · [Read checks](raw-reads.md) · [Write checks](raw-writes.md)

This version applies [ADR-0050](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md)
to R-COL-11 through R-COL-13 on desktop and headless. It changes credential
binding, proof requirements and failure handling. It is unpublished and
permits no live connection. The `depot.invalid` origin is illustrative.

Example inputs cover a [decoded request for a code](examples/device.json),
a [nonce challenge body](examples/nonce.json), a [new article](examples/create.json)
and a [final document receipt](examples/document.json).
The challenge requires HTTP 400 and a fresh `DPoP-Nonce` header. The
example bodies alone cannot authorise an action.

## Equipment counts

On 24 December 2026 @greluc specified the token spelling for
`technical.axles`, `technical.bogies` and `technical.tractionTyres`.
Require unsigned JSON numbers in ASCII digits on reads and writes.
Use 1 to 255 for axles and 0 to 255 for the other two counts. Reject
signs, fractions, exponents, leading zeroes on multi-digit counts and
quoted digits. Check this before any numeric conversion that could
discard the spelling. The unchanged [schema](exchange.json) checks
the range. [JSON Schema integers](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.1.1)
also include numbers with a zero fractional part. See the additional
[field checks](read-fields.md), [equipment count matrix](read-cases.md#equipment-count-matrix) and
[write fixtures](write-cases.md).
Checked the schema and [JSON grammar](https://www.rfc-editor.org/rfc/rfc8259#section-6)
on 24 December 2026.

## Inherited rules

Use the [draft.2 inventory rules](../0.1.0-draft.2/README.md) for destination
confirmation, direct hybrid TLS, file transfer, local storage, revisions,
permissions, delivery and recovery. The [field matrix](../0.1.0-draft.2/fields.md)
and [device protocol](../0.1.0-draft.2/authorisation.md) specify the same
field grants, client IDs, forms, polling, rotation and expiry. Enforce the
[seconds spelling](../0.1.0-draft.2/authorisation.md#seconds-in-json-replies)
on the original bytes. Use this directory's schemas, version, security
requirements, errors and migration rules in place of their predecessors.

Corrected 2027-01-01. In draft.3, the inherited `max-age=86400` is the
initial upper bound for an unfinished upload. For each creation
announcement (104), pending creation response (201) and offset reply
(204), report the whole seconds left when generating the response.
Round down as in the [joint examples](upload-progress.md#joint-comparison).
A repeat request, query or append leaves the original deadline unchanged.
The indicated deadline can move earlier by less than a second because
this profile avoids promising availability beyond the fixed cutoff.
At 24 hours return `expired` (410) to an authorised caller for the
unfinished resource. HEAD carries no body. This limit never sets the
lifetime of a stored file. Checked against
[draft 16 §5.1.5](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-5.1.5)
and [§5.3](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-5.3)
on 1 January 2027.
The old bearer examples and approval boundary do not apply.
For multi-page reads, check [dispatch and durable progress](page-batch.md)
before returning a continuation or a new watermark.
For interrupted downloads check the [range and version](download-fields.md)
before extending a prefix. Verify the entire representation on completion.

On 23 December 2026 @greluc set the [Spurwerk polling minimum](polling-capacity.md#client-minimum).
Depot starts at five seconds. Desktop and headless wait at least six
seconds before the first and each subsequent poll. Respect longer
server intervals and apply backoff to the effective wait. The code
expires at the original deadline. A busy reply stops polling.

Use only the confirmed origin, with no redirects or proxy. Keep the existing
header, body and file checks, including access checks on every retry.
A proof does not cover the query or body. Retain the approved operation
ID and exact saved change across retries. The proof ID must change.

## Signing and verification

1. Before requesting a code, generate one P-256 software key per user,
   installation, origin and inventory in `store-secrets`. Use ES256 only.
   Apply ADR-0050 rule 4 including the explicit Linux file warning and
   refusal of persistent pairing without protection. The headless service
   signs locally. Its console never handles the key.
2. Send exactly one `DPoP` header with a fresh compact JWS on each request.
   The OpenAPI `proof` scheme describes its header location. Never configure
   a static API key. Both builds sign the device request, every poll, renewal
   and revocation without an inventory access header. Bind each attempt to
   the first verified key. Keep this binding through approval, collection
   and renewal. The only issued `token_type` is `DPoP`.
3. Every inventory operation requires both the proof and one
   `Authorization` header using the DPoP scheme with the access credential.
   Include `ath` only here. Compare it with the unpadded base64url SHA-256
   digest of the ASCII access credential. Verify the granted pairing and
   current rights for the exact target before accessing inventory.
4. Apply [RFC 9449 §§4–7](https://www.rfc-editor.org/rfc/rfc9449.html#section-4.3)
   and the [ES256 representation](https://www.rfc-editor.org/rfc/rfc7518.html#section-3.4).
   Reject multiple proofs, duplicate JSON members, private parameters,
   remote key references and algorithm substitution. Verify the public
   point, signature over the original segments, header type, method, HTTPS
   target without query or fragment, nonce, time and bound key.
   Fetch no key or certificate to validate the proof.
   [proof.json](proof.json) describes the two decoded objects for acceptance.
   The wrapper is local. Never send it in place of a compact proof.
5. The public key, proof ID, issue time, algorithm, signature, method,
   target, nonce and access credential hash fall under D7 only for the
   selected Depot. Exclude credentials, keys, proofs, thumbprints and
   nonces from logs, diagnostics, reports, exports, projects and backups.

## Nonces and reservations

Follow [RFC 9449 §§8–9](https://www.rfc-editor.org/rfc/rfc9449.html#section-8).
Without a current nonce send a fresh signed proof to obtain a challenge.
It cannot authorise an operation. Depot issues an unpredictable nonce
carrying its own time and returns a new `DPoP-Nonce` on each final response.
An interim 104 cannot replace it. Keep the latest value separately for
the authorisation and inventory roles at the confirmed service.

A nonce is usable from issue until just before 60 seconds by Depot's
clock. Allow at most 300 seconds of client clock error in either direction.
This tolerance cannot extend nonce validity. Reject pre-restart nonces
unless the corresponding reservations survived. Generate a fresh `jti`
with at least 96 random bits. Atomically reserve the public key thumbprint
and `jti` across workers until nonce expiry before acting.

| Limit | Behaviour |
|---|---|
| 1,000 live proofs per key, 10,000 overall, including at most 1,000 across all unpaired keys | On exhaustion return 503 with positive whole seconds in `Retry-After`. Do nothing. |
| 1,000 signatures per pairing in any 60 seconds | [Wait before signing again](signing-checks.md). Count retries too. |
| 20 accepted starts per rolling minute, 100 pending attempts per server | Apply the [admission rules](../0.1.0-draft.2/authorisation.md#refusing-new-attempts). A refused start reserves no proof. |

Measure the starting limits in M2. A change requires another version.

## Responses and retries

Check [OAuth replies](reply-checks.md) from [original bytes](raw-replies.md) against the original request before
acting on the status, error or replacement nonce. Check [inventory refusal bodies](raw-inventory.md)
for all 16 problem types, including the 409 restriction on upload append
and empty HEAD errors. For 401 check the [response shape](inventory-controls.md) and [challenge](inventory-replies.md)
before scheduling a retry. [Match each callback](dispatch-cases.md) to
its outstanding send before changing either nonce slot.

| Condition | Result |
|---|---|
| Missing or stale nonce on an otherwise valid proof | OAuth 400 with `use_dpop_nonce`, or inventory 401 with that error in the DPoP challenge. Require the replacement nonce. |
| Invalid or repeated proof | OAuth 400 with `invalid_dpop_proof`, or inventory 401 with that challenge error. Stop visibly. |
| Valid proof with another key at the token endpoint | 400 with `invalid_grant`. Preserve the approval, attempt and grant as for an invalid proof. |
| Spent renewal credential with fresh evidence from the bound key | Revoke just that grant. Return 400 with `invalid_grant`. |
| Revocation | Missing or invalid proof gives 400 before lookup. For a fresh valid proof return an empty 200 even for a missing, retired or foreign credential. Revoke only the matching grant and original signer. |
| Missing or invalid access credential | Inventory 401 with `WWW-Authenticate` using DPoP. Use `invalid_token` for an invalid credential. |

Only an explicit `use_dpop_nonce` challenge for the outstanding request
allows an automatic proof retry. Stop after two retries. Preserve the
earlier delivery limit, deadline, polling delay, scope and generation.
A new nonce alone never triggers a retry. Keep HEAD free of response bodies.
Preserve the inventory problem type and HTTP status together. An unknown
renewal outcome requires reconciliation. Never retry a spent credential.
The device and revocation extensions are contract choices under ADR-0050.

## Purchase data in the local Collection

On desktop and headless, never expose purchase data taken from Depot to
extensions (R-SEC-10, R-COL-13). This applies even when the user saved
the data locally and gave the extension `collection.read`. Filter before
creating any extension snapshot, including document and export inputs.
There is no opt-in. The built-in view keeps its existing permissions.

In the [vehicle record](https://github.com/Spurwerk-HQ/Spurwerk/blob/fdd33ba273435ba39a7d138533eb711b6a27518efce1cc23cf7d06413a692ae0/docs/spec/extension/1.0.0-draft.1/wit/data.wit)
omit an imported `price` as a whole, including its currency. Omit an
imported `bought-on` independently. Neither field may disclose why it is
absent. Never forward the remaining `purchase` details through other
fields, derived totals or cached results.

Keep the origin of each value with any retained copy through saving,
unlinking, revocation, re-pairing, backup and restore. Editing a retained
import must not strip its protection. Only independently local values
are eligible. If the origin is uncertain, omit the value. Do not infer
origin from an active link, a matching amount or a date. See the
[local disclosure checks](checks.md#local-purchase-data). This rule
changes no D7 field, network permission or Depot credential.

## Migration

Require exact version agreement before processing data. Reject old context
values and all bearer credentials. No automatic fallback or conversion.
Discard the old approval, secrets and temporary responses. Pair again on
a version change from draft.2, key loss, disconnection, restore or move.
After key loss revoke in the authenticated Depot UI. Retain deliberate
local work and reconcile it against the current identity and revision
before another confirmed save. Never replay a previous queue automatically.
Check the [new pairing and late replies](recovery-checks.md) on both builds.

Use the [standalone contract check](comparison-suite.md#standalone-contract-check)
for the fixed examples and schemas with just the Spurwerk checkout.
Use the [joint comparison](comparison-suite.md) to check both reviewed
source revisions together. Use distinct synthetic roots and reset the
fixtures for every trial.
No product has consumed a release. Record both commits and the exact
inputs under the [version-pair procedure](../0.1.0-draft.2/checks.md#compatibility-and-migration)
for this version separately. The earlier hashes and results cannot qualify
this version. Require independent validators, real platform and recovery
tests and the release review before publishing or connecting.

The linked RFCs, [OpenAPI 3.2.1](https://spec.openapis.org/oas/v3.2.1.html)
and the [schema index](https://spec.openapis.org/oas/) were checked on
23 December 2026.
