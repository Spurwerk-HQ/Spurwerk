// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare permitted warranty offers from the two grants on a synthetic record.

use core::fmt::Write as _;
use std::collections::BTreeSet;
use std::io::{self, Write as _};

use serde_json::{Value, json};

const NAMES: [&str; 5] = ["provider", "start", "end", "terms", "extensions"];

type Grant = BTreeSet<&'static str>;

fn grants() -> Vec<Grant> {
    let mut sets = vec![Grant::new()];
    for name in NAMES {
        let with_field: Vec<_> = sets
            .iter()
            .map(|set| {
                let mut extended = set.clone();
                extended.insert(name);
                extended
            })
            .collect();
        sets.extend(with_field);
    }
    sets
}

fn offer(member: &Grant, installation: &Grant) -> Grant {
    let fields: Grant = member.intersection(installation).copied().collect();
    if fields.contains("provider") {
        fields
    } else {
        Grant::new()
    }
}

fn valid_offer(warranty: Option<&Value>, rights: &Grant) -> bool {
    let Some(value) = warranty else {
        return true;
    };
    let Some(fields) = value.as_object() else {
        return false;
    };
    value["provider"].as_str().is_some_and(|s| !s.is_empty())
        && fields.keys().all(|key| rights.contains(key.as_str()))
}

#[test]
fn warranty_grants() -> io::Result<()> {
    let mut trace = String::new();
    let sets = grants();
    for member in &sets {
        for installation in &sets {
            let allowed = offer(member, installation);
            for name in NAMES {
                let required = ["provider", name];
                let visible = required
                    .iter()
                    .all(|field| member.contains(field) && installation.contains(field));
                assert_eq!(allowed.contains(name), visible);
            }
            let ordinal = sets.iter().position(|set| set == &allowed).unwrap();
            write!(trace, "{ordinal:02x}").unwrap();
        }
    }
    assert_eq!(trace.len(), 2048);
    writeln!(io::stdout().lock(), "warranty-grants-v1 {trace}")
}

#[test]
fn only_granted_fields_can_appear_under_a_visible_provider() {
    let schema: Value = serde_json::from_str(include_str!("../../exchange.json")).unwrap();
    let warranty = &schema["$defs"]["warranty"];
    assert_eq!(warranty["required"], json!(["provider"]));
    assert_eq!(warranty["additionalProperties"], false);
    let known: Grant = NAMES.into_iter().collect();
    let keys: BTreeSet<_> = warranty["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, known);

    let fixture: Value =
        serde_json::from_str(include_str!("../../examples/read-private.json")).unwrap();
    let mut sample = fixture["item"]["fields"]["warranty"].clone();
    sample["terms"] = json!("Standard");
    sample["extensions"] = json!([{"until":"2029-01-01","terms":"Extended"}]);
    let sets = grants();
    for present in &sets {
        let mut candidate = sample.clone();
        let fields = candidate.as_object_mut().unwrap();
        fields.retain(|name, _| present.contains(name.as_str()));
        assert_eq!(fields.len(), present.len());
        for rights in &sets {
            let expected = present.contains("provider") && present.is_subset(rights);
            assert_eq!(
                valid_offer(Some(&candidate), rights),
                expected,
                "{present:?} {rights:?}"
            );
        }
    }
    assert!(valid_offer(None, &known));
    assert!(!valid_offer(Some(&Value::Null), &known));
    sample["provider"] = json!("");
    assert!(!valid_offer(Some(&sample), &known));
}
