# Inventory examples for draft.3

> **Doc type:** Living spec — synthetic exchange checks. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Joint comparison](comparison-suite.md) · [Schema checks](checks.md)

Run this block after both blocks of the schema checks in PowerShell
7.7.1. The [assembler](comparison-setup.md) includes it in contract and joint runs.
The input is the reviewed [draft.2 example set](../0.1.0-draft.2/examples/create.json)
with its tracked LF formatting. The inherited lot creation and this
draft's [article creation](examples/create.json) are separate cases.
Neither is a template for converting live requests.

## Scope of the version change

Corrected 2026-12-23. Replacing the version throughout a valid edit also
changed a note containing the old version. Match the fixed start of the
example and change only the value of `context.version`. Keep both problem
bodies and the deliberately wrong version unchanged. The two schemas
may differ only in their identifier and context version. A comparison
that ignored a soft hyphen missed a change in the version text.

A truncated negative example also counted as a schema rejection. Check
JSON syntax first. For each rejection require a positive control for
the intended operation. Apply one specified correction in a disposable
copy. For a forbidden field, substitute a permitted field in the same
patch. A second fault outside that change must still fail the run.

```powershell
function Get-ExchangeExample([string]$Name, [string]$Text) {
    if (!(Test-Json -Json $Text -ErrorAction SilentlyContinue)) { throw "Invalid JSON in $Name" }
    if ($Name -cin 'problem','deny-problem','deny-version') { return $Text }
    $start = '{' + [char]10 + '  "context": {' + [char]10 + '    "version": "'
    if (!$Text.StartsWith($start + $prior + '",', [StringComparison]::Ordinal)) {
        throw "Unexpected context in $Name"
    }
    $start + $version + $Text.Substring($start.Length + $prior.Length)
}

function Assert-ExchangeSchema([string]$Original, [string]$Exchange) {
    $id = 'https://spurwerk.org/schemas/depot/' + $prior + '/exchange.json'
    $field = '"version": { "const": "' + $prior + '" }'
    $expected = $Original
    foreach ($part in $id, $field) {
        if ($expected.Split($part,[StringSplitOptions]::None).Count -ne 2) {
            throw 'Unexpected version declaration'
        }
        $expected = $expected.Replace($part,$part.Replace($prior,$version))
    }
    if (![string]::Equals($Exchange,$expected,[StringComparison]::Ordinal)) {
        throw 'Inventory drift'
    }
}

function Get-ExchangeControl([string]$Name, [string]$Text) {
    $restricted = @{
        'deny-absolute-stock'='available'
        'deny-finance'='purchase'
        'deny-guarantee'='warranty'
        'deny-receipts'='receipts'
        'deny-unknown'='other'
    }
    $body = ConvertFrom-Json -InputObject $Text -AsHashtable -DateKind String
    switch -CaseSensitive ($Name) {
        'deny-archive-fields' { $body.item.archived = $false }
        'deny-cv' {
            $body.patch.technical.Remove('cv')
            $body.patch.technical.drive = 'fitted'
        }
        'deny-empty' { $body.patch.notes = 'Inspection' }
        'deny-local-id' { $body.Remove('collectionId') }
        'deny-missing-receipt-operation' { $body.operation = 'op17' }
        'deny-missing-revision' { $body.revision = 'r3' }
        'deny-no-quantity' { $body.initial = @{ amount='1'; unit='piece' } }
        'deny-null-movement-operation' { $body.items[0].fields.movements[0].Remove('operation') }
        'deny-problem' { $body.status = 412 }
        'deny-upload-size' { $body.size = 20MB }
        'deny-upload-type' { $body.mediaType = 'application/pdf' }
        'deny-version' { $body.context.version = $version }
        'deny-zero-curve' { $body.patch.dimensions.openings[0].track.radiusMm = '500' }
        'deny-zero-move' { $body.action.quantity.amount = '0.001' }
        { $_ -cin 'deny-definition-edit','deny-location-edit','deny-lot-equipment' } {
            $body.kind = 'object'
        }
        { $_ -cin 'deny-half','deny-number','deny-zero' } { $body.initial.amount = '1' }
        { $restricted.ContainsKey($_) } {
            $body.patch.Remove($restricted[$_])
            $body.patch.notes = 'Inspection'
        }
        default { throw "No positive control for $Name" }
    }
    ConvertTo-Json -InputObject $body -Depth 32 -Compress
}

$prior = Split-Path $previous -Leaf
$original = Get-Content "$previous/exchange.json" -Raw
$exchange = Get-Content "$base/exchange.json" -Raw
Assert-ExchangeSchema $original $exchange
$probe = Get-Content "$previous/examples/edit.json" -Raw
$note = "Inspect $prior before $version"
$probe = $probe.Replace('Ready for inspection',$note)
$projected = Get-ExchangeExample edit $probe
if (!$projected.Contains($note) -or !(Test-Json -Json $projected -Schema $exchange)) {
    throw 'Changed note or invalid projected edit'
}
$drift = $exchange.Replace($version,($version + [char]0x00ad))
try {
    Assert-ExchangeSchema $original $drift
    throw 'Accepted altered schema'
} catch {
    if ($_.Exception.Message -cne 'Inventory drift') { throw }
}
try {
    $null = Get-ExchangeExample edit ($probe.TrimEnd().TrimEnd('}'))
    throw 'Accepted truncated example'
} catch {
    if ($_.Exception.Message -cne 'Invalid JSON in edit') { throw }
}

$roles = @{
    create='create','deny-half','deny-no-quantity','deny-number','deny-zero'
    edit='edit','deny-absolute-stock','deny-cv','deny-definition-edit','deny-empty',
        'deny-finance','deny-guarantee','deny-local-id','deny-location-edit','deny-lot-equipment',
        'deny-missing-revision','deny-receipts','deny-unknown','deny-version','deny-zero-curve'
    page='page','mixed-history','deny-null-movement-operation'
    problem='problem','deny-problem'
    receipt='receipt','deny-missing-receipt-operation'
    record='record','cleared','placements','read-private','wagon','deny-archive-fields'
    stock='stock','deny-zero-move'
    upload='upload','deny-upload-size','deny-upload-type'
}
$remaining = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($file in Get-ChildItem "$previous/examples" -File -Filter '*.json') {
    if (!$remaining.Add($file.BaseName)) { throw 'Duplicate fixture name' }
}
$accepted = 0
$refused = 0
$changed = 0
foreach ($role in $roles.Keys) {
    $shape = @{
        '$ref' = '#/$defs/' + $role
        '$defs' = $schemas['exchange.json'].'$defs'
    } | ConvertTo-Json -Depth 100 -Compress
    foreach ($name in $roles[$role]) {
        if (!$remaining.Remove($name)) { throw "Missing or repeated fixture $name" }
        $payload = Get-Content -LiteralPath "$previous/examples/$name.json" -Raw
        $updated = Get-ExchangeExample $name $payload
        $deny = $name.StartsWith('deny-', [StringComparison]::Ordinal)
        foreach ($definition in $exchange, $shape) {
            $valid = Test-Json -Json $updated -Schema $definition -ErrorAction SilentlyContinue
            if ($valid -eq $deny) { throw "Unexpected $role verdict for $name" }
        }
        if ($deny) {
            $control = Get-ExchangeControl $name $updated
            foreach ($definition in $exchange, $shape) {
                if (!(Test-Json -Json $control -Schema $definition)) { throw "Control failed for $name" }
            }
            $refused++
        } else { $accepted++ }
        if (![string]::Equals($payload,$updated,[StringComparison]::Ordinal)) {
            if (Test-Json -Json $payload -Schema $exchange -ErrorAction SilentlyContinue) { throw 'Old context' }
            if (Test-Json -Json $updated -Schema $original -ErrorAction SilentlyContinue) { throw 'New context' }
            $changed++
        }
    }
}
if ($remaining.Count -or $changed -ne 35 -or $accepted -ne 13 -or $refused -ne 25) {
    throw 'Exchange coverage'
}
'Checked 35 version changes, 13 accepted examples and 25 rejection controls.'
```

## Verification boundary

This check uses [Test-Json](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/test-json)
and [ordinal string comparison](https://learn.microsoft.com/en-us/dotnet/standard/base-types/best-practices-strings),
checked on 23 December 2026. The joint [envelope checks](state-checks.md#json-envelope-checks)
read the projected bytes before comparing inventory decisions.
Passing the 13 positive examples does not establish
the 13 client and service comparisons in the [state checks](state-checks.md).
