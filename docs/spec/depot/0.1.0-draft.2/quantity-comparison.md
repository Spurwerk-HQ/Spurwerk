# Exact remainders for a stock lot

> **Doc type:** Living spec — isolated comparison for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Field rules](fields.md) · [Conformance](checks.md) · [Lot visibility](lot-comparison.md)

Start with an authorised balance. A visible position alone cannot supply
it. Check what remains after a requested positive movement. A counted lot
must stay a count and a measured lot must stay a length. Reject an
excessive movement. Report a precise remainder only when it fits the
requested representation, including its limit of nine integral digits.

For example, removing 999.999 mm from 1 m leaves 0.001 mm. Three places
in metres would lose the entire remainder. Refuse that representation.
The example exercises arithmetic before saving. It grants no right to
assign a balance or make a stock change.

## Reproduction

Use the [isolated package](authorisation-trial.md#reproduction) under the
owner's Rust 1.100.1 exception. Save the Rust block below as
`tests/quantities.rs`. Run the [comparison helpers](comparison-checks.md#run-both-comparisons)
and this PowerShell block from the repository root in the same session.
Use [the matching Depot trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/c49dd2c2c437bde50f0aacb70c8dc387565ff1ac5a2e19ae01a903f1b6e63565/crates/inventory-policy/tests/quantities.rs).
All samples are synthetic.

Validate each balance in the [lot response](examples/placements.json)
without exposing the two positions. Use the same thirteen amounts as
movements, including zero as a refusal case. For each pair request
pieces, millimetres with three fractional digits, then metres with
three and two. The reference uses decimal millimetres. Each result
occupies twelve characters with leading zeroes for the coefficient
or twelve dashes for a refusal. Compare every character with each
Rust implementation. This encoding stays outside the API.

```powershell
$base = 'docs/spec/depot/0.1.0-draft.2'
$schema = Get-Content -Raw -LiteralPath (Join-Path $base 'exchange.json')
$example = Get-Content -Raw -LiteralPath (Join-Path $base 'examples/placements.json')
$sample = $example | ConvertFrom-Json -AsHashtable
function Test-LotBalance($Unit, $Amount) {
    $sample.item.fields = @{ balance = @{ amount = $Amount; unit = $Unit } }
    $json = ConvertTo-Json -InputObject $sample -Depth 10 -Compress
    Test-Json -Json $json -Schema $schema -ErrorAction SilentlyContinue
}
$numbers = [ordered]@{
    piece = '0', '1', '999999999'
    mm = '0.001', '0.01', '500', '999.999', '999999999.999'
    m = '0.000', '0.5', '1', '1.250', '999999999.999'
}
$culture = [cultureinfo]::InvariantCulture
$amounts = foreach ($unit in $numbers.Keys) {
    foreach ($number in $numbers[$unit]) {
        if (!(Test-LotBalance $unit $number)) { throw "Invalid $unit balance" }
        $value = [decimal]::Parse($number, $culture)
        if ($unit -ceq 'm') { $value *= 1000 }
        @{ Counted = $unit -ceq 'piece'; Value = $value }
    }
}
foreach ($invalid in '1.0', '1.5', '1000000000') {
    if (Test-LotBalance 'piece' $invalid) { throw 'Accepted invalid count' }
}
foreach ($invalid in '+1', '-1', '01', '1e3', '1.0000', '1000000000', '1,5', 1) {
    if (Test-LotBalance 'mm' $invalid) { throw 'Accepted invalid length' }
}
$formats = @(
    @{ Counted = $true; Step = 1d; Limit = 1000000000d }
    @{ Counted = $false; Step = 0.001d; Limit = 1000000000000d }
    @{ Counted = $false; Step = 1d; Limit = 1000000000000d }
    @{ Counted = $false; Step = 10d; Limit = 100000000000d }
)
function Get-RemainderDigits($Balance, $Movement, $Format) {
    if ($Balance.Counted -ne $Movement.Counted -or $Balance.Counted -ne $Format.Counted -or
        $Movement.Value -le 0 -or $Balance.Value -lt $Movement.Value) { return '------------' }
    $digits = ($Balance.Value - $Movement.Value) / $Format.Step
    if ($digits -ge $Format.Limit -or [decimal]::Truncate($digits) -ne $digits) {
        return '------------'
    }
    $digits.ToString('000000000000', $culture)
}
$cases = foreach ($balance in $amounts) {
    foreach ($movement in $amounts) {
        foreach ($format in $formats) { Get-RemainderDigits $balance $movement $format }
    }
}
if ($cases.Count -ne 676 -or @($cases -cne '------------').Count -ne 79) {
    throw 'Unexpected stock matrix'
}
$package = @('-p', 'spwk-depot-inventory-policy')
$actual = Get-DepotTrace $depot quantities lot_remainders 'quantities-v1 ' $package
$client = Get-DepotTrace $trial quantities lot_remainders 'quantities-v1 ' @()
Assert-DepotTraces 'lot arithmetic' $client $actual ($cases -join '')
'All 676 lot comparisons passed.'
```

## Decoded quantities

The common calculation for desktop and headless takes whole pieces or
micrometres. Check that the coefficient multiplied by its step returns
the original remainder. The two entries for 500 mm and 0.5 m must give
the same physical result. A centimetre is the step for two decimal
places in metres, not an additional exchange unit.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check whether a client can represent the complete balance after a stock action.

#![cfg(test)]

use std::io;

#[derive(Clone, Copy)]
enum Stock {
    Pieces(u64),
    Micrometres(u64),
}

#[derive(Clone, Copy)]
enum Precision {
    Pieces,
    Micrometres,
    Millimetres,
    Centimetres,
}

const WHOLE_LIMIT: u64 = 1_000_000_000;
const TWO_PLACES: u64 = 100;
const THREE_PLACES: u64 = 1_000;
const PER_MILLIMETRE: u64 = 1_000;
const PER_CENTIMETRE: u64 = 10_000;

fn exact(length: u64, step: u64, subdivisions: u64) -> Option<u64> {
    let digits = length / step;
    (digits * step == length && digits < WHOLE_LIMIT * subdivisions).then_some(digits)
}

fn remainder(balance: Stock, moved: Stock, output: Precision) -> Option<u64> {
    match (balance, moved, output) {
        (Stock::Pieces(total), Stock::Pieces(count), Precision::Pieces) if count > 0 => {
            total.checked_sub(count)
        }
        (Stock::Micrometres(total), Stock::Micrometres(cut), precision) if cut > 0 => {
            let length = total.checked_sub(cut)?;
            match precision {
                Precision::Pieces => None,
                Precision::Micrometres => exact(length, 1, THREE_PLACES),
                Precision::Millimetres => exact(length, PER_MILLIMETRE, THREE_PLACES),
                Precision::Centimetres => exact(length, PER_CENTIMETRE, TWO_PLACES),
            }
        }
        (Stock::Pieces(_) | Stock::Micrometres(_), _, _) => None,
    }
}

#[test]
fn lot_remainders() -> io::Result<()> {
    use std::io::Write as _;

    let stock = [
        Stock::Pieces(0),
        Stock::Pieces(1),
        Stock::Pieces(999_999_999),
        Stock::Micrometres(1),
        Stock::Micrometres(10),
        Stock::Micrometres(500_000),
        Stock::Micrometres(999_999),
        Stock::Micrometres(999_999_999_999),
        Stock::Micrometres(0),
        Stock::Micrometres(500_000),
        Stock::Micrometres(1_000_000),
        Stock::Micrometres(1_250_000),
        Stock::Micrometres(999_999_999_999_000),
    ];
    let precisions = [
        Precision::Pieces,
        Precision::Micrometres,
        Precision::Millimetres,
        Precision::Centimetres,
    ];
    let mut trace = Vec::new();
    for balance in stock {
        for moved in stock {
            for precision in precisions {
                match remainder(balance, moved, precision) {
                    Some(digits) => write!(trace, "{digits:012}")?,
                    None => trace.extend_from_slice(b"------------"),
                }
            }
        }
    }
    let mut output = io::stdout().lock();
    output.write_all(b"quantities-v1 ")?;
    output.write_all(&trace)?;
    writeln!(output)
}
```

## Evidence

On 21 December 2026 on Windows x86-64 all thirteen valid balances passed
the schema and eleven malformed ones failed. The reference and both
Rust trials agreed on 79 exact results and 597 refusals. The comparison
covers neither a live write nor production parsing.
