# Applying inventory pages in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Read envelopes](raw-reads.md) · [Sequence tests](page-cases.md) · [Shared comparison](page-matrix.md)

## Conditions for progress

Use the [bounded read procedure](raw-reads.md) on synthetic responses.
Each batch belongs to one authorised subscription and selection. Its caller
assigns a fresh local batch ID even when a refresh repeats the watermark.
The page number distinguishes requests within a batch. Keep both local.
The test supplies checked access outcomes for the specified dispatch and
a separate indication of local durability. Expiry stands for an already
validated cursor expiry. No raw error or untrusted header can supply it here.

Follow the [stopped read decisions](../0.1.0-draft.2/page-recovery.md).
A denial or restore only retires the corresponding active dispatch.
A late decision cannot stop its successor. Preserve the previous record
namespace through a refresh. Check every marker and the entire page in
a separate read set before holding it or committing any record kind.
Compare kinds with prior batches as well as within a page.

A volatile page stays available for local completion. Only the same
immutable reply object can be confirmed in this in-memory trial. Recheck
access on confirmation. Keep the last confirmed state after a failure.
Retire the current request on expiry, withdrawal, restore or success.
Only a recorded conflict or a durable save can advance the cursor.
The first snapshot page fixes its watermark. In changes, follow each
continuation and take the final page's watermark for the next refresh.

The budget is a test input. The maximum ordinal fits its type because
another request requires at least one remaining page. No subscription,
persistent store, request, token or deadline is created by the trial.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Keep raw page results bound to one outstanding synthetic dispatch.

#[path = "page_cases.rs"]
mod cases;
#[path = "page_matrix.rs"]
mod matrix;

use super::super::ReadSet;
use super::Reply;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct BatchId(u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Dispatch {
    batch: BatchId,
    ordinal: u8,
}

#[derive(Clone, Copy)]
enum Access {
    Current,
    Withdrawn,
    Restored,
}

#[derive(Clone, Copy)]
enum Local {
    Volatile,
    Saved,
    ConflictSaved,
}

#[derive(Debug, Eq, PartialEq)]
enum Step<'a> {
    Continue { request: Dispatch, cursor: &'a str },
    Complete(&'a str),
    Discard,
    Limit,
    Restart,
    Hold,
    Stop,
    PairAgain,
}

#[derive(Clone, Copy)]
enum Input<'a> {
    Expired,
    Page(&'a Reply, Local),
}

enum Source<'a> {
    Snapshot { fixed: Option<&'a str> },
    Changes,
}

struct Batch<'a> {
    reads: ReadSet<'a>,
    source: Source<'a>,
    active: Option<Dispatch>,
    visited: Vec<&'a str>,
    remaining: u8,
    held: Option<&'a Reply>,
}

impl<'a> Batch<'a> {
    fn snapshot(reads: ReadSet<'a>, batch: BatchId, remaining: u8) -> Self {
        Self {
            reads,
            source: Source::Snapshot { fixed: None },
            active: Some(Dispatch { batch, ordinal: 1 }),
            visited: Vec::new(),
            remaining,
            held: None,
        }
    }

    fn changes(reads: ReadSet<'a>, batch: BatchId, remaining: u8, from: &'a str) -> Self {
        Self {
            source: Source::Changes,
            visited: vec![from],
            ..Self::snapshot(reads, batch, remaining)
        }
    }

    fn retire(&mut self, ticket: Dispatch) {
        if self.active == Some(ticket) {
            self.active = None;
            self.held = None;
        }
    }

    fn apply(
        &mut self,
        ticket: Dispatch,
        access: Access,
        reply: &'a Reply,
        local: Local,
    ) -> Step<'a> {
        self.receive(ticket, access, Input::Page(reply, local))
    }

    fn receive(&mut self, ticket: Dispatch, access: Access, input: Input<'a>) -> Step<'a> {
        let Some(active) = self.active else {
            return Step::Discard;
        };
        match access {
            Access::Withdrawn => {
                self.retire(ticket);
                return Step::Stop;
            }
            Access::Restored => {
                self.retire(ticket);
                return Step::PairAgain;
            }
            Access::Current => {}
        }
        if active != ticket {
            return Step::Discard;
        }
        let Input::Page(reply, local) = input else {
            self.retire(ticket);
            return Step::Restart;
        };
        if self.held.is_some_and(|held| !std::ptr::eq(held, reply)) {
            return Step::Discard;
        }
        let fixed = match self.source {
            Source::Snapshot { fixed } => fixed,
            Source::Changes => None,
        };
        let Some(markers) = reply.markers(fixed, &self.visited) else {
            return Step::Discard;
        };
        let mut pending = ReadSet::new(self.reads.selected);
        if !pending.page(&reply.0)
            || pending
                .known
                .iter()
                .any(|(id, kind)| self.reads.known.get(id).is_some_and(|prior| prior != kind))
        {
            return Step::Discard;
        }
        if self.remaining == 0 || (self.remaining == 1 && markers.next.is_some()) {
            return Step::Limit;
        }
        match local {
            Local::Volatile => {
                self.held = Some(reply);
                return Step::Hold;
            }
            Local::Saved | Local::ConflictSaved => {}
        }
        self.reads.known.extend(pending.known);
        self.retire(ticket);
        let Some(cursor) = markers.next else {
            return Step::Complete(markers.after);
        };
        if let Source::Snapshot { fixed } = &mut self.source {
            *fixed = Some(markers.after);
        }
        self.remaining -= 1;
        self.visited.push(cursor);
        // A continuation needs a spare page in the original u8 budget.
        let request = Dispatch {
            ordinal: ticket.ordinal + 1,
            ..ticket
        };
        self.active = Some(request);
        Step::Continue { request, cursor }
    }
}
```
