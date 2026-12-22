// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare permitted targets in trusted receipts after scope and revision checks.

use std::io::{self, Write as _};

use serde_json::Value;

#[derive(Clone, Copy)]
enum Change {
    Single,
    SplitLot,
}

struct Pending<'a> {
    kind: &'a str,
    record: &'a str,
    change: Change,
}

#[derive(Default)]
struct Restrictions<'a> {
    member: Option<&'a str>,
    installation: Option<&'a str>,
}

impl Restrictions<'_> {
    fn permits(&self, id: &str) -> bool {
        self.member != Some(id) && self.installation != Some(id)
    }
}

impl Pending<'_> {
    fn can_review(&self, receipt: &Value, rights: &Restrictions<'_>) -> bool {
        if receipt["kind"] != self.kind
            || receipt["record"] != self.record
            || !rights.permits(self.record)
        {
            return false;
        }
        match (self.change, receipt.get("created")) {
            (Change::Single, None) => true,
            (Change::SplitLot, Some(Value::String(created))) => {
                self.kind == "lot" && created != self.record && rights.permits(created)
            }
            (Change::Single, Some(_)) | (Change::SplitLot, _) => false,
        }
    }
}

fn example() -> Value {
    serde_json::from_str(include_str!("../../examples/receipt.json")).unwrap()
}

#[test]
fn receipt_targets() -> io::Result<()> {
    let schema: Value = serde_json::from_str(include_str!("../../exchange.json")).unwrap();
    let kinds = ["article", "object", "lot", "location", "definition"];
    assert_eq!(schema["$defs"]["kind"]["enum"], serde_json::json!(kinds));
    let mut trace = String::new();
    let second = "lot18";
    for (kind, change) in kinds
        .into_iter()
        .map(|kind| (kind, Change::Single))
        .chain([("lot", Change::SplitLot)])
    {
        let mut receipt = example();
        let id = format!("{kind}17");
        let pending = Pending {
            kind,
            record: &id,
            change,
        };
        receipt["kind"] = Value::from(kind);
        receipt["record"] = Value::from(id.as_str());
        if let Change::SplitLot = change {
            receipt["created"] = Value::from(second);
        }
        for blocked in [None, Some(id.as_str()), Some(second)] {
            for rights in [
                Restrictions {
                    member: blocked,
                    installation: None,
                },
                Restrictions {
                    member: None,
                    installation: blocked,
                },
            ] {
                trace.push(if pending.can_review(&receipt, &rights) {
                    'C'
                } else {
                    'D'
                });
            }
        }
    }
    assert_eq!(trace, "CCDDCC".repeat(kinds.len()) + "CCDDDD");
    writeln!(io::stdout().lock(), "receipt-targets-v1 {trace}")
}

#[test]
fn the_receipt_must_describe_the_saved_target_and_action() {
    let access = Restrictions::default();
    let single = Pending {
        kind: "object",
        record: "vehicle-17",
        change: Change::Single,
    };
    let mut receipt = example();
    assert!(single.can_review(&receipt, &access));
    for (key, value) in [
        ("kind", "article"),
        ("record", "vehicle-18"),
        ("created", "lot18"),
    ] {
        let mut changed = example();
        changed[key] = Value::from(value);
        assert!(!single.can_review(&changed, &access));
    }
    let split = Pending {
        kind: "lot",
        record: "lot17",
        change: Change::SplitLot,
    };
    receipt["kind"] = Value::from(split.kind);
    receipt["record"] = Value::from(split.record);
    assert!(!split.can_review(&receipt, &access));
    receipt["created"] = Value::from(split.record);
    assert!(!split.can_review(&receipt, &access));
    receipt["created"] = Value::from("lot18");
    assert!(split.can_review(&receipt, &access));
    let movement = Pending {
        change: Change::Single,
        ..split
    };
    assert!(!movement.can_review(&receipt, &access));
}
