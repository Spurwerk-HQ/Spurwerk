// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Stock grants on decoded, synthetic draft requests after quantity validation.

use std::io::{self, Write as _};

use serde_json::{Value, json};

#[derive(Clone, Copy)]
enum Permission {
    Move {
        from: &'static str,
        to: &'static str,
    },
    Allocate(&'static str),
    Split,
    Archive,
}

#[derive(Clone, Copy)]
struct Grant {
    record: &'static str,
    permission: Permission,
}

impl Grant {
    fn permits(self, record: &str, action: &Value) -> bool {
        if record != self.record {
            return false;
        }
        let fields = |names: &[&str]| {
            action.as_object().is_some_and(|object| {
                object.len() == names.len() && names.iter().all(|key| object.contains_key(*key))
            })
        };
        match self.permission {
            Permission::Move { from, to } => {
                fields(&["from", "moveTo", "quantity"])
                    && action["from"] == from
                    && action["moveTo"] == to
                    && action["quantity"].is_object()
            }
            Permission::Allocate(to) => {
                fields(&["allocateTo", "quantity"])
                    && action["allocateTo"] == to
                    && action["quantity"].is_object()
            }
            Permission::Split => fields(&["split"]) && action["split"].is_object(),
            Permission::Archive => action == "archive",
        }
    }
}

const LOT: &str = "lot17";
const OTHER: &str = "lot18";
const BOX: &str = "box17";
const WORKSHOP: &str = "workshop";
const SHELF: &str = "shelf";

fn grants() -> [Grant; 12] {
    use Permission::{Allocate, Archive, Move, Split};

    [
        (
            LOT,
            Move {
                from: BOX,
                to: WORKSHOP,
            },
        ),
        (
            LOT,
            Move {
                from: WORKSHOP,
                to: BOX,
            },
        ),
        (
            LOT,
            Move {
                from: SHELF,
                to: WORKSHOP,
            },
        ),
        (
            LOT,
            Move {
                from: BOX,
                to: SHELF,
            },
        ),
        (
            OTHER,
            Move {
                from: BOX,
                to: WORKSHOP,
            },
        ),
        (LOT, Allocate(WORKSHOP)),
        (LOT, Allocate(SHELF)),
        (OTHER, Allocate(WORKSHOP)),
        (LOT, Split),
        (OTHER, Split),
        (LOT, Archive),
        (OTHER, Archive),
    ]
    .map(|(record, permission)| Grant { record, permission })
}

fn example() -> Value {
    serde_json::from_str(include_str!("../../examples/stock.json")).expect("stock example")
}

fn request(body: &Value, record: &str, action: &Value) -> Value {
    json!({
        "context":body["context"],
        "operation":body["operation"],
        "record":record,
        "revision":body["revision"],
        "action":action
    })
}

fn requests() -> [Value; 12] {
    let body = example();
    let original = &body["action"];
    let quantity = &original["quantity"];
    assert_eq!(body["record"], LOT);
    let reverse = json!({"from":WORKSHOP,"moveTo":BOX,"quantity":quantity});
    let source = json!({"from":SHELF,"moveTo":WORKSHOP,"quantity":quantity});
    let target = json!({"from":BOX,"moveTo":SHELF,"quantity":quantity});
    let allocation = json!({"allocateTo":WORKSHOP,"quantity":quantity});
    let other_allocation = json!({"allocateTo":SHELF,"quantity":quantity});
    let split = json!({"split":quantity});
    let archive = json!("archive");
    [
        (LOT, original),
        (LOT, &reverse),
        (LOT, &source),
        (LOT, &target),
        (OTHER, original),
        (LOT, &allocation),
        (LOT, &other_allocation),
        (OTHER, &allocation),
        (LOT, &split),
        (OTHER, &split),
        (LOT, &archive),
        (OTHER, &archive),
    ]
    .map(|(record, action)| request(&body, record, action))
}

#[test]
fn stock_grants() -> io::Result<()> {
    let grants = grants();
    let mut trace = String::new();
    for body in requests() {
        let record = body["record"].as_str().expect("lot ID");
        let action = &body["action"];
        let mut count = 0;
        for member in 0..=grants.len() {
            for installation in 0..=grants.len() {
                let allowed = [member, installation].into_iter().all(|side| {
                    grants
                        .get(side)
                        .is_some_and(|grant| grant.permits(record, action))
                });
                count += usize::from(allowed);
                trace.push(if allowed { 'A' } else { 'D' });
            }
        }
        assert_eq!(count, 1);
    }
    writeln!(io::stdout().lock(), "stock-grants-v1 {trace}")
}

fn malformed() -> [Value; 10] {
    let body = example();
    let original = &body["action"];
    let quantity = &original["quantity"];
    [
        json!({"from":BOX,"moveTo":WORKSHOP}),
        json!({"moveTo":WORKSHOP,"quantity":quantity}),
        json!({"from":BOX,"quantity":quantity}),
        json!({"allocateTo":WORKSHOP}),
        json!({"allocateTo":WORKSHOP,"moveTo":WORKSHOP,"from":BOX,"quantity":quantity}),
        json!({"allocateTo":WORKSHOP,"quantity":quantity,"split":quantity}),
        json!({"split":quantity,"archive":true}),
        json!({"archive":true}),
        json!("Archive"),
        Value::Null,
    ]
    .map(|action| request(&body, LOT, &action))
}

#[test]
fn partial_or_mixed_actions_never_select_a_grant() {
    for body in malformed() {
        assert!(
            !grants()
                .iter()
                .any(|grant| grant.permits(LOT, &body["action"]))
        );
    }
}

#[test]
fn stock_examples() -> io::Result<()> {
    let valid = requests();
    assert_eq!(valid.first(), Some(&example()));
    let samples = json!({"valid": valid, "invalid": malformed()});
    writeln!(io::stdout().lock(), "stock-examples-v1 {samples}")
}
