# Field directions and units

> **Doc type:** Living spec — pre-release draft, decided under O-87 (ADR-0029). Last reviewed:
> 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Schema](exchange.json) · [Examples and checks](checks.md)

Each row below is an allow-list. A grant names a direction, record and fields. Read
means Depot to Spurwerk. Write means Spurwerk to Depot. The user's current inventory
permissions further restrict the installation grant. A read grant never confers a write.
Filter listings, totals, previews, search matches, change events and errors by the same
rules. Withhold inaccessible data even when a sibling field is visible.

| Category and names in `exchange.json` | Read | Write |
|---|---|---|
| `context` with `version`, `instance`, `inventory`, `generation` | Confirm before use | Echo unchanged on the selected inventory |
| `kind`, `record`, `revision`, `archived`, `operation`, `created`, `next`, `changesAfter` | Authorised result or cursor | Select kind on creation, echo target and base revision on update, provide a new operation ID once per mutation. Never set archive status directly. |
| `name`, `manufacturer`, `number`, `variant`, `source`, `category`, `articleId`, `notes` | Basic descriptive read | Separate create or edit grant. Keep supplier definitions and protected data out of notes and sources. |
| `dimensions` and `technical` | Equipment read | Equipment create or edit on articles and individual objects. Require all child fields to be authorised for any replacement. |
| `initial`, `quantity`, `balance`, `available` | Depot supplies balance and availability | Only initial lot quantity or an explicit quantity in a stock action. Never assign a balance. |
| `locationId`, `parentId`, lot `placements` with `locationId` and `quantity`, `movements` with `from`, `to`, `quantity` and optional `operation` | Separate exact location and history rights | Request `moveTo` with `from`, `allocateTo`, `split` or `archive` under its own grant. Check all affected records. |
| `maintenance` with `entryId`, `day`, `work`, `due` | Maintenance read | Manual entries only under maintenance write. No automatic counters. |
| `custom` with `definition`, `version`, `value` | Definition and field read | Edit known versions only. Resolve `definitionVersion` and `valueType` in read-only definition records. Inherit any stricter category restrictions. |
| `photos`, `documents` with `fileId`, `caption` | Separate photo and document grants; files as ADR-0041 allows | Separate category write rights for a reference already authorised in this inventory, to a file uploaded under ADR-0041. Confirm ownership and classification server-side. |
| `purchase` with `price`, `dealer`, `purchased`, `reference`, `quantity`, `discount`, `shipping`, `serviceCosts` (`entryId`, `cost`) | Financial read only | Never, even under general edit or maintenance rights |
| `warranty` with `provider`, `start`, `end`, `terms`, `extensions` (`until`, `terms`) | Warranty read only | Never |
| `receipts`, `warrantyFiles` | Separate receipt and warranty file grants, independent of all other grants | Never, including via generic file links |
| Collection IDs, Project data, layout openings, operating addresses, CVs, speed profiles, routes, hardware, runtime and session data | Never | Never |

A location or definition is readable only with its additional grant. Its name and notes
inherit that restriction. Reject any attempt to edit those records through a generic
write. Bind each file to its classification for previews, originals and history. Bytes
travel only through the bounded upload and download of the [file transfer](README.md#file-transfer).
Receipt and warranty bytes remain read-only. General document access never substitutes
for those grants.

Check the [eight basic fields](checks.md#basic-field-comparison) individually.
A grant on the article reference does not grant access to the linked record.

## Operation visibility

On 21 December 2026 the owner limited each operation ID to its original pairing.
First check the current grant and membership for the item or movement. For each
visible entry independently, include its `operation` only if the instance,
inventory, generation, account, installation and grant match the recorded
origin. Derive that scope on the service. No new identity field crosses D7.

A reader with access to the change but no matching origin receives the entry
without `operation`. Omit it also when there is no originating pairing. Never
substitute `null` or a placeholder. An item and its movement history can have
different origins. Never infer ownership of the entire history from one entry.

The ID remains required on writes and their receipts. A missing ID cannot
acknowledge pending work. Confirm the authorised outcome under the original
scope before attributing a change to an outstanding operation. Never echo
a received change as a new local edit.

## Presence and units

In single reads and on every page, only a lot can carry `placements`.
Only a definition can carry `definitionVersion` or `valueType`. Apply
the same restriction to an explicit clear. Check each item against
its own kind before interpreting these fields or applying a change.

An omitted field in an edit leaves its value unchanged. Explicit `null` clears a
permitted optional value. Reject an empty patch, unknown write, unsupported unit,
incomplete replacement of a partly visible group or unsupported definition version.
Never erase an unknown field on the server. On a newer incompatible representation,
report the upgrade and keep the original local state. Withheld data never implies a
deletion. On authorised reads including fresh snapshots, a cleared optional field is
explicitly `null`. An omitted field carries no instruction to clear a local value.
Apply changes through undoable local commands and wait for an explicit save. An archive
tombstone contains only authorised metadata. Filter placements by location grant and
never infer a full balance from a partial list.

A decimal is a non-negative string, at most nine integral and three fractional digits,
with a full stop, no sign or exponent. Compare as scaled integers. Reject precision
loss. A piece count must be integral and a movement strictly positive. Prices and costs
carry `amount` and an uppercase three-letter `currency`. Preserve the currency's actual
precision. An unknown precision blocks import. Check [each amount separately](checks.md#price-precision-comparison).
Calendar dates are valid Gregorian
`YYYY-MM-DD` dates at day precision, with end no earlier than start. Omit unknown
purchase or warranty dates rather than inventing a day. Use exact strings
for text fields. Do not infer identity or permission from spelling.

A [warranty offer](checks.md#warranty-grant-comparison) needs its provider.
When the provider is withheld, omit the group. Grants for start, end, terms
or extensions confer no right to read the provider. Keep warranty
file access independent.

Check [section arithmetic and warranty dates](record-checks.md) independently of
schema shape before applying an edit.

## Equipment

`technical` may carry `prototype`, `railway`, `era`, `class`, `runningNumber`, `scale`,
`nominalSize`, `gaugeMm`, `system`, `minimumRadiusMm`, `massG`, `currentMa`, `axles`,
`bogies`, `tractionTyres`, `traction`, `wheelsets`, `standards`, `drive`, `functions`,
`protocols` and `decoder`. Use model millimetres, grams and milliamperes. `drive`
refers to a pantograph drive. A preparation does not imply a fitted function. Treat
functions and protocols as descriptions only. Map at most one mobile decoder and
show omitted modules before confirmation. Do not send control values or commands.
Check the [technical permissions](checks.md#technical-permission-comparison)
for both the member and the installation.

Each physical measurement is either `unknown`, `inapplicable` or a value with
`mm`, `source`, `configuration` and `origin`. The last distinguishes an article
default from an individual override. Preserve the full group when changing a
coupling. `endA` and `endB` identify fitting and measuring point. Keep `overBuffers`,
`overCouplings`, `maximumWidth` and `lowered` separate. Check all eight
[measurement permissions](checks.md#dimension-permission-comparison) together. `raised` pairs each configuration
with `wire`, `working` and `extended`. Measure heights above the rail head.

In `openings`, `direction` fixes left and right when looking from one end to the other.
Each `position` and configuration has its own `origin`, `heightMm` (positive, unknown or inapplicable),
upper and lateral margins and
`sections`. At each `aboveRailMm`, require `leftMm` plus `rightMm` to equal `widthMm`.
Require increasing section heights within the opening. Margins are already included.
Keep straight track separate from each curve with positive radius and stated direction.
Only add inward throw and outward swing if `included` is false. An unknown physical
measurement proves no fit. Never exchange the measured geometry of an actual layout.
