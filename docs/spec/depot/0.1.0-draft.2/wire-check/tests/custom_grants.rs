// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Custom permissions for classified values in decoded synthetic records.

use std::io::{self, Write as _};

use serde_json::{Value, json};

const FAN: Definition = Definition {
    id: "fan",
    version: "v7",
    kind: Kind::Decimal,
    restriction: Restriction::Ordinary,
};
const INSCRIPTION: Definition = Definition {
    id: "inscription",
    version: "v1",
    kind: Kind::Text,
    restriction: Restriction::Ordinary,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Decimal,
    Text,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Restriction {
    Ordinary,
    Price,
}

#[derive(Clone, Copy, Debug)]
struct Definition {
    id: &'static str,
    version: &'static str,
    kind: Kind,
    restriction: Restriction,
}

#[derive(Clone, Copy, Debug)]
struct Classified<'a> {
    item: &'a Value,
    kind: Kind,
}

#[derive(Clone, Copy)]
enum Request<'a> {
    Read(Classified<'a>),
    Create(&'a [Classified<'a>]),
    Edit {
        stored: &'a [Classified<'a>],
        replacement: Option<&'a [Classified<'a>]>,
    },
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Grant {
    Definition(Key),
    Value(Key),
    Finance,
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Key {
    id: &'static str,
    version: &'static str,
    kind: Kind,
}

impl Definition {
    fn key(self) -> Key {
        Key {
            id: self.id,
            version: self.version,
            kind: self.kind,
        }
    }
}

// The grants belong to the requested operation on the current record.
fn grant_sets(definitions: &[Definition]) -> Vec<Vec<Grant>> {
    let mut sets = vec![Vec::new()];
    let finance = definitions
        .iter()
        .any(|d| d.restriction == Restriction::Price);
    for grant in [
        Grant::Definition(FAN.key()),
        Grant::Value(FAN.key()),
        Grant::Definition(INSCRIPTION.key()),
        Grant::Value(INSCRIPTION.key()),
    ]
    .into_iter()
    .chain(finance.then_some(Grant::Finance))
    {
        let next: Vec<_> = sets
            .iter()
            .map(|prior| prior.iter().copied().chain([grant]).collect())
            .collect();
        sets.extend(next);
    }
    sets
}

fn permits(definitions: &[Definition], grants: [&[Grant]; 2], request: Request<'_>) -> bool {
    let eligible = |value: &Classified<'_>| {
        let mut candidates = definitions
            .iter()
            .filter(|d| value.item["definition"] == d.id);
        let Some(current) = candidates.next() else {
            return false;
        };
        candidates.next().is_none()
            && value.item["version"] == current.version
            && value.kind == current.kind
            && grants.iter().all(|side| {
                side.contains(&Grant::Definition(current.key()))
                    && side.contains(&Grant::Value(current.key()))
                    && match current.restriction {
                        Restriction::Ordinary => true,
                        Restriction::Price => {
                            matches!(request, Request::Read(_)) && side.contains(&Grant::Finance)
                        }
                    }
            })
    };
    match request {
        Request::Read(value) => eligible(&value),
        Request::Create(proposed) => !proposed.is_empty() && proposed.iter().all(eligible),
        Request::Edit {
            stored,
            replacement,
        } => replacement.is_none_or(|proposed| stored.iter().chain(proposed).all(eligible)),
    }
}

#[test]
fn custom_grants() -> io::Result<()> {
    let decimal = Classified {
        item: &json!({"definition":"fan","version":"v7","value":"10.2"}),
        kind: Kind::Decimal,
    };
    let inscription = Classified {
        item: &json!({"definition":"inscription","version":"v1","value":"A"}),
        kind: Kind::Text,
    };
    let requests = [
        Request::Read(decimal),
        Request::Create(&[decimal]),
        Request::Edit {
            stored: &[inscription],
            replacement: Some(&[decimal]),
        },
        Request::Edit {
            stored: &[decimal],
            replacement: Some(&[]),
        },
    ];
    let newer = Definition {
        version: "v8",
        ..FAN
    };
    let changed = Definition {
        kind: Kind::Text,
        ..FAN
    };
    let price = Definition {
        restriction: Restriction::Price,
        ..FAN
    };
    let mut trace = String::new();
    for (definitions, expected) in [
        (&[FAN, INSCRIPTION][..], [16, 16, 1, 16]),
        (&[newer, INSCRIPTION], [0; 4]),
        (&[FAN, newer, INSCRIPTION], [0; 4]),
        (&[changed, INSCRIPTION], [0; 4]),
        (&[INSCRIPTION], [0; 4]),
        (&[price, INSCRIPTION], [16, 0, 0, 0]),
    ] {
        let grants = grant_sets(definitions);
        for (request, count) in requests.into_iter().zip(expected) {
            let mut accepted = 0;
            for member in &grants {
                for installation in &grants {
                    let allowed = permits(definitions, [member, installation], request);
                    accepted += usize::from(allowed);
                    trace.push(if allowed { 'A' } else { 'D' });
                }
            }
            assert_eq!(accepted, count, "{definitions:?}");
        }
    }
    writeln!(io::stdout().lock(), "custom-grants-v1 {trace}")
}

#[test]
fn omission_preserves_a_hidden_group_while_clear_checks_every_stored_value() {
    let stored = &[Classified {
        item: &json!({"definition":"inscription","version":"v1","value":"A"}),
        kind: Kind::Text,
    }];
    for replacement in [None, Some(&[][..])] {
        let request = Request::Edit {
            stored,
            replacement,
        };
        assert_eq!(
            permits(&[INSCRIPTION], [&[], &[]], request),
            replacement.is_none()
        );
    }
}

#[test]
fn old_grants_cannot_read_the_revised_definition() {
    let newer = Definition {
        version: "v8",
        ..FAN
    };
    let request = Request::Read(Classified {
        item: &json!({"definition":"fan","version":"v8","value":"10.2"}),
        kind: Kind::Decimal,
    });
    let old = [Grant::Definition(FAN.key()), Grant::Value(FAN.key())];
    let latest = [Grant::Definition(newer.key()), Grant::Value(newer.key())];
    assert!(permits(&[newer], [&latest, &latest], request));
    for mixed in [[old[0], latest[1]], [latest[0], old[1]], old] {
        assert!(!permits(&[newer], [&mixed, &latest], request));
        assert!(!permits(&[newer], [&latest, &mixed], request));
    }
}
