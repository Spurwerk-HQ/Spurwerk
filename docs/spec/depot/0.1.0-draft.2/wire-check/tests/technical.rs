// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Equipment permissions for already decoded synthetic fields on articles and objects.

use std::collections::BTreeSet;
use std::io::{self, Write as _};

use serde_json::{Value, json};

const CHILDREN: [&str; 22] = [
    "prototype",
    "railway",
    "era",
    "class",
    "runningNumber",
    "scale",
    "nominalSize",
    "gaugeMm",
    "system",
    "minimumRadiusMm",
    "massG",
    "currentMa",
    "axles",
    "bogies",
    "tractionTyres",
    "traction",
    "wheelsets",
    "standards",
    "drive",
    "functions",
    "protocols",
    "decoder",
];

#[derive(Clone, Copy)]
enum Operation {
    Read,
    Create,
    Edit,
}

fn permits(operation: Operation, group: &Value, member: &[&str], installation: &[&str]) -> bool {
    let both = |key: &str| member.contains(&key) && installation.contains(&key);
    let complete = || CHILDREN.iter().all(|key| both(key));
    if group.is_null() {
        return !matches!(operation, Operation::Create) && complete();
    }
    let Some(fields) = group.as_object() else {
        return false;
    };
    if fields.is_empty() || fields.keys().any(|key| !CHILDREN.contains(&key.as_str())) {
        return false;
    }
    match operation {
        Operation::Read | Operation::Create => fields.keys().all(|key| both(key)),
        Operation::Edit => complete(),
    }
}

fn decision(allowed: bool) -> char {
    if allowed { 'A' } else { 'D' }
}

#[test]
fn technical_grants() -> io::Result<()> {
    let values = sample();
    let inputs = CHILDREN.map(|key| json!({(key): values[key]}));
    let mut trace = CHILDREN.join(",");
    trace.push(':');
    for operation in [Operation::Read, Operation::Create] {
        for (requested, group) in CHILDREN.into_iter().zip(&inputs) {
            for granted in CHILDREN {
                let one = [granted];
                for (member, installation) in [(&CHILDREN[..], &one[..]), (&one[..], &CHILDREN[..])]
                {
                    let allowed = permits(operation, group, member, installation);
                    assert_eq!(allowed, requested == granted);
                    trace.push(decision(allowed));
                }
            }
        }
    }
    let replace = |member: &[&str], installation: &[&str]| {
        let allowed = permits(Operation::Edit, &Value::Null, member, installation);
        for replacement in &inputs {
            assert_eq!(
                permits(Operation::Edit, replacement, member, installation),
                allowed
            );
        }
        decision(allowed)
    };
    for missing in CHILDREN {
        let limited: Vec<_> = CHILDREN.into_iter().filter(|key| *key != missing).collect();
        trace.push(replace(&CHILDREN, &limited));
        trace.push(replace(&limited, &CHILDREN));
    }
    trace.push(replace(&CHILDREN, &CHILDREN));
    assert!(trace.ends_with(&format!("{}A", "DD".repeat(CHILDREN.len()))));
    writeln!(io::stdout().lock(), "technical-grants-v1 {trace}")
}

fn sample() -> Value {
    json!({
        "prototype": "Test", "railway": "Example", "era": "VI", "class": "E",
        "runningNumber": "007", "scale": "1:87", "nominalSize": "H0",
        "gaugeMm": "16.5", "system": "Two rail", "minimumRadiusMm": "420",
        "massG": "350", "currentMa": "120", "axles": 4, "bogies": 2,
        "tractionTyres": 0, "traction": "Electric", "wheelsets": ["Insulated"],
        "standards": ["Test"], "drive": "prepared", "functions": ["Light"],
        "protocols": ["DCC"], "decoder": "Mobile"
    })
}

#[test]
fn equipment_names_and_presence_match_the_contract() {
    let schema: Value = serde_json::from_str(include_str!("../../exchange.json")).unwrap();
    let defs = &schema["$defs"];
    let tech = &defs["tech"];
    let expected: BTreeSet<_> = CHILDREN.into_iter().collect();
    assert_eq!(expected.len(), CHILDREN.len());
    for object in [&tech["properties"], &sample()] {
        let keys: BTreeSet<_> = object
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, expected);
    }
    assert_eq!(tech["minProperties"], 1);
    assert_eq!(tech["additionalProperties"], false);
    let create = &defs["fields"]["properties"]["technical"];
    assert_eq!(create, &json!({"$ref":"#/$defs/tech"}));
    for operation in ["view", "patch"] {
        assert_eq!(
            defs[operation]["properties"]["technical"],
            json!({"anyOf":[create,{"type":"null"}]})
        );
    }
}

#[test]
fn clear_and_unsupported_keys_follow_the_group_rules() {
    assert!(permits(Operation::Read, &Value::Null, &CHILDREN, &CHILDREN));
    let group = json!({"decoder": "Mobile", "drive": "prepared"});
    for operation in [Operation::Read, Operation::Create, Operation::Edit] {
        assert!(permits(operation, &group, &CHILDREN, &CHILDREN));
        assert!(!permits(operation, &group, &["decoder"], &CHILDREN));
        assert!(!permits(operation, &group, &CHILDREN, &["drive"]));
        assert!(!permits(operation, &json!({}), &CHILDREN, &CHILDREN));
        for forbidden in ["operatingAddress", "cv", "servoSpeed", "layoutOpening"] {
            let mixed = json!({"decoder": "Mobile", (forbidden): "Test"});
            assert!(!permits(operation, &mixed, &CHILDREN, &CHILDREN));
        }
    }
    assert!(!permits(
        Operation::Create,
        &Value::Null,
        &CHILDREN,
        &CHILDREN
    ));
}
