# Pending device polls with proof reservations

> **Doc type:** Living spec — synthetic capacity check for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Polling timeline](device-states.md) · [Joint comparison](comparison-suite.md) · [Limits](README.md#nonces-and-reservations)

## Client minimum

On 23 December 2026 @greluc chose a six-second minimum for both
Spurwerk builds. Use the longer of six seconds and the validated
server interval before the first poll and between pending replies.
An omitted interval has the protocol default of five seconds. Apply
`slow_down` and timeout increases to the effective wait. Never move
the original ten-minute deadline. When the next poll would be too
late, expire without sending it. The comparison probes the local
decision with a synthetic success at expiry.

Check both clients with the interval omitted and with every validated
integer from 1 to 600. Use the service mode only to test the five-second
boundary. The Spurwerk mode uses the client minimum with the same
five-second offer.

## Two checks on the same timeline

The [12,000 observations](device-states.md#polling-timeline) isolate
the interval and deadline. To include [ADR-0050](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md)
rules 6–10, run the following block inside the [assembled comparison](comparison-setup.md).
The client model stops on a busy reply. A delay is no permission to
retry a poll. See [RFC 8628 §3.5](https://www.rfc-editor.org/rfc/rfc8628.html#section-3.5)
and [RFC 9449 §8](https://www.rfc-editor.org/rfc/rfc9449.html#section-8),
checked on 23 December 2026.

Assume zero latency and a valid nonce at each start. The next proof
uses the nonce from the previous reply. Remove reservations at nonce
expiry, admit the new wave, then poll each active wave. Both spacings
divide one minute. Twenty identical reservation deadlines per wave
let the reference count expiries by second. Depot reserves each proof
individually. All 100 attempts have separate keys and no approval.

In start order the letter pairs `ab`, `cd`, `ef`, `gh` and `ij`
represent desktop and headless per wave. Repeat each pair for ten
users. Use capitals on refusal. Compare every position for five then
six seconds between polls, oldest wave first then newest first in
each case. Exclude starts and polls at or after the deadline.

```powershell
function New-SpurwerkAttempt($Client, [ValidateRange(1,600)][int]$Advertised = 5) {
    New-DepotAttempt $Client ([Math]::Max(6, $Advertised))
}

function Test-SpurwerkIntervals {
    foreach ($name in 'spurwerk-desktop','spurwerk-headless') {
        $default = New-SpurwerkAttempt $name
        Assert-DepotStep (Invoke-DepotPoll $default $name 5 approved) wait
        Assert-DepotStep (Invoke-DepotPoll $default $name 6 approved) read-only
        foreach ($seconds in 1..600) {
            $attempt = New-SpurwerkAttempt $name $seconds
            $due = if ($seconds -le 6) { 6 } else { $seconds }
            Assert-DepotStep (Invoke-DepotPoll $attempt $name ($due - 1) approved) wait
            if ($due -eq 600) {
                Assert-DepotStep (Invoke-DepotPoll $attempt $name $due approved) expired
                continue
            }
            Assert-DepotStep (Invoke-DepotPoll $attempt $name $due authorization_pending) waiting
            $second = $due * 2
            if ($second -ge 600) {
                Assert-DepotStep (Invoke-DepotPoll $attempt $name 600 approved) expired
                continue
            }
            Assert-DepotStep (Invoke-DepotPoll $attempt $name ($second - 1) approved) wait
            Assert-DepotStep (Invoke-DepotPoll $attempt $name $second approved) read-only
        }
        foreach ($seconds in 5,7) {
            $attempt = New-SpurwerkAttempt $name $seconds
            $due = if ($seconds -eq 5) { 6 } else { 7 }
            Assert-DepotStep (Invoke-DepotPoll $attempt $name $due slow_down) waiting
            $wait = $due + 5
            $due += $wait
            Assert-DepotStep (Invoke-DepotPoll $attempt $name ($due - 1) approved) wait
            Assert-DepotStep (Invoke-DepotPoll $attempt $name $due timeout) waiting
            $due += 2 * $wait
            Assert-DepotStep (Invoke-DepotPoll $attempt $name ($due - 1) approved) wait
            Assert-DepotStep (Invoke-DepotPoll $attempt $name $due approved) read-only
        }
    }
}

Test-SpurwerkIntervals
'Checked 1200 advertised intervals and both omitted intervals.'

function Get-BoundPollTrace([ValidateSet('Service','Spurwerk')][string]$Mode, [int[]]$Order) {
    $spacing = if ($Mode -ceq 'Service') { 5 } else { 6 }
    $symbols = 'ab','cd','ef','gh','ij'
    $clients = 'spurwerk-desktop','spurwerk-headless'
    $attempts = @{}
    $expiry = [Collections.Generic.SortedDictionary[int,int]]::new()
    $unpaired = 0
    $trace = [Text.StringBuilder]::new()
    $size = 20
    $limit = 1000
    $window = 60
    $deadline = 600
    for ($now = 0; $now -lt 240 + $deadline; $now += $spacing) {
        if ($expiry.ContainsKey($now)) {
            $unpaired -= $expiry[$now]
            $null = $expiry.Remove($now)
        }
        if ($now -le 240 -and $now % 60 -eq 0) {
            $unpaired += $size
            if ($unpaired -gt $limit) { throw 'Start refused' }
            $expiry[$now + $window] = $size
        }
        foreach ($wave in $Order) {
            $age = $now - $wave * 60
            if ($age -lt 0 -or $age -ge $deadline) { continue }
            if ($age -eq 0) {
                $attempts[$wave] = @(
                    foreach ($client in $clients) {
                        if ($Mode -ceq 'Service') { New-DepotAttempt $client }
                        else { New-SpurwerkAttempt $client }
                    }
                )
                continue
            }
            if (!$attempts.ContainsKey($wave)) { continue }
            $end = $now - $spacing + $window
            $busy = $unpaired -eq $limit
            foreach ($attempt in $attempts[$wave]) {
                $name = $attempt.client
                Assert-DepotStep (Invoke-DepotPoll $attempt $name ($age - 1) approved) wait
                if ($busy) {
                    Assert-DepotStep (Invoke-DepotPoll $attempt $name $age busy) stopped
                    Assert-DepotStep (Invoke-DepotPoll $attempt $name ($age + $spacing) approved) closed
                } else {
                    Assert-DepotStep (Invoke-DepotPoll $attempt $name $age authorization_pending) waiting
                }
            }
            $pair = $symbols[$wave]
            if ($busy) {
                if ($now -ne 270 -or $spacing -ne 5 -or (@($expiry.Keys)[0] - $now) -ne 5) {
                    throw 'Unexpected proof delay'
                }
                $null = $trace.Append($pair.ToUpperInvariant() * 10)
                $attempts.Remove($wave)
                continue
            }
            $null = $trace.Append($pair * 10)
            $unpaired += $size
            if ($unpaired -gt $limit) { throw 'Capacity exceeded' }
            if (!$expiry.ContainsKey($end)) { $expiry[$end] = 0 }
            $expiry[$end] += $size
        }
    }
    $trace.ToString()
}

function Get-ScheduleEvidence {
    $runs = @(
        foreach ($mode in 'Service','Spurwerk') {
            Get-BoundPollTrace $mode (0..4)
            Get-BoundPollTrace $mode (4..0)
        }
    )
    if (($runs.Length -ne 4) -or (($runs | ForEach-Object { $_.Length }) -join ',') -cne '9640,10600,9900,9900') {
        throw 'Incomplete proof schedules'
    }
    $result = $runs -join ''
    if (($result -creplace '[a-j]', '') -cne (('IJ' * 10) + ('AB' * 10))) {
        throw 'Unexpected refusal order'
    }
    $result
}

$expectedCapacity = Get-ScheduleEvidence
Push-Location -LiteralPath $depot
try {
    Compare-DepotCase capacity bound_pairing 'schedule::shared_schedule' $expectedCapacity
} finally {
    Pop-Location
}
'Matched 40040 polls with proof reservations.'
```

## Interpretation and controls

At 270 seconds with five-second spacing the last wave processed
encounters the shared limit. All 20 affected clients stop. The
first reservation expires five seconds later. The order changes the
affected wave and hence the number of later pending replies. Both
six-second runs finish without a busy reply in this fixture. Depot
keeps its five-second initial interval and all reservation limits. Measure
actual contention, scheduling and latency in M2.

Reject a changed refusal, a client swap, a substituted wave, a
duplicate or missing trace, truncation, appended data and a different
version. Repeat the original run on the same reviewed revisions.
