# Conformance and compatibility

> **Doc type:** Living spec — pre-release draft, decided under O-87 (ADR-0029). Last reviewed:
> 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Field matrix](fields.md) · [Example directory](examples/)

## Offline validator

Run the [joint offline comparison](comparison-suite.md) to compare both
client models with a particular Depot revision. Use the individual checks
below to verify the fixtures and diagnose a disagreement.

Start with the [isolated Rust body checks](wire-check/README.md).
Corrected 2026-12-21: the schema exercise alone accepted an oversized
message with trailing whitespace and a provider containing a Unicode
noncharacter. Check the original bytes before trusting any decoded fields.

Use PowerShell 7.7.1 from the Spurwerk root. No running service or signing key is needed.
Load the [record value helpers](record-checks.md#record-value-helpers) and the
functions below for the [joint comparison](comparison-suite.md#preparation)
or a standalone run after the body checks. Read each trusted example once.
Check its JSON syntax before testing the exchange schema and the eight
[operation-specific definitions](#operation-specific-bodies).

Corrected 2026-12-22. The schema accepted all 140 combinations in the
[read field check](fields.md#presence-and-units), including 96 with a field
on the wrong kind of record. Check a value and an explicit clear for each
of `placements`, `definitionVersion` and `valueType`, plus a name alone,
on all five kinds. Use both a single record and the last of 100 items.
Require 44 matches across the exchange and operation schemas. The two
conditions use [JSON Schema 2020-12 §§4.3.2 and 10.2.2](https://json-schema.org/draft/2020-12/json-schema-core#section-10.2.2),
checked on 22 December 2026.

Corrected 2026-12-22. The draft schema accepted zero quantities in movement
history. Apply the same positive quantity rule as for stock actions. Check
the second movement against the exchange and page schemas in each unit.

```powershell
function Assert-DepotUploadDigest([string]$Payload, [string[]]$Schemas) {
    $upload = $Payload | ConvertFrom-Json -AsHashtable
    $digest = $upload.sha256
    $invalid = @(
        $digest.Substring(1)
        $digest + '0'
        $digest + [char]10
        $digest + [char]13
        $digest + [char]0
        $digest.ToUpperInvariant()
        'g' + $digest.Substring(1)
        $digest.Substring(0, 63) + 'g'
    )
    foreach ($shape in $Schemas) {
        if (!(Test-Json -Json $Payload -Schema $shape)) { throw 'Expected a valid upload' }
        foreach ($candidate in $invalid) {
            $upload.sha256 = $candidate
            $json = $upload | ConvertTo-Json -Depth 8 -Compress
            if (Test-Json -Json $json -Schema $shape -ErrorAction SilentlyContinue) {
                throw 'Accepted an invalid upload digest'
            }
        }
    }
    'Checked eight invalid upload digests against both schemas.'
}

function Assert-DepotMovementAmounts([string]$Payload, [string[]]$Schemas) {
    $page = $Payload | ConvertFrom-Json -AsHashtable -DateKind String
    $quantity = $page.items[0].fields.movements[1].quantity
    foreach ($unit in 'piece', 'mm', 'm') {
        $quantity.unit = $unit
        foreach ($shape in $Schemas) {
            $quantity.amount = if ($unit -ceq 'piece') { '1' } else { '0.001' }
            $json = $page | ConvertTo-Json -Depth 10 -Compress
            if (!(Test-Json -Json $json -Schema $shape)) { throw "Rejected positive movement in $unit" }
            $quantity.amount = if ($unit -ceq 'piece') { '0' } else { '0.000' }
            $json = $page | ConvertTo-Json -Depth 10 -Compress
            if (Test-Json -Json $json -Schema $shape -ErrorAction SilentlyContinue) {
                throw "Accepted zero movement in $unit"
            }
        }
    }
    'Checked positive and zero movements in three units against both schemas.'
}

function Assert-DepotReadKinds([string]$Payload, [string]$Schema, [hashtable]$Shapes) {
    $record = $Payload | ConvertFrom-Json -AsHashtable -DateKind String
    $item = $record.item
    $positions = $item.fields.placements
    $markers = @(foreach ($i in 1..99) {
        @{ kind = 'object'; record = "old-$i"; revision = 'r1'; archived = $true }
    })
    $page = @{ context = $record.context; items = $markers + @($item)
               next = $null; changesAfter = 'after' }
    $cases = @(
        @{ fields = @{ name = 'Example' } }
        @{ fields = @{ placements = $positions }; owner = 'lot' }
        @{ fields = @{ placements = $null }; owner = 'lot' }
        @{ fields = @{ definitionVersion = 'v7' }; owner = 'definition' }
        @{ fields = @{ definitionVersion = $null }; owner = 'definition' }
        @{ fields = @{ valueType = 'decimal' }; owner = 'definition' }
        @{ fields = @{ valueType = $null }; owner = 'definition' }
    )
    $messages = @{ record = $record; page = $page }
    $accepted = 0
    $checked = 0
    foreach ($kind in 'article','object','lot','location','definition') {
        $item.kind = $kind
        foreach ($case in $cases) {
            $item.fields = $case.fields
            $expected = !$case.ContainsKey('owner') -or $kind -ceq $case.owner
            foreach ($role in $messages.Keys) {
                $json = ConvertTo-Json -InputObject $messages[$role] -Depth 12 -Compress
                foreach ($shape in $Schema, $Shapes[$role]) {
                    $valid = Test-Json -Json $json -Schema $shape -ErrorAction SilentlyContinue
                    if ($valid -ne $expected) {
                        throw "Unexpected $role verdict for $kind with $($case.fields.Keys)"
                    }
                    if ($valid) { $accepted++ }
                    $checked++
                }
            }
        }
    }
    if ($checked -ne 140 -or $accepted -ne 44) { throw 'Incomplete read kind checks' }
    'Checked 140 record and page field combinations with 44 matches.'
}

function Assert-DepotExamples([string]$Directory, [string]$MaximumDocument) {
    $ErrorActionPreference = 'Stop'
    $schema = Get-Content -Raw -LiteralPath (Join-Path $Directory 'exchange.json')
    $document = $schema | ConvertFrom-Json -AsHashtable -DateKind String
    $cases = @(Get-ChildItem -LiteralPath (Join-Path $Directory 'examples') -File -Filter '*.json' -Force)
    if ($cases.Count -ne 38) { throw 'Expected 38 exchange documents' }
    $roles = @{
        create = 'create'
        edit = 'edit'
        stock = 'stock'
        receipt = 'receipt'
        record = 'cleared','placements','read-private','record','wagon'
        page = 'mixed-history','page'
        upload = 'upload'
        problem = 'problem'
    }
    $shapes = @{}
    foreach ($role in $roles.Keys) {
        $definition = @{ '$ref' = "#/`$defs/$role"; '$defs' = $document.'$defs' }
        $shapes[$role] = $definition | ConvertTo-Json -Depth 100 -Compress
    }
    if ($PSBoundParameters.ContainsKey('MaximumDocument')) {
        Assert-DepotUploadDigest $MaximumDocument @($schema, $shapes.upload)
    }
    $checks = 0
    $accepted = 0
    $records = 0
    foreach ($case in $cases) {
        $payload = Get-Content -LiteralPath $case.FullName -Raw
        if (!(Test-Json -Json $payload)) { throw "Invalid JSON in $($case.Name)" }
        $deny = $case.Name.StartsWith('deny-', [StringComparison]::Ordinal)
        $valid = Test-Json -Json $payload -Schema $schema -ErrorAction SilentlyContinue
        if ($valid -eq $deny) { throw "Unexpected exchange verdict for $($case.Name)" }
        if ($case.BaseName -ceq 'upload') {
            Assert-DepotUploadDigest $payload @($schema, $shapes.upload)
        } elseif ($case.BaseName -ceq 'placements') {
            Assert-DepotReadKinds $payload $schema $shapes
        } elseif ($case.BaseName -ceq 'mixed-history') {
            Assert-DepotMovementAmounts $payload @($schema, $shapes.page)
        }
        foreach ($role in $roles.Keys) {
            $matchesRole = Test-Json -Json $payload -Schema $shapes[$role] -ErrorAction SilentlyContinue
            if ($matchesRole -ne ($roles[$role] -ccontains $case.BaseName)) {
                throw "Unexpected $role verdict for $($case.Name)"
            }
            if ($matchesRole) {
                $accepted++
                if ($role -cin 'create','edit','record','page') {
                    $body = $payload | ConvertFrom-Json -AsHashtable -DateKind String
                    if (!(Test-DepotRecordValues $role $body)) { throw "Invalid record values in $($case.Name)" }
                    $records++
                }
            }
            $checks++
        }
    }
    if ($checks -ne 304 -or $accepted -ne 13 -or $records -ne 9) { throw 'Incomplete exchange role results' }
    "Checked stock, dates and opening sections in $records record-bearing messages."
    "Checked $($cases.Count) exchange documents and $checks role combinations with $accepted matches."
}
```

For the standalone check run the following from the same session.

```powershell
$base = 'docs/spec/depot/0.1.0-draft.2'
Assert-DepotExamples $base
```

Corrected 2026-12-22. PowerShell 7.7.1 accepted the
[upload fixture](examples/upload.json) with a line feed appended to its
64-character SHA-256 field. Require the exact length and end of the
lower-case hexadecimal value under [JSON Schema 2020-12 §§6.3.1–3](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.3.1),
checked on 22 December 2026. Exercise a shortened value, an extra digit,
three control characters, upper case and a non-hexadecimal character
at either end. Require the valid control and all eight refusals on
both the exchange schema and the upload definition. The separate
whole-file check still needs the actual bytes.

On 20 December 2026 twelve positive examples passed and all twenty-three `deny-` fixtures
were rejected. They cover forbidden financial and warranty writes, receipts, CVs, assigning
a balance, unsafe quantity representation, leaking a local ID, incompatible version,
unknown writes, missing revisions or initial quantities, empty edits, attempts to edit
locations or definitions, lot equipment, fractional pieces, zero stock operations,
zero radius, exposed archive fields, mismatched problem status, a photo over 20 MiB and a
document with an image type.
On 21 December 2026 the [mixed history](examples/mixed-history.json) passed
with an omitted operation ID on another pairing's movement. An explicit
[null ID](examples/deny-null-movement-operation.json) and a [receipt without an ID](examples/deny-missing-receipt-operation.json)
failed. Treat all fixture identities as synthetic, each in a fresh test inventory.

For the independent OpenAPI check place the [2026-11-12 schema](https://spec.openapis.org/oas/3.2/schema/2026-11-12)
in a local file named `oas.json` in the scratch directory pointed to by `$work`.
The check below passed for this draft on 20 December 2026, with the schema file of the same
SHA-256; 2026-11-12 was then the newest schema iteration listed for OpenAPI 3.2. The OpenAPI
schema checks the description.
The example check above separately checks the payload schema.

```powershell
$check=Join-Path $work 'oas.json'
if((Get-FileHash $check).Hash -cne 'F1F7EE38D431A7BB1082E4DF2288DBE1D4D3F49081B497AF249C07B77737FB43'){throw 'unexpected OpenAPI schema'}
$spec=Get-Content -Raw (Join-Path $base 'openapi.json')
if(!(Test-Json -Json $spec -SchemaFile $check)){throw 'Invalid OpenAPI document.'}
$document=Get-Content -Raw (Join-Path $base 'exchange.json')|ConvertFrom-Json -AsHashtable
foreach($ref in [regex]::Matches($spec,'exchange\.json#/\$defs/(\w+)')){
 if(!$document['$defs'].ContainsKey($ref.Groups[1].Value)){throw $ref.Value}
}
'OpenAPI 3.2.1 and external references passed.'
```

Run the [authorisation profile checks](authorisation-checks.md) for both public clients,
including [admission refusals](admission-checks.md), [polling](authorisation-checks.md#polling-and-cancellation) and
[rotation](authorisation-checks.md#expiry-renewal-and-revocation).

Corrected 2026-12-22. The role checks accepted incorrect section widths and
a reversed warranty period. Validate [dates and widths](record-checks.md#complete-messages)
on all nine applicable fixtures, including every item in a page.
The [offline record checks](record-checks.md) cover exact widths, profile order,
purchase and warranty dates, extensions and maintenance. All 38 structural and
47 semantic cases passed on 21 December 2026 in PowerShell 7.7.1.

Run the [custom field checks](custom-checks.md) on creation, edit and read.
The 51 full messages distinguish schema conformance from permission
to use a particular definition version. Also run the
[103 typed messages](record-checks.md#typed-custom-values) to check
the contents under the applicable definitions.

Run the [selection and identity checks](wire-check/README.md#inventory-selection-and-record-identity)
with the role checks. A structurally valid context can belong to another
service or to the generation before a restore. Check the whole selection
before using a record or comparing a retry with a saved operation.

## Operation-specific bodies

Corrected 2026-12-22. The general schema and reference checks accepted
a temporary draft in which a successful edit returned a page instead of
a receipt. Both names exist. The [route test](wire-check/tests/routes.rs)
therefore checks which body belongs to each method and response. Run it
with the [isolated package](wire-check/README.md#operation-map).
Check [cache protection and interim upload responses](wire-check/README.md#response-headers)
for the same operations.

The [offline validator](#offline-validator) requires each positive example
to match its intended definition alone. Every negative example must fail
all eight definitions. Testing each shape separately catches a negative
example matching two alternatives even if the outer `oneOf` rejects it.

On 22 December 2026 the 304 combinations gave 13 matches and 291 refusals
in PowerShell 7.7.1. The [OpenAPI 3.2.1 description](https://spec.openapis.org/oas/v3.2.1.html#operation-object)
passed the pinned schema check again. These examples exercise body
selection. Check actual response status, headers, caller permissions and
record semantics separately.

## Problem responses

Corrected 2026-12-22. In PowerShell 7.7.1 each of the three named
inventory and file problem schemas accepted all 16 examples generated
from the shared problem definition. This included `conflict` and
`key-reuse` for an upload offset mismatch. All three share HTTP 409.

The [route tests](wire-check/tests/routes.rs) check the 16 type and status
pairs independently of their order, and the extra type constraint beside
each schema reference. Run this function on the same reviewed draft.
Replace only the known external reference with a local one in memory
so the check can use the embedded definitions without resolving a URL.

```powershell
function Assert-DepotProblems([string]$Directory) {
    $ErrorActionPreference = 'Stop'
    $api = Get-Content -Raw (Join-Path $Directory 'openapi.json') | ConvertFrom-Json -AsHashtable
    $exchange = Get-Content -Raw (Join-Path $Directory 'exchange.json') | ConvertFrom-Json -AsHashtable
    $root = '/v0/inventories/{inventory}'
    $responses = @{
        offset = $api.paths["$root/uploads/{upload}"].patch.responses['409']
        stale = $api.components.responses.stale
        range = $api.paths["$root/files/{category}/{file}"].get.responses['416']
    }
    $cases = $exchange.'$defs'.problem.oneOf
    if ($cases.Count -ne 16) { throw 'Unexpected problem set' }
    foreach ($name in $responses.Keys) {
        $rule = $responses[$name].content['application/problem+json'].schema
        if ($rule.'$ref' -cne './exchange.json#/$defs/problem') { throw "Problem reference for $name" }
        $rule.'$ref' = '#/$defs/problem'
        $rule['$defs'] = $exchange.'$defs'
        $shape = $rule | ConvertTo-Json -Compress -Depth 100
        $count = 0
        foreach ($case in $cases) {
            $type = $case.properties.type.const
            $status = $case.properties.status.const
            $json = @{ type = $type; status = $status; title = 'Example' } | ConvertTo-Json -Compress
            $accepted = Test-Json -Json $json -Schema $shape -ErrorAction SilentlyContinue
            if ($accepted) { $count++ }
            if ($accepted -ne ($type -ceq "urn:spurwerk:depot:$name")) {
                throw "Unexpected $name verdict for $type"
            }
        }
        if ($count -ne 1) { throw "Missing $name match" }
    }
    'Checked 48 problem combinations with three matches.'
}
```

With `$base` from the [offline validator](#offline-validator), run
`Assert-DepotProblems $base`. Expect one match per response and 45
refusals. The default problem response has no fixed HTTP status.
Check the actual response code separately at the transport boundary.
A `HEAD` reply carries no problem body. The OAuth errors have their
own [authorisation profile](authorisation.md).

Rechecked [RFC 9457 §3.1.2](https://www.rfc-editor.org/rfc/rfc9457.html#section-3.1.2),
[OpenAPI 3.2.1 schemas](https://spec.openapis.org/oas/v3.2.1.html#schema-object),
[JSON Schema 2020-12 §8.2.3.1](https://json-schema.org/draft/2020-12/json-schema-core#section-8.2.3.1)
and [upload draft 16 §8](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html#section-8)
on 22 December 2026.

## Complete HTTP field values

Corrected 2026-12-22. PowerShell 7.7.1 accepted a final line feed after
a valid value in each of the 16 header patterns. Require the exact end
of the value using the same assertion as the exchange schema. This
covers strong tags, representation digests and byte ranges. See
[RFC 9110 §5.5](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.5),
[JSON Schema validation §6.3.3](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.3.3)
and the [OpenAPI Header Object](https://spec.openapis.org/oas/v3.2.1.html#header-object),
checked on 22 December 2026.

Set `$base` as in the [offline validator](#offline-validator). Check the
individual schemas in the trusted description. Count the shared stale
response once. A valid control must pass before any rejection counts.

```powershell
$api = Get-Content -Raw (Join-Path $base 'openapi.json') | ConvertFrom-Json -AsHashtable
$samples = @{
    'If-Match' = '"revision"'
    'If-Range' = '"revision"'
    ETag = '"revision"'
    Range = 'bytes=1-3'
    'Content-Range' = 'bytes 1-3/7'
    'Repr-Digest' = 'sha-256=:' + ('A' * 43) + '=:'
}
function Test-HeaderShape($Name, $Rule) {
    if (!$samples.ContainsKey($Name)) { return }
    $schema = $Rule.schema | ConvertTo-Json -Depth 8 -Compress
    $value = $samples[$Name]
    if (!(Test-Json -Json (ConvertTo-Json -InputObject $value) -Schema $schema)) { throw $Name }
    foreach ($suffix in [char]10, [char]13, [char]0, "`r`n", 'x') {
        $json = ConvertTo-Json -InputObject ($value + $suffix)
        if (Test-Json -Json $json -Schema $schema -ErrorAction SilentlyContinue) { throw $Name }
    }
    $Name
}
$checked = @(
    foreach ($operation in $api.paths.Values.Values) {
        foreach ($parameter in $operation.parameters) {
            if ($parameter.in -eq 'header') { Test-HeaderShape $parameter.name $parameter }
        }
        foreach ($response in $operation.responses.Values) {
            foreach ($key in $response.headers.Keys) { Test-HeaderShape $key $response.headers[$key] }
        }
    }
    $stale = $api.components.responses.stale.headers
    Test-HeaderShape ETag $stale.ETag
)
if ($checked.Count -ne 16) { throw 'Expected 16 field patterns' }
'All 16 field patterns passed.'
```

All 16 controls passed and all 80 suffixes failed on Windows x86-64.
These checks cover decoded values only. Validate the actual HTTP fields,
the interval against the file length and the digest against the full
representation separately.

## Destination checks

Corrected 2026-12-22. A token operation could select a different server
while all 50 body, route and header tests passed. Check the [embedded
destinations](wire-check/README.md#destinations-and-references) before
using the operation map. The sole synthetic origin applies to all ten
paths and 15 operations. A real client must still enforce the confirmed
origin, instance and trust path at run time.

On Windows x86-64, both unmodified controls passed around 43 rejected
variants. Rebuild the embedded documents for each case. Override the
server on each path and operation in turn, add or remove a root server
and introduce each of `$self`, `webhooks`, `callbacks` and `externalDocs`.
In each of the three documents, try an external reference, a missing
target, a nested identifier and a dynamic reference. Verify the expected
test fails each time. Use only temporary copies and no network access.

## Stock grant comparison

Compare the [client cases](wire-check/tests/stock_grants.rs) with the
[Depot permissions](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/0cd8da106124eecedcaec10019b78cc6745441d5f48f8ca54a238184fca0640f/crates/inventory-policy/tests/stock.rs)
for R-COL-11 to R-COL-13. Each case starts in a fresh inventory with
the [stock request](examples/stock.json) and independently resolved
member and installation rights. An allowed action still needs the
[quantity](quantity-comparison.md), placement, revision and retry checks.

Use `lot17` unless stated otherwise. The order of the twelve requests
also defines the order of the grants on each side.

1. Move from `box17` to `workshop`, reverse the route, substitute
   `shelf` for the source alone, then for the destination alone.
   Repeat the original route with `lot18`.
2. Allocate to `workshop`, allocate to `shelf`, then allocate
   `lot18` to `workshop`.
3. Split each lot in turn, then archive each lot in turn.

For each request, vary the member grant and within that the installation
grant. Include an empty choice last on each side. The `stock-grants-v1`
line contains 2,028 decisions. Expect `A` at zero-based indices
`i × (13 × 13 + 13 + 1)` for `i` from 0 to 11 and `D` everywhere else.

Use this function in the [joint run](comparison-suite.md#preparation).
The `stock-examples-v1` line carries the actual synthetic bodies checked
by the Rust trial. Verify their shape independently before relying on
permission decisions. An authorised move cannot also request an allocation.

```powershell
function Assert-DepotStockActions([string]$Directory, [string]$Payload) {
    $cases = $Payload | ConvertFrom-Json -AsHashtable -DateKind String
    if ($cases.Count -ne 2 -or $cases.valid.Count -ne 12 -or $cases.invalid.Count -ne 10) {
        throw 'Incomplete stock examples'
    }
    $exchange = Get-Content -Raw -LiteralPath (Join-Path $Directory 'exchange.json')
    $document = $exchange | ConvertFrom-Json -AsHashtable -DateKind String
    $stock = @{ '$ref' = '#/$defs/stock'; '$defs' = $document.'$defs' } |
        ConvertTo-Json -Depth 100 -Compress
    foreach ($group in 'valid','invalid') {
        foreach ($sample in $cases[$group]) {
            $body = ConvertTo-Json -InputObject $sample -Depth 12 -Compress
            foreach ($schema in $exchange, $stock) {
                $accepted = Test-Json -Json $body -Schema $schema -ErrorAction SilentlyContinue
                if ($accepted -ne ($group -ceq 'valid')) { throw 'Unexpected stock action verdict' }
            }
        }
    }
    'Checked twelve stock requests and ten invalid actions against both schemas.'
}
```

On 22 December 2026 both schemas accepted twelve requests and refused
ten malformed actions, including combined moves and allocations.
Replacing each accepted sample with the first refusal, and each refused
sample with the first acceptance, stopped the check in all 22 cases.
All permission decisions matched the independent index calculation.

## Creation retry comparison

Use the [twelve-piece lot](examples/create.json) from a committed creation
whose acknowledgement was lost. The [request test](wire-check/tests/record_retry.rs)
uses the same decoded fields for either client. A creation uses POST on the
record collection with its original operation key. No record ID or base
revision is available to the sender. Reject a stock target, an edit method
or a supplied record condition in this trial. Compare the confirmed instance,
inventory, version and generation independently of the path.

Run the [joint comparison](comparison-suite.md#compare-the-clients).
For `creation-retry-v1` take the following product, last dimension fastest.

| Evidence | Values in order |
|---|---|
| Inventory in the path | Selected, different case |
| Idempotency key | Matching, absent, other |
| Target | Collection, existing record |
| Base revision | Absent, strong record tag |
| Body | Saved bytes, quantity thirteen, one extra space at the end |
| Current generation | Original, restored |
| Member permission | Current, withdrawn |
| Age | One second before 24 hours, exactly 24 hours |

The first 24 decisions describe requests with matching metadata. The
remaining 552 are mismatches (`X`) before journal lookup. Check permission
before generation. Of the 24, twelve lose access (`D`) and six require
reconciliation after a restore (`R`). Four reuse the operation with
different bytes (`K`), even when the decoded values agree. Of the two
identical requests with current authority only the first returns the
original receipt (`C`). The second reaches the deadline (`R`).

On 23 December 2026 both offline models matched all 576 positions on
Windows x86-64. The reference derives the first 24 independently. Number
them from zero. Select `D` for residues 2 and 3 modulo four, then `R`
for residues 4 to 7 modulo eight. Of the remainder select `K` from
position eight onwards, `R` at one and `C` at zero.
This trial checks recognition of a prior commit. The live test must
still establish a single durable lot, event and audit entry.
See [RFC 9110 §9.2.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.2.2)
and the [contract replay rules](README.md#saving-delivery-and-recovery).

## Record retry comparison

Check the [embedded edit and stock examples](wire-check/tests/record_retry.rs)
against independent request metadata after schema validation. Use the same
two examples separately for either client. A matching request can proceed
to permission and journal checks. Only the original committed change can
return a receipt. A matching base is the one in the saved request, even
if the record has advanced in the meantime.

Compare with [Depot at `7e8067e`](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/7e8067ea3a80a895d2bb13681dfb8f4aee4b6c60c0d70203d049c429ee20967c/docs/i0-trust.md#record-retry-evidence).
Use a separate inventory for each example, as both reuse the same
operation number. In order, vary the saved action (edit or stock),
inventory (same or different), method (PATCH or POST), record
(same or different), key (same, absent or different) and condition
(exact quoted base, different quoted base, missing, wildcard, weak
or a list including the base). The condition changes fastest.
Only cases 1 and 181 of 288 qualify. Each `C` represents a match
against the successful fixture, each `X` a refusal before lookup.

In the Spurwerk root set `$base` as in the [offline validator](#offline-validator).
Use the same PowerShell version with both prepared Cargo caches, the
absolute Depot checkout path in `$depot` and an empty temporary build
directory in `$outputRoot`. Load just the `Get-DepotTrace` function from
the [comparison procedure](comparison-checks.md#run-both-comparisons).
Run the following offline with the isolated Rust 1.100.1 exception.

```powershell
$prefix = 'record-retry-v1 '
$client = Get-DepotTrace (Join-Path $base 'wire-check') record_retry record_retry_matrix $prefix @() wire
$server = Get-DepotTrace $depot replay 'requests::record_retry_matrix' $prefix @('-p','spwk-depot-inventory-policy')
$expected = 'C' + ('X' * 179) + 'C' + ('X' * 107)
if ($client -cne $expected -or $server -cne $expected) {
    throw 'Unexpected record retry decisions'
}
'Both models matched all 288 record retry cases.'
```

Both models produced the expected sequence on Windows x86-64 on
22 December 2026. See the [declaration and fixture checks](wire-check/README.md#record-revisions).
These are decoded examples with no network or external input.
Both product adapters still need checks against actual HTTP traffic.

## Receipt target comparison

For the isolated [receipt examples](wire-check/tests/receipt_targets.rs)
start with an authorised pairing, matching operation, original generation
and checked revision. The client model knows the saved record and whether
a split was requested. Depot obtains the committed records from its journal.
A result is available for review only if every target is readable. An
unrelated restriction must leave a single-record receipt available.

Use the [record retry setup](#record-retry-comparison) and
[Depot at `b8656f0`](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/b8656f0789625abf18b6c8e7cc0835caf1dd48e45799cc3a623e80913a9bc931/docs/i0-trust.md#receipt-access-by-record).
Check article, object, lot, location, definition and a lot split. For each
case block neither ID, the first ID and the second ID in turn. Alternate
member and installation restrictions within each pair. Expect `C` for
a result available for comparison and `D` for a withheld result.

```powershell
$prefix = 'receipt-targets-v1 '
$client = Get-DepotTrace (Join-Path $base 'wire-check') receipt_targets receipt_targets $prefix @() wire
$server = Get-DepotTrace $depot outcome 'targets::receipt_targets' $prefix @('-p','spwk-depot-inventory-policy')
$expected = ('CCDDCC' * 5) + 'CCDDDD'
if ($client -cne $expected -or $server -cne $expected) {
    throw 'Unexpected receipt access decisions'
}
'Both models matched all 36 receipt access cases.'
```

On 22 December 2026 both models produced the expected 36 decisions on
Windows x86-64. Seven faulty copies of the client test missed a target
or permission check. Each failed and the unchanged example passed again.
The shared comparison covers decoded examples only. Neither product
adapter nor persistent storage is exercised.

## Price precision comparison

After the [private read checks](private-comparison.md) compare authorised
amounts against [Depot at `2dbb960`](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/2dbb9604806724af4afb6ab4943bf1d527f73025aeeca1244b6dfba7e8ea1a76/docs/i0-data.md#price-precision-for-exchange).
Use the [record retry setup](#record-retry-comparison). Depot checks the
integer coefficient and recorded scale. The [client example](wire-check/tests/record_values/price_precision.rs)
checks the digits of a structurally valid decimal. Compare both against
decimal arithmetic, with EUR, CHF, JPY, KWD and XXX in that order. The
last factor is a test marker for unavailable precision. Expect a minor
unit count, `X` for a fractional minor unit or `U` for unknown precision.
Keep this output restricted to synthetic amounts.

```powershell
$prefix = 'price-precision-v1 '
$client = Get-DepotTrace (Join-Path $base 'wire-check') record_values 'price_precision::price_precision' $prefix @() wire
$server = Get-DepotTrace $depot exchange_price price_precision $prefix @('-p','spwk-depot-purchase')
$expected = foreach ($factor in 100,100,1,1000,0) {
    foreach ($amount in '0','1','1.0','1.20','1.200','1.201','125.50',
                         '999999999.999','999999999.990','999999999.000') {
        if (!$factor) { 'U'; continue }
        $scaled = [decimal]::Parse($amount, [cultureinfo]::InvariantCulture) * $factor
        if ($scaled -ne [decimal]::Truncate($scaled)) { 'X'; continue }
        $scaled.ToString('0', [cultureinfo]::InvariantCulture)
    }
}
$trace = ($expected -join ',') + ','
if ($expected.Count -ne 50 -or $client -cne $trace -or $server -cne $trace) {
    throw 'Unexpected price precision decisions'
}
'Both models matched all 50 price cases.'
```

On 22 December 2026 both models matched all 50 results on Windows x86-64.
The schema accepted all 50 amounts in the [private example](examples/read-private.json)
with price, discount, shipping and the last of 32 service costs set to the
test amount. A fourth fractional digit on the last cost alone failed the
schema. A structural pass still requires the separate currency check.
Eight faulty client copies failed the intended tests. The original passed
again. No external records, service or persistent data were used.

## Basic field comparison

Compare [decoded fields](wire-check/tests/basic_fields.rs) with the
[Depot permission test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/2e2468ba8e9a5ce83ef17775157a539c189fe0a448ab249df7f29b1852c6234e/crates/inventory-policy/tests/basic_fields.rs)
on one authorised holding. For read, create and edit in turn, request
each field in the [matrix](fields.md) order from `name` through `notes`.
Vary the single permitted field in that same order. First restrict the
installation, then the member. Expect 48 allows and 336 denials.
These are field permissions. Check required properties, record visibility
and the article target separately before accepting a complete object.
Run the [protected record comparison](comparison-suite.md#protected-records)
for names, cleared notes and custom values on locations and definitions.

Use the [trace reader](comparison-checks.md) and its directory settings
from the repository root. Compare the two results to an independent reference.

```powershell
$base = (Resolve-Path 'docs/spec/depot/0.1.0-draft.2').Path
$prefix = 'basic-fields-v1 '
$client = Get-DepotTrace (Join-Path $base 'wire-check') basic_fields basic_fields $prefix @() wire
$server = Get-DepotTrace $depot basic_fields basic_fields $prefix @('-p','spwk-depot-inventory-policy')
$reference = foreach ($operation in 'read','create','edit') {
    foreach ($requested in 0..7) {
        foreach ($granted in 0..7) {
            if ($requested -eq $granted) { 'AA' } else { 'DD' }
        }
    }
}
$expected = $reference -join ''
if ($client -cne $expected -or $server -cne $expected) { throw 'Basic field disagreement' }
```

## Dimension permission comparison

Corrected 2026-12-22. The 38 example documents and earlier semantic checks
still passed with `raised` removed from the required measurement fields.
The [joint run](comparison-suite.md#record-controls) now compares the
[complete messages](record-checks.md#record-value-helpers) with two
[Depot results](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/d433111b82581fc94b9d4eab876bf30a74de036deaa6856c68f787c460f53f12/docs/i0-trust.md#joint-dimension-comparison).
Only public field names and decisions cross the repository boundary.

Use read, edit and create in that order. In each direction count from 0
to 255 with `endA`, `endB`, `overBuffers`, `overCouplings`, `maximumWidth`,
`lowered`, `raised` and `openings` from the least significant bit upwards.
Use `A` for allow and `D` for deny.

- For `dimension-groups-v1` start with the comma-separated names and a colon.
  Keep a name on the synthetic object. With full rights omit dimensions at
  zero and include the selected parts otherwise. Only omission and all
  eight parts pass. Separately reject an empty object in all three messages.
  Accept explicit `null` on read and edit only.
- For `dimension-grants-v1` select the complete group. Restrict the member
  first, then the installation, using the same mask each time. The other
  grant is complete. Compare both decisions with the parts required by
  the schema. Both deny access if any part is missing. In a wider read
  withhold the group without clearing a local measurement.

For a control, remove each part separately from the required set. Restore
it and substitute an unrestricted object for the group in each of the
three message types in turn. Reverse their null rules individually and
truncate each Depot result separately. On 22 December 2026 PowerShell
7.7.1 rejected all 16 changes. The unchanged schema and both complete
references passed before and after the controls.

## Technical permission comparison

The [client reference](wire-check/tests/technical.rs) and
[Depot observation](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/b1c49a26f530548f506d1d3ecff58c298b40b5eb39de872f081b17a9002dbec9/crates/inventory-policy/tests/technical.rs)
compare 22 [equipment names](fields.md#equipment) followed by 1,981 decisions.
Use the [joint procedure](comparison-suite.md). The `technical-grants-v1`
result starts with the names in field order separated by commas, then
a colon. Each following character means allow (`A`) or deny (`D`).

1. For read, then creation, visit each requested child in order. For each
   request give the installation just one of the 22 permissions in turn.
   After each such decision apply the same restriction to the member
   instead. The other side has all permissions for that operation.
   Accept only equal field names. The first 1,936 decisions have 88 allows.
2. With complete visibility remove each edit permission in order, first
   from the installation and then from the member. All 44 decisions deny
   the change. End with a single allow under two complete grants.
   On the client compare every one-child replacement with the explicit
   clear in each case. Both affect the whole group, even when a decoder
   is the only supplied value and existing wheelsets would disappear.

Keep classification separate from the decisions. The comparison assumes
an authorised article or object and independently checked values.
A missing group leaves the stored values untouched. No withheld field
can serve as an explicit clear. Check unknown keys, lot restrictions
and the rest of the message independently.

## Warranty grant comparison

Use the [isolated warranty tests](wire-check/tests/warranty.rs) and
[Depot field trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/b85c4fd2d1c6541ec3226c188f63edfed473bb45ea15c3cb04a70e11800007fa/crates/inventory-policy/tests/warranty.rs)
on the [private example](examples/read-private.json). Assume the same visible
vehicle and generation. A populated warranty requires a visible provider.
An omitted group carries no instruction to clear an import. An authorised
clear is a separate operation. Check dates with the [record cases](record-checks.md).

Run `cargo +1.100.1 test --locked --offline --test warranty` in the
[isolated project](wire-check/README.md) and
`cargo test --locked --offline -p spwk-depot-inventory-policy --test warranty`
in Depot. Match the single `warranty-grants-v1` line. Only the test
decisions cross the repository boundary.

Number provider, start, end, terms and extensions from bit zero upwards.
For every member mask 0 to 31, vary the installation mask from 0 to 31.
Each pair contributes two lower-case hexadecimal digits. Include only fields
present in both grants. If either side lacks the provider, emit zero for the
whole group. The trace assumes all source fields are present. A real record
may lack any optional field. File access is independent.

For the structural check add terms and one complete extension to the example
and try each of the 32 subsets as the warranty object, keeping the other
record fields. With PowerShell 7.7.1 use the [offline validator](#offline-validator).
The 16 subsets containing a provider must pass. Test an empty provider
separately, then replace the entire group with `null` and finally omit it.
Only the empty provider fails those three structural cases. Shape alone
cannot authorise a clear.

On 22 December 2026 both trials agreed on 256 offers and 768 omissions.
All 35 full messages had the expected schema result. The separate offer
check compares each subset against every grant set. It rejects a clear in
place of a withheld offer. No live reader or saved Collection is involved.

## Behavioural cases for both implementations

Schema validation cannot prove authorisation or transaction behaviour. Apply each case to
desktop and the protected local console. Reset the fixture between independent cases.

| Starting point | Action | Required outcome |
|---|---|---|
| [Vehicle](examples/record.json) and a second example sharing its article | Change only the first coupling measurement to 212 mm and set individual origin. Save, fetch and reopen. | The sibling retains 208 mm. Both keep 200 mm over buffers, width 36 mm and heights 48, 63 and 70 mm. A 2 mm upper margin gives 50, 65 and 72 mm. The 500 mm left curve retains 24 + 22 mm. Straight track retains 20 + 20 mm. |
| [Curve sections](curve-comparison.md) | Compare separate and included allowances on both bends in the recorded direction. | Preserve source offsets, margins and heights. Apply inward throw and outward swing exactly once. Compare each side even when total widths match. |
| [Private response](examples/read-private.json) | Compare [all 256 grant pairs](private-comparison.md) for purchase, warranty, receipts and warranty files, including withdrawal and disconnection. Attempt each edit with general write rights. | Show only the matching fields. No receipt appears through a financial or general file grant. All such writes fail. A changed price needs deliberate local import. |
| [Lot quantities](quantity-comparison.md) | Compare a positive debit and a zero movement at different precisions. | Preserve every representable remainder. Refuse incompatible units, excess stock use and loss of precision. |
| [Lot creation](examples/create.json) | Lose the acknowledgement. Replay identical bytes under the same key. Then try a different quantity with that key. | One lot of twelve, one audit and one event. The replay returns the same committed ID. The changed request fails. |
| [Edit](examples/edit.json) and [movement](examples/stock.json) | Save an unmarked edit, autosave a marked one, fail a save, save a Project without the Collection, then save an approved Collection revision. | Only the last revision can send. If the source box has changed, compare all three states before a new operation. |
| [Stale revision](examples/problem.json) | Submit two different edits against the same revision. | The second response is 412. Read current authorised fields. Merge independent changes only. A conflicting value requires confirmation. |
| [Page](examples/page.json) or [receipt](examples/receipt.json) | Crash before saving progress, expire a cursor, revoke a grant or restore a backup. | Resume only from durable progress. No echo or duplicate mutation. Restore needs a new generation, fresh pairing and reconciliation. |
| [Wagon](examples/wagon.json) and [distributed lot](examples/placements.json) | Compare [each position and the balance](lot-comparison.md) with and without exact location grants. | Preserve no pantograph and unknown height. With full rights see four pieces in a box and eight on a shelf. Withhold restricted placements. |
| [Mixed history](examples/mixed-history.json) | Compare the [24 mixed views](history-comparison.md) on both clients. Grant two pairings history access. Have each use `op17` on a different move. Read from each, then withdraw history access. | Each sees both moves but only its own ID. Only the second pairing sees the item's originating ID. Neither can acknowledge the other's edit. Withdrawing access hides the history. |
| [Explicit clear](examples/cleared.json) | Compare [cleared and omitted notes](comparison-checks.md#snapshot-notes) after cursor expiry. | Only an authorised clear proposes removal. An absent field or lost grant never erases a local copy. |
| Two grants and two identical vehicles | Confirm one read-only link, then mark different changes on separate grants. Save directly and via Project. Revoke one before delivery. | Only the authorised user can deliver. The other queue stops. Neither grant inherits the other's work even if operation IDs coincide. |
| [Restore after a lost reply](restore-comparison.md) | Present a previous generation to the outcome query. Change a warranty date. | Reconcile under current rights, never resend across generations and review the changed date locally. |
| [Prices](#price-precision-comparison) | Check four currencies and unknown precision, including the last service cost. | Preserve source precision and withhold import if any amount requires rounding or has no known minor unit. |
| [Private dates](comparison-checks.md#purchase-precision-and-warranty-dates) | Compare six purchase dates and sixteen periods with Depot. | Omit incomplete dates. Accept one-sided cover. Reject reversed periods. |
| Inconsistent measurement or date | Try 20 + 20 = 41 mm or 31 February 2026. | Semantic checks must reject each, even if a structural validator accepts it. |
| [Upload of a 50 MiB document](upload-comparison.md#maximum-document) | Interrupt after 10 MiB, read the offset with `HEAD`, resume and finish. | One stored file whose SHA-256 matches `Repr-Digest`. Pieces before the offset are not sent again. |
| Upload with a wrong `Repr-Digest` | Send every piece. | `digest` (400). Nothing is stored or referenced. |
| [Unfinished upload](upload-comparison.md) | Append at an incorrect offset, then query progress at 24 hours. | `offset` (409) with the current `Upload-Offset` and `Upload-Complete: ?0`. At expiry a `HEAD` response has status 410 and no body. |
| [Interim progress](interim-comparison.md) | Interrupt after each possible prefix of the eight-byte document, including the last byte. | Both clients match Depot for all 45 pairs. A progress notice cannot change the upload address on append or confirm storage. |
| Photo with place and time | Import, send to Depot, fetch back. | Only orientation and colour profile remain. The SHA-256 is the same on both sides. |
| DOCX or ODT holding macros, and a renamed DOCM | Import, upload. | Refused on import and as `unsupported` (415). |
| Download of a document | Interrupt and resume with `Range` and `If-Range`; change the file between two attempts. | The resumed file has the SHA-256 of `Repr-Digest`. After a change a `200` with the whole new file, never a mix. |
| Receipt or warranty file | Try an upload under each grant. | No category takes it. Downloads need their own grant. |

## Compatibility and migration

This draft replaces 0.1.0-draft.1, which no product used, without migration. There is no
compatible released product pair. On 21 December 2026 the public client forms and
paths were added in place under ADR-0016. Rebuild the draft evidence against the new
OpenAPI and authorisation schema digests.

On 21 December 2026 O-94 also narrowed the displayed code to ten symbols
in the [authorisation profile](authorisation.md#code-entry-and-polling-limits).
Rebuild the challenge fixtures. The [operation visibility rule](fields.md#operation-visibility)
also makes the ID optional in movement history. Recompute the authorisation
and exchange schema digests and repeat the checks before comparing versions.
No stored credentials migrate. No persisted Collection format is introduced. Require
exact version agreement for these fixtures. Each pre-release uses isolated synthetic roots
and distinct grants. Reject a different version before processing data. Recreate draft
fixtures on an incompatible change. Never silently reinterpret saved records. Before
introducing persistent state, add a versioned Collection part with forward migration,
restore and interrupted-write tests from every supported predecessor. A published stable
schema is immutable.

Record Spurwerk version and commit, Depot version and commit, contract version and
digest, platform, build, synthetic fixture revision and result per case. Publish
compatible schemas and independent validators in Spurwerk before Depot consumes them.
No Rust source is shared between products. The local PowerShell examples and
the isolated [Rust authorisation trial](authorisation-trial.md) are review
checks only. The latter checks six decoded shapes and one fixed origin.
The [device reply tests](wire-check/README.md#device-replies) feed the three
response shapes from bounded JSON bodies into those same field checks.
The [delayed poll cases](wire-check/README.md#delayed-poll-replies) discard
stale successes before decoding and keep the current request available.
The [record trial](record-trial.md) independently checks decoded section
arithmetic and warranty dates. The [save trial](save-trial.md)
checks approval, save outcomes and binding before a send. At the limit of
100 pending operations [test admission and confirmation](queue-comparison.md)
with both client models and the independent Depot journal. Check the
[retry budget and waiting period](save-trial.md#retrying-a-saved-change)
independently of the server receipt. Run the [challenge trial](challenge-trial.md)
with both clients and check that proof retries spend the same delivery budget.
Compare the [permitted rounds with Depot receipts](challenge-comparison.md)
before expiry, at the deadline and after restoration. Compare
[read-only outcomes](outcome-comparison.md) after the third retry and
at 24 hours, including changed permissions during a read. The
[delivery trial](delivery-trial.md)
checks receipt identity, replay expiry, access before lookup and whether a
visible change confirms a specific local edit. The [page trial](pages-trial.md)
checks dispatch identity, durability and handover from a snapshot to changes.
Check the [selected record](link-comparison.md) when two results carry
the same name. Preserve the confirmed identity when the order changes.
A readable [article reference](link-comparison.md#article-readback) cannot
supply its target's name without a separate authorised read.
Check [the query pair](query-comparison.md) against each phase before
sending. A valid search term can never accompany a continuation cursor.
Keep the [same dispatch](page-recovery.md) across delayed replies after expiry,
withdrawal and restore. A foreign grant cannot retire the current read.
The [receipt trial](receipt-trial.md) checks version continuity,
whole-file verification and access before recovery using synthetic
bodies emitted by Depot. Compare [whole-file digests](receipt-trial.md#whole-file-digests-after-interruption)
after an interruption and both kinds of replacement. Run the [joint comparisons](comparison-checks.md)
against both readers.

- M2 requires off-by-default, device-code pairing on both builds, credential storage per
  platform with refusal on FAT or exFAT, the console's single same-user client, search,
  preview, confirmed read-only link, restart, separate accounts and rejection of
  unauthorised writes.
- M6 requires both builds with the actual Depot service and virtual layout. Exercise both
  directions, every grant and refusal, cursor expiry, lost replies, recovery, offline
  edits, access loss, interrupted file transfers, performance under load and
  emergency-stop independence.
- Complete M6 before M9. Repeat on release candidates at M9. A missing result or
  failure in either build blocks 1.0.

On 21 December 2026 both isolated [delivery traces](delivery-checks.md) passed.
Use the [publication procedure](delivery-checks.md#publishing-evidence-for-a-tested-pair)
to collect results. The [matrix check](delivery-checks.md#offline-completeness-check)
accepted one complete sample in both orders and rejected 69 faulty variants
on 21 December 2026. Corrected 2026-12-21. The sample also checks the
column set, scalar types and exact comparison of result and revision labels.
On 22 December 2026 the [joint comparison](comparison-suite.md#version-pair-controls)
added separate platform, build and case checks for M2, M6 and M9.
The earlier four-row example could only review a single platform.
Corrected 2026-12-21. [ADR-0046](../../../adr/0046-tls-with-aws-lc-rs-and-the-platform-verifier.md)
settled O-14 and O-54. Repeat the direct connection with both trust paths.
Reject a different host name, an expired certificate and a changed pin independently.
Check the absence of operating-system verification under a pin. Check D9 separately
under system trust. Linux performs no certificate revocation check.
Use the [transport comparison](transport-comparison.md) for all twelve
synthetic cases across the four client targets. Keep the actual provider
and platform observations separate.
Run the [sender binding cases](authorisation-checks.md#sender-binding-decision-cases)
for both builds. Compare [two pairings after renewal](comparison-checks.md#two-pairings-after-renewal)
with Depot across both history capacities. Before publication verify a new
contract version covering ADR-0050, including the agreed
service-wide limits. Complete the cross-product state tests, run the
independent validators and verify publication of the evidence. No live
test has run.
