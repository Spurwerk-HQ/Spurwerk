# Third-page decisions in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Page sequence](page-batch.md) · [Reference cases](../0.1.0-draft.2/comparison-checks.md#pages) · [Joint comparison](comparison-suite.md)

## Repeat the service comparison

Use the same 160 positions as the [single-page model](../0.1.0-draft.2/pages-trial.md).
Here the first two pages actually pass through the bounded read checks
before each third dispatch. Use three or four pages per batch. For each
snapshot and change batch, compare the eight replies under five access
and dispatch conditions. Require the exact ordered service output and
check how many record IDs remain after every decision. The separate
expiry case covers a late expiry and an expiry during a local hold.

The standalone run compares with the fixed rows. The joint run checks
both the decoded model and the page sequence against the same Depot
output. No additional service operation or permission is involved.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare third-page decisions with both clients and the Depot fixture.

use std::io::{self, Write as _};

use super::super::super::{ReadSet, SELECTED};
use super::cases::{FIRST, advance, response, snapshot};
use super::{Access, Batch, BatchId, Dispatch, Input, Local, Source, Step};

fn marker(step: Step<'_>, source: &Source<'_>) -> char {
    match step {
        Step::Discard => 'R',
        Step::Hold => 'H',
        Step::PairAgain => 'G',
        Step::Stop => 'D',
        Step::Limit => 'L',
        Step::Restart => 'X',
        Step::Complete("watermark") => 'B',
        Step::Complete("later") => 'Z',
        Step::Continue { cursor: "more", .. } => match source {
            Source::Snapshot {
                fixed: Some("watermark"),
            } => 'N',
            Source::Changes => 'C',
            Source::Snapshot { .. } => panic!("changed snapshot watermark"),
        },
        other @ (Step::Continue { .. } | Step::Complete(_)) => {
            panic!("unexpected page decision {other:?}")
        }
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Snapshot,
    Changes,
}

#[test]
fn page_matrix() -> io::Result<()> {
    let first = response("first", Some("previous"), "watermark");
    let second = response("second", Some("here"), "watermark");
    let final_page = response("third", None, "watermark");
    let conflict = response("third", None, "later");
    let more = response("third", Some("more"), "watermark");
    let drift = response("third", Some("more"), "later");
    let current = response("third", Some("here"), "watermark");
    let earlier = response("third", Some("previous"), "watermark");
    let inputs = [
        Input::Expired,
        Input::Page(&final_page, Local::Volatile),
        Input::Page(&final_page, Local::Saved),
        Input::Page(&conflict, Local::ConflictSaved),
        Input::Page(&more, Local::Saved),
        Input::Page(&drift, Local::Saved),
        Input::Page(&current, Local::Saved),
        Input::Page(&earlier, Local::Saved),
    ];
    let mut trace = String::new();
    let active = Dispatch {
        ordinal: 3,
        ..FIRST
    };
    let late = Dispatch {
        ordinal: 2,
        ..FIRST
    };
    let other = Dispatch {
        batch: BatchId(8),
        ..active
    };
    for (mode, budget, row) in [
        (Mode::Snapshot, 4, "XHBRNRRR"),
        (Mode::Snapshot, 3, "XHBRLRRR"),
        (Mode::Changes, 4, "XHBZCCRR"),
        (Mode::Changes, 3, "XHBZLLRR"),
    ] {
        for (access, ticket, reference) in [
            (Access::Current, active, row),
            (Access::Withdrawn, active, "DDDDDDDD"),
            (Access::Restored, active, "GGGGGGGG"),
            (Access::Current, late, "RRRRRRRR"),
            (Access::Current, other, "RRRRRRRR"),
        ] {
            for (input, expected) in inputs.into_iter().zip(reference.chars()) {
                let mut run = match mode {
                    Mode::Snapshot => snapshot(budget),
                    Mode::Changes => {
                        Batch::changes(ReadSet::new(SELECTED), FIRST.batch, budget, "watermark")
                    }
                };
                let request = advance(&mut run, FIRST, &first);
                assert_eq!(advance(&mut run, request, &second), active);
                let step = run.receive(ticket, access, input);
                let saved = matches!(step, Step::Continue { .. } | Step::Complete(_));
                let result = marker(step, &run.source);
                assert_eq!(result, expected, "position {}", trace.len() + 1);
                assert_eq!(run.reads.known.len(), 2 + usize::from(saved));
                trace.push(result);
            }
        }
    }
    assert_eq!(trace.len(), 160);
    writeln!(io::stdout().lock(), "pages-v1 {trace}")
}

#[test]
fn expiry_can_only_retire_the_current_dispatch() {
    let first = response("first", Some("more"), "fixed");
    let last = response("last", None, "fixed");
    let mut run = snapshot(2);
    let next = advance(&mut run, FIRST, &first);
    assert_eq!(
        run.receive(FIRST, Access::Current, Input::Expired),
        Step::Discard
    );
    assert_eq!(
        run.apply(next, Access::Current, &last, Local::Volatile),
        Step::Hold
    );
    assert_eq!(
        run.receive(next, Access::Current, Input::Expired),
        Step::Restart
    );
    assert_eq!(
        run.apply(next, Access::Current, &last, Local::Saved),
        Step::Discard
    );
    assert_eq!(run.reads.known.len(), 1);
}
```
