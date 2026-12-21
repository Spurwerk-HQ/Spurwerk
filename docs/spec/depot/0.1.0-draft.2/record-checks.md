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
and calendar rules on the private view. Corrected 2026-12-21: the reference
check required both warranty bounds and skipped purchase, extension and
maintenance dates. Check each supplied day independently, including later
entries in a list. Only complete periods need an ordering check. The negative cases change one condition at a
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

function Test-DepotDay($day) {
    $value = [datetime]::MinValue
    return $day -is [string] -and $day.Length -eq 10 -and
        [datetime]::TryParseExact($day, 'yyyy-MM-dd', [cultureinfo]::InvariantCulture,
                                  'None', [ref]$value)
}

function Test-DepotPeriod($warranty) {
    foreach ($key in 'start', 'end') {
        if ($warranty.ContainsKey($key) -and !(Test-DepotDay $warranty[$key])) { return $false }
    }
    if ($warranty.ContainsKey('start') -and $warranty.ContainsKey('end') -and
        [string]::CompareOrdinal($warranty.start, $warranty.end) -gt 0) { return $false }
    foreach ($extension in $warranty.extensions) {
        if (!(Test-DepotDay $extension.until)) { return $false }
    }
    return $true
}

function Test-DepotDates($fields) {
    if ($null -ne $fields.purchase -and $fields.purchase.ContainsKey('purchased') -and
        !(Test-DepotDay $fields.purchase.purchased)) { return $false }
    if ($null -ne $fields.warranty -and !(Test-DepotPeriod $fields.warranty)) { return $false }
    foreach ($entry in $fields.maintenance) {
        if (!(Test-DepotDay $entry.day)) { return $false }
        if ($entry.ContainsKey('due') -and !(Test-DepotDay $entry.due)) { return $false }
    }
    return $true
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
$fields = Read-DepotSample 'read-private'
$fields.warranty.Remove('end')
if (!(Test-DepotDates $fields)) { throw 'Start without end rejected' }
$fields.warranty.end = $fields.warranty.start
$fields.warranty.Remove('start')
if (!(Test-DepotDates $fields)) { throw 'End without start rejected' }
$fields.warranty.Remove('end')
if (!(Test-DepotDates $fields)) { throw 'Open cover rejected' }
$fields.warranty.extensions = @(
    @{ until = '2028-02-29'; terms = 'First' }
    @{ until = '2030-01-01'; terms = 'Second' }
)
$fields.maintenance = @(
    @{ entryId = 'm1'; day = '2026-03-01'; work = 'Inspection' }
    @{ entryId = 'm2'; day = '2026-05-01'; due = '2027-05-01'; work = 'Service' }
)
$fields.purchase.purchased = '2000-02-29'
if (!(Test-DepotDates $fields)) { throw 'Valid private record rejected' }
foreach ($field in @(
    @{ group = $fields.purchase; key = 'purchased' }
    @{ group = $fields.warranty; key = 'start' }
    @{ group = $fields.warranty; key = 'end' }
    @{ group = $fields.warranty.extensions[1]; key = 'until' }
    @{ group = $fields.maintenance[1]; key = 'day' }
    @{ group = $fields.maintenance[1]; key = 'due' }
)) {
    $present = $field.group.ContainsKey($field.key)
    $original = $field.group[$field.key]
    foreach ($day in '0000-01-01', '1900-02-29', '2026-04-31', '2026-05', $null) {
        $field.group[$field.key] = $day
        if (Test-DepotDates $fields) { throw "Invalid date accepted for $($field.key)" }
    }
    if ($present) {
        $field.group[$field.key] = $original
    } else {
        $field.group.Remove($field.key)
    }
}
if (!(Test-DepotDates $fields)) { throw 'Restored record rejected' }
'Passed eleven positive and thirty-six negative semantic cases.'
```

Repeat the opening and warranty boundary cases with the [independent Rust trial](record-trial.md).
The checks assume structurally valid groups except for deliberate date mutations. A consumer still
has to validate every applicable date and measurement on the resulting record,
including edits and authorised clears. An omitted or withheld date supplies no
boundary for comparison. Missing visibility must never justify replacing a group.

For the pairing review, inspect both the desktop view and console output with
synthetic inputs. Only the user code and verification address belong in the prompt.
The separate device code must be absent from displayed text, links, history and
logs. On refusal or expiry no installation grant may appear. This remains a
behavioural check for M2.
