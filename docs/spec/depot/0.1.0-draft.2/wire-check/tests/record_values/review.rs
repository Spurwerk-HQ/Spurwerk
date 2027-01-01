// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Apply all value rules to each record of a single synthetic message.

use serde_json::{Value, json};

use super::custom_grants::Definition;
use super::{calendar, custom_grants, measurements, placements, price_precision};

const MAX_PAGE: usize = 100;

fn valid_fields(fields: &Value, definitions: &[Definition]) -> bool {
    calendar::dates_in_fields(fields)
        && price_precision::check_purchase(&fields["purchase"]).is_ok()
        && measurements::valid(&fields["dimensions"])
        && placements::valid(fields)
        && custom_grants::values::valid_values(&fields["custom"], definitions)
}

pub(super) fn accepts(body: &Value, definitions: &[Definition]) -> bool {
    if let Some(items) = body["items"].as_array() {
        return items
            .iter()
            .all(|item| valid_fields(&item["fields"], definitions));
    }
    if let Some(item) = body.get("item") {
        return valid_fields(&item["fields"], definitions);
    }
    body.get("fields")
        .or_else(|| body.get("patch"))
        .is_some_and(|fields| valid_fields(fields, definitions))
}

pub(super) fn full_page(item: Value) -> Value {
    let mut page: Value = serde_json::from_str(include_str!("../../../examples/page.json"))
        .expect("page with archive marker");
    let items = page["items"].as_array_mut().expect("items");
    let marker = items.pop().expect("archived vehicle");
    for number in 1..MAX_PAGE {
        let mut archived = marker.clone();
        archived["record"] = json!(format!("old-{number}"));
        items.push(archived);
    }
    items.push(item);
    page
}

pub(super) fn messages(fields: &Value) -> [Value; 4] {
    let mut record: Value =
        serde_json::from_str(include_str!("../../../examples/wagon.json")).expect("wagon");
    record["item"]["fields"] = fields.clone();
    let item = &record["item"];
    let context = &record["context"];
    let create = json!({"context":context,"operation":"new","kind":item["kind"],"fields":fields});
    let edit = json!({"context":context,"operation":"change","kind":item["kind"],
        "record":item["record"],"revision":item["revision"],"patch":fields});
    [create, edit, full_page(item.clone()), record]
}

#[test]
fn check_the_complete_set_of_record_examples() {
    for body in [
        include_str!("../../../examples/record.json"),
        include_str!("../../../examples/page.json"),
        include_str!("../../../examples/placements.json"),
        include_str!("../../../examples/read-private.json"),
        include_str!("../../../examples/cleared.json"),
        include_str!("../../../examples/mixed-history.json"),
        include_str!("../../../examples/edit.json"),
        include_str!("../../../examples/create.json"),
        include_str!("../../../examples/wagon.json"),
    ] {
        assert!(accepts(
            &serde_json::from_str(body).expect("record fixture"),
            &[]
        ));
    }
}
