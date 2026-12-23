// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Visible lot placements may account for only part of the balance.

use serde_json::{Value, json};

use super::{exact, review};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Unit {
    Piece,
    Micrometre,
}

struct Quantity {
    unit: Unit,
    amount: u64,
}

impl Quantity {
    fn from_record(value: &Value) -> Option<Self> {
        let amount = value["amount"].as_str()?;
        let (unit, amount) = match value["unit"].as_str()? {
            "piece" => (Unit::Piece, amount.parse().ok()?),
            "mm" => (Unit::Micrometre, exact::thousandths(amount)?),
            "m" => (
                Unit::Micrometre,
                exact::thousandths(amount)?.checked_mul(1_000)?,
            ),
            _ => return None,
        };
        Some(Self { unit, amount })
    }
}

pub(super) fn valid(fields: &Value) -> bool {
    let Some(entries) = fields["placements"].as_array() else {
        return true;
    };
    let balance = Quantity::from_record(&fields["balance"]);
    if balance.is_none() && !fields["balance"].is_null() {
        return false;
    }
    let mut unit = balance.as_ref().map(|limit| limit.unit);
    let mut visible = 0_u64;
    for entry in entries {
        let Some(value) = Quantity::from_record(&entry["quantity"]) else {
            return false;
        };
        if *unit.get_or_insert(value.unit) != value.unit {
            return false;
        }
        let Some(total) = visible.checked_add(value.amount) else {
            return false;
        };
        visible = total;
    }
    balance.is_none_or(|limit| visible <= limit.amount)
}

#[test]
fn the_balance_sets_the_unit_even_for_a_single_small_position() {
    let mut lot: Value =
        serde_json::from_str(include_str!("../../../examples/placements.json")).expect("lot");
    lot["item"]["fields"]["placements"] = json!([
        {"locationId":"box-1","quantity":{"amount":"0.001","unit":"mm"}}
    ]);
    assert!(!review::accepts(&lot, &[]));
    lot["item"]["fields"]
        .as_object_mut()
        .expect("lot fields")
        .remove("balance");
    assert!(review::accepts(&lot, &[]));
}

#[test]
fn compare_only_visible_positions_in_compatible_units() {
    let mut lot: Value =
        serde_json::from_str(include_str!("../../../examples/placements.json")).expect("lot");
    for (balance, amount, unit, expected) in [
        (json!({"amount":"1","unit":"m"}), "0.001", "mm", true),
        (json!({"amount":"1","unit":"m"}), "0.002", "mm", false),
        (json!({"amount":"2","unit":"m"}), "0.001", "m", true),
        (json!({"amount":"12","unit":"piece"}), "1", "piece", false),
        (Value::Null, "1", "piece", false),
        (Value::Null, "1", "m", true),
    ] {
        let fields = &mut lot["item"]["fields"];
        fields["balance"] = balance;
        fields["placements"][0]["quantity"] = json!({"amount":"999.999","unit":"mm"});
        fields["placements"][1]["quantity"] = json!({"amount":amount,"unit":unit});
        for body in [&lot, &review::full_page(lot["item"].clone())] {
            assert_eq!(review::accepts(body, &[]), expected, "{amount} {unit}");
        }
    }
}

#[test]
fn the_last_visible_piece_counts_even_on_a_full_page() {
    let mut lot: Value =
        serde_json::from_str(include_str!("../../../examples/placements.json")).expect("lot");
    let fields = &mut lot["item"]["fields"];
    fields["balance"]["amount"] = json!("100");
    fields["placements"] = Value::Array((1..=100).map(|id| {
        json!({"locationId":format!("box-{id}"),"quantity":{"amount":"1","unit":"piece"}})
    }).collect());
    let mut page = review::full_page(lot["item"].take());
    assert!(review::accepts(&page, &[]));
    page["items"][99]["fields"]["placements"][99]["quantity"]["amount"] = json!("2");
    assert!(!review::accepts(&page, &[]));
}
