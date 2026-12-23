// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cross-check protected records using grants already scoped to one operation.

use std::io::{self, Write as _};

use serde_json::{Value, json};

use super::{
    Classified, Definition, Description, FAN, Grant, INSCRIPTION, Key, Kind, LocationId, Record,
    Request,
};

const BOX: LocationId = LocationId(17);

fn targets() -> [(Record, Grant); 2] {
    [
        (Record::Location(BOX), Grant::Location(BOX)),
        (Record::Definition(FAN.key()), Grant::Definition(FAN.key())),
    ]
}

fn decision(record: Record, grants: [&[Grant]; 2], request: Request<'_>) -> char {
    if super::permits(record, &[FAN, INSCRIPTION], grants, request) {
        'A'
    } else {
        'D'
    }
}

#[test]
fn basic() -> io::Result<()> {
    let mut trace = String::new();
    for (record, access) in targets() {
        for field in [Description::Name, Description::Notes] {
            let request = Request::Description(field);
            let value = Grant::Description(field);
            let scopes: [&[Grant]; 4] = [&[], &[access], &[value], &[value, access]];
            for member in scopes {
                for installation in scopes {
                    trace.push(decision(record, [member, installation], request));
                }
            }
        }
    }
    assert_eq!(trace, "DDDDDDDDDDDDDDDA".repeat(4));
    writeln!(io::stdout().lock(), "restricted-basic-v1 {trace}")
}

fn inscription() -> Value {
    json!({"definition":"inscription","version":"v1","value":"A"})
}

#[test]
fn custom() -> io::Result<()> {
    let item = inscription();
    let request = Request::Read(Classified {
        item: &item,
        kind: Kind::Text,
    });
    let definition = Grant::Definition(INSCRIPTION.key());
    let value = Grant::Value(INSCRIPTION.key());
    let mut trace = String::new();
    for (record, host) in targets() {
        let choices: [&[Grant]; 4] = [
            &[value, host, definition],
            &[value, definition],
            &[host, value],
            &[definition, host],
        ];
        for member in choices {
            for installation in choices {
                trace.push(decision(record, [member, installation], request));
            }
        }
    }
    assert_eq!(trace, "ADDDDDDDDDDDDDDD".repeat(2));
    writeln!(io::stdout().lock(), "restricted-custom-v1 {trace}")
}

#[test]
fn writes() -> io::Result<()> {
    let item = inscription();
    let values = [Classified {
        item: &item,
        kind: Kind::Text,
    }];
    let grants = [
        Grant::Definition(INSCRIPTION.key()),
        Grant::Value(INSCRIPTION.key()),
        Grant::Location(BOX),
        Grant::Definition(FAN.key()),
    ];
    let mut trace = String::new();
    for record in [
        Record::Location(BOX),
        Record::Definition(FAN.key()),
        Record::Holding,
    ] {
        for request in [
            Request::Create(&values),
            Request::Edit {
                stored: &[],
                replacement: Some(&values),
            },
            Request::Edit {
                stored: &values,
                replacement: Some(&[]),
            },
        ] {
            trace.push(decision(record, [&grants, &grants], request));
        }
    }
    assert_eq!(trace, "DDDDDDAAA");
    writeln!(io::stdout().lock(), "restricted-writes-v1 {trace}")
}

#[test]
fn a_different_location_or_definition_cannot_unlock_a_record() {
    let value = Grant::Description(Description::Notes);
    let request = Request::Description(Description::Notes);
    let wrong = [
        Grant::Location(LocationId(18)),
        Grant::Definition(INSCRIPTION.key()),
        Grant::Definition(Key {
            version: "v8",
            ..FAN.key()
        }),
        Grant::Definition(Key {
            kind: Kind::Text,
            ..FAN.key()
        }),
    ];
    for (record, access) in targets() {
        let full = [access, value];
        for other in wrong {
            let partial = [other, value];
            for [member, installation] in [[&partial, &full], [&full, &partial]] {
                assert_eq!(decision(record, [member, installation], request), 'D');
            }
        }
    }
    let full = [Grant::Definition(FAN.key()), value];
    let newer = Definition {
        version: "v8",
        ..FAN
    };
    let other_type = Definition {
        kind: Kind::Text,
        ..FAN
    };
    for declarations in [&[][..], &[FAN, FAN], &[newer], &[other_type]] {
        assert!(!super::permits(
            Record::Definition(FAN.key()),
            declarations,
            [&full, &full],
            request
        ));
    }
}
