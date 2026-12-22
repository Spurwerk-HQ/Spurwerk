# Review of the draft.2 JSON body trial

> **Doc type:** Living reference — independent and owner reviews complete for the isolated trial. Last reviewed: 2026-12-22.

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
