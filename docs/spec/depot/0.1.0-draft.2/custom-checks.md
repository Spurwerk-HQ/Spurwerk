# Custom values in complete inventory messages

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Field permissions](fields.md) · [Conformance](checks.md) · [Record checks](record-checks.md)

## Shape and permission

Take a fan diameter defined as a decimal at version `v7`. The string
`10.2` at version `v6` passes the [message schema](exchange.json).
The schema cannot tell which definition applies to this record.
The [Depot permission tests](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/fd9d663a821367c67e335539ae98be6e4b9442563e18ebf6d780ff514b7c42d1/crates/inventory-policy/tests/custom.rs)
reject an unrecognised version even with matching grants for that version.

For R-COL-11 to R-COL-13 exercise these cases independently in desktop and headless.

| Condition | Required result |
|---|---|
| The member or the installation lacks the definition or its value grant. | Omit the value before lookup. Preserve any saved local copy. |
| A definition is unknown, ambiguous or has a different type or version. | Stop the write. Keep the existing record intact. |
| The custom value represents a price. | Require financial read access in addition to the custom grants. Refuse writes. |
| An edit replaces a group containing a concealed inscription. | Check the stored set and the replacement. Reject the entire edit if permission for a removed value is missing. |
| An edit omits the group. | Preserve stored values. Only an authorised explicit clear can remove the whole group. |

## Full message check

Use PowerShell 7.7.1 from the repository root after the
[fixture checks](checks.md#offline-validator). Start each case from a
fresh example. Keep the controls separate from the permission checks.

```powershell
$ErrorActionPreference = 'Stop'
$base = 'docs/spec/depot/0.1.0-draft.2'
$schema = Get-Content -Raw -LiteralPath (Join-Path $base 'exchange.json')

$cases = @{ create = 0; edit = 0; record = 0 }
$matchesByRole = $cases.Clone()
function Test-DepotCustomGroup([string]$sample, [hashtable]$group, [bool]$expected) {
    $path = Join-Path $base "examples/$sample.json"
    $body = Get-Content -LiteralPath $path -Raw | ConvertFrom-Json -AsHashtable -DateKind String
    if ($body.context.version -cne '0.1.0-draft.2') { throw 'Unexpected contract' }
    switch ($sample) {
        'create' { $fields = $body.fields }
        'edit'   { $fields = $body.patch }
        'record' {
            if ($group.Contains('valueType')) {
                $body.item.kind = 'definition'
                $body.item.record = 'fan'
                $body.item.fields = @{}
            }
            $fields = $body.item.fields
        }
        default { throw 'Unexpected example' }
    }
    foreach ($name in $group.Keys) { $fields.Add($name, $group[$name]) }
    $json = ConvertTo-Json -InputObject $body -Depth 50 -Compress
    if (!(Test-Json -Json $json)) { throw 'Invalid JSON' }
    $valid = Test-Json -Json $json -Schema $schema -ErrorAction SilentlyContinue
    $cases[$sample]++
    if ($valid) { $matchesByRole[$sample]++ }
    if ($valid -ne $expected) { throw "Unexpected $sample result, expected $expected" }
}

foreach ($sample in 'create', 'edit', 'record') {
    foreach ($size in 0, 1, 32, 33) {
        $items = @(for ($i = 0; $i -lt $size; $i++) {
            @{ definition = "fan_$i"; version = 'v7'; value = '10.2' }
        })
        Test-DepotCustomGroup $sample @{ custom = $items } ($size -in 1, 32)
    }
    Test-DepotCustomGroup $sample @{ custom = $null } ($sample -ne 'create')
    $stale = @{ definition = 'fan'; version = 'v6'; value = '10.2' }
    Test-DepotCustomGroup $sample @{ custom = @($stale) } $true
    foreach ($key in 'definition', 'version', 'value') {
        $item = @{ definition = 'fan'; version = 'v7'; value = '10.2' }
        $item.Remove($key)
        Test-DepotCustomGroup $sample @{ custom = @($item) } $false
    }
    foreach ($kind in 'text', 'decimal', 'date', 'script') {
        $group = @{ definitionVersion = 'v7'; valueType = $kind }
        Test-DepotCustomGroup $sample $group ($sample -eq 'record' -and $kind -ne 'script')
    }
    foreach ($length in 0, 1, 512, 513) {
        $item = @{ definition = 'fan'; version = 'v7'; value = ('a' * $length) }
        Test-DepotCustomGroup $sample @{ custom = @($item) } ($length -in 1, 512)
    }
}
$accepted = @{ create = 5; edit = 6; record = 9 }
foreach ($role in $accepted.Keys) {
    if ($cases[$role] -ne 17 -or $matchesByRole[$role] -ne $accepted[$role]) {
        throw "Incomplete custom cases for $role"
    }
}
'Checked 51 complete messages for custom values and definition metadata.'
```

The [joint run](comparison-suite.md#record-controls) requires 17 checks per role,
including five accepted creations, six edits and nine reads.
On 22 December 2026 the full message check passed on Windows x86-64.
The 48 type, presence, size and length cases agreed with
[Depot's checks of individual groups](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/fd9d663a821367c67e335539ae98be6e4b9442563e18ebf6d780ff514b7c42d1/docs/i0-trust.md#custom-field-permissions).
All three stale versions passed structural validation. Test the actual
client decisions and server classification separately before claiming
compatibility for a product pair.
