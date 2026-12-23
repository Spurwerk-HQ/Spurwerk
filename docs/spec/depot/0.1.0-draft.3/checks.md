# Offline checks for 0.1.0-draft.3

> **Doc type:** Living spec — offline pre-release draft. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Migration](README.md#migration) · [Previous checks](../0.1.0-draft.2/checks.md)

Use PowerShell 7.7.1 from the Spurwerk root. Set `$work` to an isolated
directory containing the [OpenAPI 3.2 schema of 12 November 2026](https://spec.openapis.org/oas/3.2/schema/2026-11-12)
as `oas.json`. Run the first three blocks in order. The last block also needs a reviewed
Depot checkout as described [below](#joint-renewal-check). All input is local
and synthetic. These checks cover the description and decoded shapes.
No signed JWS, actual credentials, private keys or HTTP requests are needed.

## Operations

Compare all methods with draft.2. Require proof alone on three OAuth
operations and both requirements on the other twelve. A second security
alternative would permit either credential alone. Test exactly that
change, and anonymous OAuth access, on disposable in-memory descriptions.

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
function Assert-DepotProtection($Document, $Baseline) {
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
                if ($code -ceq '503' -and $fields.'Retry-After'.'$ref' -cne '#/components/headers/busyDelay') {
                    throw 'Capacity'
                }
                if (($method.Key -ceq 'head' -or ($op.operationId -ceq 'revokePairing' -and $code -ceq '200')) -and
                    $reply.Contains('content')) { throw 'Unexpected body' }
            }
            $count++
        }
    }
    if ($count -ne 15) { throw 'Incomplete operation table' }
}
Assert-DepotProtection $api $old
foreach ($field in 'nextNonce','busyDelay','authenticate') {
    if ($parts.headers[$field].required -ne $true) { throw $field }
}
if ($parts.headers.nextNonce.schema.'$ref' -cne './proof.json#/$defs/nonce' -or
    $parts.headers.busyDelay.schema.minimum -ne 1) { throw 'Response fields' }
'Checked 15 operations and all local OpenAPI references.'
$nonceErrors = @('DPoP','DPoP error="invalid_token"','DPoP error="invalid_dpop_proof"','DPoP error="use_dpop_nonce"')
if (Compare-Object $nonceErrors $parts.headers.authenticate.schema.enum -CaseSensitive) { throw 'Challenge values' }
$issuedShape = $api.paths['/v0/oauth/token'].post.responses['200'].content.'application/json'.schema
if ($issuedShape.'$ref' -cne './authorisation.json#/$defs/issued') { throw 'Issued credential' }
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
```

## Bodies and migration

The example coordinates are inert length markers. The proof wrapper
does not represent a valid signature or curve point. Verify random
generation, key protection, URL matching and the hash against the real
request separately. Reuse the 38 inventory inputs by replacing only
the fixture version in memory. Never apply this to user data.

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
    $reply = $api.paths["/v0/oauth/$name"].post.responses['400']
    $ref = $reply.content.'application/json'.schema.'$ref'
    if ($ref -cne ('./authorisation.json#/$defs/' + $errors[$name])) { throw 'Error role' }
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

$exchange = Get-Content "$base/exchange.json" -Raw
$prior = Split-Path $previous -Leaf
$original = Get-Content "$previous/exchange.json" -Raw
if ($exchange -cne $original.Replace($prior,$version)) { throw 'Inventory drift' }
$cases = @(Get-ChildItem "$previous/examples" -File -Filter '*.json')
$accepted = 0
foreach ($case in $cases) {
    $payload = Get-Content $case.FullName -Raw
    $updated = $payload.Replace($prior,$version)
    $deny = $case.Name.StartsWith('deny-', [StringComparison]::Ordinal)
    $valid = Test-Json -Json $updated -Schema $exchange -ErrorAction SilentlyContinue
    if ($valid -eq $deny) { throw $case.Name }
    if ($valid) { $accepted++ }
    if ($updated -cne $payload) {
        if (Test-Json -Json $payload -Schema $exchange -ErrorAction SilentlyContinue) { throw 'Old context' }
        if (Test-Json -Json $updated -Schema $original -ErrorAction SilentlyContinue) { throw 'New context' }
    }
}
if ($cases.Count -ne 38 -or $accepted -ne 13) { throw 'Exchange coverage' }
'Checked 38 exchange fixtures, 13 accepted.'
```

## Renewal decisions

The synthetic model starts after verification. Ages and skew are
whole seconds. The challenge cases assume an otherwise valid proof
and an explicit nonce challenge. Capacity exhaustion prevents any
credential lookup. Reuse of a spent credential with fresh evidence
and replay of the same proof have different outcomes.

```powershell
function Get-DepotProofDecision($Case) {
    if (!$Case.valid -or $Case.replay -or $Case.skew -lt -300 -or $Case.skew -gt 300) {
        return 'invalid_dpop_proof'
    }
    if (!$Case.present -or !$Case.retained -or $Case.age -lt 0 -or
        $Case.age -ge 60 -or $Case.nonceRole -cne $Case.role) {
        if ($Case.retries -ge 2) { return 'stop' }
        return 'use_dpop_nonce'
    }
    if (!$Case.bound) { return 'invalid_grant' }
    if ($Case.full) { return 'busy' }
    if ($Case.spent) { return 'revoke' }
    return 'continue'
}
$cases = @(
    ,@(@{},'continue')
    ,@(@{age=59;skew=-300},'continue')
    ,@(@{age=59;skew=300},'continue')
    ,@(@{age=60},'use_dpop_nonce')
    ,@(@{age=60;retries=1},'use_dpop_nonce')
    ,@(@{age=60;retries=2},'stop')
    ,@(@{skew=301},'invalid_dpop_proof')
    ,@(@{skew=-301},'invalid_dpop_proof')
    ,@(@{nonceRole='inventory'},'use_dpop_nonce')
    ,@(@{spent=$true;valid=$false},'invalid_dpop_proof')
    ,@(@{spent=$true;replay=$true},'invalid_dpop_proof')
    ,@(@{spent=$true;bound=$false},'invalid_grant')
    ,@(@{spent=$true;full=$true},'busy')
    ,@(@{spent=$true},'revoke')
    ,@(@{present=$false},'use_dpop_nonce')
    ,@(@{retained=$false},'use_dpop_nonce')
)
if ($cases.Count -ne 16) { throw 'Renewal coverage' }
$symbols = @{
    continue='I'; use_dpop_nonce='C'; invalid_dpop_proof='P'
    invalid_grant='G'; busy='B'; revoke='R'
}
$expectedService = ''
foreach ($client in 'spurwerk-desktop','spurwerk-headless') {
    if ($client -cnotin $schemas['authorisation.json'].'$defs'.client.enum) { throw 'Public client' }
    foreach ($case in $cases) {
        $request = @{
            valid=$true; replay=$false; bound=$true; spent=$false; full=$false
            present=$true; retained=$true; skew=0; age=0; retries=0
            role='authorisation'; nonceRole='authorisation'
        }
        foreach ($entry in $case[0].GetEnumerator()) { $request[$entry.Key] = $entry.Value }
        $decision = Get-DepotProofDecision $request
        if ($decision -cne $case[1]) { throw "Renewal $client" }
        if ($request.retries -eq 0) { $expectedService += $symbols[$decision] }
    }
}
if ($expectedService -cne ('IIICPPCPPGBRCC' * 2)) { throw 'Service projection' }
'Checked 16 synthetic renewal decisions for each public client.'
```

On 23 December 2026 the Windows x86-64 run accepted the description
and rejected all 15 weakened security declarations. Thirteen exchange
inputs passed and 25 failed as intended. The issue, error and proof cases
passed, as did the original fourteen renewal cases for each public client. Recheck
the original bytes, actual signature verification, cross-worker reservation
limits and platform behaviour independently before release.

## Joint renewal check

For SYNC-01, compare the service observations with the decisions above.
The final two cases exercise a missing nonce and an earlier service epoch
whose reservations were lost. Only the clients count retries. Project
each sequence onto the fourteen service decisions by keeping the first
challenge and omitting the two client-only retry decisions. Use **I**
for issue, **C** for challenge, **P** for invalid or repeated proof,
**G** for a foreign signer, **B** for exhausted history and **R** for
retirement. G and R both return `invalid_grant`. The distinction is
observable in the trial because Depot checks whether access survives.

Use the [version-pair controls](../0.1.0-draft.2/comparison-suite.md#version-pair-controls)
with separate clean, reviewed checkouts. Set `$depot` to the absolute Depot
checkout path and `$depotCommit` to its full reviewed commit ID. Use a fresh
`CARGO_TARGET_DIR` outside both trees and the approved Rust 1.100.1 trial
toolchain. Run in the same session as the three blocks above.

```powershell
function Assert-RenewalTrace([string[]]$Lines, [string]$Expected) {
    $observed = @($Lines | Where-Object { $_.StartsWith('renewal-', [StringComparison]::Ordinal) })
    if ($observed.Count -ne 1 -or
        ![string]::Equals($observed[0], "renewal-v3 $Expected", [StringComparison]::Ordinal)) {
        throw 'Unexpected renewal observations'
    }
}
if ($expectedService -cne ('IIICPPCPPGBRCC' * 2)) { throw 'Run the reference cases first' }
if ($depotCommit -cnotmatch '^[a-f0-9]{64}\z' -or
    ![IO.Path]::IsPathFullyQualified($depot)) { throw 'Select a reviewed Depot revision' }
function Assert-DepotRevision {
    $prefix = git rev-parse --show-prefix
    if ($LASTEXITCODE -or $prefix) { throw 'Expected Depot root' }
    $actual = git rev-parse HEAD
    if ($LASTEXITCODE -or $actual -cne $depotCommit) { throw 'Depot revision' }
    $dirty = git status --porcelain --untracked-files=all
    if ($LASTEXITCODE -or $dirty) { throw 'Depot checkout' }
}
Push-Location -LiteralPath $depot
try {
    Assert-DepotRevision
    $output = @(cargo +1.100.1 test --locked --offline -p spwk-depot-inventory-policy `
        --test sender renewal::renewal_decisions -- --exact --nocapture)
    if ($LASTEXITCODE -or @($output -cmatch '^test result: ok\. 1 passed; 0 failed;').Count -ne 1) {
        throw 'Depot renewal test'
    }
    Assert-DepotRevision
    Assert-RenewalTrace $output $expectedService
} finally {
    Pop-Location
}
'Compared 28 renewal decisions with Depot.'
```

Change each of the 28 positions separately. Delete or duplicate the
result, change its version or append a character. Every change must fail.
Check a wrong commit and a dirty tree before running Cargo. Keep the
[proof checks](README.md#signing-and-verification), actual client retry
scheduling and durable restart tests separate. This comparison never
passes a key, proof or credential between the repositories.

On 23 December 2026 on Windows x86-64, all sixteen reference cases for
each public client passed. The [Depot trial at 95a101d](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/95a101dccd0451303773eaac0f1f51b3ee2dab87389dd3a142cd243250b2c438/crates/inventory-policy/tests/sender/renewal.rs)
matched all 28 service decisions. The comparison rejected 32 altered
observations, a different revision and a dirty tree. These results cover
the synthetic renewal model only.
