# Spurwerk Depot inventory exchange 0.1.0-draft.1

> **Doc type:** Living spec — proposed for O-87. Last reviewed: 2026-12-17.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[OpenAPI](openapi.json) · [Exchange schema](exchange.json) · [Field matrix](fields.md) ·
[Checks and migration](checks.md) · [Licences](../../README.md)

This proposal supplies review material for [O-87](../../../open-points.md) and
[ADR-0029](../../../adr/0029-spurwerk-depot-inventory-interface.md). D7 remains disabled.
The proposed limits, paths and trust policy require the owner's decision. No product
may use this draft to connect. The deadline in O-86 still applies to both builds.

## Destination and access

1. Off by default. Start no task, discovery or listener. A user selects and confirms one
   HTTPS origin, its instance identity and inventory. Restrict every request to that
   origin. Reject redirects, cross-origin links, identity changes and unapproved trust
   sources. Keep discovery, downloads and certificate lookups outside this flow.
2. Before implementation resolve O-87. Before the first TLS connection resolve O-14 and
   O-54. Require TLS 1.3, X25519MLKEM768, trusted chain, validity and name verification.
   A proxy must enforce the same strict policy on both legs with a separate strict
   endpoint. A browser's compatibility mode cannot authorise an adapter fallback.
3. Propose a native desktop authorisation code flow in the system browser with PKCE S256
   and a verified application link where supported. Verify state, issuer, redirect and
   transaction before accepting a code. Use device authorisation without registration
   on portable installations and desktops without a verified link. Never open a local
   listener. The running headless process offers
   a protected, local, per-user console. Show a short-lived device code and verification
   address. Confirm the matching installation and inventory in Depot. Honour polling
   limits, cancellation and expiry. Never expose a web administration port.
4. Bind an initially read-only grant to the selected instance, inventory, user and
   installation. Check the intersection with current local roles and field permissions
   on every request and retry. A shared computer or operator console cannot lend rights.
   Grant creation, modification and stock actions independently. Confirm any expansion.
5. Present a short-lived access credential only in the authorisation header. Rotate
   renewal credentials on every use. Revoke the grant on reuse. Store credentials in a
   per-user protected `store-secrets` area inside the data root, apart from settings,
   the Collection, logs, backups and exports.
   Without secure storage refuse persistent pairing. Final registration, endpoints,
   sender binding and expiry policy remain review items before any implementation.

Corrected 2026-12-17 following review against ADR-0015 and R-NF-13 to R-NF-17.
Keep credentials under the data root and preserve registration-free portable operation.

Both builds offer search, preview, confirm link, create, edit, manual save, inspect pending
changes, resolve a conflict and disconnect. The console shows the same fields, source,
destination, last successful refresh and unavailable or stale states as the desktop.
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
| Refresh | `GET changes` returns `page` | Require an authorised cursor. Include archival markers and the originating operation ID where visible. |

A record or receipt carries a strong quoted `ETag` for its revision. Edits and stock
operations require `If-Match` on that record with the same quoted token as the base
revision. Reject a weak, missing or wildcard precondition. Require `Idempotency-Key`
equal to `operation` on each mutation. Use opaque IDs of 1–64 ASCII letters, digits,
underscores or hyphens. Keep the same request bytes and key for a retry.

Proposed limits are 1 MiB per JSON body, depth 16, 100 records per page, 120 characters
per search term, a 15 second request deadline and one active request per inventory.
Stop accepting new shared changes after 100 pending operations and keep local edits
available. Enforce schema limits before allocation. Reject duplicate names, invalid
Unicode, non-finite numbers and oversized input. Require UTF-8 I-JSON. Never auto-follow
a reference in a response. Use `Cache-Control: no-store` throughout.

Report errors as `application/problem+json`. Map `urn:spurwerk:depot:` suffixes to
`invalid` (400), `authentication` (401), `denied` (403), `unavailable` (404, including
concealed records), `conflict` or `key-reuse` (409), `expired` (410 for cursors), `stale`
(412), `limit` (413), `precondition` (428), `throttled` (429) and `busy` (503). Keep
details free of field values and hidden identities. Only return 412 with the authorised current `ETag` after rechecking read access.
Otherwise conceal the record. Retrieve the current permitted fields before merging. Only retry temporary faults within the safe window and respect `Retry-After`.
Bound retries to three, then require review. Never continue on revoked rights.

## Saving, delivery and recovery

- Confirm matches. Store only a local mapping from the Collection entry to the selected
  instance, inventory, kind and record ID. Scope each saved link, cursor, base and pending
  operation to the local user, installation and grant. Never transfer pending work between
  grants. A link sends neither the local installation ID nor a Collection ID and owns or
  moves nothing. An article on a track plan gives no evidence of available stock.
- Show exactly what will leave the computer. Editing a marked value cancels its approval.
  Persist the approved changes, base revision, operation ID and destination with the
  versioned Collection. A successful explicit Collection save, including one performed
  during a manual Project save, permits delivery. Failed saves, autosaves and Project-only
  saves never qualify. Show local durability separately from remote acknowledgement.
- Depot checks the caller before looking up an operation. Scope outcomes to instance,
  generation, inventory, actor and operation ID. Compare method, target, preconditions
  and body. A matching replay returns the original authorised receipt before checking
  the changed base. Refuse changed requests. Commit outcome, record change, audit and
  feed entry together. Propose 24 hours for automatic replay and retain durable operation
  identity thereafter. Query the outcome with the original `generation` under current
  authority. On generation change never replay an old operation. Compare the receipt
  with the fresh snapshot and require a new explicit decision even if the outcome is lost. Never generate a fresh key just because an acknowledgement was lost.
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

## Sources reviewed on 17 December 2026

Use [OpenAPI 3.2.1](https://spec.openapis.org/oas/v3.2.1.html),
[JSON Schema 2020-12](https://json-schema.org/draft/2020-12),
[I-JSON](https://www.rfc-editor.org/rfc/rfc7493.html),
[HTTP preconditions](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.1) and
[problem details](https://www.rfc-editor.org/rfc/rfc9457.html). The replay window and
idempotency header are proposed application rules. For authorisation review
[native applications](https://www.rfc-editor.org/rfc/rfc8252.html),
[device flow](https://www.rfc-editor.org/rfc/rfc8628.html) and
[OAuth security practice](https://www.rfc-editor.org/rfc/rfc9700.html).
