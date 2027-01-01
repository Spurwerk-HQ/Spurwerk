# Review of the Depot JSON body trials

> **Doc type:** Living reference — draft.2 reviewed, draft.3 owner review pending. Last reviewed: 2027-01-01.

The [offline comparison](../spec/depot/0.1.0-draft.2/wire-check/README.md)
covers the isolated `spwk-depot-wire-check` package 0.0.0 and synthetic
fixtures only. The review follows [O-70](../open-points.md) and
[roadmap §2](../plan/05-roadmap.md). The general M0 runbook and reviews
of deployed readers remain separate.

## Checklist

- **Scope and privacy.** All source is test-only. Inputs are embedded
  examples or generated in memory. No real records, external files at
  run time, keys, services, device access or production imports. Check the
  [test dependency list](../spec/depot/0.1.0-draft.2/wire-check/README.md#locked-test-dependencies)
  against the locked Cargo tree and the limited native-code exception.
- **Resources.** Inspect byte rejection before UTF-8 conversion, the
  depth budget before descent and per-container counts before reading
  another name or element. Confirm sets of names are local to objects.
- **Errors.** Verify rejection of truncation, duplicate decoded names,
  malformed escapes, noncharacters, invalid numbers and trailing data.
  Check omitted fields and schema decisions separately.
- **Device replies.** Check the separate 16 KiB limit before decoding,
  one flat object and at most five fields. Inspect the limits before
  copying names and values, including escaped strings. Distinguish the
  temporary decoder buffer from stored text. Verify rejection of a
  duplicate before conversion to a map and the complete fixed address.
  See the [synthetic reply cases](../spec/depot/0.1.0-draft.2/wire-check/src/reply_checks.rs).
- **Late delivery.** Inspect the [last poll](../spec/depot/0.1.0-draft.2/wire-check/src/poll.rs).
  Preserve the callback sequence across view changes. Confirm that old
  events cannot close a new request. Reject a late result before decoding.
  Check timeout without a response and a second delivery of the same result.
  Repeat with two queues of the same build and equal local sequences.
  Replace a queue while an old reply is outstanding.
- **Evidence.** The twelve general body checks, six shared shape tests,
  ten reply tests and nine delivery tests passed locally. The mutation checks are
  deterministic. There was no coverage-guided fuzz run. Any reader of
  untrusted data still needs its own fuzz target, PR and scheduled runs,
  input limits before allocation, and review of its error paths.

## Reviewers

An independent Codex session without the implementation context reviewed
the source on 21 December 2026. It identified gaps in count limits and
tests of escapes, controls and number syntax. The same reviewer checked
the added limits and tests and reviewed the Serde visitor independently.
It found a rounding discrepancy for decimal inputs near binary64 overflow.
A Rust regression case reproduced the failure. With `float_roundtrip`,
both boundary cases agree with direct Rust conversion. The independent
reviewer confirmed the correction and reported no remaining finding
in this scope. The implementing session ran the tests separately.

A separate independent session inspected the device reply reader and
requested earlier rejection of nested values and stronger boundary tests.
It confirmed the flat visitor and identified two cases where late rejection
could mask a missing length guard. The tests distinguish those errors and
exercise fractional and exponent spellings of whole seconds. The reviewer
confirmed these changes with no remaining findings in this scope.

The independent reviewer checked the delivery boundary on 21 December
2026. They flagged sequence reuse on view reconstruction and expiry
without a reply. They rechecked the queue lifetime and the timer path
and reported no remaining finding for one live queue per client.

On 21 December 2026 @greluc completed the owner review of
[the isolated trial at 753af29](https://github.com/Spurwerk-HQ/Spurwerk/tree/753af294a63ae497818cc412cb01566de99514b23c2a4affb3e9c1090fc3e6fc/docs/spec/depot/0.1.0-draft.2/wire-check)
without objections. The review covers the embedded JSON examples,
device replies and delayed delivery after cancellation, view reconstruction
and expiry. It grants no approval to use external inputs, connect to Depot
or publish a contract.

## Queue isolation

Corrected 2026-12-22. Two queues of one build could share a local sequence.
One accepted a foreign send and a replacement accepted its predecessor's
reply. The [local model](../spec/depot/0.1.0-draft.2/wire-check/src/poll.rs)
now requires both the identity of the queue and the sequence. A pending
ticket keeps the identity alive. Rebuilding the view keeps the queue.

A separate Codex session without the implementation context reviewed
the source and tests at Git blob `e5e5e3d` on 22 December 2026. It reported
no finding for the isolated model. The implementing session reproduced
both failures and ran all nine delivery tests on Windows x86-64.
Seven altered copies failed. They compared the build alone, ignored the
sequence, accepted a foreign send, cancellation, timeout or reply, or
closed the current attempt on a stale reply. The original passed again.

The body reader and dependencies are unchanged. On 22 December 2026
@greluc reviewed the [two queue scenarios](https://github.com/Spurwerk-HQ/Spurwerk/blob/69ee5cba94ccda17fd88ddd17cc0c7ec9fb020432cce851ca13309b581a9f752/docs/spec/depot/0.1.0-draft.2/wire-check/README.md#delayed-poll-replies)
at `69ee5cb` without objections. The additional review covers local
delivery, cancellation and expiry in parallel and replacement queues.
It excludes live routing, concurrent execution, external inputs and
connections.

## Draft.3 reply bytes

On 23 December 2026 a separate Codex session without implementation
context reviewed the [shared reader](../spec/depot/0.1.0-draft.2/wire-check/src/flat.rs)
at Git blob `b1c88a1`, the draft.2 policy at `5aa4546`, the
[draft.3 cases](../spec/depot/0.1.0-draft.3/raw-replies.md) at `b76a5f3`,
response decisions and the two comparison modes. It found no blocking
issue in the isolated model. The [instructions](../spec/depot/0.1.0-draft.3/comparison-setup.md)
now list the offline advisory database, cargo-deny, rustfmt and Clippy
required by both modes. The implementing session ran the 96 draft.2
tests and the 80 draft.3 fixture tests on Windows x86-64.

### Capacity responses

Corrected 2026-12-23. The empty body rule below applies to successful
responses. [OAuth refusals](../spec/depot/0.1.0-draft.3/reply-checks.md#capacity-refusals)
also require zero bytes. A separate Codex session without implementation
context reviewed the decision at Git blob `638842c`, decoded cases
at `22e9ee8`, byte cases at `f67dcd2` and the comparison procedure.
It identified the checklist ambiguity and found no blocking code issue.
Request correlation, HTTP limits and clock arithmetic remain outside
the isolated test.

The implementing session reproduced two missing refusal decisions on
Windows x86-64. All 83 fixture tests passed after the change. Eight
faulty variants failed the focused tests. They widened 429 to other
operations, treated 503 as revocation success, accepted hidden fields,
allowed signs, replaced invalid durations, confused units, ignored
repeated delays or retried on a body. The restored version passed again.

### Inventory refusal bodies

On 23 December 2026 a separate Codex session without implementation
context reviewed the [six body checks](../spec/depot/0.1.0-draft.3/raw-inventory.md)
at Git blob `d5b7641`, the shared reader at `d563d61` and both comparison
modes. It found no blocking issue for the synthetic trial. The trial
instructions clarify its finding on allocation limits. The bounded
first pass rejects duplicate names before a second pass builds a complete
value. An external reader must enforce the field limits before allocation.

The implementing session reproduced five failures with the envelope
alone. All 89 fixture tests passed on Windows x86-64. Nine altered
copies failed the focused checks. They allowed whitespace on HEAD,
extra fields, wrong title bounds or units, missing type or status
agreement, ambiguous numeric handling or skipped envelope checks.
The restored version passed again.

### All inventory problem types

On 23 December 2026 the implementing session reproduced a rejected 400
problem and an unrecognised empty HEAD error. The [nine body checks](../spec/depot/0.1.0-draft.3/raw-inventory.md)
cover all 16 problem types, the append restriction, duplicate decoded
names and the exact one MiB boundary. They caught 14 deliberately
faulty variants and passed again after restoration. The single pass
does not bound the decoder's internal scratch allocation per field.

A separate Codex session without implementation context reviewed the
reader at Git blob `bf553eb`, the shared envelope helpers and both
comparison modes on the same date. It found no blocker for synthetic
inputs. It identified a missing independent check of the OpenAPI
append constraint. The [response controls](../spec/depot/0.1.0-draft.3/inventory-controls.md)
rejected 12 changes to named responses and one change to the default.
The independent reviewer repeated all 13 controls and verified both
procedure digests. The follow-up found no remaining blocker.

### Embedded OpenAPI documents

On 23 December 2026 a separate Codex session without implementation
context reviewed the [operation comparison](../spec/depot/0.1.0-draft.3/surface.md)
at Git blob `9b9edaf`. The static review checked all five document hashes,
unique keys, 385 local references, both changed module hashes and the
assembled procedure in both modes. It found no blocking issue for the
compiled synthetic documents.

The implementing session separately checked duplicate names and verified
that changing any one of the five files stopped assembly of the test
project. The Rust assertions detected all 15 changes made after copying.
Neither check authorises reading external messages.

### Decoded request binding

On 23 December 2026 a separate Codex session without implementation
context reviewed the [request comparison](../spec/depot/0.1.0-draft.3/request-checks.md#independent-request-comparison).
At Git blob `01f7346` a case-insensitive access hash comparison could
still pass. The implementing session reproduced that gap. The inventory
control changes only letter case in the original digest. The independent
follow-up at `4b0d3da` checked both marker digests, the three module
digests and the exact assembled procedure. No blocking finding remains
for this synthetic scope.

The focused Windows x86-64 run agreed on all 378 decisions, including
42 matches. Twelve altered Rust copies failed the focused assertions.
Both languages rejected case-insensitive digest matching. Ten missing,
duplicate or altered reports failed, and the unchanged report passed
again. The 33 assembly controls stopped before execution. These examples
start with decoded values and an already normalised target. No external
input, signature check, key access or live connection is involved.

### Decoded proof structure

On 24 December 2026 a separate Codex session without implementation
context inspected the [proof checks](../spec/depot/0.1.0-draft.3/proof-shape.md).
It confirmed the closed field sets, 160 accepted and 352 rejected
coordinate spellings and the assembly checks. The follow-up at Git blob
`541f19f` covered signed issue time boundaries and independently
reproduced the final module and procedure digests. No blocking finding
remains for the synthetic examples.

On Windows x86-64 all 512 coordinate decisions agreed with the schema.
The focused assertions caught 14 altered Rust copies. Both complete
reports passed and 12 incomplete, altered or duplicated reports failed.
All 33 assembly controls stopped before writing a comparison script.
These checks cover decoded structure only. Point validation, signature
verification and live inputs remain outside the trial.

### Mutation receipts

On 24 December 2026 a separate Codex session without implementation
context inspected the [receipt reader](../spec/depot/0.1.0-draft.3/raw-receipts.md).
It requested two more precise controls. A split for a vehicle must fail
even if both record IDs are valid. A revision ending in a line feed must
fail even when the JSON correctly escapes it. The reviewer rechecked
Git blob `38a3928` and independently reproduced the two module digests
and both procedure pins. No blocking finding remains for this trial.

On Windows x86-64 the seven tests caught twelve changes to the Rust
checks. All 33 procedure variations failed before script creation.
The one MiB check precedes decoding. Name matching consumes one slot per
field. Decoding only descends into the context, then accepts strings
alone. Escaped text can use decoder scratch space. The caller supplies
an authorised request and one parsed ETag. These examples do not
validate transport, current grants or the lifetime of a queued request.

### Final upload receipts

The [upload check](../spec/depot/0.1.0-draft.3/raw-uploads.md) uses the same
[bounded field reader](../spec/depot/0.1.0-draft.3/receipt-fields.md) as
record changes. Only the size field accepts an unsigned integer token.
The joint comparison reconstructs the synthetic document's digest. The
photo fixture checks equality alone. The origin, parsed headers, pairing,
request lifetime and authorised file are inputs to this isolated test.

### Inventory read envelopes

The [eight read checks](../spec/depot/0.1.0-draft.3/raw-reads.md) run
inside the temporary selection test. Check the bounded syntax pass
before tree allocation, the closed response and the selected generation.
Inspect the staging boundary on the last record. Access rights and
durable cursor advancement need separate evidence.

### Projected fields

On 24 December 2026 a separate agent session without the implementation
context inspected the [field checks](../spec/depot/0.1.0-draft.3/read-fields.md),
[measurements](../spec/depot/0.1.0-draft.3/read-clearance.md), test assembly
and [eight additional cases](../spec/depot/0.1.0-draft.3/read-cases.md).
Check every shape before the decoded rules that assume validated amounts
and lists. Use only the selected definition fixtures. A refusal must leave
the record namespace untouched.

The review identified a missing positive control. A reader rejecting
all positive bogie and traction tyre counts passed the first cases.
The updated tests accept two for each count before checking invalid
spellings. The independent recheck found no remaining blocker.
All 15 altered Rust variants failed as intended on Windows x86-64.
The restored field tests passed. All 33 changes to the assembly failed
before the comparison could run. The trial covers synthetic read replies.
The field review covered read projections only.

### Record write requests

The [write checks](../spec/depot/0.1.0-draft.3/raw-writes.md) use the
same bounded reader for creation, editing and stock changes. The
[eight cases](../spec/depot/0.1.0-draft.3/write-cases.md) compare synthetic
requests before permission checks. No request is sent or committed.

On 24 December 2026 an independent session reviewed the write checks
without implementation context and found no blocker. It identified
two gaps in the test cases. Check valid maintenance, custom fields and
documents on both paths. Reject zero and fractional piece quantities
when moving or allocating stock as well as splitting a lot.

### Interrupted receipt downloads

The [field checks](../spec/depot/0.1.0-draft.3/download-fields.md) use
individual field values after framing and the existing synthetic receipt
bodies. The seven additional cases check the selected range, replacement
and complete file before acceptance. The trial assumes a previously
checked prefix and a trusted grant decision for the selected receipt.
The fields do not select a destination or grant access.

On 24 December 2026 an independent session reviewed the field checks
and the assembled procedure. It identified two test gaps for bounded
intermediate responses. Check an older prefix of the same length and
reject shorter and longer pieces even with matching range fields.
The [regression cases](../spec/depot/0.1.0-draft.3/download-cases.md#regression-checks)
catch both omissions. The separate owner review remains open.

### Page sequences

The [page batch](../spec/depot/0.1.0-draft.3/page-batch.md) tests only
bounded synthetic pages, previously checked access decisions and local
outcomes. A batch ID is unique to an authorised read in this test.
It has no authentication value. The trial models expiry after validation.
The caller must supply the same immutable object while a page is held.

On 24 December 2026 an independent session identified gaps in the
handling of held pages, late denials and marker checks on the final
available page. A second review identified that a volatile page with a
conflicting kind could prevent acceptance of a corrected page. The
[regression tests](../spec/depot/0.1.0-draft.3/page-cases.md) failed
before the respective corrections. The final review found no remaining
issue in the isolated sequence. The new [comparison](../spec/depot/0.1.0-draft.3/page-matrix.md)
checks 160 decisions and the size of the accepted record set. In a
temporary copy, all 24 changes to the decision rules failed at test time.
No production store, proof, external input or client was involved.

### Matching replies to outstanding edits

On 24 December 2026 the implementing session delivered a decoded challenge
twice without caller correlation. The second callback consumed the final
retry. The [six dispatch cases](../spec/depot/0.1.0-draft.3/dispatch-cases.md)
exercise that caller separately from the JSON body checks. Only the joint
mode runs them.

A separate Codex session identified a missing permission check on a
matching ticket. An isolated regression reproduced a retry after the
exact edit lost permission. The revised caller consumes that ticket
without saving the replacement nonce. The same reviewer found no
remaining blocker at Git blob `08df3db` and also checked the partially
spent delivery budget. The implementing session ran all six cases on
both client models and rejected 18 altered Rust variants. These cases
assume fresh permission data and disposal of the dispatch on session
replacement. Real transport and authorisation remain separate.

### Positions after an interrupted upload

On 24 December 2026 the independent static review of the
[progress checks](../spec/depot/0.1.0-draft.3/upload-progress.md)
requested two regression cases. A valid 401 or 410 body must never
allow reconciliation, even with plausible progress fields. An
acknowledgement at full length can still be pending. The reviewer
confirmed both changes at Git blob `6cc1150` and independently
reproduced the four affected module hashes and the procedure digest.

The implementing session passed 77 library tests and checked the
rejection of 23 altered Rust variants, five changed reports and 66
assembly changes. The trial assumes an authorised request, checked
limits and decoded headers. It cannot grant access or confirm storage.

### Separate proof inputs

On 24 December 2026 an independent static review of the
[input checks](../spec/depot/0.1.0-draft.3/proof-input.md) at Git blob
`2891900` found no blocker. The reviewer confirmed the recursive name
check across all thirteen fields, the fifteen request shapes and both
fixture limits. The reviewer independently reproduced the four module
hashes and the procedure digest for both modes.

The implementing session passed 82 library tests. The five added tests
caught nine altered Rust variants. All 70 altered preparation cases
stopped before writing the comparison. This result covers synthetic
JSON buffers only. Compact decoding, signature verification and
admission of external messages remain separate.

### Receipt token limits

On 24 December 2026 a separate session reviewed the
[receipt limits](../spec/depot/0.1.0-draft.3/receipt-fields.md#token-limits-before-decoding).
It identified missing cases for two leading escape digits, the final
hexadecimal digit and raw non-ASCII text. Four altered checks survived
the initial tests. The independent follow-up at Git blob `ca25bd6`
confirmed all four new cases, the five relevant module digests and both
procedure pins. It found no remaining blocker for the isolated trial.

On Windows x86-64 two tests reproduced the missing token limits with
deliberately oversized expectations. All 86 library tests passed with
the limits. The tests caught all 18 changes to the Rust checks and
preparation refused all 72 altered procedures. The pass bounds the
input to the decoder. It makes no claim about total memory consumption
or other JSON shapes. External input still requires review and fuzzing.

### Receipts derived from checked writes

On 24 December 2026 a separate session reviewed the
[paired checks](../spec/depot/0.1.0-draft.3/write-receipts.md).
It found that all stock examples used lots. A change assigning every
stock response to a lot passed the original five cases. The sixth
case checks all 30 combinations of writable kind, response kind and
route for an archive request. It also refuses both read-only input kinds.
The independent reviewer checked Git blob `c45bac9`, all eight changed
module hashes and both procedure pins with no remaining finding.

On Windows x86-64 all 179 fixture tests passed. The six cases rejected
all 18 altered Rust variants. Preparation rejected all 78 changes to the
procedure. The record target includes all 18 existing receipt tests.
The reader compares the checked request and the returned fields only.
The outstanding callback, pairing and rights for each affected record
still require a separate check. This grants no external input access.

### Access to the returned records

On 24 December 2026 two of the nine [paired cases](../spec/depot/0.1.0-draft.3/write-receipts.md#record-access)
failed when the reader returned only a shape decision. Verify the actual
decoded ID on creation and both IDs on a split. Require current member
and installation access. An unrelated denial must leave other records
available. No access callback may run before the end of the message.

A separate reviewer identified a missing negative control. Trailing
`false` failed the byte filter and could not exercise the decoder's end
check. Removing that check still passed the nine cases. Adding a second
object exposed the error. Also omit the second ID and check both routes.
The independent follow-up verified Git blob `0138b0e`, all four changed
module hashes and both procedure pins with no remaining finding.

All 182 fixture tests passed on Windows x86-64. The nine paired cases
detected 17 altered Rust variants. Preparation rejected 81 changes to
the procedure. The joint test compares 24 Depot outcome decisions with
each of two response routes. This is a synthetic record access check.
The current pairing, outstanding send and field grants remain separate.

### Owner checklist for draft.3

- Verify that the 16 KiB check precedes decoding and uses the actual
  byte count. Check escaped duplicate names and trailing content.
- Check that seconds written with a decimal point or exponent fail.
  A draft.2 bearer reply must fail the draft.3 issuance check.
- Confirm that one nonce and the original request select the action.
  Of the successful replies, only revocation allows zero bytes.
- Check empty 429 replies only for device starts and empty 503 replies
  for all four operations. Require one positive whole-second delay.
  Neither a delay nor a nonce alone can trigger another request.
- Check all 16 inventory problem types separately from OAuth.
  An append at 409 accepts only `offset`. HEAD errors require
  zero bytes. Other operations require a matching problem, HTTP status
  and title of one to 120 Unicode scalar values. Unsupported numeric
  forms cannot authorise an action.
- Verify ordinal method, target, nonce and access hash matching. Check
  that an old hash or nonce fails after replacement, the current one
  succeeds, and an authorisation request carries no access hash.
- Check that the closed decoded view excludes private fields and key
  references. Check both coordinates, including the final symbol.
  A shape match cannot establish key validity or authorise a request.
- Check the [two JSON inputs](../spec/depot/0.1.0-draft.3/proof-input.md)
  before conversion. Repeat literal and escaped names in the header,
  nested key and claims, including an unchanged final value. Check each
  buffer limit independently and bind the result to the selected request.
- Check the [receipt budget](../spec/depot/0.1.0-draft.3/receipt-fields.md#token-limits-before-decoding)
  before decoding. Compare fully escaped text at 71 and 72 characters,
  eight and nine digits and padding at the one MiB message limit.
- Use the checked write to select the expected kind for an archive.
  Check a single target for a move and both targets for a split.
- Deny member and installation access to the assigned record or either
  lot. Check the original first. Verify that trailing input or a missing
  second ID prevents any lookup, even for an otherwise valid split.
- Check receipts against the selected inventory, generation, operation
  and target. Require a matching strong ETag and a distinct second ID
  only for a lot split. Verify 201 for a direct creation and 200 for
  its outcome. A match alone cannot settle a pending change.
- Check the [upload progress cases](../spec/depot/0.1.0-draft.3/upload-progress.md).
  Require a matching offset problem and one different position on a
  mismatch. A 204 cannot contain bytes or confirm final storage.
  Compare a full prefix, repeated fields and contradictory positions.
- Verify 201 and a single true completion flag. Change the inventory,
  operation, file ID, media type, length or digest separately. Check
  both category limits, escaped duplicate names and fractional sizes.
  A match cannot attach a file or prove the payload's actual type.
- Swap record and page replies. Check the target, strong tag, escaped
  duplicates, explicit end marker and fixed watermark. A conflict at
  item 100 must leave the namespace unchanged and return no markers.
- Verify that malformed costs, invalid dates, inconsistent clearances
  and misplaced clears fail before recording an ID. Check both the
  preview and item 100. Require unsigned digit tokens for all three
  technical counts and verify valid positive controls.
- Check creation and editing with unsigned equipment counts, including
  zero bogies and tyres. Reject fractional and exponent tokens, changes
  to financial and warranty fields, empty patches and equipment on lots.
  Verify the route and strong revision condition, closed stock actions
  and positive quantities. A shape match grants no permission.
- Check a suffix, a bounded intermediate reply and a complete replacement.
  Reject a changed version on 206, repeated fields and a digest over
  only the suffix. Recheck access after interruption. Damaged partial
  contents must never produce a completed file.
- Verify that a volatile page can still be saved, while a different
  page cannot take its place. Check cursor cycles on the last page,
  delayed withdrawal, expiry and conflicting kinds across batches.
  A rejected page cannot reserve an ID or advance the read.
- Replay a reply after a fresh send and after a replacement session.
  Check the current ticket, delivery count and both nonce slots.
  Withdraw permission for the saved edit and restore it before a
  duplicate. Neither the old callback nor the new grant may revive it.
- Keep the trial limited to synthetic inputs. Fixture mode alone gives
  no client agreement, external input approval or permission to connect.

Owner review of this addition is pending. The separate fuzz and review
requirements for external messages still apply.

### Synthetic standard input

On 1 January 2027 the owner approved the isolated [Cargo example](../spec/depot/0.1.0-draft.3/stdin-check.md)
on Rust 1.101.0. Only its caller can ensure that the stream contains
synthetic data and ends. A non-terminal handle does not establish
provenance. No connection or production reader is included.

Six Rust tests passed on Windows x86-64. The comparison also checked
four successful example invocations and two refusals. A separate binary
pipe check accepted exactly 1 MiB, rejected one extra byte and invalid
UTF-8, and refused an extra argument. Each process returned the expected
status and fixed line with an empty error stream.

Independent source review found no blocker for the isolated Rust reader.
It identified ambiguous PowerShell checks for repeated success lines
and a success line on the error stream alone. The revised checks require
one string and the expected exit status. Both negative controls failed as
intended on PowerShell 7.7.1. Removing the invocation or lowering the test
count stopped preparation before it wrote a script. Restoring the inputs
reproduced the [pinned digest](../spec/depot/0.1.0-draft.3/comparison-setup.md).
The independent follow-up reproduced both pins and found no remaining
blocker for the isolated trial.

### Owner checklist for standard input

- Review the [example](../spec/depot/0.1.0-draft.3/stdin-check.rs) with the
  [shared reader](../spec/depot/0.1.0-draft.2/wire-check/src/wire.rs).
  Check the first excess byte, short reads, duplicate names, bounds,
  trailing input and failure before EOF.
- Confirm that fixed output carries no input data, failed writes cannot
  succeed and a structure match grants no operation or schema approval.
- Keep the trial on trusted finite synthetic streams. External messages,
  real records, connections and publication require separate review.

On 1 January 2027 the owner reviewed the isolated standard input example
at `0ec4b5c70a49522d69f983c6d5a740ffbcedc8acb13dc6b95de9661bdb4a70d7`
and raised no objections. This completes the review of that example
only. The wider draft.3 checklist remains open.
