# Spurwerk Depot inventory exchange 0.1.0-draft.2

> **Doc type:** Living spec — pre-release draft, decided under O-87 (ADR-0029). Last reviewed:
> 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Authorisation](authorisation.md) · [OpenAPI](openapi.json) · [Exchange schema](exchange.json) · [Field matrix](fields.md) ·
[Checks and migration](checks.md) · [Licences](../../README.md)

This draft carries the design @greluc decided under [O-87](../../../open-points.md) on
2026-12-20 and that [ADR-0029](../../../adr/0029-spurwerk-depot-inventory-interface.md) and
[ADR-0041](../../../adr/0041-photos-and-documents-of-the-collection.md) record. D7 is approved,
O-14 and O-54 are decided (ADR-0046), and ADR-0029 was accepted on 2026-12-21. It replaces
0.1.0-draft.1. The deadline in O-86 still applies to both builds.

## Destination and access

1. Off by default. Start no task, discovery or listener. A user selects and confirms one
   HTTPS origin, its instance identity and inventory. Restrict every request to that
   origin. Reject redirects, cross-origin links, identity changes and unapproved trust
   sources. Keep discovery, downloads and certificate lookups outside this flow.
2. Follow [ADR-0046](../../../adr/0046-tls-with-aws-lc-rs-and-the-platform-verifier.md). Connect directly to the
   confirmed origin, never through a proxy. Require TLS 1.3, `X25519MLKEM768`, a trusted
   chain, validity and name verification. Trust the operating system's store, or a
   certificate pinned after the user compared its SHA-256 fingerprint with the one Depot
   shows. A browser's compatibility mode cannot authorise an adapter fallback.
3. Pair both builds through device authorisation (RFC 8628) without client registration.
   Show the short-lived `user_code` and verification address. Keep the `device_code`
   private to the client for polling. Confirm the matching
   installation and inventory in Depot. Honour the polling interval, cancellation and
   expiry. Open no local listener, use no redirect into the app and never expose a web
   administration port. The headless build pairs in `spurwerk-headless console`, a local
   client of the running `spurwerk-headless serve` (ADR-0029 rule 13).
4. Bind an initially read-only grant to the selected instance, inventory, user and
   installation. Check the intersection with current local roles and field permissions
   on every request and retry. A shared computer or operator console cannot lend rights.
   Grant creation, modification and stock actions independently. Confirm any expansion.
5. Present a short-lived access credential only in the authorisation header. Rotate
   renewal credentials on every use. Revoke the grant on reuse. Store credentials in the
   per-user `store-secrets` area inside the data root, apart from settings, the
   Collection, logs, backups and exports, protected by the operating system: DPAPI, the
   Keychain, the Secret Service or the Flatpak's secret portal. On Linux without a keyring
   the user may confirm a file only the user can read (mode 0600). Otherwise, as on a FAT
   or exFAT volume, refuse persistent pairing. Use the [public clients, fixed endpoints and agreed lifetimes](authorisation.md).
   Both builds bind their credentials with DPoP under
   [ADR-0050](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md). The next contract
   version carries that profile, before any real connection.

Corrected 2026-12-21. O-14 and O-54 are decided. D7 never uses a proxy. D9 covers
only operating-system verification during an enabled connection. Expect no D9
fetch under a pin or on Linux. For a pin check the compared certificate locally,
including validity and host name, without falling back to system trust.
Reject a replacement until the user compares it again.

Corrected 2026-12-21. The prompt in step 3 confused the two codes. See
[RFC 8628 §§3.3–3.4](https://www.rfc-editor.org/rfc/rfc8628.html#section-3.3)
and the [prompt check](record-checks.md). No wire field has changed.

Corrected 2026-12-17 following review against ADR-0015 and R-NF-13 to R-NF-17.
Keep credentials under the data root and preserve registration-free portable operation.

Both builds offer search, preview, confirm link, create, edit, manual save with approval of
the list of changes, inspect pending changes, resolve a conflict and disconnect. The console
shows the same fields, source, destination, last successful refresh and unavailable or stale
states as the desktop. While enabled, the adapter fetches changes at start, every 5 minutes,
before each send and on request. Purchase, warranty and receipt data are read only, each
under a grant of its own; photos and documents travel both ways ([file transfer](#file-transfer)).
No extension, hardware backend, Project command or runtime can submit an inventory write.
Keep all synchronisation outside the model, UI and emergency-stop paths.

## Requests and responses

The [operations](openapi.json) are relative to the confirmed origin. The example host is
reserved for documentation. One inventory uses one ID namespace across record kinds.
The initial snapshot specifies the instance and generation for all subsequent mutations.
Compare the inventory and record in the path with every body and access grant.
Validate the exact version, kind, ID and current generation before applying any field.

| Action | Contract | Additional checks |
|---|---|---|
| Search or browse | `GET records` returns `page` | First request may supply `search`. Subsequent requests carry only the opaque `cursor`. Keep queries out of logs. |
| Preview | `GET records/{record}` returns `record` | Return the permitted fields only. An absent, forbidden or archived record never implies erasure. |
| Create | `POST records` accepts `create` | Require a name. Only a new lot accepts an initial positive quantity. Allocate one permanent ID. |
| Edit | `PATCH records/{record}` accepts `edit` | Change named fields only. Check the whole resulting record atomically. |
| Stock | `POST records/{record}` accepts `stock` | Check source, destination, available balance and operation-specific permission. Splitting returns the new ID as `created`. Archive preserves history. |
| Reconcile | `GET operations/{operation}` returns `receipt` | Check current access to the original outcome. An unknown outcome requires reconciliation. |
| Refresh | `GET changes` returns `page` | Require an authorised cursor. Include archival markers. Apply [operation visibility](fields.md#operation-visibility) per item and movement. |
| Upload | `POST files/{category}`, then the upload resource, ends in `upload` | See [file transfer](#file-transfer). |
| Download | `GET files/{category}/{file}` returns the file | See [file transfer](#file-transfer). |

A record or receipt carries a strong quoted `ETag` for its revision. Edits and stock
operations require `If-Match` on that record with the same quoted token as the base
revision. Reject a weak, missing or wildcard precondition. Require `Idempotency-Key`
equal to `operation` on each mutation. Use opaque IDs of 1–64 ASCII letters, digits,
underscores or hyphens. Keep the same request bytes and key for a retry.
Check [request and body agreement](checks.md#record-retry-comparison) before journal lookup.
Check [receipt targets](checks.md#receipt-target-comparison) before reviewing an outcome.

The limits are starting values: 1 MiB per JSON body, depth 16, 100 records per page,
120 characters per search term, a 15 second deadline per JSON request, and one active
JSON request and one file transfer per inventory. Stop accepting new shared changes
after 100 pending operations and keep local edits available. M2 measures the limits
against the real service; a change is a new contract version. Enforce schema limits
before allocation. Reject duplicate names, invalid Unicode, non-finite numbers and
oversized input. Require UTF-8 I-JSON. Never auto-follow a reference in a response. Use
`Cache-Control: no-store` throughout. Corrected 2026-12-22. The description omitted this
field on inventory and file responses, including shared errors. Require it also on
bodyless responses and interim upload messages. Rechecked
[RFC 9111 §5.2.2.5](https://www.rfc-editor.org/rfc/rfc9111.html#section-5.2.2.5)
and [OpenAPI 3.2.1 response headers](https://spec.openapis.org/oas/v3.2.1.html#response-object)
on that date. Test [the response policy](wire-check/README.md#response-headers) separately
from the body. Corrected 2026-12-22. Check [complete HTTP field values](checks.md#complete-http-field-values)
and the [request parameter sets](wire-check/README.md#request-parameters-and-file-responses).
The former end assertion accepted a final line feed in the offline validator.

For inventory and file operations report errors as `application/problem+json`
when the method permits response content. A `HEAD` response has no content,
including on failure. Use the status and headers alone.
The [authorisation profile](authorisation.md#refusing-new-attempts) defines its own
errors and empty admission refusals. Map `urn:spurwerk:depot:` suffixes to
`invalid` or `digest` (400), `authentication` (401), `denied` (403), `unavailable` (404,
including concealed records), `conflict`, `key-reuse` or `offset` (409), `expired` (410
for cursors and expired uploads), `stale` (412), `limit` (413), `unsupported` (415),
`range` (416), `precondition` (428), `throttled` (429) and `busy` (503). Keep details free
of field values and hidden identities. Only return 412 with the authorised current `ETag`
after rechecking read access. Otherwise conceal the record. Retrieve the current permitted
fields before merging. Only retry temporary faults within the safe window and respect
`Retry-After`. Bound retries to three, then require review. Never continue on revoked
rights.

Corrected 2026-12-22. The three explicitly named problem responses
accepted any problem body in the OpenAPI description. Restrict an
append offset mismatch (409) to `offset`, a stale edit or stock request
(412) to `stale` and an unsatisfiable download range (416) to `range`.
The [problem checks](checks.md#problem-responses) exercise the type
and its status together. For a default response also compare the body
status with the actual HTTP status before acting on the problem.

## File transfer

Photos and documents follow ADR-0041. The category `photo` takes `image/jpeg`, `image/png`,
`image/webp` and `image/heic` up to 20 MiB; `document` takes `application/pdf` and the DOCX,
XLSX, ODT and ODS media types of [`exchange.json`](exchange.json) up to 50 MiB. Spurwerk
removes a photo's metadata except orientation and colour profile before it sends the photo
and when it receives one. Both sides check the type by content, never by name or declared
type, and refuse a document with macros or scripts as `unsupported` (415). Receipts and
warranty files are only downloaded, under their own grants.

Uploads follow
[`draft-ietf-httpbis-resumable-upload-16`](https://datatracker.ietf.org/doc/html/draft-ietf-httpbis-resumable-upload-16)
as written; a later revision or RFC is adopted only with a new contract version.

Corrected 2026-12-22. The description omitted the draft identification and
append progress response. Rechecked [draft 16 Appendix B](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#appendix-B)
and [§12](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-12).
Both clients send `Upload-Draft-Interop-Version: 11` on creation, offset retrieval,
append and cancellation. The draft revision and the interop value are distinct.
Send a `104` only for a matching request and include the same version on that
response. Both clients ignore a `104` with a missing or different version.
No interim message confirms a stored file.

1. `POST files/{category}` creates the upload (draft §6). It carries the file's media type
   as `Content-Type`, `Upload-Length`, `Upload-Complete`, `Idempotency-Key` and
   `Repr-Digest` with the SHA-256 of the whole file (RFC 9530 §3).
   Corrected 2026-12-22. The [JSON receipt check](checks.md#offline-validator)
   accepted a trailing line feed. Require exactly 64 lower-case hexadecimal
   characters in the upload result's `sha256` field. The draft makes
   `Upload-Length` optional; this contract requires it. Depot may send
   `104 (Upload Resumption Supported)` and answers `201` with the upload resource in
   `Location` and `Upload-Limit` set to `max-size` 20971520 for a photo or 52428800 for a
   document, `max-append-size=1048576` and `max-age=86400`. A retry with the same key and
   bytes gets the same upload resource. A creation announcement may also carry
   `Upload-Offset`. Keep the same upload address across progress reports. The
   final response for a completed file identifies the stored file instead.
2. Accept only an upload resource on the confirmed origin and of the same inventory. Do
   not follow a redirect on it.
3. `PATCH` on the upload resource appends a piece of at most 1 MiB as
   `application/partial-upload` with `Upload-Offset` and `Upload-Complete` (draft §8).
   An authorised request with a mismatched offset gets `offset` (409) with
   the current `Upload-Offset` and `Upload-Complete: ?0`, even on a final piece.
   Do not disclose progress before checking access. During an append an optional
   `104` reports the current `Upload-Offset` and must omit `Location` (draft §8.2).
4. After an interruption wait for any active write to end. Query the upload resource
   using `HEAD` (draft §7). Resume only from a valid `Upload-Offset` in a successful
   response and only if the matching bytes are available. `DELETE` cancels the
   upload (draft §9).
5. With the last piece Depot checks size, type and SHA-256, stores the file and answers
   `201` with `Upload-Complete: ?1`, the file in `Location` and an `upload` document. A
   wrong SHA-256 gives `digest` (400) and stores nothing. An upload not completed within
   24 hours expires (`expired`, 410) and starts again from the beginning.

`GET files/{category}/{file}` returns the file with a strong `ETag`, `Repr-Digest` and
`Accept-Ranges: bytes`. Resume a download with one `bytes` range in `Range` and the
`ETag` in `If-Range` (RFC 9110 §13.1.5, §14.2). A `206` carries `Content-Range`, and its
`Repr-Digest` still covers the whole file. A file that changed in between comes back
whole with `200`. An unsatisfiable range gives `range` (416). Check the SHA-256 over the
complete file before storing it.

Corrected 2026-12-22. The draft described a problem body on failed offset
queries and omitted the incomplete flag on an offset mismatch. See the
[recovery checks](upload-comparison.md), [RFC 9110 §9.3.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.2)
and [upload draft 16 §§7–8](https://datatracker.ietf.org/doc/html/draft-ietf-httpbis-resumable-upload-16#section-7),
rechecked on that date.

## Saving, delivery and recovery

- Confirm matches. Store only a local mapping from the Collection entry to the selected
  instance, inventory, kind and record ID. Scope each saved link, cursor, base and pending
  operation to the local user, installation and grant. Never transfer pending work between
  grants. A link sends neither the local installation ID nor a Collection ID and owns or
  moves nothing. An article on a track plan gives no evidence of available stock.
- Show exactly what will leave the computer. Editing a marked value cancels its approval.
  At an explicit save list the changes to send; the user approves the list, and the
  approved changes are then delivered without a further step. Persist the approved
  changes, base revision, operation ID and destination with the versioned Collection. A
  successful explicit Collection save, including one performed during a manual Project
  save, permits delivery. Failed saves, autosaves and Project-only saves never qualify.
  Show local durability separately from remote acknowledgement.
- Depot checks the caller before looking up an operation. Scope outcomes to instance,
  generation, inventory, account, installation, grant and operation ID. Compare method,
  target, preconditions and body. A matching replay returns the original authorised
  receipt before checking the changed base. Refuse changed requests. Commit outcome,
  record change, audit and feed entry together. Replay automatically for 24 hours and
  retain durable operation identity thereafter. Query the outcome under current
  authority with the original `generation`. On generation change never replay an old
  operation. Compare the receipt with the fresh snapshot and require a new explicit
  decision even if the outcome is lost.
  Never generate a fresh key just because an acknowledgement was lost.
- Bind snapshot and change cursors to the same authority, filter, generation and snapshot.
  Finish all snapshot pages before reading from the fixed `changesAfter` watermark.
  Follow `next` while present. After the final change page save its `changesAfter`
  cursor. On expiry restart with a fresh authorised snapshot. Validate incoming edits as
  undoable commands and advance only with a durable save or a durably recorded conflict.
  Acknowledge one's own committed operation without echoing it. Undoing a sent change
  needs a new reviewed operation.
- Merge independent fields only if all constraints still hold. Show base, local and remote
  values for competing changes, moves, links, financial changes, warranty dates or terms
  and archive versus edit.
  Preserve the last confirmed state while offline. Never replay a movement against
  changed stock. Financial review can change the local import only.
- On logout, unlink, disconnection or detected revocation stop affected sends and clear
  temporary previews. Unlink preserves both records. Remove grant credentials at logout,
  disconnection or revocation. Keep imported sensitive values only after deliberate
  adoption and explicit save. Warn before import and disconnection. Offer local removal
  on disconnect. An offline copy or
  existing backup cannot be recalled. After restore change generation, pair again and
  reconcile a fresh snapshot before reconsidering any pending operation.

## Sources

Reviewed on 17 December 2026: [OpenAPI 3.2.1](https://spec.openapis.org/oas/v3.2.1.html),
[JSON Schema 2020-12](https://json-schema.org/draft/2020-12),
[I-JSON](https://www.rfc-editor.org/rfc/rfc7493.html),
[HTTP preconditions](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.1) and
[problem details](https://www.rfc-editor.org/rfc/rfc9457.html). The replay window and
idempotency header are application rules. For authorisation review
[native applications](https://www.rfc-editor.org/rfc/rfc8252.html),
[device flow](https://www.rfc-editor.org/rfc/rfc8628.html) and
[OAuth security practice](https://www.rfc-editor.org/rfc/rfc9700.html).

Reviewed on 20 December 2026:
[`draft-ietf-httpbis-resumable-upload-16`](https://datatracker.ietf.org/doc/html/draft-ietf-httpbis-resumable-upload-16)
(23 November 2026, an Internet-Draft, not an RFC),
[digest fields](https://www.rfc-editor.org/rfc/rfc9530.html),
[range requests](https://www.rfc-editor.org/rfc/rfc9110.html#section-14) and the
[IANA media types](https://www.iana.org/assignments/media-types/media-types.xhtml) of
ADR-0041.
