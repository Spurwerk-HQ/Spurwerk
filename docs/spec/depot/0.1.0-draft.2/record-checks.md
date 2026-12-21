# Offline record checks for draft.2

> **Doc type:** Living spec — synthetic review cases. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Fields](fields.md) · [Conformance](checks.md)

Run the [38 structural cases](checks.md#offline-validator) first. Use PowerShell 7.7.1
from the repository root. This second check works independently of the schema's
format assertions. It exercises the four opening profiles of the synthetic locomotive
and calendar rules on the private view. The negative cases change one condition at a
time in memory. A failure to load either fixture must stop the check.

```powershell
$ErrorActionPreference = 'Stop'
$examples = 'docs/spec/depot/0.1.0-draft.2/examples'
function Read-DepotSample([string]$name) {
    $document = Get-Content -Raw -LiteralPath (Join-Path $examples "$name.json") |
        ConvertFrom-Json -AsHashtable -DateKind String
    if ($document.context.version -cne '0.1.0-draft.2' -or
        $document.item.record -cne 'vehicle-17') { throw "Unexpected fixture $name" }
    return $document.item.fields
}

function ConvertTo-DepotMicrometres([string]$value) {
    if ($value -cnotmatch '\A(0|[1-9][0-9]{0,8})(?:\.([0-9]{1,3}))?\z') {
        throw 'Invalid measurement fixture'
    }
    return [long]$Matches[1] * 1000 + [long]([string]$Matches[2]).PadRight(3, '0')
}

function Test-DepotSections($profiles) {
    foreach ($profile in $profiles) {
        $last = -1
        foreach ($section in $profile.sections) {
            $height = ConvertTo-DepotMicrometres $section.aboveRailMm
            $left = ConvertTo-DepotMicrometres $section.leftMm
            $right = ConvertTo-DepotMicrometres $section.rightMm
            $width = ConvertTo-DepotMicrometres $section.widthMm
            if ($height -le $last -or $left + $right -ne $width) { return $false }
            $last = $height
        }
    }
    return $true
}

function Test-DepotPeriod($warranty) {
    $start = [datetime]::MinValue
    $end = [datetime]::MinValue
    $culture = [cultureinfo]::InvariantCulture
    return [datetime]::TryParseExact($warranty.start, 'yyyy-MM-dd', $culture, 'None', [ref]$start) -and
        [datetime]::TryParseExact($warranty.end, 'yyyy-MM-dd', $culture, 'None', [ref]$end) -and
        $start -le $end
}

$profiles = (Read-DepotSample 'record').dimensions.openings
if ($profiles.Count -ne 4 -or !(Test-DepotSections $profiles)) { throw 'Opening fixture' }
$first = $profiles[0].sections[0]
$first.widthMm = '41'
if (Test-DepotSections $profiles) { throw 'Inconsistent width accepted' }
$first.leftMm = '20.001'
$first.widthMm = '40.001'
if (!(Test-DepotSections $profiles)) { throw 'Lost micrometre' }
$next = $first.Clone()
$profiles[0].sections += $next
if (Test-DepotSections $profiles) { throw 'Duplicate height accepted' }
$next.aboveRailMm = '29.999'
if (Test-DepotSections $profiles) { throw 'Descending heights accepted' }
$next.aboveRailMm = '30.001'
if (!(Test-DepotSections $profiles)) { throw 'Increasing heights rejected' }

$period = (Read-DepotSample 'read-private').warranty
if (!(Test-DepotPeriod $period)) { throw 'Warranty fixture' }
foreach ($day in '2026-02-31', '2026-02-29', '2025-12-31') {
    $period.end = $day
    if (Test-DepotPeriod $period) { throw "Invalid period accepted for $day" }
}
foreach ($day in '2026-01-01', '2028-02-29') {
    $period.end = $day
    if (!(Test-DepotPeriod $period)) { throw "Valid period rejected for $day" }
}
'Passed six positive and six negative semantic cases.'
```

Repeat the semantic cases with the [independent Rust trial](record-trial.md).
These checks take complete, structurally checked sample groups. A consumer still
has to validate every applicable date and measurement on the resulting record,
including edits and authorised clears. An omitted or withheld date supplies no
boundary for comparison. Missing visibility must never justify replacing a group.

For the pairing review, inspect both the desktop view and console output with
synthetic inputs. Only the user code and verification address belong in the prompt.
The separate device code must be absent from displayed text, links, history and
logs. On refusal or expiry no installation grant may appear. This remains a
behavioural check for M2.
