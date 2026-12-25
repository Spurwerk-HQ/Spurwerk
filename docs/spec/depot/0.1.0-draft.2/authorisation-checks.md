# Offline device authorisation checks

> **Doc type:** Living spec — synthetic review cases. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Profile](authorisation.md) · [Conformance](checks.md) · [Independent Rust trial](authorisation-trial.md)

## Forms and endpoints

Use PowerShell 7.7.1 at the repository root after the [fixture checks](checks.md#offline-validator).
The following examples use inert strings in memory. They exercise the decoded forms.
Run the [device reply checks](wire-check/README.md#device-replies) on synthetic
JSON bytes as well. They check duplicate names and the complete fixed verification
address. A transport must separately check form encoding and duplicate form fields,
response headers, TLS and the actual confirmed origin.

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

$schemaText = Get-Content -Raw (Join-Path $base 'authorisation.json')
$profile = $schemaText | ConvertFrom-Json -AsHashtable
if (($profile.'$defs'.client.enum | Sort-Object) -join ',' -cne 'spurwerk-desktop,spurwerk-headless') {
    throw 'Unexpected client list'
}
$exchange = Get-Content -Raw (Join-Path $base 'exchange.json') | ConvertFrom-Json -AsHashtable
if (($profile.'$defs'.inventory | ConvertTo-Json -Compress) -cne
    ($exchange.'$defs'.id | ConvertTo-Json -Compress)) { throw 'Inventory ID mismatch' }
$forms = @{ profile = $schemaText }
foreach ($role in 'deviceRequest','challenge','tokenRequest','poll','renew','issued','revoke','failure') {
    $check = @{ '$ref' = ('#/$defs/' + $role); '$defs' = $profile.'$defs' }
    $forms[$role] = $check | ConvertTo-Json -Depth 20 -Compress
}
$counts = @{ valid = 0; invalid = 0; checks = 0; matches = 0 }
function Assert-DepotForm($sample, $role) {
    $json = $sample | ConvertTo-Json -Depth 10 -Compress
    $expected = if ($role) {
        $counts.valid++
        'profile', $role
        if ($role -cin 'poll','renew') { 'tokenRequest' }
    } else {
        $counts.invalid++
    }
    foreach ($shape in $forms.Keys) {
        $valid = Test-Json -Json $json -Schema $forms[$shape] -ErrorAction SilentlyContinue
        if ($valid -ne ($shape -cin $expected)) { throw "Unexpected $shape result for form $role" }
        $counts.checks++
        if ($valid) { $counts.matches++ }
    }
}

function Assert-DepotMinimal($sample, $role) {
    Assert-DepotForm $sample $role
    foreach ($key in $sample.Keys) {
        $missing = $sample.Clone()
        $missing.Remove($key)
        Assert-DepotForm $missing
    }
    Assert-DepotForm ($sample + @{ unexpected = 'extra' })
}

$marker = 'synthetic'
foreach ($client in 'spurwerk-desktop', 'spurwerk-headless') {
    $start = @{ client_id = $client; inventory = 'example' }
    $poll = @{ client_id = $client; device_code = $marker
               grant_type = 'urn:ietf:params:oauth:grant-type:device_code' }
    $renew = @{ client_id = $client; grant_type = 'refresh_token'; refresh_token = $marker }
    $revoke = @{ client_id = $client; token = $marker }
    Assert-DepotMinimal $start deviceRequest
    Assert-DepotMinimal $poll poll
    Assert-DepotMinimal $renew renew
    Assert-DepotMinimal $revoke revoke
    Assert-DepotForm ($revoke + @{ token_type_hint = 'refresh_token' }) revoke
    Assert-DepotForm ($start + @{ installation = 'local' })
    Assert-DepotForm ($poll + @{ refresh_token = $marker })
    Assert-DepotForm ($renew + @{ scope = 'extended' })
    $poll.Remove('device_code')
    Assert-DepotForm ($poll + @{ user_code = 'ABCDE-FGHJK' })
}
Assert-DepotForm @{ client_id = 'other'; inventory = 'example' }
$challenge = @{ device_code = $marker; user_code = 'ABCDE-FGHJK'; expires_in = 600
                verification_uri = 'https://depot.invalid/v0/oauth/verify' }
Assert-DepotMinimal $challenge challenge
foreach ($value in 'ABCDE-FGHJ', 'ABCDE-FGHJKL', 'ABCDEFGHIJ', 'ABCD-EFGHJK',
                   'ABCDE--FGHJ', 'ABCDE-fghjk', "ABCDE-FGHJ`n", 'ABCDE-FGHJÄ') {
    $invalid = $challenge.Clone()
    $invalid.user_code = $value
    Assert-DepotForm $invalid
}
$insecure = $challenge.Clone()
$insecure.verification_uri = 'http://depot.invalid/v0/oauth/verify'
Assert-DepotForm $insecure
Assert-DepotForm @{ client_id = 'spurwerk-desktop'; access_token = $marker }
foreach ($seconds in 1, 600) { Assert-DepotForm ($challenge + @{ interval = $seconds }) challenge }
foreach ($seconds in 0, 1.5, 601) { Assert-DepotForm ($challenge + @{ interval = $seconds }) }
$challenge.expires_in++
Assert-DepotForm $challenge
$issued = @{ access_token = $marker; refresh_token = 'renewal'; expires_in = 300; token_type = 'Bearer' }
Assert-DepotMinimal $issued issued
foreach ($seconds in 1, 299) {
    $issued.expires_in = $seconds
    Assert-DepotForm $issued issued
}
foreach ($seconds in 0, -1, 1.5, 301) {
    $issued.expires_in = $seconds
    Assert-DepotForm $issued
}
Assert-DepotMinimal @{ error = 'slow_down' } failure
foreach ($name in 'invalid_request','invalid_client','unauthorized_client','invalid_grant',
                   'unsupported_grant_type','invalid_scope','authorization_pending','access_denied','expired_token') {
    Assert-DepotForm @{ error = $name } failure
}
Assert-DepotForm @{ error = 'access_denied'; detail = 'private' }
Assert-DepotForm @{ error = 'unknown' }
if ($counts.valid -ne 26 -or $counts.invalid -ne 69 -or
    $counts.checks -ne 855 -or $counts.matches -ne 56) { throw 'Incomplete device cases' }
'Checked 95 device samples and 855 schema combinations with 56 matches.'
```

Corrected 2026-12-22. The individual definitions passed even when a
temporary copy of the complete schema pointed the issued response to
the failure definition. A valid issued response then failed the complete
schema. Test every decoded sample against the complete schema, all six
top-level roles and the two forms within `tokenRequest`. Each valid poll
or renewal must match three checks. Every other valid sample must match
two. An invalid sample must match none.

The [joint run](comparison-suite.md#device-controls) requires 26 valid and
69 invalid samples. Include all ten error names, both optional fields,
each omitted mandatory property and an additional property for every
minimal form. Check the original spelling of seconds separately in the
[raw reply tests](wire-check/README.md#device-replies).

On 21 December 2026 thirteen positive and 26 negative forms passed,
including eight rejected display codes.
The three public routes, inherited inventory security and required response
cache headers matched the profile.

## Polling and cancellation

Run after the forms above in the same shell. Seconds start at issuance. Each
simulated reply arrives at the poll time. A local cancellation can occur at
any time. The decision to wait means no request was sent. These synthetic
clocks do not require sleeps, operating-system credentials or a service.
Also run the [delayed response cases](wire-check/README.md#delayed-poll-replies)
for both builds. They separate sending a poll from consuming its response
and check a user restart after cancellation.

```powershell
$codeSeconds = $profile.'$defs'.challenge.properties.expires_in.const
function New-DepotAttempt($client, $interval = 5) {
    return @{ client = $client; wait = $interval; due = $interval; state = 'waiting' }
}
function Invoke-DepotPoll($attempt, $client, $time, $event) {
    if ($attempt.client -cne $client) { return 'mismatch' }
    if ($attempt.state -cne 'waiting') { return 'closed' }
    if ($event -ceq 'cancel') { $attempt.state = 'cancelled'; return $attempt.state }
    if ($time -ge $codeSeconds) { $attempt.state = 'expired'; return $attempt.state }
    if ($time -lt $attempt.due) { return 'wait' }
    switch -CaseSensitive ($event) {
        'authorization_pending' { $attempt.due = $time + $attempt.wait }
        'slow_down' { $attempt.wait += 5; $attempt.due = $time + $attempt.wait }
        'timeout' { $attempt.wait *= 2; $attempt.due = $time + $attempt.wait }
        'approved' { $attempt.state = 'read-only' }
        default { $attempt.state = 'stopped' }
    }
    return $attempt.state
}
function Assert-DepotStep($actual, $expected) {
    if ($actual -cne $expected) { throw "Expected $expected, received $actual" }
}
foreach ($client in $profile.'$defs'.client.enum) {
    $attempt = New-DepotAttempt $client
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 4 approved) wait
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 5 authorization_pending) waiting
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 10 slow_down) waiting
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 19 approved) wait
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 20 slow_down) waiting
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 35 timeout) waiting
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 64 approved) wait
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 65 authorization_pending) waiting
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 94 approved) wait
    Assert-DepotStep (Invoke-DepotPoll $attempt other 95 approved) mismatch
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 95 approved) read-only
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 96 approved) closed

    $attempt = New-DepotAttempt $client 7
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 6 approved) wait
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 7 approved) read-only
    $attempt = New-DepotAttempt $client
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 1 cancel) cancelled
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 5 approved) closed
    foreach ($errorName in 'expired_token', 'access_denied', 'invalid_grant', 'unexpected') {
        $attempt = New-DepotAttempt $client
        Assert-DepotStep (Invoke-DepotPoll $attempt $client 5 $errorName) stopped
        Assert-DepotStep (Invoke-DepotPoll $attempt $client 10 approved) closed
    }
    $attempt = New-DepotAttempt $client
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 599 approved) read-only
    $attempt = New-DepotAttempt $client
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 600 approved) expired
    Assert-DepotStep (Invoke-DepotPoll $attempt $client 601 approved) closed
    "$client polling passed"
}
```

## Pending attempts across both clients

Run after the polling checks. On 21 December 2026 the owner approved the
[isolated admission profile](authorisation.md#code-entry-and-polling-limits).
Use synthetic elapsed seconds. Each wave starts ten attempts per client
one minute after the preceding wave. No attempt is approved. Just before
each scheduled poll the client must wait. At expiry it sends no further
request. The Depot trial separately forces a poll at expiry to check refusal.

```powershell
$attempts = foreach ($wave in 0..4) {
    foreach ($client in $profile.'$defs'.client.enum) {
        foreach ($user in 1..10) {
            @{ issued = $wave * 60; state = (New-DepotAttempt $client) }
        }
    }
}
Assert-DepotStep $attempts.Count 100
$pending = 0
$expired = 0
$peak = 0
for ($second = 0; $second -le 840; $second += 5) {
    $active = 0
    foreach ($entry in $attempts) {
        $age = $second - $entry.issued
        if ($age -lt 0 -or $age -gt 600) { continue }
        $attempt = $entry.state
        $name = $attempt.client
        if ($age -lt 600) { $active++ }
        if ($age -eq 0) { continue }
        Assert-DepotStep (Invoke-DepotPoll $attempt $name ($age - 1) approved) wait
        if ($age -eq 600) {
            Assert-DepotStep (Invoke-DepotPoll $attempt $name $age approved) expired
            $expired++
        } else {
            Assert-DepotStep (Invoke-DepotPoll $attempt $name $age authorization_pending) waiting
            $pending++
        }
    }
    $peak = [Math]::Max($peak, $active)
}
Assert-DepotStep $peak 100
Assert-DepotStep $pending 11900
Assert-DepotStep $expired 100
"Peak $peak, pending $pending, expired $expired."
```

Compare the counts against the [Depot cases](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/4bf1373a9aa3bcc09271ae057c8eda20996e398392b385d72dc907970fa1ef3a/docs/i0-trust.md#instance-admission-trial).
This comparison exercises deterministic client timing. It measures no server
throughput, fairness or network delays.

## Expiry, renewal and revocation

Use numbered generations in place of credentials. Each object below represents
a distinct pairing. The caller has already matched its grant, owner, installation,
instance and inventory. Repeat those checks in the real service before looking up
a generation. Check concurrent use in a transaction there. The exercise models
the resulting serial order. An unknown generation must not invalidate an
unrelated pairing.

At 2,591,999 seconds the pairing has one second left. A successful manual or
automatic inventory read extends it. A second read at 2,592,000 seconds starts
another full period. A separate trace uses one second at issue and
17 seconds at renewal. An expired access credential, failed read and renewal alone
cannot extend it. The event names are fixture labels and never cross the wire.

```powershell
$access = $profile.'$defs'.issued.properties.expires_in
if ($access.minimum -ne 1 -or $access.maximum -ne 300) { throw 'Access lifetime bounds' }
$idleSeconds = [TimeSpan]::FromDays(30).TotalSeconds
function New-DepotGrant($client, $seconds = $access.maximum) {
    return @{ client = $client; current = 1; until = $seconds; lastUse = 0; active = $true }
}
function Invoke-DepotGrantStep($grant, $client, $time, $event, $generation, $seconds = $access.maximum) {
    if ($grant.client -cne $client -or $generation -lt 1 -or $generation -gt $grant.current) {
        return 'unavailable'
    }
    if (!$grant.active) { return 'revoked' }
    if ($time - $grant.lastUse -ge $idleSeconds) {
        $grant.active = $false
        return 'idle'
    }
    if ($event -ceq 'revoke' -or ($event -ceq 'renew' -and $generation -lt $grant.current)) {
        $grant.active = $false
        return 'revoked'
    }
    if ($event -ceq 'renew') {
        $grant.current++
        $grant.until = $time + $seconds
        return 'rotated'
    }
    if ($event -cnotin 'read', 'automatic' -or $generation -ne $grant.current) { return 'denied' }
    if ($time -ge $grant.until) { return 'expired' }
    $grant.lastUse = $time
    return 'visible'
}
foreach ($client in $profile.'$defs'.client.enum) {
    $brief = New-DepotGrant $client $access.minimum
    Assert-DepotStep (Invoke-DepotGrantStep $brief $client 0 read 1) visible
    Assert-DepotStep (Invoke-DepotGrantStep $brief $client 1 automatic 1) expired
    Assert-DepotStep (Invoke-DepotGrantStep $brief $client 1 renew 1 17) rotated
    Assert-DepotStep (Invoke-DepotGrantStep $brief $client 17 automatic 2) visible
    Assert-DepotStep (Invoke-DepotGrantStep $brief $client 18 read 2) expired
    $one = New-DepotGrant $client
    $two = New-DepotGrant $client
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 0 edit 1) denied
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 299 read 1) visible
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 300 read 1) expired
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 300 renew 1) rotated
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 300 read 2) visible
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 301 renew 2) rotated
    Assert-DepotStep (Invoke-DepotGrantStep $one other 301 renew 1) unavailable
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 301 renew 4) unavailable
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 301 read 3) visible
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 301 renew 1) revoked
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 301 read 3) revoked
    Assert-DepotStep (Invoke-DepotGrantStep $one $client 301 renew 3) revoked

    Assert-DepotStep (Invoke-DepotGrantStep $two $client 301 renew 1) rotated
    Assert-DepotStep (Invoke-DepotGrantStep $two $client 301 read 2) visible
    Assert-DepotStep (Invoke-DepotGrantStep $two $client 301 revoke 2) revoked
    Assert-DepotStep (Invoke-DepotGrantStep $two $client 301 read 2) revoked
    $idle = New-DepotGrant $client
    Assert-DepotStep (Invoke-DepotGrantStep $idle $client 2591999 renew 1) rotated
    Assert-DepotStep (Invoke-DepotGrantStep $idle $client 2592000 read 2) idle
    Assert-DepotStep (Invoke-DepotGrantStep $idle $client 2592001 renew 2) revoked
    foreach ($read in 'read', 'automatic') {
        $used = New-DepotGrant $client
        Assert-DepotStep (Invoke-DepotGrantStep $used $client 2591999 renew 1) rotated
        Assert-DepotStep (Invoke-DepotGrantStep $used $client 2591999 $read 2) visible
        Assert-DepotStep (Invoke-DepotGrantStep $used $client 2592000 $read 2) visible
        Assert-DepotStep (Invoke-DepotGrantStep $used $client 2592299 $read 2) expired
        Assert-DepotStep (Invoke-DepotGrantStep $used $client 5183999 renew 2) rotated
        Assert-DepotStep (Invoke-DepotGrantStep $used $client 5184000 $read 3) idle
    }
    $failed = New-DepotGrant $client
    Assert-DepotStep (Invoke-DepotGrantStep $failed $client 2591999 renew 1) rotated
    Assert-DepotStep (Invoke-DepotGrantStep $failed $client 2591999 failed-read 2) denied
    Assert-DepotStep (Invoke-DepotGrantStep $failed $client 2592000 automatic 2) idle
    "$client grant checks passed"
}
```

On 21 December 2026 both clients passed the synthetic polling and grant traces.
Compare these reference outcomes with both implementations at M2 and M6.
Also test late replies after cancellation, simultaneous refreshes, lost renewal
responses, a restore and live withdrawal during change delivery with distinct
users and installations. No results for a product pair are implied.

## Sender binding decision cases

Run after the grant cases. This separate O-94 exercise starts **after** a
hypothetical verifier. Integers stand for distinct pairing keys and verified
proof IDs in one acceptance window. Zero denotes a missing proof. Two workers
share one serial history. The four-slot budget belongs to the fixture only.
Nothing here defines a wire field, handles a key or authorises D7 changes.

```powershell
function Invoke-DepotBoundStep($worker, $binding, $client, $key, $proof, $event, $generation) {
    $revoke = $event -ceq 'revoke'
    if ($proof -le 0) {
        if ($revoke) { return 'invalid-400' }
        return 'unbound'
    }
    if (!$revoke -and ($client -cne $binding.grant.client -or $key -ne $binding.key)) {
        return 'unbound'
    }
    $entry = "$key/$proof"
    $history = $worker.history
    if ($history.ContainsKey($entry)) {
        if ($revoke) { return 'invalid-400' }
        return 'repeated'
    }
    if ($history.Count -ge $worker.capacity) { return 'full' }
    $history.Add($entry, $true)
    if ($revoke) {
        if ($binding -and $key -eq $binding.key) {
            $null = Invoke-DepotGrantStep $binding.grant $client 1 revoke $generation
        }
        return 'empty-200'
    }
    return Invoke-DepotGrantStep $binding.grant $client 1 $event $generation
}

foreach ($client in $profile.'$defs'.client.enum) {
    $shared = @{}
    $left = @{ history = $shared; capacity = 4 }
    $right = $left.Clone()
    $a = @{ key = 11; grant = New-DepotGrant $client }
    $b = @{ key = 12; grant = New-DepotGrant $client }
    Assert-DepotStep (Invoke-DepotBoundStep $left $a $client 11 0 read 1) unbound
    Assert-DepotStep (Invoke-DepotBoundStep $left $a $client 12 1 revoke 1) empty-200
    Assert-DepotStep (Invoke-DepotBoundStep $left $a $client 11 1 renew 1) rotated
    Assert-DepotStep (Invoke-DepotBoundStep $right $a $client 11 1 renew 1) repeated
    Assert-DepotStep (Invoke-DepotBoundStep $right $a $client 11 2 read 2) visible
    Assert-DepotStep (Invoke-DepotBoundStep $left $a $client 11 3 renew 1) revoked
    Assert-DepotStep (Invoke-DepotBoundStep $right $b $client 12 1 read 1) repeated
    Assert-DepotStep (Invoke-DepotBoundStep $left $b $client 12 2 renew 1) full
    Assert-DepotStep $b.grant.current 1
    $probe = @{ history = @{}; capacity = 3 }
    $selected = @{ key = 11; grant = New-DepotGrant $client }
    Assert-DepotStep (Invoke-DepotBoundStep $probe $selected $client 11 0 revoke 1) invalid-400
    Assert-DepotStep (Invoke-DepotBoundStep $probe $null $client 11 1 revoke 1) empty-200
    Assert-DepotStep (Invoke-DepotBoundStep $probe $selected $client 11 1 revoke 1) invalid-400
    if (!$selected.grant.active) { throw 'Unexpected withdrawal' }
    foreach ($number in 2, 3) {
        Assert-DepotStep (Invoke-DepotBoundStep $probe $selected $client 11 $number revoke 1) empty-200
        if ($selected.grant.active) { throw 'Missing withdrawal' }
        Assert-DepotStep (Invoke-DepotBoundStep $probe $null $client 11 $number revoke 1) invalid-400
    }
    "$client sender binding decision cases passed"
}
```

A repeated proof is rejected before renewal. A fresh proof with a spent
renewal credential revokes that pairing. Exhaustion leaves the other pairing
unchanged. Test atomic reservation, restart, proof verification, device polling,
clock policy and actual protected signing separately before adoption.
