# Search and continuation checks for draft.2

> **Doc type:** Living spec — isolated checks for #124. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Request rules](README.md#requests-and-responses) · [Page trial](pages-trial.md) · [Joint comparison](comparison-suite.md#compare-the-clients)

## Decisions

The [parameter check](wire-check/README.md#request-parameters-and-file-responses)
verifies individual definitions. A search term and cursor can each satisfy
[OpenAPI](openapi.json) yet be invalid together. Check the decoded pair
against the next read. An initial browse omits both parameters. An initial
search supplies only a term. Further reads supply only the expected cursor
on the appropriate endpoint. Carry the filter in the subscription.

Exercise these axes in order, changing the last one fastest.

| Axis | Order |
|---|---|
| Position | Initial read, second snapshot page, first change read after durable handover |
| Endpoint | Records, changes |
| Search | Absent, empty, one letter, 120 supplementary characters, 121 letters, 60 pairs of a letter and combining mark, the same pairs plus one letter |
| Cursor | Absent, snapshot continuation, change watermark |

Only positions 1, 7, 10, 16, 44 and 108 in the one-based sequence allow
a request. Reverse the two marker identities for the headless model.
The client and Depot each emit 126 decisions without query text.
The [length constraints](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.3.1)
in [OpenAPI 3.2.1](https://spec.openapis.org/oas/v3.2.1.html#schema-object)
count characters of the decoded value. Checked 23 December 2026.
The trial uses valid Unicode scalar values. Transport decoding, authority
and the actual binding of the filter to an opaque cursor need separate checks.

## Reproduction

Follow the [isolated page procedure](pages-trial.md#reproduction).
Save the block as `tests/pages/query.rs` and add `#[path = "pages/query.rs"]`
and `mod query;` on separate lines in `tests/pages.rs`. Run the
[joint comparison](comparison-checks.md#run-both-comparisons) against
[Depot #1](https://github.com/Spurwerk-HQ/Spurwerk-Depot/pull/1).
The model uses no external input or connection.

On 23 December 2026 all ten altered examples failed the comparison with
the six allowed positions. They accepted mixed selectors, changed either
length bound, counted bytes or UTF-16 units, reversed marker equality,
changed the snapshot endpoint, permitted a repeated filter on changes,
accepted a cursor during initial browsing or reused the snapshot after
handover. The original passed again and matched Depot.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decoded search and continuation choices before each synthetic read.

use std::io::{self, Write as _};

use super::{Access, Batch, Dispatch, Local, Marker, Outcome, Read, Subscription};

#[derive(Clone, Copy)]
enum Endpoint {
    Records,
    Changes,
}

fn matches(
    expected: Option<Read>,
    endpoint: Endpoint,
    term: Option<&str>,
    cursor: Option<Marker>,
) -> bool {
    match (expected, endpoint, term, cursor) {
        (None, Endpoint::Records, None, None) => true,
        (None, Endpoint::Records, Some(text), None) => (1..=120).contains(&text.chars().count()),
        (Some(Read::Snapshot { from, .. }), Endpoint::Records, None, Some(token))
        | (Some(Read::Changes(from)), Endpoint::Changes, None, Some(token)) => from == token,
        _ => false,
    }
}

fn decisions(subscription: Subscription, next: Marker, watermark: Marker) -> io::Result<String> {
    let dispatch = Dispatch {
        subscription,
        serial: 2,
    };
    let second = Batch {
        active: dispatch,
        read: Read::Snapshot {
            from: next,
            fixed: watermark,
        },
        earlier: &[],
        remaining: 1,
    };
    let reply = super::page(None, watermark, Local::Committed);
    let Outcome::Fetch(changes) = second.review(Access::Current, dispatch, reply) else {
        return Err(io::Error::other("expected the first change request"));
    };

    let supplementary = "\u{1f682}".repeat(120);
    let oversized = "a".repeat(121);
    let decomposed = "a\u{0308}".repeat(60);
    let extra = format!("{decomposed}x");
    let terms = [
        None,
        Some(""),
        Some("a"),
        Some(supplementary.as_str()),
        Some(oversized.as_str()),
        Some(decomposed.as_str()),
        Some(extra.as_str()),
    ];
    let mut trace = String::new();
    for read in [None, Some(second.read), Some(changes)] {
        for endpoint in [Endpoint::Records, Endpoint::Changes] {
            for term in terms {
                for cursor in [None, Some(next), Some(watermark)] {
                    let allowed = matches(read, endpoint, term, cursor);
                    trace.push(if allowed { 'A' } else { '-' });
                }
            }
        }
    }
    Ok(trace)
}

#[test]
fn page_queries() -> io::Result<()> {
    let desktop = decisions(super::ACTIVE.subscription, super::HERE, super::WATERMARK)?;
    let headless = decisions(Subscription(2), super::WATERMARK, super::HERE)?;
    assert_eq!(desktop, headless);
    assert_eq!(desktop.len(), 126);
    for (index, actual) in desktop.chars().enumerate() {
        let expected = match index + 1 {
            1 | 7 | 10 | 16 | 44 | 108 => 'A',
            _ => '-',
        };
        assert_eq!(actual, expected, "page query {}", index + 1);
    }
    writeln!(io::stdout().lock(), "page-queries-v1 {desktop}")
}
```
