# Synthetic JSON body checks for draft.2

> **Doc type:** Living spec — isolated comparison for #124. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

Run these checks before the [schema and semantic cases](../checks.md#offline-validator).
The [contract](../README.md) applies to both clients. This separate test package
has no published API, command-line input or connection. The owner
approved Rust 1.100.1 here on 21 December 2026 for this trial alone. O-76 and
the application workspace remain separate. The compiler exception expired
on 24 December. Use the shared sources only in the [draft.3 comparison](../../0.1.0-draft.3/comparison-setup.md)
under Rust 1.101.0. Standalone draft.2 runs require separate approval.

## Reproduce

From this directory use a fresh temporary Cargo target directory outside
the checkout. Use the prepared crate cache and local advisory database. Stop on any failure.

```powershell
$env:RUSTFLAGS = '-D warnings'
$env:RUSTDOCFLAGS = '-D warnings'
cargo +1.101.0 fmt --check
if ($LASTEXITCODE) { throw 'Formatting' }
cargo +1.101.0 test --locked --offline
if ($LASTEXITCODE) { throw 'Body checks' }
cargo +1.101.0 clippy --locked --offline --all-targets -- -D warnings
if ($LASTEXITCODE) { throw 'Clippy' }
cargo +1.101.0 doc --locked --offline --no-deps
if ($LASTEXITCODE) { throw 'Documentation' }
cargo +1.101.0 deny --locked --offline check
if ($LASTEXITCODE) { throw 'Dependency policy' }
```

All 35 tests passed on Windows x86-64 on 21 December 2026. All
[38 embedded examples](src/fixtures.rs) must pass the byte checks. Each
`deny-` example must then fail its separate schema test for a structural
reason. Keep the fixture list in step with the example directory.

## Operation map

The [separate integration test](tests/routes.rs) embeds the three local
draft documents at compile time. It checks all 15 methods by path and
operation ID, their request requirements and all 40 response entries.
A shared response must select the expected component, including the
distinct stale response for edits and stock actions. Empty responses,
including both outcomes of the offset query, must have no body. Check
the installation security requirement separately from the public forms.
Compare the upload, full download and partial download types with the
four photo and five document formats in the two upload categories.

With the same environment as above, use
`cargo +1.101.0 test --locked --offline --test routes` to repeat the check.
Run the [individual example checks](../checks.md#operation-specific-bodies)
with it. Only repository fixtures enter this test. The [reviewed reader](../../../../security-reviews/depot-wire-check.md)
is unchanged.

On 22 December 2026 all 35 body tests and the route test passed on
Windows x86-64. In a separate copy the route test rejected 81 altered
descriptions. For each method change its request requirement and security
override separately. For each response remove its body, replace a shared
reference with an empty response or add a body to an empty response.
The other twelve cases changed the edit request, receipt, stale reference,
shared stale body, file media or schema, operation ID, response set, method
set or overall security requirement. Recompile after each edit and rerun
the original at the end. Use a fresh target directory when restoring
older files with their original timestamps.

## Problem type checks

On 22 December 2026 the [route tests](tests/routes.rs) rejected the
unrestricted stale response. The corrected draft passed both tests on
Windows x86-64. In a separate copy, change each of the 16 expected
statuses in `exchange.json` to 599 in turn. Substitute `conflict` or
`key-reuse` for the offset response in `openapi.json`, then exchange the
stale and range types one at a time. Each change failed its specific
test. Both controls passed. Repeat the [48 schema checks](../checks.md#problem-responses)
to verify how a separate validator applies the constraints.

## Destinations and references

[Destination tests](tests/destinations.rs) require the single root server
`https://depot.invalid`. A [path item](https://spec.openapis.org/oas/v3.2.1.html#path-item-object)
or [operation](https://spec.openapis.org/oas/v3.2.1.html#operation-object)
can override it in OpenAPI 3.2.1. Reject these overrides and require review
of callbacks, webhooks and other destination fields before use.

Resolve all 104 OpenAPI references within the embedded components or
the two named schema documents. The 19 authorisation and 181 exchange
references must each name a definition in their own document. Fix the
root identifiers and dialect and reject changes to the resolution base
within a document. See [JSON Schema Core 2020-12, §8.2](https://json-schema.org/draft/2020-12/json-schema-core#section-8.2).
Both specifications were checked on 22 December 2026.

The tests inspect trusted embedded fixtures. They never fetch a reference
or open a connection. Keep the [runtime trust checks](../README.md)
separate.

## Response headers

Corrected 2026-12-22. Only nine of the original 39 response entries
specified the required cache policy. The description also omitted
the upload draft identifier and the interim append response.
The [header tests](tests/headers.rs) cover all 40 entries including
shared errors and bodyless replies. Resolve the local component and
require `Cache-Control: no-store`. Reject ambiguous case variants.
The [upload rules](../README.md#file-transfer) distinguish a creation
announcement from progress during an append. Check the version on
the four upload requests and both interim replies.

Run `cargo +1.101.0 test --locked --offline --test headers --test routes`
alongside the [example checks](../checks.md#operation-specific-bodies).
On 22 December 2026 Windows x86-64 passed 35 body tests, one route
test and three header tests. In a separate copy remove the cache
field for each of the 40 responses in turn, then omit each of the four
request parameters. Fifteen further changes altered the common policy,
duplicated a field, changed version handling or confused announcement
and progress metadata. Each of the 59 edits failed the intended test.
The original passed before and after the edits. These tests read trusted
descriptions only. Verify actual requests, responses and cache behaviour
with both implementations before relying on them.

## Upload response fields

Corrected 2026-12-22. The six Rust header tests and two route tests
accepted three faulty descriptions. Removing the stored file's location,
restricting creation to a completed upload or advertising a progress
offset on a failed query each went undetected. The [expanded header test](tests/headers.rs)
checks the 17 declarations of `Location` and `Upload-*` across the seven
responses below. Reject these fields elsewhere in this draft, including
on shared errors. Match names without regard to case and reject duplicates.

| Operation | Status | Required fields | Optional fields |
|---|---|---|---|
| Create | 104 | Interop version, location, limits | Offset |
| Create | 201 | Location, limits, completion (`?0` or `?1`) | None |
| Query | 204 | Offset, limits | None |
| Append | 104 | Interop version, offset | None |
| Append | 201 | File location, completion (`?1`) | None |
| Append | 204 | Completion (`?0`) | Offset |
| Append | 409 | Offset, completion (`?0`) | None |

These are the [draft.2 choices](../README.md#file-transfer). Checked
[resumable upload draft 16 §§6–8](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-6)
and [OpenAPI 3.2.1 §4.21](https://spec.openapis.org/oas/v3.2.1.html#header-object)
on 22 December 2026. The test checks the description only. Check actual
locations, limits and byte positions with both products before relying
on a response.

Repeat the [header and route tests](#response-headers) in an isolated
copy. For each declaration remove it, reverse its required flag, set
its schema to the null type and add a lower-case duplicate, one change
at a time. Separately require only `?1` on creation, add an offset to a
failed query or the shared error, add a location to cancellation or
add the interop version to a mismatch. All 73 changes failed the targeted
test on Windows x86-64. All 17 lower-case replacements passed. The
unchanged draft passed again.

## Request parameters and file responses

Corrected 2026-12-22. All 52 offline tests still passed after making
the cursor on `changes` optional. The [expanded checks](tests/headers.rs)
match all 43 parameters across the 15 methods. The snapshot cursor
is optional and the changes cursor is mandatory. A parameter must
match exactly once in its operation, including its location, required
flag and schema. Keep the four shared upload version references.
Match HTTP field names without regard to case. Preserve case for query
and path names. Check the digest on both download responses, the byte
range on a partial response and range support on the full response.

Use the [complete value checks](../checks.md#complete-http-field-values)
as well. The description follows the existing exchange schema's end
assertion to reject final line feeds. Checked the
[OpenAPI 3.2.1 parameter rules](https://spec.openapis.org/oas/v3.2.1.html#parameter-object),
[RFC 9110 §§5 and 14](https://www.rfc-editor.org/rfc/rfc9110.html#section-5)
and [RFC 9530 §3](https://www.rfc-editor.org/rfc/rfc9530.html#section-3)
on 22 December 2026.

In an isolated copy remove, duplicate and invert the required flag of
each parameter separately. For a shared reference invert the flag at
its definition. Rebuild the [header tests](#reproduce) for every edit.
All 129 variants failed the intended test. Restoring the previous end
assertion in each of the 16 patterns individually also failed. The
original and a control with reversed parameter order and lower-case
HTTP field names passed on Windows x86-64.

## Inventory selection and record identity

Corrected 2026-12-23. The [retry check](tests/record_retry.rs) accepted
an edit from another instance when the path, operation and strong tag
matched. Check the [confirmed selection](tests/record_retry/selection.rs)
independently of the request path. Even a matching change to the inventory
in both the path and the body cannot change the confirmed selection.

Run `cargo +1.101.0 test --locked --offline --test record_retry` with
the [isolated settings](#reproduce). Use the twelve embedded examples
with a context. Alter the contract version, instance, inventory and
restore generation separately. Each of the 48 changes must fail. Keep
the error example outside this check because it has no context.

For one confirmed selection, check the exact preview target and require
each record ID to retain its kind across a preview, intervening pages
and archive markers. A new revision can retain the same kind. Exercise
all 25 ordered pairs of kinds across two pages. A fresh generation has
a separate namespace. The old selection must reject every restored page.
These checks assume the caller has already confirmed the new generation.

Stage the associations for each page until all its items agree. An
inconsistent final item on a 100-item page must leave no earlier
association from that page. Distinct case-sensitive IDs may have
different kinds. The model stores only borrowed synthetic IDs and kinds.
[Durable progress](../pages-trial.md) and [authority](../page-recovery.md)
remain separate decisions. The reviewed byte reader is unchanged.

## Record creation

The [creation retry](../checks.md#creation-retry-comparison) compares
the operation, collection target and selected inventory before deciding
whether the received body can confirm the original twelve-piece lot.
Use the [creation fixture](../examples/create.json) after schema validation.
The changed quantity and the equivalent JSON with an extra space both
differ from the original bytes. Test revoked access, restore and the
24-hour boundary independently. These cases use only embedded examples
and leave the reviewed byte reader unchanged.

## Record revisions

The [parameter and response checks](tests/headers.rs) cover the inventory,
record, operation and generation selectors and the `Idempotency-Key` and
`If-Match` fields of the [OpenAPI document](../openapi.json). Require each
at its intended location with its declared schema. Check the strong
`ETag` on records, receipts, the authorised stale response and full or
partial downloads. Resolve the common stale definition for both operations.
Check header names without regard to case and reject duplicate spellings.

The [fixture checks](tests/record_retry.rs) apply after structural
validation. Compare identifiers and the quoted base exactly. The
[contract](../README.md#requests-and-responses) restricts `If-Match` to
one strong tag. A list containing the right revision fails this profile.
For a preview compare the tag with the nested item revision. For a receipt
compare with the revision at commit. Use only the four embedded synthetic
examples. These cases do not parse raw HTTP fields or authorise disclosure.
Checked [RFC 9110 §§8.8.3.2 and 13.1.1](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.1)
and the [OpenAPI 3.2.1 Parameter Object](https://spec.openapis.org/oas/v3.2.1.html#parameter-object)
on 22 December 2026.

Run the [package checks](#reproduce) and [joint comparison](../checks.md#record-retry-comparison).
On 22 December 2026 Windows x86-64 passed 35 body tests, one route
test, five header tests and three record retry tests. In a separate
copy, weaken each of the 23 required parameters and remove each of
the seven directly declared entity tags in turn. Eight further changes
weakened the shared stale tag, added an unexpected tag, duplicated a
tag, relaxed a tag pattern, moved or weakened a condition, duplicated
it with different case or replaced a key schema. The intended test
rejected all 38 changes. The unchanged description passed again.

## Receipt targets

The [target checks](tests/receipt_targets.rs) use the embedded
[receipt](../examples/receipt.json) and the five record kinds in the
[exchange schema](../exchange.json). Apply them after structural,
context, operation and revision checks. Match the original kind and
record. A split lot also needs a distinct new lot ID. Reject a missing
second ID for a split and an unexpected second ID for a single record.
Compare the [36 access decisions](../checks.md#receipt-target-comparison)
with Depot before using any result for review. These examples exercise
neither transport nor a new input path in the reviewed reader.

## Combined record checks

Run `cargo +1.101.0 test --locked --offline --test record_values`. The
[review](tests/record_values/review.rs) assumes an embedded message that
has passed its role schema. Check the fields of each read, every page item,
the fields of a creation and the patch of an edit. One invalid value
rejects the entire message. Check the [calendar](#calendar-days) and
[financial amounts](#price-precision) alongside these rules.

- [Opening sections](tests/record_values/measurements.rs) start a new
  height sequence per opening. Compare both offsets with the recorded
  span in whole micrometres before applying any curve allowances.
- [Visible placements](tests/record_values/placements.rs) must agree
  with the unit of the balance, or with each other when it is hidden.
  Convert lengths to micrometres. Permit a partial sum below the balance.
  A single 0.001 mm position is incompatible with a balance of twelve pieces.
- [Custom values](tests/record_values/custom_grants/values.rs) require a
  unique current definition at the supplied version. Validate a date or
  [decimal](tests/record_values/exact.rs) only when that type applies.
  Preserve text even when it resembles an invalid date. The separate
  [permission checks](#custom-grants) still govern replacements and clears.

On 23 December 2026 a temporary copy passed each synthetic message and
its fixture definitions to the [independent PowerShell checks](../record-checks.md#record-value-helpers).
All 495 calls matched the exchange schema. Both implementations accepted
73 and refused 422 on value checks. The calls included 236 single reads,
215 pages, 21 creations and 23 edits. Repeated inputs are counted per call.
The tests detected all 16 altered implementations and the restored suite
passed again. This exercise covers the supplied fields. Checking a resulting
record against stored state and processing external input remain separate.

## Price precision

The [price checks](tests/record_values/price_precision.rs) use only embedded synthetic
amounts after schema validation and a financial read grant. Check the
price, discount, shipping and every service cost in its own currency.
Keep the source amount unchanged. Additional fractional digits must be
zero to represent a whole number of minor units. Block the import for
an unknown precision even when the amount is zero.

The [comparison](../checks.md#price-precision-comparison) uses four
currencies and one code without a minor unit, checked against
[SIX ISO 4217 List One](https://www.six-group.com/dam/download/financial-information/data-center/iso-currrency/lists/list-one.xml)
dated 17 September 2026 on 22 December 2026. A complete currency
catalogue and live imports remain outside this trial.

## Calendar days

The [calendar checks](tests/record_values/calendar.rs) apply after structural validation.
They use only the embedded synthetic [private read](../examples/read-private.json)
and [page](../examples/page.json) plus in-memory changes. Check every
supplied purchase and warranty day, all 32 extensions and both dates
of each of 32 maintenance entries. Missing or cleared groups supply no
dates. Check maintenance on creation and editing as well as on reads.

Use the [Gregorian rules](https://www.rfc-editor.org/rfc/rfc3339.html#section-5.7)
checked on 23 December 2026. Match Depot's civil year range 0001 to 9999.
Require full days. For two warranty bounds accept equality and reject
a reversed period. Check a single boundary on its own. An invalid day in
any item stops the page, including a final item after 99 archive markers.

Run `cargo +1.101.0 test --locked --offline --test record_values calendar::` in this
directory. The [joint comparison](../comparison-checks.md#purchase-precision-and-warranty-dates)
checks the ordered purchase and warranty results against Depot. Keep the
[separate definition checks](../record-checks.md#typed-custom-values)
for custom values with a date type. This trial changes no raw reader,
authorisation decision, local Collection or wire field.

## Basic field grants

Run `cargo +1.101.0 test --locked --offline --test basic_fields` to check
the [eight basic fields](tests/basic_fields.rs) on decoded examples.
Compare the [384 decisions](../checks.md#basic-field-comparison) with Depot.
An explicit clear requires the field grant. Withhold an unauthorised field
entirely. Test a combined write with each grant narrowed in turn.

## Custom grants

Run `cargo +1.101.0 test --locked --offline --test record_values custom_grants::` for the
[custom permission comparison](../custom-checks.md#permission-comparison).
The [tests](tests/record_values/custom_grants.rs) take classified values and grants for
the requested operation. They check each version and type, including
concealed values removed by a replacement. They also distinguish omission
from a clear and reject stale grants on a revised definition.

### Protected records

Use the filter `custom_grants::restricted::` to check the
[three ordered results](../comparison-suite.md#protected-records).
The [tests](tests/record_values/custom_grants/restricted.rs) also substitute the wrong
location, definition, version or type on either side. Require exactly one
current declaration when resolving the definition itself. Reject a
missing, duplicate or mismatched declaration even if both parties present
matching grants. These checks use decoded synthetic requests for either
client. They do not change the body reader or implement a connection.

On 23 December 2026 on Windows x86-64 all 72 tests passed. In a
temporary copy, checking only one party, skipping a location or
definition grant, accepting an ambiguous or outdated declaration,
ignoring the host or value permissions, allowing generic writes or
refusing all writes each failed a targeted test. All eleven variants
were detected. Restoring the original files passed all seven tests in
`custom_grants`.

## Stock grants

Run `cargo +1.101.0 test --locked --offline --test stock_grants` for the
[stock comparison](../checks.md#stock-grant-comparison). The
[tests](tests/stock_grants.rs) emit the synthetic bodies and grant decisions
separately. The joint suite checks each body against the exchange schema
and the stock definition. The trial assumes a validated quantity and a
current pairing. It performs no stock movement.

## Technical grants

[Compare the equipment fields](../checks.md#technical-permission-comparison)
using `cargo +1.101.0 test --locked --offline --test technical`. Check the
exact names, presence rules and group restrictions against the draft.
The three [technical tests](tests/technical.rs) use decoded synthetic
objects with known values. Check the schema and the record kind separately.
A description of a mobile decoder never permits operating data.
The test grants no real access and makes no decision about replacing an
existing group with incomplete visibility.

## Warranty grants

The [warranty tests](tests/warranty.rs) compare independent sets of
member and installation rights. Check the [embedded record](../examples/read-private.json)
after adding terms and an extension. Require the provider and check every
present field against the effective permissions. Omission is valid. An
explicit clear must follow its own authorisation path.
Compare the [1,024 decisions](../checks.md#warranty-grant-comparison)
with Depot before testing local import.

## Device replies

The [draft.2 policy](src/reply.rs) uses the [flat reader](src/flat.rs)
shared with the [draft.3 cases](../../0.1.0-draft.3/raw-replies.md).
The reader checks original JSON bytes for the
device challenge, issued credentials and error responses. It checks the
16 KiB limit including whitespace before parsing and consumes one flat
object. A sixth field, duplicate decoded name, nested value or trailing
document ends the check. The reader limits stored names to 16 bytes and
text values to 2,048 bytes. Serde can use temporary space for escapes
within the body budget.

The operation selects the expected shape. Apply the same
[decoded field checks](src/authorisation.rs) as the
[standalone trial](../authorisation-trial.md). Six tests run in both
suites. The [ten reply tests](src/reply_checks.rs) exercise 1,506 time
values on the wire, the exact synthetic verification address and both
sides of the byte and credential limits. Enforce the [seconds rule](../authorisation.md#seconds-in-json-replies)
before applying the numeric ranges. The schema alone cannot distinguish equivalent
number spellings.

## Delayed poll replies

Run the [nine delivery tests](src/poll.rs) alongside the
[polling schedule](../authorisation-checks.md#polling-and-cancellation).
The scheduler supplies the final due poll. The trial separates its send
and receipt times. It keeps one local sequence per client callback queue
across changes of view. Every queue owns a distinct local identity.
A ticket holds that identity and its sequence in memory only. Compare
the allocation identity even if the build and sequence are identical.
An outstanding ticket keeps the identity alive after its queue closes.
No ticket enters the protocol.

1. Cancel a poll after sending it. Discard its success. Only a fresh
   user start permits a new attempt. Deliver an old poll, cancellation,
   timer and response while the new attempt is waiting.
2. Send at 599 seconds. Accept the response for further review up to one
   nanosecond before the 600-second deadline. Discard it at the deadline,
   after it or before the recorded send time. Expire a silent attempt
   through the timer.
3. Rebuild the view and keep the queue. Route both clients' first replies
   in reverse. A stale event leaves the pending request intact. Consume
   the matching response once, even if its JSON is invalid. Refuse sequence
   exhaustion.
4. Start two queues of the same build at the same sequence. Reject the
   other queue's send, cancellation, timer and reply. Both own replies
   must still reach review once. Replace a closed queue, deliver its
   previous reply first and accept only the new queue's reply.

Corrected 2026-12-22. The build and sequence alone allowed a second queue
to send a poll on behalf of the first and a replacement to accept a stale
reply. Both cases reproduced before the change. See the [recheck](../../../../security-reviews/depot-wire-check.md#queue-isolation).

These tests assume one outstanding final poll per queue and a monotonic
clock. The scheduler, live callback routing, concurrent execution,
credential checks, storage and server-side revocation need separate
evidence. Discarding a response cannot confirm remote revocation.

## Locked test dependencies

On 21 December 2026 the eleven registry entries in [Cargo.lock](Cargo.lock)
matched the latest stable non-yanked versions and archive checksums at
crates.io. Checked the five compiled dependencies against their upstream
source revisions, including the licence files and build paths. The locked
offline dependency check passed with cargo-deny 0.22.3 and local advisories.

On 1 January 2027 the [draft.3 trial](../../0.1.0-draft.3/state-checks.md)
updated only serde_json from 1.0.157 to 1.0.158. The table shows the
current dependencies. The [standard input example](../../0.1.0-draft.3/stdin-check.md)
runs only inside the generated draft.3 workspace. This renewal excludes
standalone draft.2 execution.

| Compiled only for tests | Licence | Source review |
|---|---|---|
| [serde_core 1.0.230](https://github.com/serde-rs/serde/tree/0233d417233589e5429d6235cacdb93d738d543a/serde_core) and [serde_json 1.0.158](https://github.com/serde-rs/json/tree/82d8261fa536e6a7866d4dd524dd1b92545f4495) | MIT OR Apache-2.0 | Version detection and generated private Rust modules, internal ownership and UTF-8 invariants. Traverse one value using a visitor and require the decoder to finish. |
| [itoa 1.0.19](https://github.com/dtolnay/itoa/tree/9339ca99a43c550b5ee36e2afe524d1c90413461) and [memchr 2.8.4](https://github.com/BurntSushi/memchr/tree/9a179612d1a534ccd33546b9b21b44cc4ab3dfa6) | MIT available for each | Integer buffer writes, byte searches and SIMD intrinsics. |
| [zmij 1.0.23](https://github.com/dtolnay/zmij/tree/7b7cc48b58028e8af7be87e94c0c1c8936f1a57c) | MIT | Floating-point formatting, unchecked table access and empty assembly barriers. See the [native-code register](../../../../plan/04-architecture.md#11-native-code-exception-register). |

The remaining entries only participate in resolution. They are `serde` and
`serde_derive` 1.0.230, `proc-macro2` 1.0.107, `quote` 1.0.47, `syn` 3.0.10
and `unicode-ident` 1.0.27 (MIT OR Apache-2.0, with Unicode-3.0 also
required for the last). No procedural macro runs. Review any change in
the active graph or native code before use.

## Boundaries

- Check the 1 MiB byte limit before decoding. Count both objects and
  arrays towards the depth of 16. Reset the budget for each sibling.
- Bound each object at 26 names and each array at 128 elements. These
  outer limits derive from the widest containers in [exchange.json](../exchange.json),
  `view` and `tech.functions`. The schema applies each narrower limit,
  including 100 items on a page. Recheck both maxima on schema changes.
- Reject duplicate names after escape processing within one object.
  Compare Unicode scalar sequences exactly. Keep case and distinct
  spellings without normalisation. Reject unpaired surrogates and
  noncharacters in names and values.
- Require one complete JSON value. Check the grammar before testing
  whether a number converts to a finite binary64 value. Use the built-in
  `float_roundtrip` feature for the boundary cases in [checks.rs](src/checks.rs).
  Its lexical module carries the same dual licence. Discard the
  conversion. Money, measurements and quantities retain their own
  exact representations and checks.
- Exercise every single UTF-16 code unit as an escape, all 66 noncharacters,
  each byte in a quoted string and after a backslash, and every truncation
  and single-byte substitution of a nested sample. See the [review](../../../../security-reviews/depot-wire-check.md)
  for the limits of this evidence.

Checked [RFC 8259 §§2–8](https://www.rfc-editor.org/rfc/rfc8259.html#section-2),
[RFC 7493 §2](https://www.rfc-editor.org/rfc/rfc7493.html#section-2) and the
[Unicode noncharacter ranges](https://www.unicode.org/faq/private_use.html)
on 21 December 2026. Before accepting external input, review streaming
limits, field-specific allocation, fuzz coverage and both real consumers
separately. This example does not release a validator or enable D7.
