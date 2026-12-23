# Local selection and readback for draft.2

> **Doc type:** Living spec — isolated checks for #124. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Link rules](README.md#saving-delivery-and-recovery) · [Stable identity](../../../adr/0029-spurwerk-depot-inventory-interface.md) · [Joint comparison](comparison-suite.md#compare-the-clients)

## Cases

For R-COL-11 select one of two coaches with the same name. A preview
alone creates no link. Confirming a different coach from the one
previewed also fails. Repeat each selection with the two results in
each order. Only the confirmed vehicle qualifies. The local mapping
does not send a Collection identifier or change stock.

Check the first coach, the second coach and a lot in that order. For each
target keep the complete identity, then change just the following fields
in turn. Change the instance, inventory, user, installation, grant,
restore generation, record kind and record ID. Use the other coach or
a second lot for the ID change. The binding is trusted local context and
does not add fields to the response.

For each of those nine candidates [Depot](https://github.com/Spurwerk-HQ/Spurwerk-Depot/pull/1)
grants access to the candidate's name to neither party, the installation
alone, the member alone and finally both. The client model sees an omitted
name for the first three cases. It never needs a reason for the omission.
Compare whether the name may be shown for the selected target. Only
positions 4, 40 and 76 of the 108 decisions allow it. Run the models with
separate installation and grant IDs. No result contains the name.

These checks use decoded synthetic records in memory. Confirm persistence
after reopening the Collection, actual request contents and unchanged lot
quantities separately at M2. A missing field cannot clear a local value.

## Article readback

For the first coach and then the lot, check a present `articleId` and
then an explicit clear. For each, use the same nine candidates as above
for the referenced article. Vary permission on the holding's reference
first and on the article's name inside that loop. Use the same four
grant combinations for each field. The model sees only the fields
released by Depot.

In the 576 decisions expect 432 omitted references (`-`), 72 visible
clears (`C`), 70 visible IDs without a name (`R`) and two names (`A`).
A clear affects only the reference. Only a matching article in the
current binding and generation can supply a name. Additionally reject
32 stale holding replies per client before accepting either an ID or
a clear. Keep the confirmed holding independent of Catalogue updates.

On 23 December 2026 the article check rejected 13 deliberately altered
models on Windows x86-64. The original model passed again.

## Reproduction

Prepare the [save model](save-trial.md#reproduction). Save the block below
as `tests/save/links.rs` and add `#[path = "save/links.rs"]` and
`mod links;` on separate lines in `tests/save.rs`. Run the
[joint comparison](comparison-setup.md) with the two reviewed checkouts.

On 23 December 2026 the Windows x86-64 trial detected ten altered models.
Eight ignored one identity field each. One accepted either a matching
identity or a visible name. One reversed the field presence check.
The unmodified model passed again.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local selection and readback after the results have changed order.

use std::io::{self, Write as _};

use super::{Binding, Generation, Grant, Installation, Instance, Inventory, OWNER, Record, User};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Article,
    Object,
    Lot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Target {
    binding: Binding,
    generation: Generation,
    kind: Kind,
    record: Record,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Link(Target);

impl Link {
    fn confirm(preview: Target, selection: Option<Target>) -> Option<Self> {
        selection.filter(|&target| target == preview).map(Self)
    }

    fn accepts(self, reply: Target, name: Option<&str>) -> bool {
        self.0 == reply && name.is_some()
    }
}

const FIRST: Target = Target {
    binding: OWNER,
    generation: Generation(6),
    kind: Kind::Object,
    record: Record(17),
};
const SECOND: Target = Target {
    record: Record(18),
    ..FIRST
};
const LOT: Target = Target {
    kind: Kind::Lot,
    record: Record(19),
    ..FIRST
};

#[test]
fn confirmation_survives_reordering_but_cannot_select_another_match() {
    assert_eq!(Link::confirm(FIRST, None), None);
    assert_eq!(Link::confirm(FIRST, Some(SECOND)), None);
    for selected in [FIRST, SECOND] {
        let link = Link(selected);
        assert_eq!(Link::confirm(selected, Some(selected)), Some(link));
        for results in [[FIRST, SECOND], [SECOND, FIRST]] {
            let mut matching = results
                .into_iter()
                .filter(|&reply| link.accepts(reply, Some("IC")));
            assert_eq!(matching.next(), Some(selected));
            assert_eq!(matching.next(), None);
        }
    }
}

fn candidates(target: Target, sibling: Record) -> [Target; 9] {
    let foreign = |binding| Target { binding, ..target };
    let binding = target.binding;
    let kind = match target.kind {
        Kind::Object => Kind::Lot,
        Kind::Lot | Kind::Article => Kind::Object,
    };
    [
        target,
        foreign(Binding {
            instance: Instance(9),
            ..binding
        }),
        foreign(Binding {
            inventory: Inventory(9),
            ..binding
        }),
        foreign(Binding {
            user: User(9),
            ..binding
        }),
        foreign(Binding {
            installation: Installation(9),
            ..binding
        }),
        foreign(Binding {
            grant: Grant(9),
            ..binding
        }),
        Target {
            generation: Generation(9),
            ..target
        },
        Target { kind, ..target },
        Target {
            record: sibling,
            ..target
        },
    ]
}

fn decisions(binding: Binding) -> io::Result<String> {
    let mut trace = String::new();
    for (record, sibling) in [
        (FIRST, SECOND.record),
        (SECOND, FIRST.record),
        (LOT, Record(20)),
    ] {
        let target = Target { binding, ..record };
        let saved = Link::confirm(target, Some(target))
            .ok_or_else(|| io::Error::other("missing confirmed link"))?;
        for reply in candidates(target, sibling) {
            for name in [None, None, None, Some("IC")] {
                trace.push(if saved.accepts(reply, name) { 'A' } else { '-' });
            }
        }
    }
    Ok(trace)
}

#[test]
fn selected_records() -> io::Result<()> {
    let desktop = decisions(OWNER)?;
    let headless = decisions(HEADLESS)?;
    assert_eq!(desktop, headless);
    assert_eq!(desktop, format!("---A{}", "-".repeat(32)).repeat(3));
    writeln!(io::stdout().lock(), "selected-records-v1 {desktop}")
}

const HEADLESS: Binding = Binding {
    installation: Installation(12),
    grant: Grant(13),
    ..OWNER
};

#[derive(Clone, Copy)]
enum Reference {
    Omitted,
    Cleared,
    Present(Record),
}

impl Link {
    fn article_name(
        self,
        holding: Target,
        reference: Reference,
        article: Target,
        name: Option<&str>,
    ) -> char {
        if self.0 != holding {
            return '-';
        }
        let record = match reference {
            Reference::Omitted => return '-',
            Reference::Cleared => return 'C',
            Reference::Present(record) => record,
        };
        let expected = Target {
            kind: Kind::Article,
            record,
            ..holding
        };
        if article == expected && name.is_some() {
            'A'
        } else {
            'R'
        }
    }
}

fn article_decisions(binding: Binding) -> String {
    let mut trace = String::new();
    for selected in [FIRST, LOT] {
        let holding = Target {
            binding,
            ..selected
        };
        let link = Link(holding);
        let article = Target {
            kind: Kind::Article,
            record: Record(21),
            ..holding
        };
        for visible in [Reference::Present(article.record), Reference::Cleared] {
            for reply in candidates(article, Record(22)) {
                let hidden = Reference::Omitted;
                for reference in [hidden, hidden, hidden, visible] {
                    for name in [None, None, None, Some("IC")] {
                        trace.push(link.article_name(holding, reference, reply, name));
                    }
                }
            }
        }
        for reference in [Reference::Present(article.record), Reference::Cleared] {
            for stale in candidates(holding, SECOND.record).into_iter().skip(1) {
                assert_eq!(
                    link.article_name(stale, reference, article, Some("IC")),
                    '-'
                );
            }
        }
    }
    trace
}

#[test]
fn article_readback() -> io::Result<()> {
    let desktop = article_decisions(OWNER);
    assert_eq!(desktop, article_decisions(HEADLESS));
    assert_eq!(desktop.len(), 576);
    assert_eq!(desktop.matches('A').count(), 2);
    assert_eq!(desktop.matches('R').count(), 70);
    assert_eq!(desktop.matches('C').count(), 72);
    writeln!(io::stdout().lock(), "article-readback-v1 {desktop}")
}
```
