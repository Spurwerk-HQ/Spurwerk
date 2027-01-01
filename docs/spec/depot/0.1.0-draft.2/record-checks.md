# Offline record checks for draft.2

> **Doc type:** Living spec — synthetic review cases. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Fields](fields.md) · [Conformance](checks.md)

Use PowerShell 7.7.1 from the repository root. Check stock, dates and section
widths independently of schema format assertions. Exercise all four opening
profiles of the synthetic locomotive and the wagon on a full page. Corrected 2026-12-21: the reference
check required both warranty bounds and skipped purchase, extension and
maintenance dates. Check each supplied day independently, including later
entries in a list. Only complete periods need an ordering check. Change one condition at a
time in memory. A missing fixture must stop the check.

Corrected 2026-12-22. The check accepted thirteen visible pieces against a
balance of twelve and mixed pieces with lengths. Compare the sum of visible
[placements](lot-comparison.md) with the authorised balance on the same record.
Use whole pieces or micrometres for [lengths](quantity-comparison.md).
The schema allows up to 100 positions. Even at 999999999.999 m each,
their sum fits in a signed 64-bit integer. When the balance is absent,
check only unit compatibility. Exclude past movements from the sum.

Corrected 2026-12-22. Complete records accepted `0.001 EUR` even though
the [separate price check](checks.md#price-precision-comparison) rejected it.
Use the same four synthetic currency precisions after validating the shape.
Reject any amount with unknown precision or a fractional minor unit.
The trial uses [decimal parsing](https://learn.microsoft.com/en-us/dotnet/api/system.decimal.parse)
and [truncation](https://learn.microsoft.com/en-us/dotnet/api/system.decimal.truncate)
for an exact comparison, checked on 22 December 2026. Never round the input.
This fixture covers no other currencies.

## Typed custom values

Corrected 2026-12-23. A stale fan diameter, an exponent and an impossible
service date passed both a single read and a full page. All six messages
matched the schema. The [field rules](fields.md#presence-and-units) also
require the value to match its current definition.

Supply the applicable synthetic definitions separately from the message.
For each value resolve exactly one ID and compare the version using
[ordinal equality](https://learn.microsoft.com/en-us/dotnet/api/system.string.equals).
Keep [date strings](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/convertfrom-json#-datekind)
intact during decoding. Both references were checked on 23 December 2026.
Check calendar days and exact decimal syntax using the shared record helpers.
Leave text unchanged. Missing definitions block supplied values. A clear
still needs its separate [permission check](custom-checks.md#permission-comparison).

Run the three blocks in this document in order. The 25 groups of 32 values
each exercise creation, editing, a single read and item 100 of a full page.
Three valid groups per role cover text resembling an impossible date, zero,
the largest decimal and leap days. Change one condition per negative case,
including a definition in the middle of the list. Also check three explicit
clears on edit and read. The fixture assumes the same authorised definition
set for the one populated record in each message.

## Record value helpers

Load this block before running the [exchange checks](checks.md#offline-validator).
The [Rust value checks](wire-check/README.md#combined-record-checks)
apply the same rules to the four record-bearing roles.
Each message has already matched its role. An absent field group, an
authorised clear or an archive marker supplies no measurements or dates.

```powershell
function ConvertTo-DepotThousandths([string]$value) {
    if ($value -cnotmatch '\A(0|[1-9][0-9]{0,8})(?:\.([0-9]{1,3}))?\z') {
        return $null
    }
    return [long]$Matches[1] * 1000 + [long]([string]$Matches[2]).PadRight(3, '0')
}

function ConvertTo-DepotMicrometres([string]$value) {
    $scaled = ConvertTo-DepotThousandths $value
    if ($null -eq $scaled) { throw 'Invalid measurement fixture' }
    return $scaled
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

function Test-DepotPurchaseAmounts($purchase) {
    if ($null -eq $purchase) { return $true }
    $factors = @{ EUR = 100; CHF = 100; JPY = 1; KWD = 1000 }
    $amounts = @(
        foreach ($name in 'price', 'discount', 'shipping') {
            if ($purchase.ContainsKey($name)) { $purchase[$name] }
        }
        foreach ($entry in $purchase.serviceCosts) { $entry.cost }
    )
    foreach ($money in $amounts) {
        $factor = $factors[$money.currency]
        if ($null -eq $factor) { return $false }
        $units = [decimal]::Parse($money.amount, [cultureinfo]::InvariantCulture) * $factor
        if ($units -ne [decimal]::Truncate($units)) { return $false }
    }
    return $true
}

function Get-DepotStockUnits($quantity) {
    switch -CaseSensitive ($quantity.unit) {
        'piece' { return [long]$quantity.amount }
        'mm'    { return ConvertTo-DepotMicrometres $quantity.amount }
        'm'     { return (ConvertTo-DepotMicrometres $quantity.amount) * 1000L }
        default { throw 'Unexpected stock unit' }
    }
}

function Test-DepotPlacements($fields) {
    $reference = $fields.balance
    $visible = 0L
    foreach ($placement in $fields.placements) {
        $quantity = $placement.quantity
        if ($null -eq $reference) { $reference = $quantity }
        if (($reference.unit -ceq 'piece') -ne ($quantity.unit -ceq 'piece')) { return $false }
        $visible += Get-DepotStockUnits $quantity
    }
    return $null -eq $fields.balance -or $visible -le (Get-DepotStockUnits $fields.balance)
}

function Test-DepotDimensionMessage($message, $schema) {
    $json = ConvertTo-Json -InputObject $message -Depth 50 -Compress
    return Test-Json -Json $json -Schema $schema -ErrorAction SilentlyContinue
}

function Assert-DepotDimensions($directory, $groups, $grants) {
    $schema = Get-Content -Raw (Join-Path $directory 'exchange.json')
    $document = $schema | ConvertFrom-Json -AsHashtable -DateKind String
    $required = $document.'$defs'.dimensions.required
    $parts = 'endA','endB','overBuffers','overCouplings','maximumWidth','lowered','raised','openings'
    if ($required.Count -ne $parts.Count -or (Compare-Object $parts $required -CaseSensitive)) {
        throw 'Changed dimension requirements'
    }
    $sample = Get-Content -Raw (Join-Path $directory 'examples/record.json') |
        ConvertFrom-Json -AsHashtable -DateKind String
    $item = $sample.item
    $values = $item.fields.dimensions
    $fields = @{ name = $item.fields.name }
    $item.fields = $fields
    $messages = [ordered]@{
        record = $sample
        edit = @{ context = $sample.context; operation = 'change'; kind = $item.kind
                  record = $item.record; revision = $item.revision; patch = $fields }
        create = @{ context = $sample.context; operation = 'new'; kind = $item.kind; fields = $fields }
    }
    $selection = [Text.StringBuilder]::new(($parts -join ',') + ':')
    $access = [Text.StringBuilder]::new()
    $full = (1 -shl $parts.Count) - 1
    foreach ($role in $messages.Keys) {
        $message = $messages[$role]
        foreach ($mask in 0..$full) {
            $chosen = @{}
            for ($bit = 0; $bit -lt $parts.Count; $bit++) {
                if ($mask -band (1 -shl $bit)) {
                    $name = $parts[$bit]
                    $chosen[$name] = $values[$name]
                }
            }
            if ($mask) { $fields.dimensions = $chosen } else { $fields.Remove('dimensions') }
            $valid = Test-DepotDimensionMessage $message $schema
            if ($valid -ne ($mask -eq 0 -or $mask -eq $full)) { throw "Unexpected $role selection $mask" }
            $null = $selection.Append(($valid ? 'A' : 'D'))
            $missing = $required.Where({ !$chosen.ContainsKey($_) })
            $null = $access.Append(($missing.Count ? 'DD' : 'AA'))
        }
        $fields.dimensions = @{}
        if (Test-DepotDimensionMessage $message $schema) { throw "Empty group in $role" }
        $fields.dimensions = $null
        if ((Test-DepotDimensionMessage $message $schema) -ne ($role -cne 'create')) {
            throw "Unexpected clear in $role"
        }
    }
    if ($selection.ToString() -cne $groups -or $access.ToString() -cne $grants) {
        throw 'Depot dimension decisions differ'
    }
    'Checked 768 selections, 1,536 dimension grants and six empty or null groups.'
}

function Test-DepotCustomValues($items, $definitions) {
    if ($null -eq $items) { return $true }
    if ($null -eq $definitions) { return $false }
    foreach ($entry in $items) {
        $matchesById = @($definitions | Where-Object {
            [string]::Equals($_.record, $entry.definition, [StringComparison]::Ordinal)
        })
        if ($matchesById.Count -ne 1) { return $false }
        $definition = $matchesById[0]
        if (![string]::Equals($definition.definitionVersion, $entry.version,
                              [StringComparison]::Ordinal)) { return $false }
        if ($definition.valueType -isnot [string]) { return $false }
        switch -CaseSensitive ($definition.valueType) {
            'text'    { continue }
            'date'    { if (!(Test-DepotDay $entry.value)) { return $false } }
            'decimal' { if ($null -eq (ConvertTo-DepotThousandths $entry.value)) { return $false } }
            default   { return $false }
        }
    }
    return $true
}

function Test-DepotFields($fields, $definitions) {
    if ($null -eq $fields) { return $true }
    return (Test-DepotSections $fields.dimensions.openings) -and
        (Test-DepotDates $fields) -and (Test-DepotPlacements $fields) -and
        (Test-DepotPurchaseAmounts $fields.purchase) -and
        (Test-DepotCustomValues $fields.custom $definitions)
}

function Test-DepotRecordValues($role, $message, $definitions) {
    switch -CaseSensitive ($role) {
        'create' { return Test-DepotFields $message.fields $definitions }
        'edit'   { return Test-DepotFields $message.patch $definitions }
        'record' { return Test-DepotFields $message.item.fields $definitions }
        'page'   {
            foreach ($item in $message.items) {
                if (!(Test-DepotFields $item.fields $definitions)) { return $false }
            }
            return $true
        }
        default { throw 'Expected a record-bearing message' }
    }
}
```

The [joint run](comparison-suite.md#record-controls) calls
`Assert-DepotDimensions` with the draft directory and two checked
Depot results. Compare every selection against the full exchange
schema. A failed schema check cannot stand in for permission denial.
Use the required parts separately to check membership and installation.

## Boundary cases

After the structural checks run the next two blocks in the same session.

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

function New-DepotMaintenance {
    @(
        @{ entryId = 'm1'; day = '2026-03-01'; work = 'Inspection' }
        @{ entryId = 'm2'; day = '2026-05-01'; due = '2027-05-01'; work = 'Service' }
    )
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
$fields.maintenance = @(New-DepotMaintenance)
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

## Complete messages

Use the same fields for creation, editing, a single read and the last of
100 page entries. The first 99 entries are archive markers. Serialise
each message and check it against the schema before testing the decoded
fields. A width error of one micrometre or an impossible due date on
the second service entry must fail each role. Compare a reversed warranty
with an open period on the two read paths. No private fields enter writes.

For each read path, check a mixed purchase, then alter each of its 35
amounts independently. Include every service cost. A thousandth is valid
in the KWD sample. Reject the same amount in EUR and refuse unknown
precision. Check the restored purchase, fractional
yen, fractional Swiss centimes, a dealer alone and an authorised clear.

```powershell
function Assert-DepotRecordMessages($messages, $schema, $expected, $definitions) {
    foreach ($role in $messages.Keys) {
        $json = ConvertTo-Json -InputObject $messages[$role] -Depth 50 -Compress
        if (!(Test-Json -Json $json -Schema $schema)) { throw "Invalid $role structure" }
        $decoded = $json | ConvertFrom-Json -AsHashtable -DateKind String
        if ((Test-DepotRecordValues $role $decoded $definitions) -ne $expected) {
            throw "Unexpected record values in $role"
        }
    }
}

function Assert-DepotCustomValues($messages, $schema, $fields) {
    $labels = @(foreach ($i in 1..30) {
        @{ record = "label-$i"; definitionVersion = 'v1'; valueType = 'text' }
    })
    $fan = @{ record = 'fan'; definitionVersion = 'v7'; valueType = 'decimal' }
    $service = @{ record = 'service'; definitionVersion = 'v2'; valueType = 'date' }
    $definitions = $labels + @($fan, $service)
    $inscriptions = @(foreach ($label in $labels) {
        @{ definition = $label.record; version = 'v1'; value = '2026-02-29' }
    })
    $diameter = @{ definition = 'fan'; version = 'v7'; value = '0' }
    $day = @{ definition = 'service'; version = 'v2'; value = '2028-02-29' }
    $fields.custom = $inscriptions + @($diameter, $day)
    Assert-DepotRecordMessages $messages $schema $true $definitions
    Assert-DepotRecordMessages $messages $schema $false
    Assert-DepotRecordMessages $messages $schema $false ($definitions + @($fan))
    $inscriptions[0].definition = 'absent'
    Assert-DepotRecordMessages $messages $schema $false $definitions
    $inscriptions[0].definition = $labels[0].record
    $inscriptions[14].version = 'V1'
    Assert-DepotRecordMessages $messages $schema $false $definitions
    $inscriptions[14].version = 'v1'
    $labels[14].valueType = 'date'
    Assert-DepotRecordMessages $messages $schema $false $definitions
    $labels[14].valueType = 'text'
    foreach ($number in '1e3', '-1', '00', '1,2', '1.0001', '1000000000', "1.2`n") {
        $diameter.value = $number
        Assert-DepotRecordMessages $messages $schema $false $definitions
    }
    $diameter.value = '999999999.999'
    Assert-DepotRecordMessages $messages $schema $true $definitions
    foreach ($date in '2026-02-29', '1900-02-29', '2026-11-31', '0000-01-01', '2026-1-01') {
        $day.value = $date
        Assert-DepotRecordMessages $messages $schema $false $definitions
    }
    $day.value = '2000-02-29'
    $day.version = 'v1'
    Assert-DepotRecordMessages $messages $schema $false $definitions
    $day.version = 'v2'
    $day.definition = 'Service'
    Assert-DepotRecordMessages $messages $schema $false $definitions
    $day.definition = 'service'
    $service.Remove('valueType')
    Assert-DepotRecordMessages $messages $schema $false $definitions
    $service.valueType = 'decimal'
    Assert-DepotRecordMessages $messages $schema $false $definitions
    $service.valueType = 'unknown'
    Assert-DepotRecordMessages $messages $schema $false $definitions
    $service.valueType = 'date'
    Assert-DepotRecordMessages $messages $schema $true $definitions
    $fields.custom = $null
    $clear = @{ edit = $messages.edit; record = $messages.record; page = $messages.page }
    Assert-DepotRecordMessages $clear $schema $true
    $fields.Remove('custom')
    'Checked 103 typed custom messages including 32 values on the final record.'
}

$schema = Get-Content -Raw (Join-Path $examples '../exchange.json')
$vehicle = Get-Content -Raw (Join-Path $examples 'wagon.json') |
    ConvertFrom-Json -AsHashtable -DateKind String
$values = $vehicle.item.fields
$values.maintenance = @(New-DepotMaintenance)
$values.maintenance[1].due = '2028-02-29'
$context = $vehicle.context
$items = @(foreach ($i in 1..99) {
    @{ kind = 'object'; record = "prior-$i"; revision = 'r1'; archived = $true }
})
$items += $vehicle.item
$messages = @{
    create = @{ context = $context; operation = 'new'; kind = 'object'; fields = $values }
    edit = @{ context = $context; operation = 'change'; kind = 'object'; record = $vehicle.item.record
              revision = $vehicle.item.revision; patch = $values }
    record = $vehicle
    page = @{ context = $context; items = $items; next = $null; changesAfter = 'cursor9' }
}
Assert-DepotRecordMessages $messages $schema $true
$section = $values.dimensions.openings[0].sections[0]
$section.widthMm = '40.001'
Assert-DepotRecordMessages $messages $schema $false
$section.leftMm = '20.001'
Assert-DepotRecordMessages $messages $schema $true
$values.maintenance[1].due = '2027-02-29'
Assert-DepotRecordMessages $messages $schema $false
$values.maintenance[1].Remove('due')
Assert-DepotRecordMessages $messages $schema $true
Assert-DepotCustomValues $messages $schema $values
$reads = @{ record = $vehicle; page = $messages.page }
$values.warranty = (Read-DepotSample 'read-private').warranty
$values.warranty.end = '2025-12-31'
Assert-DepotRecordMessages $reads $schema $false
$values.warranty.Remove('start')
Assert-DepotRecordMessages $reads $schema $true
'Checked 24 record messages including the final item on a full page.'

$lot = Get-Content -Raw (Join-Path $examples 'placements.json') |
    ConvertFrom-Json -AsHashtable -DateKind String
$messages.page.items[-1] = $lot.item
$reads = @{ record = $lot; page = $messages.page }
$stock = $lot.item.fields
$box, $shelf = $stock.placements
Assert-DepotRecordMessages $reads $schema $true
$shelf.quantity.amount = '9'
Assert-DepotRecordMessages $reads $schema $false
$stock.placements = @($box)
Assert-DepotRecordMessages $reads $schema $true
$stock.placements = @($box, $shelf)
$shelf.quantity = @{ unit = 'mm'; amount = '0.001' }
Assert-DepotRecordMessages $reads $schema $false
$stock.Remove('balance')
Assert-DepotRecordMessages $reads $schema $false
$box.quantity = @{ unit = 'mm'; amount = '999.999' }
Assert-DepotRecordMessages $reads $schema $true
$stock.balance = @{ unit = 'piece'; amount = '12' }
Assert-DepotRecordMessages $reads $schema $false
$stock.balance = @{ unit = 'm'; amount = '1' }
Assert-DepotRecordMessages $reads $schema $true
$shelf.quantity.amount = '0.002'
Assert-DepotRecordMessages $reads $schema $false
$stock.balance = $null
Assert-DepotRecordMessages $reads $schema $true
$stock.balance = @{ unit = 'm'; amount = '999999999.999' }
$box.quantity = $stock.balance
Assert-DepotRecordMessages $reads $schema $false
$stock.placements = @($box)
Assert-DepotRecordMessages $reads $schema $true
$stock.placements = $null
$stock.balance.amount = '0'
Assert-DepotRecordMessages $reads $schema $true
'Checked 26 lot messages including the final item on a full page.'

$privateRead = Get-Content -Raw (Join-Path $examples 'read-private.json') |
    ConvertFrom-Json -AsHashtable -DateKind String
$messages.page.items[-1] = $privateRead.item
$reads = @{ record = $privateRead; page = $messages.page }
$fields = $privateRead.item.fields
$purchase = $fields.purchase
$purchase.discount = @{ currency = 'CHF'; amount = '1.200' }
$purchase.shipping = @{ currency = 'JPY'; amount = '999999999.000' }
$purchase.serviceCosts = @(foreach ($id in 1..32) {
    @{ entryId = "entry$id"; cost = @{ currency = 'KWD'; amount = '0.001' } }
})
Assert-DepotRecordMessages $reads $schema $true
$amounts = @($purchase.price, $purchase.discount, $purchase.shipping) + $purchase.serviceCosts.cost
if ($amounts.Count -ne 35) { throw 'Incomplete purchase fixture' }
foreach ($money in $amounts) {
    $original = $money.currency, $money.amount
    $money.amount = '0.001'
    foreach ($currency in 'EUR', 'XXX') {
        $money.currency = $currency
        Assert-DepotRecordMessages $reads $schema $false
    }
    $money.currency, $money.amount = $original
}
Assert-DepotRecordMessages $reads $schema $true
$purchase.shipping.amount = '1.10'
Assert-DepotRecordMessages $reads $schema $false
$purchase.shipping.amount = '1'
$purchase.discount.amount = '1.201'
Assert-DepotRecordMessages $reads $schema $false
$fields.purchase = @{ dealer = 'Example' }
Assert-DepotRecordMessages $reads $schema $true
$fields.purchase = $null
Assert-DepotRecordMessages $reads $schema $true
'Checked 152 purchase messages including all 32 service costs.'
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
