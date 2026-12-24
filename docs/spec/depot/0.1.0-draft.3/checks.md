# Offline checks for 0.1.0-draft.3

> **Doc type:** Living spec — offline pre-release draft. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Migration](README.md#migration) · [Previous checks](../0.1.0-draft.2/checks.md)

For a complete run of the draft.3 examples, use the [joint offline
comparison](comparison-suite.md) and its [preparation procedure](comparison-setup.md).
The blocks below can also run separately.

Use PowerShell 7.7.1 from the Spurwerk root. Set `$work` to an isolated
directory containing the [OpenAPI 3.2 schema of 12 November 2026](https://spec.openapis.org/oas/3.2/schema/2026-11-12)
as `oas.json`. Run both blocks in order. All input is local
and synthetic. These checks cover the description and decoded shapes.
No signed JWS, actual credentials, private keys or HTTP requests are needed.

## Operations

Corrected 2026-12-23: the checks below allow an optional cursor and an
incorrect success payload on `changes`. Run the [operation comparison](surface.md)
in any of the [three modes](comparison-setup.md#run) to check every parameter and response binding.

Compare all methods with draft.2. Require proof alone on three OAuth
operations and both requirements on the other twelve. A second security
alternative would permit either credential alone. Test exactly that
change, and anonymous OAuth access, on disposable in-memory descriptions.
Corrected 2026-12-23. The check accepted a 429 response without a wait.
Exercise the required positive whole-second delays, cache restrictions and
empty bodies for both device admission refusals.

Corrected 2026-12-23. The check accepted an inventory 503 without
`Cache-Control`, without a body or with a different problem type.
Require the busy problem for inventory requests except HEAD, which
has no body. Require the no-store directive and a delay on both paths.

Corrected 2026-12-23. OAuth 200 and 400 replies could lose either cache
directive. A token issue could replace the initial device challenge.
Run the [reply checks](reply-checks.md) after both blocks below.

Corrected 2026-12-23. The 401 check missed both cache restrictions, a
missing problem, extra media and changes to the problem reference or type.
Run the [inventory response controls](inventory-controls.md) for both
401 and 503. Check the [decoded challenges](inventory-replies.md)
before permitting another proof.

```powershell
$ErrorActionPreference = 'Stop'
$root = 'docs/spec/depot'
$base = "$root/0.1.0-draft.3"
$previous = "$root/0.1.0-draft.2"
$version = Split-Path $base -Leaf
$schema = Join-Path $work 'oas.json'
if ((Get-FileHash $schema).Hash -cne 'F1F7EE38D431A7BB1082E4DF2288DBE1D4D3F49081B497AF249C07B77737FB43') {
    throw 'Unexpected OpenAPI schema'
}
$source = Get-Content "$base/openapi.json" -Raw
if (!(Test-Json -Json $source -SchemaFile $schema)) { throw 'OpenAPI' }
$api = $source | ConvertFrom-Json -AsHashtable
$old = Get-Content "$previous/openapi.json" -Raw | ConvertFrom-Json -AsHashtable
$parts = $api.components
$proof = $parts.securitySchemes.proof
if ($api.info.version -cne $version -or $api.openapi -cne '3.2.1' -or
    $api.servers.Count -ne 1 -or $api.servers[0].url -cne 'https://depot.invalid' -or
    $parts.securitySchemes.Count -ne 2 -or $proof.type -cne 'apiKey' -or
    $proof.name -cne 'DPoP' -or $proof.in -cne 'header' -or
    $parts.securitySchemes.installation.type -cne 'http' -or
    $parts.securitySchemes.installation.scheme -cne 'DPoP') { throw 'Contract or scheme' }

$schemas = @{}
foreach ($name in 'authorisation','exchange','proof') {
    $file = "$name.json"
    $shape = Get-Content "$base/$file" -Raw | ConvertFrom-Json -AsHashtable
    if ($shape.'$id' -cne "https://spurwerk.org/schemas/depot/$version/$file") { throw $file }
    $schemas[$file] = $shape
}
foreach ($match in [regex]::Matches($source, '"\$ref"\s*:\s*"([^"]+)"')) {
    $ref = $match.Groups[1].Value
    $file, $pointer = $ref.Split('#')
    $node = if (!$file) { $api } else { $schemas[$file.Substring(2)] }
    if ($file -and !$file.StartsWith('./')) { throw 'External reference' }
    foreach ($segment in $pointer.TrimStart('/').Split('/')) {
        if (!$node.Contains($segment)) { throw "Unresolved $ref" }
        $node = $node[$segment]
    }
}
function Assert-InventoryRefusal($Reply, $Method, $Code) {
    if ($Reply.headers.'Cache-Control'.'$ref' -cne '#/components/headers/noStore') {
        throw 'Inventory cache'
    }
    if ($Method -ceq 'head') { return }
    $kind = switch -CaseSensitive ($Code) {
        '401' { 'authentication' }
        '409' { 'offset' }
        '412' { 'stale' }
        '416' { 'range' }
        '503' { 'busy' }
        'default' { $null }
        default { throw 'Unknown inventory refusal' }
    }
    $problem = $Reply.content.'application/problem+json'.schema
    if ($Reply.content.Count -ne 1 -or
        $problem.'$ref' -cne './exchange.json#/$defs/problem' -or
        ($null -eq $kind -and $problem.Count -ne 1) -or
        ($null -ne $kind -and $problem.properties.type.const -cne "urn:spurwerk:depot:$kind")) {
        throw 'Inventory problem'
    }
}
function Assert-DepotProtection($Document, $Baseline) {
    $roles = @{
        requestDeviceCode = @{'200'='challenge'; '400'='deviceFailure'}
        exchangeDeviceCodeOrRenew = @{'200'='issued'; '400'='failure'}
        revokePairing = @{'400'='revokeFailure'}
    }
    $headers = $Document.components.headers
    foreach ($name in 'admissionDelay','busyDelay') {
        $delay = $headers[$name]
        if ($delay.required -isnot [bool] -or !$delay.required -or
            $delay.schema.type -cne 'integer' -or $delay.schema.minimum -ne 1) {
            throw 'Delay definition'
        }
    }
    foreach ($name in 'noStore','noCache') {
        $literal = if ($name -ceq 'noStore') { 'no-store' } else { 'no-cache' }
        if (!$headers[$name].required -or $headers[$name].schema.const -cne $literal) {
            throw 'Cache definition'
        }
    }
    $count = 0
    foreach ($route in $Document.paths.GetEnumerator()) {
        $authority = $route.Key.StartsWith('/v0/oauth/', [StringComparison]::Ordinal)
        foreach ($method in $route.Value.GetEnumerator()) {
            $op = $method.Value
            $prior = $Baseline.paths[$route.Key][$method.Key]
            if (!$prior -or $prior.operationId -cne $op.operationId -or $op.servers -or $route.Value.servers) { throw 'Operation' }
            $policy = if ($op.Contains('security')) { ,$op.security } else { ,$Document.security }
            $expected = if ($authority) { 'proof' } else { 'installation,proof' }
            if ($policy.Count -ne 1 -or (($policy[0].Keys | Sort-Object) -join ',') -cne $expected) {
                throw "Protection $($op.operationId)"
            }
            $codes = @($prior.responses.Keys) + @('503')
            if (!$authority) { $codes += '401' }
            if (Compare-Object @($codes | Sort-Object -Unique) @($op.responses.Keys)) { throw 'Status codes' }
            foreach ($code in $op.responses.Keys) {
                $reply = $op.responses[$code]
                if ($reply.'$ref') {
                    $reply = $Document.components.responses[$reply.'$ref'.Split('/')[-1]]
                }
                $fields = $reply.headers
                if ($code -ceq '104') {
                    if ($fields.Contains('DPoP-Nonce')) { throw 'Interim nonce' }
                    continue
                }
                if ($fields.'DPoP-Nonce'.'$ref' -cne '#/components/headers/nextNonce') { throw 'Nonce' }
                if ($code -ceq '401' -and $fields.'WWW-Authenticate'.'$ref' -cne '#/components/headers/authenticate') {
                    throw 'Challenge'
                }
                if ($code -cin '429','503') {
                    $delay = if ($code -ceq '429') { 'admissionDelay' } else { 'busyDelay' }
                    if ($fields.'Retry-After'.'$ref' -cne "#/components/headers/$delay") { throw 'Capacity' }
                }
                if (!$authority -and $code -cin '401','409','412','416','503','default') {
                    Assert-InventoryRefusal $reply $method.Key $code
                }
                if ($authority) {
                    if ($fields.'Cache-Control'.'$ref' -cne '#/components/headers/noStore' -or
                        $fields.Pragma.'$ref' -cne '#/components/headers/noCache') { throw 'OAuth cache' }
                    $role = $roles[$op.operationId][$code]
                    if (!$role) {
                        if ($reply.Contains('content')) { throw 'Unexpected body' }
                    } elseif ($reply.content.Count -ne 1 -or
                        $reply.content.'application/json'.schema.'$ref' -cne ('./authorisation.json#/$defs/' + $role)) {
                        throw 'OAuth body'
                    }
                } elseif ($method.Key -ceq 'head' -and $reply.Contains('content')) { throw 'Unexpected body' }
            }
            $count++
        }
    }
    if ($count -ne 15) { throw 'Incomplete operation table' }
}
Assert-DepotProtection $api $old
foreach ($field in 'nextNonce','authenticate') {
    if ($parts.headers[$field].required -ne $true) { throw $field }
}
if ($parts.headers.nextNonce.schema.'$ref' -cne './proof.json#/$defs/nonce') { throw 'Response fields' }
'Checked 15 operations and all local OpenAPI references.'
$nonceErrors = @('DPoP','DPoP error="invalid_token"','DPoP error="invalid_dpop_proof"','DPoP error="use_dpop_nonce"')
if (Compare-Object $nonceErrors $parts.headers.authenticate.schema.enum -CaseSensitive) { throw 'Challenge values' }
$rejected = 0
foreach ($route in $api.paths.Values) {
    foreach ($op in $route.Values) {
        $explicit = $op.Contains('security')
        $original = $op.security
        $op.security = if ($explicit) { ,@() } else { ,@(@{installation=@()},@{proof=@()}) }
        try {
            Assert-DepotProtection $api $old
            throw 'Lost proof requirement'
        } catch {
            if ($_.Exception.Message -cne "Protection $($op.operationId)") { throw }
            $rejected++
        } finally {
            if ($explicit) { $op.security = $original } else { $op.Remove('security') }
        }
    }
}
Assert-DepotProtection $api $old
if ($rejected -ne 15) { throw 'Protection coverage' }
'Rejected all 15 weakened security declarations.'

function Assert-DepotResponseControl($Document, $Baseline, $Change) {
    $object, $field, $value, $expectedError = $Change
    $hadField = $object.Contains($field)
    $saved = $object[$field]
    if ($null -eq $value) { $object.Remove($field) } else { $object[$field] = $value }
    try {
        Assert-DepotProtection $Document $Baseline
        throw 'Weakened response accepted'
    } catch {
        if ($_.Exception.Message -cne $expectedError) { throw }
    } finally {
        if ($hadField) { $object[$field] = $saved } else { $object.Remove($field) }
    }
}
$rate = $api.paths['/v0/oauth/device'].post.responses['429']
$busy = $parts.responses.oauthBusy
$refusals = 0
foreach ($item in @(@{reply=$rate; delay=$parts.headers.admissionDelay},
                    @{reply=$busy; delay=$parts.headers.busyDelay})) {
    $reply = $item.reply
    foreach ($change in @(
        @($reply.headers,'Retry-After',$null,'Capacity'),
        @($reply.headers,'Cache-Control',$null,'OAuth cache'),
        @($reply.headers,'Pragma',$null,'OAuth cache'),
        @($reply,'content',@{},'Unexpected body'),
        @($item.delay,'required',$false,'Delay definition'),
        @($item.delay.schema,'type','number','Delay definition'),
        @($item.delay.schema,'minimum',0,'Delay definition')
    )) {
        Assert-DepotResponseControl $api $old $change
        $refusals++
    }
}
Assert-DepotProtection $api $old
if ($refusals -ne 14) { throw 'Refusal coverage' }
'Rejected all 14 weakened admission responses.'

```

## Bodies and migration

The example coordinates are inert length markers. The proof wrapper
does not represent a valid signature or curve point. Verify random
generation, key protection, URL matching and the hash against the real
request separately. After this block run the [inventory examples](exchange-checks.md)
to check the version change, all eight message types and each rejection
with its positive control. Never apply fixture changes to user data.

```powershell
function Assert-DepotShape($Value, [string]$Schema, [bool]$Expected) {
    $payload = ConvertTo-Json -InputObject $Value -Depth 32 -Compress
    $valid = Test-Json -Json $payload -Schema $Schema -ErrorAction SilentlyContinue
    if ($valid -ne $Expected) { throw 'Unexpected fixture decision' }
}
function Get-DepotRole([string]$Name) {
    $definitions = $schemas['authorisation.json'].'$defs'
    $role = @{ '$ref' = '#/$defs/' + $Name; '$defs' = $definitions }
    return ConvertTo-Json $role -Depth 32 -Compress
}
$device = Get-Content "$base/examples/device.json" -Raw | ConvertFrom-Json -AsHashtable
$nonceReply = Get-Content "$base/examples/nonce.json" -Raw | ConvertFrom-Json -AsHashtable
Assert-DepotShape $device (Get-DepotRole deviceRequest) $true
Assert-DepotShape $nonceReply (Get-DepotRole deviceFailure) $true
if ($nonceReply.error -cne 'use_dpop_nonce') { throw 'Expected a nonce challenge' }
$create = Get-Content "$base/examples/create.json" -Raw | ConvertFrom-Json -AsHashtable
$createSchema = @{ '$ref' = '#/$defs/create'; '$defs' = $schemas['exchange.json'].'$defs' }
Assert-DepotShape $create (ConvertTo-Json $createSchema -Depth 100 -Compress) $true
Assert-DepotShape $create (Get-Content "$previous/exchange.json" -Raw) $false
'Checked pairing, nonce challenge and inventory creation examples.'
$issued = Get-DepotRole issued
$example = @{ access_token = 'sample'; token_type = 'DPoP'; expires_in = 300; refresh_token = 'fixture' }
Assert-DepotShape $example $issued $true
foreach ($wrong in 'Bearer','bearer','') {
    $example.token_type = $wrong
    Assert-DepotShape $example $issued $false
}
$errors = @{
    device = 'deviceFailure'
    token = 'failure'
    revoke = 'revokeFailure'
}
foreach ($name in $errors.Keys) {
    $failure = Get-DepotRole $errors[$name]
    foreach ($errorCode in 'invalid_dpop_proof','use_dpop_nonce','invalid_grant','slow_down','unexpected') {
        $allowed = $errorCode -cin 'invalid_dpop_proof','use_dpop_nonce' -or
            ($name -ceq 'token' -and $errorCode -cin 'invalid_grant','slow_down')
        Assert-DepotShape @{error = $errorCode} $failure $allowed
    }
}
$proofShape = Get-Content "$base/proof.json" -Raw
$placeholder = 'A' * 43
$key = @{ kty = 'EC'; crv = 'P-256'; x = $placeholder; y = $placeholder }
$header = @{ typ = 'dpop+jwt'; alg = 'ES256'; jwk = $key }
$claims = @{ jti = 'sample'; htm = 'POST'; iat = 1; nonce = 'sample' }
$inputView = @{ header = $header; claims = $claims }
$origin = 'https://depot.invalid'
foreach ($route in $api.paths.GetEnumerator()) {
    foreach ($method in $route.Value.Keys) {
        $claims.htu = $origin + ($route.Key -replace '\{[a-z]+\}', 'sample')
        $claims.htm = $method.ToUpperInvariant()
        $inventory = $route.Key.StartsWith('/v0/inventories/', [StringComparison]::Ordinal)
        $claims.Remove('ath')
        Assert-DepotShape $inputView $proofShape (!$inventory)
        $claims.ath = $placeholder
        Assert-DepotShape $inputView $proofShape $inventory
    }
}
$claims.htu = "$origin/v0/inventories/sample/records"
$claims.htm = 'GET'
Assert-DepotShape $inputView $proofShape $true
foreach ($change in @(
    @($key,'d','forbidden'), @($key,'crv','P-384'), @($key,'x','short'),
    @($header,'jku','forbidden'), @($header,'alg','none'), @($header,'typ','JWT'),
    @($claims,'iat','1'), @($claims,'nonce',''), @($claims,'nonce',("line" + [char]10)),
    @($claims,'htu',($claims.htu + '?search=a')), @($claims,'htu',($claims.htu + '#a')),
    @($claims,'htu','http://depot.invalid/v0/inventories/sample/records'),
    @($claims,'ath',($placeholder + '=')), @($claims,'ath',(('A' * 42) + 'B'))
)) {
    $object, $field, $value = $change
    $saved = $object[$field]
    $object[$field] = $value
    Assert-DepotShape $inputView $proofShape $false
    if ($null -eq $saved) { $object.Remove($field) } else { $object[$field] = $saved }
}
foreach ($field in @($claims.Keys)) {
    $saved = $claims[$field]
    $claims.Remove($field)
    Assert-DepotShape $inputView $proofShape $false
    $claims[$field] = $saved
}
Assert-DepotShape $inputView $proofShape $true
'Checked issue, endpoint errors and decoded proof shapes.'
```

On 23 December 2026 the Windows x86-64 run accepted the description
and rejected all 15 weakened security declarations and all 14 altered
admission responses. Thirteen exchange inputs passed and 25 failed as intended. The issue, error and proof cases
passed. Recheck the original bytes, signature verification, reservation
limits across workers and platform behaviour independently before release.

## Recovery after a pairing ends

Run the [client recovery trial](recovery-checks.md#reproduction) and its
[late reply cases](recovery-cases.md). Check a fresh review after each
transition and isolate the new queue even if all query fields coincide.
[Compare the recovered queues](collection-cases.md#journal-comparison) with
Depot's receipts for both installations. Check [process interruption](restart-checks.md)
with the original pairing separately.

## Local purchase data

Apply the [Collection rule](README.md#purchase-data-in-the-local-collection)
to document and export extensions on both builds. Check a local vehicle,
a preview, a linked vehicle and a saved copy. A preview never creates a
Collection record. Repeat after unlinking, revocation, re-pairing and
restore, with and without a retained import. Check that removing an
import leaves no stale value in a cached snapshot. Verify that changing
an imported amount does not make it local. Compare each hidden value
with an absent one, including exports and totals. Check the built-in
view separately.

The [joint run](comparison-suite.md#require-all-cases) includes the
following synthetic model as `tests/disclosure.rs`. For a focused run,
save the block under the same name in the `tests` directory of the
[dependency-free trial](../0.1.0-draft.2/authorisation-trial.md#reproduction)
outside the checkout. Run `cargo +1.100.1 test --locked --offline --test disclosure`
in that trial.

The initial matrix covers 64 decisions across two amounts, four states
per field and two access states. A further 32 check a change of amount,
currency and date. Editing an existing value retains its origin, including
an uncertain one. The owner keeps the new value. The edit cannot create
a missing field. Neither test takes a link or pairing as evidence of origin.
Storage, cached snapshots and installed extension hosts need separate tests.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local Collection visibility for document and export extensions.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Field<T> {
    Local(T),
    Depot(T),
    Unverified(T),
    Missing,
}

impl<T> Field<T> {
    fn edited(self, replacement: T) -> Self {
        match self {
            Self::Local(_) => Self::Local(replacement),
            Self::Depot(_) => Self::Depot(replacement),
            Self::Unverified(_) => Self::Unverified(replacement),
            Self::Missing => Self::Missing,
        }
    }

    fn visible(self) -> Option<T> {
        match self {
            Self::Local(value) => Some(value),
            Self::Depot(_) | Self::Unverified(_) | Self::Missing => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Price {
    amount: &'static str,
    currency: &'static str,
}

#[derive(Debug, Eq, PartialEq)]
struct Vehicle {
    name: &'static str,
    price: Option<Price>,
    bought_on: Option<&'static str>,
}

#[derive(Clone, Copy)]
enum Access {
    Denied,
    CollectionRead,
}

fn snapshot(
    access: Access,
    name: &'static str,
    price: Field<Price>,
    bought_on: Field<&'static str>,
) -> Option<Vehicle> {
    match access {
        Access::Denied => None,
        Access::CollectionRead => Some(Vehicle {
            name,
            price: price.visible(),
            bought_on: bought_on.visible(),
        }),
    }
}

fn cases<T: Copy>(value: T) -> [(Field<T>, Option<T>); 4] {
    [
        (Field::Local(value), Some(value)),
        (Field::Depot(value), None),
        (Field::Unverified(value), None),
        (Field::Missing, None),
    ]
}

#[test]
fn filter_each_purchase_value_before_disclosure() {
    let name = "Coach 007";
    for amount in ["0.00", "249.90"] {
        let cost = Price {
            amount,
            currency: "EUR",
        };
        for (price, expected_price) in cases(cost) {
            for (day, expected_day) in cases("2026-03-19") {
                assert_eq!(snapshot(Access::Denied, name, price, day), None);
                assert_eq!(
                    snapshot(Access::CollectionRead, name, price, day),
                    Some(Vehicle {
                        name,
                        price: expected_price,
                        bought_on: expected_day,
                    })
                );
            }
        }
    }
}

#[test]
fn editing_a_retained_value_preserves_its_origin() {
    let old = Price {
        amount: "249.90",
        currency: "EUR",
    };
    let new = Price {
        amount: "0.00",
        currency: "GBP",
    };
    let name = "Coach 007";
    for ((price, _), (expected_price, visible_price)) in cases(old).into_iter().zip(cases(new)) {
        for ((day, _), (expected_day, visible_day)) in
            cases("2026-03-19").into_iter().zip(cases("2026-04-01"))
        {
            let price = price.edited(new);
            let day = day.edited("2026-04-01");
            assert_eq!(price, expected_price);
            assert_eq!(day, expected_day);
            assert_eq!(snapshot(Access::Denied, name, price, day), None);
            assert_eq!(
                snapshot(Access::CollectionRead, name, price, day),
                Some(Vehicle {
                    name,
                    price: visible_price,
                    bought_on: visible_day,
                })
            );
        }
    }
}
```

## Request binding

After checking the decoded shapes, [compare each proof to every
request](request-checks.md). A valid shape alone cannot distinguish
a read from an edit on the same record.

## Client signing limit

Run the [rolling window trial](signing-checks.md) for desktop and
headless. Check the last nanosecond before expiry and the first
available place across both endpoint roles.

## Joint renewal check

Run the [bound pairing and renewal comparison](pairing-checks.md) on
separate reviewed checkouts. It uses synthetic service decisions and
runs independently of the schema checks.
