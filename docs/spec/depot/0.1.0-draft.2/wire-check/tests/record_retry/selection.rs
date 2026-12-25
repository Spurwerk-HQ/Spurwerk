// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bind decoded examples to one confirmed inventory and its record namespace.

use std::collections::BTreeMap;

use serde_json::{Value, json};

#[derive(Clone, Copy)]
/// Confirmed service, inventory and restore generation of this comparison.
pub(super) struct Selection<'a> {
    instance: &'a str,
    inventory: &'a str,
    generation: &'a str,
}

/// Fixed selection independent of the embedded examples.
pub(super) const SELECTED: Selection<'static> = Selection {
    instance: "test-site",
    inventory: "sample-ho",
    generation: "g1",
};

impl Selection<'_> {
    /// Requires all four version and identity fields to agree exactly.
    pub(super) fn matches(self, body: &Value) -> bool {
        let context = &body["context"];
        context["version"] == "0.1.0-draft.2"
            && context["instance"] == self.instance
            && context["inventory"] == self.inventory
            && context["generation"] == self.generation
    }
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct RecordId<'a>(&'a str);

#[derive(Clone, Copy, Eq, PartialEq)]
enum Kind {
    Article,
    Object,
    Lot,
    Location,
    Definition,
}

impl Kind {
    fn of(item: &Value) -> Option<Self> {
        match item["kind"].as_str()? {
            "article" => Some(Self::Article),
            "object" => Some(Self::Object),
            "lot" => Some(Self::Lot),
            "location" => Some(Self::Location),
            "definition" => Some(Self::Definition),
            _ => None,
        }
    }
}

struct ReadSet<'a> {
    selected: Selection<'a>,
    known: BTreeMap<RecordId<'a>, Kind>,
}

impl<'a> ReadSet<'a> {
    fn new(selected: Selection<'a>) -> Self {
        Self {
            selected,
            known: BTreeMap::new(),
        }
    }

    fn preview(&mut self, body: &'a Value, target: RecordId<'_>) -> bool {
        let item = &body["item"];
        self.selected.matches(body)
            && item["record"] == target.0
            && self.observe(core::slice::from_ref(item))
    }

    fn page(&mut self, body: &'a Value) -> bool {
        self.selected.matches(body)
            && body["items"]
                .as_array()
                .is_some_and(|items| self.observe(items))
    }

    fn observe(&mut self, items: &'a [Value]) -> bool {
        let mut pending = BTreeMap::new();
        for item in items {
            let (Some(id), Some(kind)) = (item["record"].as_str(), Kind::of(item)) else {
                return false;
            };
            let id = RecordId(id);
            if self.known.get(&id).is_some_and(|prior| *prior != kind)
                || pending.insert(id, kind).is_some_and(|prior| prior != kind)
            {
                return false;
            }
        }
        self.known.extend(pending);
        true
    }
}

#[test]
fn the_twelve_inventory_examples_belong_to_the_confirmed_selection() {
    for sample in [
        include_str!("../../../examples/create.json"),
        include_str!("../../../examples/edit.json"),
        include_str!("../../../examples/stock.json"),
        include_str!("../../../examples/receipt.json"),
        include_str!("../../../examples/upload.json"),
        include_str!("../../../examples/record.json"),
        include_str!("../../../examples/cleared.json"),
        include_str!("../../../examples/placements.json"),
        include_str!("../../../examples/wagon.json"),
        include_str!("../../../examples/read-private.json"),
        include_str!("../../../examples/page.json"),
        include_str!("../../../examples/mixed-history.json"),
    ] {
        let mut body: Value = serde_json::from_str(sample).unwrap();
        assert!(SELECTED.matches(&body));
        for (field, wrong) in [
            ("version", "0.1.0-draft.1"),
            ("instance", "test-Site"),
            ("inventory", "sample-HO"),
            ("generation", "G1"),
        ] {
            let saved = core::mem::replace(&mut body["context"][field], Value::from(wrong));
            assert!(!SELECTED.matches(&body), "accepted changed {field}");
            body["context"][field] = saved;
        }
    }
}

#[test]
fn only_a_matching_preview_can_establish_the_kind_across_pages() {
    let preview: Value =
        serde_json::from_str(include_str!("../../../examples/record.json")).unwrap();
    let mut page: Value =
        serde_json::from_str(include_str!("../../../examples/page.json")).unwrap();
    let mut other = page.clone();
    other["items"][0]["kind"] = json!("article");
    let mut restored = page.clone();
    restored["context"]["generation"] = json!("g2");
    page["items"][0]["revision"] = json!("r4");

    let mut intervening = page.clone();
    intervening["items"][0]["record"] = json!("wagon-1");
    let mut reads = ReadSet::new(SELECTED);
    assert!(!reads.preview(&preview, RecordId("Vehicle-17")));
    let mut different = ReadSet::new(Selection {
        inventory: "other",
        ..SELECTED
    });
    assert!(!different.preview(&preview, RecordId("vehicle-17")));
    assert!(different.known.is_empty());
    assert!(!reads.page(&restored));
    assert!(reads.known.is_empty());
    assert!(reads.preview(&preview, RecordId("vehicle-17")));
    assert!(reads.page(&intervening));
    assert!(!reads.page(&other));
    assert!(reads.page(&page));
    assert_eq!(reads.known.len(), 2);
}

#[test]
fn successive_pages_keep_all_five_kinds_in_one_namespace() {
    fn page(kind: &str, generation: &str) -> Value {
        let mut body: Value =
            serde_json::from_str(include_str!("../../../examples/page.json")).unwrap();
        body["context"]["generation"] = json!(generation);
        body["items"][0]["kind"] = json!(kind);
        body
    }

    let schema: Value = serde_json::from_str(include_str!("../../../exchange.json")).unwrap();
    let kinds = schema["$defs"]["kind"]["enum"].as_array().unwrap();
    assert_eq!(kinds.len(), 5);
    for first in kinds {
        let start = page(first.as_str().unwrap(), SELECTED.generation);
        for next in kinds {
            let current = page(next.as_str().unwrap(), SELECTED.generation);
            let restored = page(next.as_str().unwrap(), "g2");
            let mut reads = ReadSet::new(SELECTED);
            assert!(reads.page(&start));
            assert_eq!(reads.page(&current), first == next);
            assert!(!reads.page(&restored));
            assert!(reads.page(&start));

            let mut fresh = ReadSet::new(Selection {
                generation: "g2",
                ..SELECTED
            });
            assert!(fresh.page(&restored));
            assert!(!fresh.page(&current));
        }
    }
}

#[test]
fn a_conflict_at_item_one_hundred_discards_the_entire_page() {
    let mut page: Value =
        serde_json::from_str(include_str!("../../../examples/page.json")).unwrap();
    let items = page["items"].as_array_mut().unwrap();
    for index in 1..99 {
        items.push(json!({
            "kind": "lot", "record": format!("lot-{index}"), "revision": "r1", "archived": true
        }));
    }
    items.push(json!({
        "kind": "definition", "record": "vehicle-17", "revision": "r2", "archived": true
    }));
    assert_eq!(items.len(), 100);
    let mut reads = ReadSet::new(SELECTED);
    assert!(!reads.page(&page));
    assert!(reads.known.is_empty());
    page["items"][99]["record"] = json!("Vehicle-17");
    let mut reads = ReadSet::new(SELECTED);
    assert!(reads.page(&page));
    assert_eq!(reads.known.len(), 100);
}
