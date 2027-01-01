# Comparing a distributed lot with Depot

> **Doc type:** Living spec — isolated comparison for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Field rules](fields.md) · [Conformance](checks.md) · [Comparison helpers](comparison-checks.md#run-both-comparisons)

The [sample lot](examples/placements.json) contains twelve pieces of track.
Four are in a box and eight on a shelf. Read the total only from an
authorised `balance`. A partial list cannot establish it. Visible pieces
of the same lot at the same revision cannot exceed its stated balance.
Never treat an omitted placement as an instruction to delete local data.

## Grant combinations

Keep the sample name readable. Vary three rights independently for the
member and the installation. Use a test index from zero to seven for
each. Add one for the balance, two for the box and four for the shelf.
Only a right present on both sides permits disclosure. No test index or
placeholder goes into an API response.

Check all eight views against the exchange schema and use their decoded
piece counts to predict 64 projections. For each member index in ascending
order vary the installation index from zero to seven. Compare all three
fields with the [independent Depot observations](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/42879328c3c20acb20441daf0752a65473d4d9c34013a1dab8204a4aa558c35a/crates/inventory-policy/tests/placements.rs).
Each observation has two characters for each of the balance, box and
shelf. Use leading zeroes for these small fixture counts and `--` for
a hidden amount. The six characters `--04--` represent only four visible
pieces in the box. Even `--0408` carries no confirmed total.

On 21 December 2026 on Windows x86-64 all eight JSON views passed the
schema check and the 64 observations matched. Desktop and headless each
accepted their own 64 replies and refused the other subscription's 64.
Changing each of the 384 sample characters in turn, truncating the sample
or appending a character failed before writing. Seven modified client
copies failed the Rust tests. They inferred totals from positions, confused
slots, inverted the client check or changed the upper bound. The original
three tests passed again afterwards.

## Reproduction

Use the [isolated package](authorisation-trial.md#reproduction) under the
owner's Rust 1.100.1 exception. Save the Rust block as `tests/lot.rs`.
Run the [comparison helpers](comparison-checks.md#run-both-comparisons)
and this PowerShell block from the repository root in the same session.
Use a fresh scratch package each time. The block checks the entire sample
before creating `lot.bin` once. The sample contains only synthetic data.

```powershell
$base = 'docs/spec/depot/0.1.0-draft.2'
$lotSchema = Get-Content -Raw -LiteralPath (Join-Path $base 'exchange.json')
$fixture = Get-Content -Raw -LiteralPath (Join-Path $base 'examples/placements.json')
if (!(Test-Json -Json $fixture -Schema $lotSchema)) { throw 'Invalid lot fixture' }
$stock = ($fixture | ConvertFrom-Json -AsHashtable).item.fields
function Get-LotPieces($Quantity) {
    if ($Quantity.unit -cne 'piece' -or $Quantity.amount -cnotmatch '\A[1-9][0-9]?\z') {
        throw 'Expected the small positive piece counts of the fixture'
    }
    $Quantity.amount.PadLeft(2, '0')
}
$views = foreach ($rights in 0..7) {
    $projected = $fixture | ConvertFrom-Json -AsHashtable
    $fields = @{ name = 'Test straight' }
    if ($rights -band 1) { $fields.balance = $stock.balance }
    $places = @($stock.placements | Where-Object {
        ($_.locationId -ceq 'box-1' -and ($rights -band 2)) -or
        ($_.locationId -ceq 'shelf-3' -and ($rights -band 4))
    })
    if ($places.Count) { $fields.placements = $places }
    $projected.item.fields = $fields
    $json = ConvertTo-Json -InputObject $projected -Depth 10 -Compress
    if (!(Test-Json -Json $json -Schema $lotSchema)) { throw 'Invalid projected lot' }
    $received = ($json | ConvertFrom-Json -AsHashtable).item.fields
    $amounts = [System.Collections.Hashtable]::new([StringComparer]::Ordinal)
    if ($received.ContainsKey('balance')) {
        $amounts.Add('balance', (Get-LotPieces $received.balance))
    }
    foreach ($place in $received.placements) {
        $amounts.Add($place.locationId, (Get-LotPieces $place.quantity))
    }
    $row = foreach ($key in 'balance', 'box-1', 'shelf-3') { $amounts[$key] ?? '--' }
    $row -join ''
}
if ($views.Count -ne 8 -or $views[7] -cne '120408' -or $stock.placements.Count -ne 2) {
    throw 'Unexpected lot quantities'
}
$cases = foreach ($member in 0..7) {
    foreach ($installation in 0..7) { $views[$member -band $installation] }
}
$lot = Get-DepotTrace $depot placements distributed_lot 'lot-v1 ' @('-p', 'spwk-depot-inventory-policy')
Write-DepotSample 'lot.bin' $lot ($cases -join '')
Push-Location -LiteralPath $trial
try {
    $result = cargo +1.100.1 test --locked --offline --target-dir (Join-Path $outputRoot 'lot') --test lot
    if ($LASTEXITCODE -or !($result -cmatch '^test result: ok\. 3 passed; 0 failed; 0 ignored;') -or
        $result -cnotcontains 'test distributed_lot ... ok') { throw 'Lot comparison failed' }
    'Both clients passed the lot comparison.'
} finally {
    Pop-Location
}
```

## Decoded client decisions

Each client takes only its own reply. Verify the three amounts against
the authorised subsets and refuse the peer's reply even when the quantities
match. Client identity here stands for two distinct subscriptions. The
[page trial](pages-trial.md) separately checks dispatch and generation.
These cases exercise a fixed two-position example after decoding. They
cannot establish production filtering, transport, storage or UI behaviour.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Keep a lot balance separate from the quantities visible at individual positions.

#![cfg(test)]

const SAMPLE: &[u8; 384] = include_bytes!("../lot.bin");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Client {
    Desktop,
    Headless,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Pieces(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Lot {
    balance: Option<Pieces>,
    boxed: Option<Pieces>,
    shelved: Option<Pieces>,
}

#[derive(Debug, Eq, PartialEq)]
enum Refusal {
    OtherClient,
    InvalidSample,
    Excess,
}

fn pieces(pair: [u8; 2]) -> Result<Option<Pieces>, Refusal> {
    Ok(match &pair {
        b"--" => None,
        b"12" => Some(Pieces(12)),
        b"04" => Some(Pieces(4)),
        b"08" => Some(Pieces(8)),
        _ => return Err(Refusal::InvalidSample),
    })
}

fn accept(current: Client, source: Client, row: [[u8; 2]; 3]) -> Result<Lot, Refusal> {
    if current != source {
        return Err(Refusal::OtherClient);
    }
    let [balance, boxed, shelved] = row;
    let lot = Lot {
        balance: pieces(balance)?,
        boxed: pieces(boxed)?,
        shelved: pieces(shelved)?,
    };
    if let Some(total) = lot.balance {
        let visible: u16 = [lot.boxed, lot.shelved]
            .into_iter()
            .flatten()
            .map(|amount| u16::from(amount.0))
            .sum();
        if visible > u16::from(total.0) {
            return Err(Refusal::Excess);
        }
    }
    Ok(lot)
}

#[test]
fn a_box_alone_cannot_establish_the_balance() -> Result<(), Refusal> {
    let row = [*b"--", *b"04", *b"--"];
    let lot = accept(Client::Desktop, Client::Desktop, row)?;
    assert_eq!(lot.boxed, Some(Pieces(4)));
    assert_eq!(lot.shelved, None);
    assert_eq!(lot.balance, None);
    Ok(())
}

#[test]
fn visible_pieces_cannot_exceed_a_stated_balance() {
    let row = [*b"08", *b"04", *b"08"];
    assert_eq!(
        accept(Client::Desktop, Client::Desktop, row),
        Err(Refusal::Excess)
    );
}

#[test]
fn distributed_lot() {
    let pairs = SAMPLE.as_chunks::<2>().0;
    let rows = pairs.as_chunks::<3>().0;
    let members = rows.as_chunks::<8>().0;
    assert_eq!(members.len(), 8);
    for (client, other) in [
        (Client::Desktop, Client::Headless),
        (Client::Headless, Client::Desktop),
    ] {
        for (member, installations) in members.iter().enumerate() {
            for (installation, &row) in installations.iter().enumerate() {
                let allows =
                    |scopes: &[usize]| scopes.contains(&member) && scopes.contains(&installation);
                let expected = Lot {
                    balance: allows(&[1, 3, 5, 7]).then_some(Pieces(12)),
                    boxed: allows(&[2, 3, 6, 7]).then_some(Pieces(4)),
                    shelved: allows(&[4, 5, 6, 7]).then_some(Pieces(8)),
                };
                assert_eq!(
                    accept(client, client, row),
                    Ok(expected),
                    "{client:?}, member {member}, installation {installation}"
                );
                assert_eq!(accept(client, other, row), Err(Refusal::OtherClient));
            }
        }
    }
}
```
