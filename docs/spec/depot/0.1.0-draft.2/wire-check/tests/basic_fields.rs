// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check basic field grants on decoded, synthetic inventory objects.

use std::io::{self, Write as _};

use serde_json::{Value, json};

const BASIC: [&str; 8] = [
    "name",
    "manufacturer",
    "number",
    "variant",
    "source",
    "category",
    "articleId",
    "notes",
];

#[derive(Clone, Copy, Eq, PartialEq)]
enum Operation {
    Read,
    Create,
    Edit,
}

impl Operation {
    fn properties(self, schema: &Value) -> &Value {
        let group = match self {
            Self::Read => "view",
            Self::Create => "fields",
            Self::Edit => "patch",
        };
        &schema["$defs"][group]["properties"]
    }
}

struct Grant<'a> {
    operation: Operation,
    fields: &'a [&'a str],
}

fn permits(
    operation: Operation,
    member: &Grant<'_>,
    installation: &Grant<'_>,
    field: &str,
) -> bool {
    BASIC.contains(&field)
        && [member, installation]
            .iter()
            .all(|grant| grant.operation == operation && grant.fields.contains(&field))
}

fn accepts(
    operation: Operation,
    member: &Grant<'_>,
    installation: &Grant<'_>,
    body: &Value,
) -> bool {
    let Some(fields) = body.as_object() else {
        return false;
    };
    if fields.is_empty() || (operation == Operation::Create && !fields.contains_key("name")) {
        return false;
    }
    fields.iter().all(|(field, value)| {
        let clear_allowed = operation != Operation::Create && field != "name";
        permits(operation, member, installation, field)
            && (value.is_string() || (clear_allowed && value.is_null()))
    })
}

#[test]
fn basic_fields() -> io::Result<()> {
    let schema: Value = serde_json::from_str(include_str!("../../exchange.json")).unwrap();
    let mut trace = String::new();
    for operation in [Operation::Read, Operation::Create, Operation::Edit] {
        let full = Grant {
            operation,
            fields: &BASIC,
        };
        let properties = operation.properties(&schema);
        for field in BASIC {
            assert!(properties[field].is_object(), "missing {field}");
            for granted in BASIC {
                let single = Grant {
                    operation,
                    fields: &[granted],
                };
                for (member, installation) in [(&full, &single), (&single, &full)] {
                    let allowed = permits(operation, member, installation, field);
                    assert_eq!(allowed, granted == field);
                    trace.push(if allowed { 'A' } else { 'D' });
                }
            }
        }
    }
    writeln!(io::stdout().lock(), "basic-fields-v1 {trace}")
}

#[test]
fn both_grants_must_cover_the_whole_write() {
    let pair = json!({"name":"Wagon","number":"007"});
    for operation in [Operation::Create, Operation::Edit] {
        let full = Grant {
            operation,
            fields: &BASIC,
        };
        let name = Grant {
            operation,
            fields: &["name"],
        };
        assert!(accepts(operation, &full, &full, &pair));
        assert!(!accepts(operation, &name, &full, &pair));
        assert!(!accepts(operation, &full, &name, &pair));
        let clear = json!({"name":"Wagon","number":null});
        assert_eq!(
            accepts(operation, &full, &full, &clear),
            operation == Operation::Edit
        );
        assert!(!accepts(operation, &full, &name, &clear));
        assert!(!accepts(operation, &name, &full, &clear));
    }
}

#[test]
fn a_clear_needs_the_same_permission_as_a_value() {
    let schema: Value = serde_json::from_str(include_str!("../../exchange.json")).unwrap();
    let example: Value = serde_json::from_str(include_str!("../../examples/cleared.json")).unwrap();
    let fields = &example["item"]["fields"];
    let reader = Grant {
        operation: Operation::Read,
        fields: &BASIC,
    };
    let editor = Grant {
        operation: Operation::Edit,
        fields: &BASIC,
    };
    let creator = Grant {
        operation: Operation::Create,
        fields: &BASIC,
    };
    let name = Grant {
        operation: Operation::Read,
        fields: &["name"],
    };

    assert!(accepts(Operation::Read, &reader, &reader, fields));
    assert!(!accepts(Operation::Read, &reader, &name, fields));
    assert!(!accepts(Operation::Edit, &reader, &editor, fields));
    assert!(!accepts(Operation::Edit, &editor, &reader, fields));
    assert!(!accepts(Operation::Create, &creator, &creator, fields));
    assert!(!accepts(
        Operation::Create,
        &creator,
        &creator,
        &json!({"number":"007"})
    ));
    for field in BASIC {
        let clear = json!({(field): null});
        let initial = &Operation::Create.properties(&schema)[field];
        assert!(initial.get("anyOf").is_none());
        for grant in [&editor, &reader] {
            let rule = &grant.operation.properties(&schema)[field];
            if field == "name" {
                assert_eq!(rule, initial);
            } else {
                assert_eq!(rule, &json!({"anyOf":[initial,{"type":"null"}]}));
            }
            assert_eq!(
                accepts(grant.operation, grant, grant, &clear),
                field != "name"
            );
        }
    }
}
