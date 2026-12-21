# New pairing attempts at capacity

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Device profile](authorisation.md#refusing-new-attempts) · [Pending attempts](authorisation-checks.md#pending-attempts-across-both-clients)

## Response checks

Run with PowerShell 7.7.1 at the repository root. Check the
[OpenAPI description](openapi.json) before exercising synthetic elapsed
seconds. Neither test sends a request. The two overload responses apply
only to starting a challenge. Check each whole second up to the ten-minute
challenge lifetime. This covers the I0 profile without imposing a maximum
on the general response schema.

```powershell
$ErrorActionPreference = 'Stop'
$base = 'docs/spec/depot/0.1.0-draft.2'
$api = Get-Content -Raw (Join-Path $base 'openapi.json') | ConvertFrom-Json -AsHashtable
$headers = @{
    'Retry-After' = 'admissionDelay'
    'Cache-Control' = 'noStore'
    Pragma = 'noCache'
}
$directives = @{ noStore = 'no-store'; noCache = 'no-cache' }
foreach ($id in $directives.Keys) {
    $header = $api.components.headers[$id]
    $value = $header.schema.const
    if ($header.required -isnot [bool] -or !$header.required -or
        $value -isnot [string] -or !$value.Equals($directives[$id], [StringComparison]::Ordinal)) {
        throw "Missing or incorrect $id directive"
    }
}
foreach ($path in 'device', 'token', 'revoke') {
    $replies = $api.paths["/v0/oauth/$path"].post.responses
    foreach ($status in '429', '503') {
        if ($path -cne 'device') {
            if ($replies.ContainsKey($status)) { throw "Admission rule on $path" }
            continue
        }
        $reply = $replies[$status]
        if (!$reply -or $reply.ContainsKey('content') -or !$reply.headers) {
            throw "Expected an empty $status response with headers"
        }
        foreach ($name in $headers.Keys) {
            $target = '#/components/headers/' + $headers[$name]
            $reference = $reply.headers[$name].'$ref'
            if ($reference -isnot [string] -or
                !$reference.Equals($target, [StringComparison]::Ordinal)) {
                throw "$status needs $name"
            }
        }
    }
}
$delay = $api.components.headers.admissionDelay
if ($delay.required -isnot [bool] -or !$delay.required -or
    $delay.schema.type -cne 'integer' -or $delay.schema.minimum -ne 1) {
    throw 'Expected a required delay of at least one whole second'
}
$schema = $delay.schema | ConvertTo-Json -Compress
foreach ($seconds in 1..600) {
    if (!(Test-Json -Json ([string]$seconds) -Schema $schema -ErrorAction SilentlyContinue)) {
        throw "Unexpected delay rejection at $seconds seconds"
    }
}
foreach ($value in '0','-1','1.5','"60"','null') {
    if (Test-Json -Json $value -Schema $schema -ErrorAction SilentlyContinue) {
        throw "Unexpected delay $value"
    }
}
'Admission responses passed'
```

## Starting again

Use 20 starts per rolling minute and 100 outstanding attempts as the I0
inputs. The minute check precedes the slot check. Once the client receives
a refusal it has no challenge to poll. Waiting alone cannot start a request.
Supply a new user action at or after the delay to try again.

```powershell
function Get-DepotStartDecision([int]$recent, [int]$open) {
    if ($recent -ge 20) { return 429 }
    if ($open -ge 100) { return 503 }
    return 200
}
function Get-DepotNextAction([int]$delay, [int]$elapsed, [string]$action) {
    if ($delay -le 0) { return 'stop' }
    if ($elapsed -lt $delay) { return 'wait' }
    if ($action -ceq 'start') { return 'request' }
    return 'idle'
}
$profile = Get-Content -Raw (Join-Path $base 'authorisation.json') | ConvertFrom-Json -AsHashtable
foreach ($client in $profile.'$defs'.client.enum) {
    foreach ($case in @((19,99,200), (20,99,429), (20,100,429), (19,100,503))) {
        $recent, $open, $expected = $case
        $status = Get-DepotStartDecision $recent $open
        if ($status -ne $expected) { throw "Unexpected decision for $client" }
        if ($status -eq 200) { continue }
        foreach ($wait in 1, 60, 600) {
            foreach ($action in 'timer', 'poll', 'start') {
                $before = Get-DepotNextAction $wait ($wait - 1) $action
                $due = Get-DepotNextAction $wait $wait $action
                $later = Get-DepotNextAction $wait ($wait + 1) $action
                $want = if ($action -ceq 'start') { 'request' } else { 'idle' }
                if ($before -cne 'wait' -or $due -cne $want -or $later -cne $want) {
                    throw "Unexpected retry for $client after $status"
                }
            }
        }
    }
    if ((Get-DepotNextAction 0 1 start) -cne 'stop') { throw 'Missing delay' }
    "$client admission passed"
}
```

On 21 December 2026 both clients passed the synthetic traces.
The response check accepted all 600 delays and rejected 19 faulty
descriptions in isolated copies of the OpenAPI document. Eight had passed
the three-delay sample. Three restricted the valid delays to the sampled
values or excluded 59 or 599 seconds. The other five made a directive
optional, changed its value or shape, or supplied an array or an altered
reference for the delay. The remaining cases omitted a status or header,
allowed a challenge body, weakened the delay constraints or applied
admission to token exchange or revocation.

The [Depot trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/f855993c2363ec6024a12ede2ae3df3fc9465eaa1f5841e47d82a412ad07dc60/docs/i0-trust.md#admission-under-contention)
checks actual slot accounting with a synthetic clock. Check header parsing,
timer overflow, the confirmation interface and concurrent requests separately
in both builds before enabling the connection.
