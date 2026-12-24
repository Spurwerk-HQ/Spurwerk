# Page sequence checks in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Read sequence](page-batch.md) · [Joint comparison](comparison-suite.md) · [Run the fixtures](comparison-setup.md#run)

## Regression checks

Use the projected page fixture. Pass each changed body through the
bounded byte reader before exercising the [sequence](page-batch.md).
Keep a held reply alive through confirmation. A competing reply cannot
replace it. Test the final page with a repeated marker and with a changed
snapshot watermark before applying the page limit.

In a new change batch, put an unseen ID before a conflicting record.
Neither ID may change the saved namespace. Exercise the same conflict
inside one page. Even a volatile conflicting page must leave room for
a corrected reply on the same dispatch.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check page ownership, persistence decisions and record identity together.

use serde_json::json;

use super::super::super::{Kind, ReadSet, RecordId, SELECTED};
use super::super::{PAGE, Reply, changed, sample};
use super::{Access, Batch, BatchId, Dispatch, Local, Step};

pub(super) fn snapshot(remaining: u8) -> Batch<'static> {
    Batch::snapshot(ReadSet::new(SELECTED), FIRST.batch, remaining)
}

pub(super) fn advance<'a>(run: &mut Batch<'a>, ticket: Dispatch, page: &'a Reply) -> Dispatch {
    let Step::Continue { request, .. } = run.apply(ticket, Access::Current, page, Local::Saved)
    else {
        panic!("missing continuation");
    };
    request
}

pub(super) fn response(record: &str, next: Option<&str>, after: &str) -> Reply {
    let mut body = sample(PAGE).0;
    body["items"][0]["record"] = json!(record);
    body["next"] = json!(next);
    body["changesAfter"] = json!(after);
    changed(&body)
}

pub(super) const FIRST: Dispatch = Dispatch {
    batch: BatchId(7),
    ordinal: 1,
};

#[test]
fn snapshot_advances_only_after_each_committed_page() {
    let first = response("first", Some("next"), "fixed");
    let last = response("last", None, "fixed");
    let mut run = snapshot(2);
    let Step::Continue { request, cursor } =
        run.apply(FIRST, Access::Current, &first, Local::Saved)
    else {
        panic!("missing continuation");
    };
    assert_eq!(cursor, "next");
    assert_eq!(
        request,
        Dispatch {
            ordinal: 2,
            ..FIRST
        }
    );
    assert_eq!(
        run.apply(request, Access::Current, &last, Local::ConflictSaved),
        Step::Complete("fixed")
    );
    assert_eq!(run.reads.known.len(), 2);
    assert_eq!(
        run.apply(request, Access::Current, &last, Local::Saved),
        Step::Discard
    );
}

#[test]
fn late_or_foreign_pages_cannot_claim_a_record_or_finish_the_batch() {
    let first = response("first", Some("next"), "fixed");
    let stale = response("foreign", None, "fixed");
    let current = response("second", None, "fixed");
    let mut run = snapshot(2);
    let request = advance(&mut run, FIRST, &first);
    let other = Dispatch {
        batch: BatchId(8),
        ..request
    };
    for ticket in [FIRST, other] {
        assert_eq!(
            run.apply(ticket, Access::Current, &stale, Local::Saved),
            Step::Discard
        );
        assert_eq!(run.reads.known.len(), 1);
    }
    assert_eq!(
        run.apply(request, Access::Current, &current, Local::Saved),
        Step::Complete("fixed")
    );
    assert!(run.reads.known.contains_key(&RecordId("second")));
}

#[test]
fn loss_of_access_or_restore_retires_the_dispatch() {
    let body = response("first", Some("next"), "fixed");
    for (access, local, expected) in [
        (Access::Withdrawn, Local::Saved, Step::Stop),
        (Access::Restored, Local::ConflictSaved, Step::PairAgain),
    ] {
        let mut run = snapshot(2);
        assert_eq!(run.apply(FIRST, access, &body, local), expected);
        assert_eq!(
            run.apply(FIRST, Access::Current, &body, Local::Saved),
            Step::Discard
        );
        assert!(run.reads.known.is_empty());
    }
}

#[test]
fn budget_exhaustion_cannot_reserve_the_last_id() {
    let first = response("first", Some("next"), "fixed");
    let middle = response("middle", Some("another"), "fixed");
    let last = response("last", None, "fixed");
    for (budget, page) in [(0, &last), (1, &first)] {
        let mut run = snapshot(budget);
        assert_eq!(
            run.apply(FIRST, Access::Current, page, Local::Saved),
            Step::Limit
        );
        assert!(run.reads.known.is_empty());
    }
    let mut run = snapshot(2);
    let request = advance(&mut run, FIRST, &first);
    assert_eq!(
        run.apply(request, Access::Current, &middle, Local::Saved),
        Step::Limit
    );
    assert_eq!(run.reads.known.len(), 1);
}

#[test]
fn every_snapshot_page_keeps_the_first_watermark_and_all_cursors() {
    let first = response("first", Some("c2"), "fixed");
    let middle = response("second", Some("c3"), "fixed");
    let mut malformed = response("third", None, "fixed").0;
    malformed["items"][0]["fields"] = json!({"name":"archived"});
    for bad in [
        response("third", None, "different"),
        response("third", Some("c2"), "fixed"),
        response("third", Some("c3"), "fixed"),
        changed(&malformed),
    ] {
        let mut run = snapshot(4);
        let mut ticket = FIRST;
        for page in [&first, &middle] {
            ticket = advance(&mut run, ticket, page);
        }
        assert_eq!(
            run.apply(ticket, Access::Current, &bad, Local::Saved),
            Step::Discard
        );
        assert_eq!(run.reads.known.len(), 2);
    }
}

#[test]
fn changes_use_the_last_watermark_and_cannot_loop_to_the_start() {
    let first = response("first", Some("more"), "temporary");
    let cycle = response("second", Some("start"), "later");
    let last = response("second", None, "later");
    for (reply, result, count) in [
        (&cycle, Step::Discard, 1),
        (&last, Step::Complete("later"), 2),
    ] {
        let mut run = Batch::changes(ReadSet::new(SELECTED), FIRST.batch, 3, "start");
        let Step::Continue { request, cursor } =
            run.apply(FIRST, Access::Current, &first, Local::Saved)
        else {
            panic!("missing continuation");
        };
        assert_eq!(cursor, "more");
        assert_eq!(
            run.apply(request, Access::Current, reply, Local::Saved),
            result
        );
        assert_eq!(run.reads.known.len(), count);
    }
}

#[test]
fn unchanged_watermark_does_not_make_another_batch_current() {
    let idle = response("first", None, "same");
    let mut run = Batch::changes(ReadSet::new(SELECTED), BatchId(8), 1, "same");
    assert_eq!(
        run.apply(FIRST, Access::Current, &idle, Local::Saved),
        Step::Discard
    );
    assert!(run.reads.known.is_empty());
    let current = Dispatch {
        batch: BatchId(8),
        ..FIRST
    };
    assert_eq!(
        run.apply(current, Access::Current, &idle, Local::Saved),
        Step::Complete("same")
    );
}

#[test]
fn a_new_change_batch_keeps_the_snapshot_namespace() {
    let first = response("first", None, "start");
    let mut conflicting = response("first", None, "end").0;
    conflicting["items"][0]["kind"] = json!("lot");
    let unconfirmed = response("unconfirmed", None, "end");
    conflicting["items"]
        .as_array_mut()
        .unwrap()
        .insert(0, unconfirmed.0["items"][0].clone());
    let conflict = changed(&conflicting);
    let mut run = snapshot(1);
    let Step::Complete(from) = run.apply(FIRST, Access::Current, &first, Local::Saved) else {
        panic!("missing watermark");
    };
    let next = Dispatch {
        batch: BatchId(8),
        ..FIRST
    };
    let mut changes = Batch::changes(run.reads, next.batch, 1, from);
    assert_eq!(
        changes.apply(next, Access::Current, &conflict, Local::Volatile),
        Step::Discard
    );
    assert_eq!(
        changes.apply(next, Access::Current, &conflict, Local::Saved),
        Step::Discard
    );
    assert_eq!(changes.reads.known.len(), 1);
    assert!(matches!(
        changes.reads.known.get(&RecordId("first")),
        Some(Kind::Object)
    ));
    assert_eq!(
        changes.apply(next, Access::Current, &unconfirmed, Local::Saved),
        Step::Complete("end")
    );
}

#[test]
fn a_late_denial_cannot_retire_a_newer_dispatch() {
    let first = response("first", Some("more"), "fixed");
    let last = response("last", None, "fixed");
    let mut run = snapshot(2);
    let second = advance(&mut run, FIRST, &first);
    for (access, result) in [
        (Access::Withdrawn, Step::Stop),
        (Access::Restored, Step::PairAgain),
    ] {
        assert_eq!(run.apply(FIRST, access, &first, Local::Saved), result);
    }
    assert_eq!(
        run.apply(second, Access::Current, &last, Local::Saved),
        Step::Complete("fixed")
    );
}

#[test]
fn the_held_page_can_be_saved_without_accepting_another_page_in_its_place() {
    let first = response("first", Some("more"), "fixed");
    let other = response("foreign", None, "fixed");
    let mut run = snapshot(2);
    assert_eq!(
        run.apply(FIRST, Access::Current, &first, Local::Volatile),
        Step::Hold
    );
    assert_eq!(
        run.apply(FIRST, Access::Current, &other, Local::Saved),
        Step::Discard
    );
    assert!(run.reads.known.is_empty());
    let second = advance(&mut run, FIRST, &first);
    assert_eq!(
        run.apply(second, Access::Current, &other, Local::Saved),
        Step::Complete("fixed")
    );
    assert_eq!(run.reads.known.len(), 2);
}

#[test]
fn marker_errors_precede_limits_and_neither_spends_the_last_page() {
    let first = response("first", Some("here"), "fixed");
    let cycle = response("cycle", Some("here"), "fixed");
    let drift = response("drift", Some("more"), "changed");
    let extra = response("extra", Some("more"), "fixed");
    let last = response("last", None, "fixed");
    let mut run = snapshot(2);
    let request = advance(&mut run, FIRST, &first);
    for (page, result) in [
        (&cycle, Step::Discard),
        (&drift, Step::Discard),
        (&extra, Step::Limit),
    ] {
        assert_eq!(
            run.apply(request, Access::Current, page, Local::Volatile),
            result
        );
    }
    assert_eq!(
        run.apply(request, Access::Current, &last, Local::Saved),
        Step::Complete("fixed")
    );
    assert_eq!(run.reads.known.len(), 2);
}

#[test]
fn conflicting_kinds_in_one_page_never_block_a_valid_replacement() {
    let valid = response("first", None, "start");
    let mut body = response("first", None, "start").0;
    body["items"][0]["kind"] = json!("lot");
    body["items"]
        .as_array_mut()
        .unwrap()
        .push(valid.0["items"][0].clone());
    let conflict = changed(&body);
    let mut run = snapshot(1);
    assert_eq!(
        run.apply(FIRST, Access::Current, &conflict, Local::Volatile),
        Step::Discard
    );
    assert!(run.reads.known.is_empty());
    assert_eq!(
        run.apply(FIRST, Access::Current, &valid, Local::Saved),
        Step::Complete("start")
    );
}
```
