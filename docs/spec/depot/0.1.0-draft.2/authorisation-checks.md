# Offline device authorisation checks

> **Doc type:** Living spec — synthetic review cases. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Profile](authorisation.md) · [Conformance](checks.md)

## Forms and endpoints

Use PowerShell 7.7.1 at the repository root after the [fixture checks](checks.md#offline-validator).
The following examples use inert strings in memory. They exercise the decoded forms.
A transport must separately check raw bytes, duplicate fields, response headers, TLS
and the exact verification origin.

```powershell
$ErrorActionPreference = 'Stop'
$base = 'docs/spec/depot/0.1.0-draft.2'
$api = Get-Content -Raw (Join-Path $base 'openapi.json') | ConvertFrom-Json -AsHashtable
function Test-DepotPath($path, $request, $reply) {
    $post = $api.paths["/v0/oauth/$path"].post
    if (!$post -or !$post.ContainsKey('security') -or $post.security -isnot [array] -or
        $post.security.Count -ne 0) { throw "Expected public client operation $path" }
    $form = $post.requestBody.content['application/x-www-form-urlencoded']
    $prefix = './authorisation.json#/$defs/'
    if (!$post.requestBody.required -or $form.schema.'$ref' -cne "$prefix$request") {
        throw "Unexpected request for $path"
    }
    $ok = $post.responses['200']
    if ($reply) {
        if ($ok.content['application/json'].schema.'$ref' -cne "$prefix$reply") {
            throw "Unexpected reply for $path"
        }
    } elseif (!$ok -or $ok.ContainsKey('content')) { throw 'Unexpected revocation reply' }
    if ($post.responses['400'].'$ref' -cne '#/components/responses/authorisationFailure') {
        throw "Unexpected error response for $path"
    }
}
Test-DepotPath device deviceRequest challenge
Test-DepotPath token tokenRequest issued
Test-DepotPath revoke revoke $null
if ($api.security.Count -ne 1 -or !$api.security[0].ContainsKey('installation')) {
    throw 'Missing inventory security'
}
$public = '/v0/oauth/device', '/v0/oauth/token', '/v0/oauth/revoke'
foreach ($path in $api.paths.Keys) {
    if ($path -cin $public) {
        if ($api.paths[$path].Count -ne 1) { throw "Unexpected operation at $path" }
        continue
    }
    foreach ($method in 'get', 'post', 'patch', 'head', 'delete', 'put') {
        $op = $api.paths[$path][$method]
        if ($op -and $op.ContainsKey('security')) { throw "Inventory security override at $path" }
    }
}

$failure = $api.components.responses.authorisationFailure
if ($failure.content['application/json'].schema.'$ref' -cne './authorisation.json#/$defs/failure') {
    throw 'Missing authorisation failure shape'
}
$expected = @{ 'Cache-Control' = @('noStore', 'no-store'); Pragma = @('noCache', 'no-cache') }
foreach ($response in @($failure) + @($public | ForEach-Object { $api.paths[$_].post.responses['200'] })) {
    foreach ($name in $expected.Keys) {
        $id, $value = $expected[$name]
        $header = $api.components.headers[$id]
        if ($response.headers[$name].'$ref' -cne "#/components/headers/$id" -or
            !$header.required -or $header.schema.const -cne $value) {
            throw "Missing or incorrect $name"
        }
    }
}

$profile = Get-Content -Raw (Join-Path $base 'authorisation.json') | ConvertFrom-Json -AsHashtable
$exchange = Get-Content -Raw (Join-Path $base 'exchange.json') | ConvertFrom-Json -AsHashtable
if (($profile.'$defs'.inventory | ConvertTo-Json -Compress) -cne
    ($exchange.'$defs'.id | ConvertTo-Json -Compress)) { throw 'Inventory ID mismatch' }
function Assert-DepotForm($shape, $sample, $expected) {
    $check = @{ '$ref' = ('#/$defs/' + $shape); '$defs' = $profile.'$defs' }
    $schema = $check | ConvertTo-Json -Depth 20 -Compress
    $inputJson = $sample | ConvertTo-Json -Depth 10 -Compress
    $valid = Test-Json -Json $inputJson -Schema $schema -ErrorAction SilentlyContinue
    if ($valid -ne $expected) { throw "Unexpected validation result for $shape" }
}

$marker = 'synthetic'
foreach ($client in 'spurwerk-desktop', 'spurwerk-headless') {
    $start = @{ client_id = $client; inventory = 'example' }
    $poll = @{ client_id = $client; device_code = $marker
               grant_type = 'urn:ietf:params:oauth:grant-type:device_code' }
    $renew = @{ client_id = $client; grant_type = 'refresh_token'; refresh_token = $marker }
    Assert-DepotForm deviceRequest $start $true
    Assert-DepotForm tokenRequest $poll $true
    Assert-DepotForm tokenRequest $renew $true
    Assert-DepotForm revoke @{ client_id = $client; token = $marker } $true
    Assert-DepotForm deviceRequest ($start + @{ installation = 'local' }) $false
    Assert-DepotForm tokenRequest ($poll + @{ refresh_token = $marker }) $false
    Assert-DepotForm tokenRequest ($renew + @{ scope = 'extended' }) $false
    $poll.Remove('device_code')
    Assert-DepotForm tokenRequest ($poll + @{ user_code = 'DISPLAY' }) $false
}
Assert-DepotForm deviceRequest @{ client_id = 'other'; inventory = 'example' } $false
$challenge = @{ device_code = $marker; user_code = 'DISPLAY'; expires_in = 600
                verification_uri = 'https://depot.invalid/v0/oauth/verify' }
Assert-DepotForm challenge $challenge $true
$insecure = $challenge.Clone()
$insecure.verification_uri = 'http://depot.invalid/v0/oauth/verify'
Assert-DepotForm challenge $insecure $false
Assert-DepotForm revoke @{ client_id = 'spurwerk-desktop'; access_token = $marker } $false
Assert-DepotForm challenge ($challenge + @{ interval = 0 }) $false
$challenge.expires_in++
Assert-DepotForm challenge $challenge $false
$issued = @{ access_token = $marker; refresh_token = 'renewal'; expires_in = 300; token_type = 'Bearer' }
Assert-DepotForm issued $issued $true
$issued.expires_in++
Assert-DepotForm issued $issued $false
Assert-DepotForm failure @{ error = 'slow_down' } $true
Assert-DepotForm failure @{ error = 'access_denied'; detail = 'private' } $false
'Passed device authorisation forms and route checks.'
```

On 21 December 2026 eleven positive and fifteen negative forms passed.
The three public routes, inherited inventory security and required response
cache headers matched the profile.
