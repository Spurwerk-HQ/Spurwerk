# Projected record checks

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Read envelopes](raw-reads.md) · [Run the checks](comparison-setup.md#run)

Run these eight cases in the same temporary target as the [value
checks](read-fields.md). Test both single previews and the last position
on a full page. Use the projected archive marker for the other 99 entries.
A failed page must return no markers and retain the prior selection.
The valid controls prevent rejection of an entire group from passing
as a field check. These inputs are local synthetic data.

## Equipment count matrix

Use one [digit rule](README.md#equipment-counts) for the single preview,
record 100, article creation and object editing. Each route checks the
three fields individually. For each field try 0 through 256 inclusive,
then 18 more tokens including a sign, a quoted number, a non-ASCII digit,
a fraction near an integer and an exponent. Replace only the named marker
in the serialised body. Check all 825 cases per route without issuing a
grant. A rejected read must leave the set of known records empty.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exercise complete previews and the last record of a full page.

use serde_json::{Value, json};

use super::super::{ReadSet, SELECTED};
use super::{PAGE_LIMIT, RECORD, TAG, TARGET};
use crate::review;

fn record(fields: &Value) -> Value {
    let mut body = super::sample(RECORD).0;
    body["item"]["fields"] = fields.clone();
    body
}

fn refuse(fields: &Value) {
    let mut body = record(fields);
    super::rejected_preview(&super::changed(&body), TARGET, TAG);
    super::rejected_page(&super::changed(&review::full_page(body["item"].take())));
}

fn accept(fields: &Value) {
    let mut body = record(fields);
    let valid = super::changed(&body);
    assert!(valid.preview(&mut ReadSet::new(SELECTED), TARGET, TAG));
    let page = super::changed(&review::full_page(body["item"].take()));
    let mut reads = ReadSet::new(SELECTED);
    assert!(page.page(&mut reads, None, &[]).is_some());
    assert_eq!(reads.known.len(), PAGE_LIMIT);
}

#[test]
fn check_every_field_before_recording_a_page() {
    for fields in [
        json!({"command":null}),
        json!({"command":"unavailable"}),
        json!({"name":null}),
        json!({"name":""}),
        json!({"number":42}),
        json!({"notes":"x".repeat(2049)}),
        json!({"category":"engine"}),
        json!({"articleId":"has space"}),
        json!({"placements":null}),
        json!({"definitionVersion":null}),
        json!({"valueType":"decimal"}),
    ] {
        refuse(&fields);
    }
    accept(&json!({"name":"\u{1f682}".repeat(120),"number":"00042","notes":null}));
    refuse(&json!({"name":"\u{1f682}".repeat(121)}));
}

#[test]
fn measurement_sources_positions_and_clearances_are_checked_together() {
    let source = super::sample(RECORD).0;
    let fields = &source["item"]["fields"];
    accept(fields);
    for (pointer, value) in [
        ("/endA/point", json!("")),
        ("/overBuffers/mm", json!("0")),
        ("/overCouplings/source", json!("guess")),
        ("/lowered/origin", json!("other")),
        ("/raised/0/working", json!("absent")),
        ("/openings/0/position", json!("high")),
        ("/openings/0/sections/0/widthMm", json!("0.001")),
        ("/openings/3/track/radiusMm", json!("0.000")),
        ("/openings/3/track/included", json!(1)),
        ("/openings/0/marginRightMm", json!("1e2")),
    ] {
        let mut dimensions = fields["dimensions"].clone();
        *dimensions.pointer_mut(pointer).unwrap() = value;
        refuse(&json!({"dimensions":dimensions}));
    }
}

#[test]
fn prices_and_calendar_values_fail_together_with_the_record() {
    for fields in [
        json!({"purchase":{"price":{"amount":1,"currency":"EUR"}}}),
        json!({"purchase":{"discount":{"amount":"0.001","currency":"EUR"}}}),
        json!({"purchase":{"shipping":{"amount":"0.50","currency":"JPY"}}}),
        json!({"purchase":{"serviceCosts":[{"entryId":"s1","cost":null}]}}),
        json!({"purchase":{"serviceCosts":"none"}}),
        json!({"purchase":{"purchased":"2026-02-29"}}),
        json!({"warranty":{"end":"2026-04-01"}}),
        json!({"warranty":{"provider":"p","start":"2026-02-01","end":"2026-01-31"}}),
        json!({"warranty":{"provider":"p","extensions":[{"until":"2027-01-01"}]}}),
        json!({"maintenance":[{"entryId":"m","day":"2024-02-29","work":"test","due":"2026-04-31"}]}),
    ] {
        refuse(&fields);
    }
    accept(
        &json!({"purchase":{"price":{"amount":"0.001","currency":"KWD"}},
        "warranty":{"provider":"p","extensions":[{"until":"2028-02-29","terms":"ok"}]}}),
    );
}

#[test]
fn list_entries_require_their_own_keys_and_limits() {
    for fields in [
        json!({"custom":[{"definition":"fan","version":"v6","value":"1"}]}),
        json!({"custom":[{"definition":"fan","version":"v7","value":"1.0001"}]}),
        json!({"photos":[{"fileId":"ok","caption":"sample","path":"local"}]}),
        json!({"documents":[]}),
        json!({"receipts":vec!["id";33]}),
        json!({"warrantyFiles":["one",null]}),
        json!({"available":{"amount":"1.0","unit":"piece"}}),
        json!({"movements":[{"from":"a","to":"b","quantity":{"amount":"0","unit":"mm"}}]}),
    ] {
        refuse(&fields);
    }
    accept(
        &json!({"custom":[{"definition":"fan","version":"v7","value":"1.125"}],
        "available":{"amount":"0","unit":"piece"},"receipts":vec!["id";32],
        "movements":[{"from":"a","to":"b","quantity":{"amount":"0.001","unit":"m"}}]}),
    );
}

#[test]
fn technical_counts_and_lists_stay_in_range() {
    for technical in [
        json!({}),
        json!({"drive":"ready"}),
        json!({"unlisted":null}),
        json!({"gaugeMm":"01"}),
        json!({"axles":0}),
        json!({"bogies":256}),
        json!({"tractionTyres":1.1}),
        json!({"protocols":vec!["DCC";33]}),
        json!({"functions":["lights", ""]}),
    ] {
        refuse(&json!({"technical":technical}));
    }
    accept(
        &json!({"technical":{"drive":"prepared","axles":255,"bogies":0,
        "tractionTyres":0,"functions":vec!["lights";128]}}),
    );
}

#[test]
fn placements_and_definition_metadata_follow_the_kind_even_on_clear() {
    let mut lot = super::sample(include_str!("../../examples/placements.json")).0;
    lot["item"]["fields"]["balance"]["amount"] = json!("11");
    super::rejected_preview(&super::changed(&lot), "lot-9", TAG);
    super::rejected_page(&super::changed(&review::full_page(lot["item"].take())));

    for (kind, fields) in [
        ("lot", json!({"placements":[]})),
        ("lot", json!({"placements":null})),
        (
            "definition",
            json!({"definitionVersion":"v1","valueType":"decimal"}),
        ),
        ("definition", json!({"valueType":null})),
    ] {
        let mut valid = record(&fields);
        valid["item"]["kind"] = json!(kind);
        assert!(super::changed(&valid).preview(&mut ReadSet::new(SELECTED), TARGET, TAG));
        refuse(&fields);
    }
}

#[test]
fn invalid_nested_data_keeps_an_existing_selection_intact() {
    let prior = super::sample(RECORD);
    let mut body = record(&json!({"purchase":{"serviceCosts":[{"entryId":"s1",
        "cost":{"amount":"0.001","currency":"EUR"}}]}}));
    body["item"]["record"] = json!("new-id");
    let wrong = super::changed(&review::full_page(body["item"].take()));
    let mut reads = ReadSet::new(SELECTED);
    assert!(prior.preview(&mut reads, TARGET, TAG));
    assert_eq!(wrong.page(&mut reads, None, &[]), None);
    assert_eq!(reads.known.len(), 1);
    assert!(reads.known.contains_key(&super::RecordId(TARGET)));
}

/// Exercises each spelling at the single marked position in a synthetic body.
pub(super) fn check_counts(key: &str, body: &Value, mut accepts: impl FnMut(&[u8]) -> bool) {
    const INVALID: [&str; 18] = [
        "-1",
        "-0",
        "+2",
        "02",
        "2.0",
        "2e0",
        "2E+0",
        "1.999999999999999999",
        "2.000000000000000001",
        "0.0",
        "0e0",
        "\"2\"",
        "null",
        "true",
        "{}",
        "[]",
        "２",
        "256.0",
    ];
    let template = body.to_string();
    let marker = format!(r#""{key}":"COUNT""#);
    assert_eq!(template.matches(&marker).count(), 1);
    let mut probe = |token: &str| {
        let message = template.replace(&marker, &format!(r#""{key}":{token}"#));
        accepts(message.as_bytes())
    };
    let minimum = match key {
        "axles" => 1,
        "bogies" | "tractionTyres" => 0,
        _ => panic!("unexpected equipment field"),
    };
    for count in 0..=256 {
        let expected = (minimum..=255).contains(&count);
        assert_eq!(probe(&count.to_string()), expected, "{key} {count}");
    }
    for token in INVALID {
        assert!(!probe(token), "{key} {token}");
    }
}

#[test]
fn technical_counts_use_unsigned_digit_tokens() {
    for key in ["axles", "bogies", "tractionTyres"] {
        let mut record = record(&json!({"technical":{(key):"COUNT"}}));
        check_counts(key, &record, |bytes| {
            let Some(reply) = super::Reply::decode(super::OK, bytes) else {
                return false;
            };
            let mut reads = ReadSet::new(SELECTED);
            let accepted = reply.preview(&mut reads, TARGET, TAG);
            assert_eq!(reads.known.len(), usize::from(accepted));
            accepted
        });
        let page = review::full_page(record["item"].take());
        check_counts(key, &page, |bytes| {
            let Some(reply) = super::Reply::decode(super::OK, bytes) else {
                return false;
            };
            let mut reads = ReadSet::new(SELECTED);
            let accepted = reply.page(&mut reads, None, &[]).is_some();
            assert_eq!(reads.known.len(), if accepted { PAGE_LIMIT } else { 0 });
            accepted
        });
    }
}
```
