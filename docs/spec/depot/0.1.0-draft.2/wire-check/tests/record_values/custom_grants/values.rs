// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match each supplied custom value against the authoritative fixture definitions.

use serde_json::{Value, json};

use super::{Definition, FAN, INSCRIPTION, Kind};
use crate::{calendar, exact, review};

pub(crate) fn valid_values(items: &Value, definitions: &[Definition]) -> bool {
    if items.is_null() {
        return true;
    }
    let Some(values) = items.as_array() else {
        return false;
    };
    for entry in values {
        let (Some(id), Some(value)) = (entry["definition"].as_str(), entry["value"].as_str())
        else {
            return false;
        };
        let Some(current) = super::declaration(definitions, id) else {
            return false;
        };
        if entry["version"] != current.version {
            return false;
        }
        let matches = match current.kind {
            Kind::Text => true,
            Kind::Date => calendar::civil_day(value),
            Kind::Decimal => exact::thousandths(value).is_some(),
        };
        if !matches {
            return false;
        }
    }
    true
}

#[test]
fn inspect_the_last_custom_value_and_accept_authorised_clears() {
    let labels = "a b c d e f g h i j k l m n o p q r s t u v w x y z aa ab ac ad ae";
    let mut definitions: Vec<_> = labels
        .split_ascii_whitespace()
        .map(|id| Definition { id, ..INSCRIPTION })
        .collect();
    definitions.push(FAN);
    assert_eq!(definitions.len(), 32);
    let entries: Vec<_> = definitions
        .iter()
        .map(|field| json!({"definition":field.id,"version":field.version,"value":"0"}))
        .collect();
    let mut fields = json!({"name":"Unit 17","custom":entries});
    for body in review::messages(&fields) {
        assert!(review::accepts(&body, &definitions));
    }
    fields["custom"][31]["value"] = json!("1e2");
    for body in review::messages(&fields) {
        assert!(!review::accepts(&body, &definitions));
    }
    fields["custom"] = Value::Null;
    let [_, edit, page, record] = review::messages(&fields);
    for body in [edit, page, record] {
        assert!(review::accepts(&body, &[]));
    }
}

#[test]
fn require_current_typed_values_on_reads_and_writes() {
    let service = Definition {
        id: "service",
        version: "v2",
        kind: Kind::Date,
        ..FAN
    };
    let definitions = [FAN, INSCRIPTION, service];
    let mut fields = json!({"name":"Unit 17","custom":[
        {"definition":"inscription","version":"v1","value":"2026-02-29"},
        {"definition":"fan","version":"v7","value":"10.250"},
        {"definition":"service","version":"v2","value":"2028-02-29"}
    ]});
    for body in review::messages(&fields) {
        assert!(review::accepts(&body, &definitions));
        assert!(!review::accepts(&body, &[]));
        assert!(!review::accepts(&body, &[FAN, INSCRIPTION, service, FAN]));
    }
    for (index, key, wrong) in [
        (0, "definition", "Inscription"),
        (1, "version", "V7"),
        (1, "value", "1e3"),
        (2, "value", "2026-02-29"),
        (2, "version", "v1"),
    ] {
        let original = fields["custom"][index][key].take();
        fields["custom"][index][key] = json!(wrong);
        for body in review::messages(&fields) {
            assert!(!review::accepts(&body, &definitions), "{key} {wrong}");
        }
        fields["custom"][index][key] = original;
    }
}
