# Device authorisation for Spurwerk Depot

> **Doc type:** Living spec — pre-release draft. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [OpenAPI](openapi.json) · [Shapes](authorisation.json) ·
[Offline checks](authorisation-checks.md)

## Public clients and origin

On 21 December 2026 the owner confirmed the two public clients and fixed paths.
The desktop uses `spurwerk-desktop` and the local service operated through the console
uses `spurwerk-headless`. Both are known to Depot in advance. Do not register individual
copies or embed a shared password. Anyone can claim either name. It identifies the
build, proves no identity and conveys no rights.

Use only the [confirmed origin](README.md#destination-and-access), including the port.
Resolve every path below from its root. Refuse redirects. The browser confirmation is
a Depot page. No browser callback reaches Spurwerk. The following three POST operations
accept UTF-8 `application/x-www-form-urlencoded` bodies. Check the [schema](authorisation.json)
against the decoded fields after rejecting malformed encodings and duplicate names.
Use distinct limits for these small messages. Reject a body over 16 KiB before decoding.
No query parameters, cookies or inventory access header belong on these requests.

| POST path | Form | Success |
|---|---|---|
| `/v0/oauth/device` | `deviceRequest` with public client and selected inventory | `challenge` |
| `/v0/oauth/token` | `tokenRequest` with exactly one of the poll and renewal forms | `issued` with new access and renewal credentials |
| `/v0/oauth/revoke` | `revoke` with the renewal credential and public client | Empty 200 even for an unknown or already revoked credential |

The three operations override the OpenAPI installation security requirement.
The form identifies the pending attempt or existing grant where applicable.
Every inventory operation retains its own installation check. Success uses 200.
Protocol errors use 400 with a `failure` object. Use JSON for response bodies,
`Cache-Control: no-store` and `Pragma: no-cache` for every response. Keep credentials
and codes out of paths, logs, diagnostics, history and the evidence report.
The strings in the checks are deliberately inert markers.

## Seconds in JSON replies

Depot must write `expires_in` and any `interval` as positive JSON numbers
using ASCII digits only. Both clients must enforce this on the original
tokens before numeric conversion. Reject leading zeroes, signs, quotes,
decimal points and exponents, even for an integral value. For example,
accept `600` for the device lifetime and reject `600.0`, `6e2` and `"600"`.
Enforce the existing field ranges separately.

The owner confirmed this profile on 21 December 2026. Compare
[RFC 6749 Appendix A.14](https://www.rfc-editor.org/rfc/rfc6749.html#appendix-A.14)
and [RFC 8628 §3.2](https://www.rfc-editor.org/rfc/rfc8628.html#section-3.2).
The interval spelling is a shared contract choice. The
[JSON Schema integer type](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.1.1)
checks the mathematical value. Run the [byte checks](wire-check/README.md#device-replies)
as well. All three sources were checked on 21 December 2026.

## Approval and polling

1. Bind an attempt to the requested inventory, service and client. Depot assigns the
   pairing its own installation reference. Never send a local installation ID or a
   Collection ID. Show only the user code and the verification address. Require an
   exact match to the trusted origin and `/v0/oauth/verify`, with no user information,
   query or fragment. A schema match alone cannot establish that origin.
2. On the authenticated page the user enters the displayed code and checks the
   installation, inventory, requested read access and expiry. Refuse a missing or
   withdrawn pairing permission. Limit attempts and code lifetime. Consume approval
   at most once. Never show the polling credential in the page or prompt.
3. Post the device grant type, client ID and private device code to the token path.
   Wait the advertised interval between polls, initially five seconds if omitted.
   Keep the interval on `authorization_pending`. Add five seconds on each `slow_down`
   for all following polls. Reduce frequency after a timeout. The reference check
   doubles the interval. Stop on any other protocol error, local cancellation or
   expiry. Discard a late success. Restart only on a fresh user action.
4. Depot issues an initially read-only grant for the approving account and this
   pairing. Confirm every expansion in Depot. Enforce current membership, generation
   and [field permissions](fields.md) on every call, even within the token lifetime.

## Code entry and polling limits

On 21 December 2026 the owner chose ten display symbols. Use two groups of
five uppercase ASCII letters or digits separated by one hyphen. The separator
does not count towards the ten. Never substitute this code for the private
device credential. The [schema](authorisation.json) checks presentation only.

On the authenticated page allow at most five failed entries per account
in any rolling ten minutes. Share that history across sessions, browsers
and challenges. A match does not erase prior failures. After the fifth failure, refuse
further verification until the oldest failure expires. A refusal during that wait
must not extend it or affect existing grants.

For the isolated Depot trial the owner set the initial poll interval to
five seconds. A premature request returns `slow_down`. Add five seconds
to the existing interval from the time of that request, including for
later polls. Keep the original 600-second deadline. A slower client after
a timeout still follows step 3. Keep the client's accepted interval range.
For the [joint I0 scenario](authorisation-checks.md#pending-attempts-across-both-clients)
the owner approved 20 new attempts per rolling minute and 100 outstanding
attempts per server on 21 December 2026. Both clients and all inventories
share these budgets. Only successful starts consume capacity. Keep pending
confirmations, collection and revocation available when admission stops.
On 23 December 2026 the owner made these two limits the starting values for production.
Measure them in M2.

## Refusing new attempts

On 21 December 2026 @greluc chose the following responses for a valid
`POST /v0/oauth/device` that cannot start. Check the rolling minute first.
Return 429 if its start budget is exhausted, otherwise 503 if all pending
slots are occupied. These are HTTP admission refusals. Return an empty
body, the usual cache restrictions and one `Retry-After` delay in positive
whole seconds. Do not allocate a slot, charge a start or issue either code.
Keep the [I0 limits](#code-entry-and-polling-limits) provisional.

In both builds wait at least the indicated interval from receipt. Show the
wait without starting a polling loop. Only a fresh user action after the
wait can request another attempt. The delay reserves no slot. Stop on a
missing, invalid or unrepresentable delay. An existing attempt keeps its
own polling interval and expiry. This rule leaves confirmation, collection,
renewal, inventory access and revocation unchanged.

Run the [admission cases](admission-checks.md). Checked on 21 December 2026
against [RFC 6585 §4](https://www.rfc-editor.org/rfc/rfc6585.html#section-4),
[RFC 9110 §10.2.3](https://www.rfc-editor.org/rfc/rfc9110.html#section-10.2.3)
and [§15.6.4](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.6.4).
The positive delay, empty body and explicit new start are profile rules.

## Rotation and revocation

On 21 December 2026 the owner fixed these limits for the first shared contract.
Each deadline is exclusive. Device codes expire 600 seconds after issue. On each
issue or renewal, use the returned `expires_in` (1 to 300 whole seconds) for
that access credential. An earlier revocation or pairing expiry takes precedence.
Require fresh approval after 30 days (2,592,000 seconds) without use.

Decided on 21 December 2026. Start the inactivity period when the pairing is issued.
Every successful authorised inventory operation restarts the period for that pairing.
This includes manual and scheduled reads, even a successful refresh with no changes.
A running server can therefore stay paired indefinitely. No client activity flag
is needed. Measure from the last successful operation at Depot. Check expiry
before accepting a new operation. Neither failed requests, device polling nor
credential rotation extend the deadline. Access expiry and immediate revocation
remain independent.

Use the current renewal credential only once. Serialise renewal per pairing.
Check binding and current rights, retire the previous credential and issue its
replacement together. Retain the relationship so reuse of a spent credential
revokes the grant, including its latest replacement. A lost rotation reply
requires fresh pairing rather than retrying the spent credential. Neither an
unknown value nor the public client ID alone can revoke a different grant.

Revoke in Depot or send a revocation form before removing local credentials on
disconnect. Deny further access immediately, including with an unexpired credential.
Keep independent pairings intact. If unreachable, stop local use, clear local secrets
and explain that remote revocation is unconfirmed. Follow the [recovery rules](README.md#saving-delivery-and-recovery).
A restored generation requires new approval.

### Device revocation

On 22 December 2026 the owner required both desktop and headless to
prove possession of the original pairing key on every revocation.
Require a fresh proof for the POST to `/v0/oauth/revoke`, including on
each [permitted retry](#proof-retries). Reserve the verified proof in
the shared history before matching the renewal credential. Rotation
keeps the original signer. Neither a copied credential nor a replacement
key suffices. Refuse missing, expired, foreign or repeated evidence and
stop if the history cannot record the proof. Only a matched grant can change.

On 22 December 2026 the owner chose the following responses for this trial.

| Condition | Response and next step |
|---|---|
| Missing, invalid, expired or reused proof | HTTP 400 before looking up the credential. Stop. |
| Explicit, valid nonce challenge for the outstanding request | Retry within the original [proof limits](#proof-retries) with fresh evidence. |
| Fresh valid proof | Empty HTTP 200 regardless of the lookup result. Withdraw only for the matching client, original signer and grant. |

An unknown, retired or foreign credential consumes the verified proof
under its actual signer too. Otherwise a second request could reveal a
match through replay behaviour. If the history cannot reserve the proof,
stop before lookup. Never represent an infrastructure failure as a
successful withdrawal.

After loss of the key, revoke the selected pairing from its owner's
authenticated Depot session. A lost response leaves remote revocation
unconfirmed. Never retry as bearer. Compare the [sender decisions](comparison-checks.md#two-pairings-after-renewal)
and [client challenges](challenge-trial.md) without credentials or network access.

This profile extends [RFC 7009 §2](https://www.rfc-editor.org/rfc/rfc7009.html#section-2)
using the checks in [RFC 9449 §4.3](https://www.rfc-editor.org/rfc/rfc9449.html#section-4.3),
both reviewed on 22 December 2026. ADR-0050 rule 9 confirms the revocation
decision for the next contract version. Keep the bearer fixtures offline.

## Proof retries

On 21 December 2026 the owner chose at most **two automatic retries per
original request** for the [isolated DPoP trial](challenge-trial.md).
Both desktop and headless stop visibly on a third challenge. Keep nonce
state separate for authorisation and inventory access, even at the same
origin. Only a valid challenge for the outstanding request permits a retry.
Require a fresh proof each time, even if the nonce repeats. An intervening
token request cannot reset the original request's counter.

Keep the approved change and operation identifier intact. Each retry of a
saved change also spends one of the [three delivery retries](save-trial.md#retrying-a-saved-change).
Respect the earlier limit, the original deadline, current permission and
generation. Preserve polling delays and the lost rotation reply rule.

The separation follows [RFC 9449 §§8–9](https://www.rfc-editor.org/rfc/rfc9449.html#section-8),
checked on 21 December 2026. ADR-0050 rule 8 confirms the retry limit.
No proof fields enter the bearer schema of this draft.

## Decision boundary and sources

The bearer form reflects the existing draft only. A copy can be used until expiry
or revocation. On 23 December 2026 the owner accepted
[ADR-0050](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md) under
[O-94](../../../open-points.md). It fixes the DPoP profile of both builds and approves its
proof fields in D7. A bearer-only profile cannot satisfy it. The next contract version carries
the profile. Until then this draft serves offline checks only and permits no real connection.

Checked on 21 December 2026 against [RFC 8628 §§3 and 5](https://www.rfc-editor.org/rfc/rfc8628.html#section-3),
[RFC 6749 §§5 and 6](https://www.rfc-editor.org/rfc/rfc6749.html#section-5),
[RFC 7009 §2](https://www.rfc-editor.org/rfc/rfc7009.html#section-2) and
[RFC 9700 §4.14](https://www.rfc-editor.org/rfc/rfc9700.html#section-4.14).
The client names, inventory parameter, paths, limits and immediate per-grant revocation
are specific to this draft.

### Device proof comparison

Checked on 22 December 2026 for O-94. The individual Internet-Draft
[draft-parecki-oauth-dpop-device-flow-01 §§3.1–3.2](https://datatracker.ietf.org/doc/html/draft-parecki-oauth-dpop-device-flow-01#section-3)
of 18 December proposes binding the device code to the key at the initial
request, checking that key at every poll and retaining the binding for
both credentials of a public client. This matches the sequence in
[ADR-0050](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md).
The draft is work in progress. Its device flow does not define the
[revocation extension](#device-revocation).

The draft recommends `invalid_dpop_proof` at initiation and uses `invalid_grant` for
both poll failures. [RFC 9449 §5](https://www.rfc-editor.org/rfc/rfc9449.html#section-5)
uses `invalid_dpop_proof` for a failed proof at the token endpoint.
Corrected 2026-12-23. ADR-0050 rules 3 and 8 require a fresh proof
on the initial request and each poll. At the token endpoint return
`invalid_dpop_proof` for invalid evidence and `invalid_grant` for a valid
proof from another key. Preserve the approval, attempt and grant in both
cases. Both clients stop visibly. Only `use_dpop_nonce` permits an
automatic [proof retry](#proof-retries).
