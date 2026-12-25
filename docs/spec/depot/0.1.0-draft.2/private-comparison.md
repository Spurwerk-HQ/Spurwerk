# Comparing private reads and local imports

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

## Cases

For [vehicle 17](examples/read-private.json) retain the basic name and
vary the [read grants](fields.md) for purchase, warranty, receipts and
warranty files independently. Add synthetic warranty terms and a file
reference to the example. For each of the 16 member masks try all 16
installation masks. Assign the least significant bit to purchase, then
the next three to warranty, receipts and warranty files in that order.
Compare the presence of each category in the schema-checked response
with Depot's decision on its representative field. A visible field
gives `V` and an omitted one gives `-`. No value crosses repositories.

Run each decision for desktop and headless with an empty Collection field
and with a previous import. A preview or a decision to keep the local value
preserves the Collection. Adopting a visible offer requires an explicit,
successful save of the Collection. A manual Project save qualifies only
when it also saves the Collection. A withdrawn field clears the preview
and cannot clear a saved value or supply an offer for a later save.

On logout, disconnection or detected revocation, discard the preview and
the grant marker for that pairing. Ignore late replies. Remove a saved
import only on the explicit removal path at disconnection. Exercise a
different installation, a different grant and both together.

## Reproduction

Prepare the [isolated package](authorisation-trial.md#reproduction) and
[save trial](save-trial.md#reproduction) with Rust 1.100.1. Use the
[Depot field test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/920b445b318c9df0d0df08110365b334f2f9a81a007a1815906df461e5e7abbf/crates/inventory-policy/tests/fields.rs).
After [running both comparisons](comparison-checks.md#run-both-comparisons)
run this block in the same PowerShell 7.7.1 session from the Spurwerk root.
Keep the temporary output outside both repositories. The helper requires
an exact match before it creates the sample.

```powershell
$base = 'docs/spec/depot/0.1.0-draft.2'
$schema = Get-Content -Raw -LiteralPath (Join-Path $base 'exchange.json')
$fixture = Get-Content -Raw -LiteralPath (Join-Path $base 'examples/read-private.json')
if (!(Test-Json -Json $fixture -Schema $schema)) { throw 'Invalid private example' }
$categories = 'purchase', 'warranty', 'receipts', 'warrantyFiles'
$limit = 1 -shl $categories.Count
$rows = foreach ($member in 0..($limit - 1)) {
    foreach ($installation in 0..($limit - 1)) {
        $response = $fixture | ConvertFrom-Json -AsHashtable
        $fields = $response.item.fields
        if ($response.item.record -cne 'vehicle-17' -or
            $fields.purchase.price.amount -cne '125.50' -or
            $fields.warranty.provider -cne 'Sample' -or
            $fields.receipts[0] -cne 'invoice17') { throw 'Unexpected example' }
        $fields.name = 'Unit 17'
        $fields.warranty.terms = 'Sample cover'
        $fields.warrantyFiles = @('cover17')
        for ($index = 0; $index -lt $categories.Count; $index++) {
            $right = 1 -shl $index
            if (!($member -band $right) -or !($installation -band $right)) {
                $fields.Remove($categories[$index])
            }
        }
        $json = $response | ConvertTo-Json -Depth 16 -Compress
        if (!(Test-Json -Json $json -Schema $schema)) { throw 'Invalid projection' }
        $received = ($json | ConvertFrom-Json -AsHashtable).item.fields
        if ($received.name -cne 'Unit 17') { throw 'Missing basic field' }
        foreach ($key in $categories) {
            if ($received.ContainsKey($key)) { 'V' } else { '-' }
        }
    }
}
$sample = Get-DepotTrace $depot fields private_reads 'private-reads-v1 ' @(
    '-p', 'spwk-depot-inventory-policy'
)
Write-DepotSample 'private.bin' $sample ($rows -join '')
```

Save the Rust block below as `tests/save/private.rs` in the scratch
package. Append a blank line and these two lines to `tests/save.rs`.

```text
#[path = "save/private.rs"]
mod private;
```

Repeat the [Cargo checks](authorisation-trial.md#reproduction) from
the package root. The test only handles synthetic decisions. It uses
a grant number to represent a credential and no actual secret.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local adoption of independently visible fields on a synthetic vehicle.

use super::{Binding, Grant, Installation, OWNER, Save};

const RIGHTS: usize = 4;
const MASKS: usize = 1 << RIGHTS;
const SAMPLE: &[u8; RIGHTS * MASKS * MASKS] = include_bytes!("../../private.bin");
const HEADLESS: Binding = Binding {
    installation: Installation(5),
    grant: Grant(6),
    ..OWNER
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Value {
    Saved,
    Offered,
}

#[derive(Clone, Copy)]
enum Choice {
    Preview,
    KeepLocal,
    Adopt,
}

#[derive(Clone, Copy)]
enum End {
    Logout,
    Revoked,
    Disconnect,
    DisconnectAndRemove,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct LocalField {
    pairing: Binding,
    credential: Option<Grant>,
    preview: Option<Value>,
    collection: Option<Value>,
}

impl LocalField {
    fn open(pairing: Binding, saved: Option<Value>) -> Self {
        Self {
            pairing,
            credential: Some(pairing.grant),
            preview: None,
            collection: saved,
        }
    }

    fn show(&mut self, source: Binding, offer: Option<Value>) {
        if self.pairing == source && self.credential == Some(source.grant) {
            self.preview = offer;
        }
    }

    fn decide(&mut self, choice: Choice, save: Save) {
        if let (Choice::Adopt, Save::Collection | Save::ProjectWithCollection, Some(value)) =
            (choice, save, self.preview)
        {
            self.collection = Some(value);
        }
    }

    fn end(&mut self, source: Binding, reason: End) {
        if self.pairing != source {
            return;
        }
        self.credential = None;
        self.preview = None;
        if let End::DisconnectAndRemove = reason {
            self.collection = None;
        }
    }
}

#[test]
fn adoption_requires_access_review_and_a_collection_save() {
    for (row, projection) in SAMPLE.as_chunks::<RIGHTS>().0.iter().enumerate() {
        let common = (row / MASKS) & (row % MASKS);
        for (index, &marker) in projection.iter().enumerate() {
            let offered = (common & (1 << index) != 0).then_some(Value::Offered);
            assert_eq!(marker, if offered.is_some() { b'V' } else { b'-' });
            for pairing in [OWNER, HEADLESS] {
                for saved in [None, Some(Value::Saved)] {
                    let mut field = LocalField::open(pairing, saved);
                    field.show(pairing, (marker == b'V').then_some(Value::Offered));
                    assert_eq!(field.preview, offered);
                    assert_eq!(field.collection, saved);
                    for mode in [Save::Collection, Save::ProjectWithCollection] {
                        for choice in [Choice::Preview, Choice::KeepLocal] {
                            field.decide(choice, mode);
                            assert_eq!(field.collection, saved);
                        }
                        let mut adopted = field;
                        adopted.decide(Choice::Adopt, mode);
                        assert_eq!(adopted.collection, offered.or(saved));
                    }
                    for mode in [Save::Autosave, Save::ProjectOnly, Save::Failed] {
                        field.decide(Choice::Adopt, mode);
                        assert_eq!(field.collection, saved);
                    }
                }
            }
        }
    }
}

fn distinct_pairings() -> impl Iterator<Item = (Binding, Binding)> {
    [OWNER, HEADLESS].into_iter().flat_map(|active| {
        let other = if active == OWNER { HEADLESS } else { OWNER };
        [
            (active, other),
            (
                active,
                Binding {
                    grant: other.grant,
                    ..active
                },
            ),
            (
                active,
                Binding {
                    installation: other.installation,
                    ..active
                },
            ),
        ]
    })
}

#[test]
fn withdrawing_one_preview_prevents_late_adoption() {
    for (active, other) in distinct_pairings() {
        let mut field = LocalField::open(active, Some(Value::Saved));
        field.show(active, Some(Value::Offered));
        field.show(other, None);
        assert_eq!(field.preview, Some(Value::Offered));
        field.show(active, None);
        field.show(other, Some(Value::Offered));
        field.decide(Choice::Adopt, Save::Collection);
        assert_eq!(field.preview, None);
        assert_eq!(field.collection, Some(Value::Saved));
        assert_eq!(field.credential, Some(active.grant));
    }
}

#[test]
fn ending_one_pairing_preserves_the_other_and_blocks_late_replies() {
    for (active, other) in distinct_pairings() {
        for reason in [
            End::Logout,
            End::Revoked,
            End::Disconnect,
            End::DisconnectAndRemove,
        ] {
            let mut field = LocalField::open(active, None);
            field.show(active, Some(Value::Offered));
            field.decide(Choice::Adopt, Save::Collection);
            let before = field;
            field.end(other, reason);
            assert_eq!(field, before);
            field.end(active, reason);
            field.show(active, Some(Value::Offered));
            field.decide(Choice::Adopt, Save::ProjectWithCollection);
            assert_eq!(field.preview, None);
            assert_eq!(field.credential, None);
            let expected = match reason {
                End::DisconnectAndRemove => None,
                End::Logout | End::Revoked | End::Disconnect => Some(Value::Offered),
            };
            assert_eq!(field.collection, expected);
        }
    }
}
```

## Results

On 22 December 2026 on Windows x86-64 all 256 projections matched.
Of the 1,024 decisions, 256 permitted a read and 768 withheld the field.
Flipping each marker separately, truncating the sample or extending it
gave 1,026 refusals before file creation.

All three tests passed. Ten faulty variants failed. They admitted
autosave or a Project-only save, imported a preview, kept a withdrawn
offer, cleared a saved value on omission, accepted a late reply, checked
only the grant or only the installation, removed an import at logout
or retained a credential.

This comparison covers decisions in memory for one field at a time.
Check actual storage, Project exclusion, removal of credentials, backup
warnings, attachment access and the [publication criteria](checks.md)
separately. The trial opens no connection.
