# Review of the draft.2 JSON body trial

> **Doc type:** Living reference — independent check complete, owner review pending. Last reviewed: 2026-12-21.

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
- **Evidence.** Twelve tests passed locally. The mutation checks are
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

The owner review by @greluc remains pending. The trial grants no approval
to use external inputs, connect to Depot or publish a contract.
