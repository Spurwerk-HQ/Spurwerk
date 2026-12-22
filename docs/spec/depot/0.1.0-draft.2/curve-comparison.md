# Required openings on curves

> **Doc type:** Living spec — isolated comparison for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Equipment](fields.md#equipment) · [Vehicle](examples/record.json) · [Offline cases](checks.md)

Use the recorded direction of view for the bend and for both offsets.
For the example's 500 mm left curve, the body needs 4 mm on the inside
and the ends need 2 mm on the outside. The recorded 24 mm left and
22 mm right already include both. The same opening can be represented
by 20 mm on each side with the two allowances separate. On a right
curve with the same base offsets the required sides are 22 and 24 mm.
A comparison of widths alone would miss a side reversal.

Validate the reported width and section order before deriving a second
profile. Preserve the source values, inclusion flag, heights and margins.
Do not write a derived span back as a measured value. These calculations
assume one known radius and a single configuration. They say nothing
about a different curve or the opening available on a layout.

## Reproduction

Use the [record trial](record-trial.md#reproduction) and its temporary
package. Add the following lines to `tests/record.rs`. Put the
[separate module](#decoded-profile) in `tests/record/curve.rs`.

```rust
#[path = "record/curve.rs"]
mod curve;
```

From the Spurwerk root, run the [comparison helpers](comparison-checks.md#run-both-comparisons)
and this block in the same PowerShell 7.7.1 session. Use the
[Depot opening tests](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/codex/depot-i0/crates/equipment/tests/opening.rs).
Change only the in-memory copy of the vehicle. Check the original and
two alternate forms against the schema, then omit the flag and substitute
text for the boolean. The arithmetic comparison uses decoded numbers.

```powershell
$base = 'docs/spec/depot/0.1.0-draft.2'
$schema = Get-Content -Raw -LiteralPath (Join-Path $base 'exchange.json')
$vehicle = Get-Content -Raw -LiteralPath (Join-Path $base 'examples/record.json') |
    ConvertFrom-Json -AsHashtable -DateKind String
$curves = @($vehicle.item.fields.dimensions.openings | Where-Object { $_.track -is [System.Collections.IDictionary] })
if ($curves.Count -ne 1) { throw 'Expected one curve' }
$curve = $curves[0]
if ($curve.track.radiusMm -cne '500' -or $curve.track.inwardMm -cne '4' -or
    $curve.track.outwardMm -cne '2' -or $curve.track.direction -cne 'left' -or
    $curve.direction -cne 'A-B' -or $curve.track.included -isnot [bool] -or
    !$curve.track.included -or $curve.sections.Count -ne 1) { throw 'Curve fixture' }
$section = $curve.sections[0]
if ($section.leftMm -cne '24' -or $section.rightMm -cne '22' -or
    $section.widthMm -cne '46' -or $section.aboveRailMm -cne '30') { throw 'Recorded offsets' }
function Test-DepotCurveFixture {
    $json = $vehicle | ConvertTo-Json -Depth 20 -Compress
    Test-Json -Json $json -Schema $schema -ErrorAction SilentlyContinue
}
if (!(Test-DepotCurveFixture)) { throw 'Inclusive profile' }
$section.leftMm = '20'
$section.rightMm = '20'
$section.widthMm = '40'
$curve.track.included = $false
foreach ($side in 'left', 'right') {
    $curve.track.direction = $side
    if (!(Test-DepotCurveFixture)) { throw "Separate offsets for $side" }
}
$curve.track.Remove('included')
if (Test-DepotCurveFixture) { throw 'Missing allowance flag' }
$curve.track.included = 'false'
if (Test-DepotCurveFixture) { throw 'Text flag' }

$case = 'curve_sections'
$client = Get-DepotTrace $trial record "curve::$case" 'curve-v1 ' @()
$service = Get-DepotTrace $depot opening $case 'curve-v1 ' @('-p', 'spwk-depot-equipment')
$expected = foreach ($side in 'left', 'right') {
    foreach ($included in $true, $false) {
        foreach ($pair in @(@(0, 0), @(4000, 2000), @(1, 0))) {
            $inside = if ($included) { 0 } else { $pair[0] }
            $outside = if ($included) { 0 } else { $pair[1] }
            $left = if ($side -ceq 'left') { $inside } else { $outside }
            $right = $inside + $outside - $left
            foreach ($row in @(@(0, 0, 1), @(30000, 20000, 20000), @(30001, 18001, 15002))) {
                $a = $row[1] + $left
                $b = $row[2] + $right
                '{0:D5}{1:D5}{2:D5}{3:D5}' -f $row[0], $a, $b, ($a + $b)
            }
        }
    }
}
Assert-DepotTraces $case $client $service ($expected -join '')
```

## Decoded profile

Run the common calculation for desktop and headless. Check three levels,
including one on the rail head and two just one micrometre apart. For each
level compare height, left, right and total width in that order. The
five-digit test output uses whole micrometres.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Required offsets for one decoded curve in its recorded viewing direction.

use std::io::{self, Write as _};

use super::{Micrometres, STRAIGHT, Section, opening};

#[derive(Clone, Copy)]
enum Bend {
    Left,
    Right,
}

#[derive(Clone, Copy)]
enum Allowances {
    InProfile,
    Extra,
}

fn required(
    profile: &[Section],
    bend: Bend,
    status: Allowances,
    inward: Micrometres,
    outward: Micrometres,
) -> Option<Vec<Section>> {
    if !opening(profile) {
        return None;
    }
    let (left, right) = match (status, bend) {
        (Allowances::InProfile, _) => (0, 0),
        (Allowances::Extra, Bend::Left) => (inward.0, outward.0),
        (Allowances::Extra, Bend::Right) => (outward.0, inward.0),
    };
    let extra = u128::from(left) + u128::from(right);
    profile
        .iter()
        .map(|row| {
            let span = u128::from(row.width.0) + extra;
            Some(Section {
                height: row.height,
                left: Micrometres(row.left.0.checked_add(left)?),
                right: Micrometres(row.right.0.checked_add(right)?),
                width: Micrometres(u64::try_from(span).ok()?),
            })
        })
        .collect()
}

#[test]
fn refuse_a_bad_width_or_an_unrepresentable_final_span() {
    let bad = Section {
        width: Micrometres(46_000),
        ..STRAIGHT
    };
    let full = Section {
        height: Micrometres(30_001),
        left: Micrometres(u64::MAX - 1),
        right: Micrometres(1),
        width: Micrometres(u64::MAX),
    };
    for bend in [Bend::Left, Bend::Right] {
        let apply = |profile: &[Section], status| {
            required(
                profile,
                bend,
                status,
                Micrometres(4_000),
                Micrometres(2_000),
            )
        };
        for status in [Allowances::Extra, Allowances::InProfile] {
            assert!(apply(&[bad], status).is_none());
            assert!(apply(&[STRAIGHT, STRAIGHT], status).is_none());
        }
        assert!(apply(&[STRAIGHT, full], Allowances::Extra).is_none());
        assert!(apply(&[STRAIGHT, full], Allowances::InProfile).is_some());
    }
}

#[test]
fn curve_sections() -> Result<(), Box<dyn std::error::Error>> {
    let profile = [
        Section {
            height: Micrometres(0),
            left: Micrometres(0),
            right: Micrometres(1),
            width: Micrometres(1),
        },
        STRAIGHT,
        Section {
            height: Micrometres(30_001),
            left: Micrometres(18_001),
            right: Micrometres(15_002),
            width: Micrometres(33_003),
        },
    ];
    let mut trace = Vec::new();
    for bend in [Bend::Left, Bend::Right] {
        for status in [Allowances::InProfile, Allowances::Extra] {
            for (inside, outside) in [(0, 0), (4_000, 2_000), (1, 0)] {
                let rows = required(
                    &profile,
                    bend,
                    status,
                    Micrometres(inside),
                    Micrometres(outside),
                )
                .ok_or("valid opening rejected")?;
                assert_eq!(rows.len(), profile.len());
                for row in rows {
                    for field in [row.height, row.left, row.right, row.width] {
                        write!(trace, "{:05}", field.0)?;
                    }
                }
            }
        }
    }
    let mut output = io::stdout().lock();
    output.write_all(b"curve-v1 ")?;
    output.write_all(&trace)?;
    writeln!(output)?;
    Ok(())
}
```

## Evidence

On 22 December 2026 on Windows x86-64, all three valid vehicle shapes
passed and both invalid flags failed. The Rust 1.100.1 trials and the
separate PowerShell calculation agreed on 36 sections and all 720 digits.
The comparison rejected 2,166 changes. Change one digit at every position
in turn, remove the first digit or append a zero. Run each case on either
side alone and on both together. This checks the shared arithmetic for the
two builds. Live clients, decoding into the model, authorisation and
persistence remain separate checks.
