# Polling and grant isolation in draft.3

> **Doc type:** Living spec — isolated checks for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Joint comparison](comparison-suite.md) · [Device profile](authorisation.json) · [Renewal decisions](pairing-checks.md)

## Polling timeline

Use the [preparation procedure](comparison-setup.md). It selects the
[polling, grant and sender checks](../0.1.0-draft.2/authorisation-checks.md#polling-and-cancellation)
under the **draft.3** profile. Keep the older form and bearer examples
out of the run. The clocks and device identities are synthetic.

Start ten desktop and ten headless attempts every minute for five
waves. Calculate each attempt independently and group events by
absolute time. Within a tick order waves by issue time, then the ten
users, with desktop before headless. Check that the client waits
one second before each scheduled poll. A timely pending result is
**d** or **h**. At expiry the client stops. A forced poll in Depot
must then be refused (**D** or **H**). Compare the ordered decisions
with the [Depot case](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/3797f46f2db5492bde9f02fd68cdf2c34cd759e78039041ee49ca7a2c4fb227f/docs/i0-trust.md#ordered-polling-decisions) over 168 ticks, including all
11,900 pending results and 100 deadlines. No actual request is sent.
Corrected 2026-12-23. This timeline and the five-second checks
inherited from draft.2 exercise the server boundary. They exclude
the shared unpaired budget and the new client minimum. The [bound runs](polling-capacity.md) check both limits together.

```powershell
function Get-PollSchedule {
    $clients = [ordered]@{ 'spurwerk-desktop'='d'; 'spurwerk-headless'='h' }
    $interval = 5
    $lifetime = 600
    $perClient = 10
    $ticks = [Collections.Generic.SortedDictionary[int,Text.StringBuilder]]::new()
    foreach ($issued in 0,60,120,180,240) {
        foreach ($user in 1..$perClient) {
            foreach ($name in $clients.Keys) {
                $attempt = New-DepotAttempt $name
                for ($age = $interval; $age -le $lifetime; $age += $interval) {
                    Assert-DepotStep (Invoke-DepotPoll $attempt $name ($age - 1) approved) wait
                    $state = Invoke-DepotPoll $attempt $name $age authorization_pending
                    $symbol = $clients[$name]
                    if ($age -eq $lifetime) {
                        Assert-DepotStep $state expired
                        $symbol = $symbol.ToUpperInvariant()
                    } else {
                        Assert-DepotStep $state waiting
                    }
                    $tick = $issued + $age
                    if (!$ticks.ContainsKey($tick)) { $ticks.Add($tick, [Text.StringBuilder]::new()) }
                    $null = $ticks[$tick].Append($symbol)
                }
            }
        }
    }
    $trace = $ticks.Values -join ''
    if ($ticks.Count -ne 168 -or $trace.Length -ne 12000 -or
        ($trace -creplace '[dh]', '') -cne ('DH' * 50)) { throw 'Polling coverage' }
    $trace
}

$expectedPolls = Get-PollSchedule
Push-Location -LiteralPath $depot
try {
    Compare-DepotCase polls pairing_pool 'polls::ordered_decisions' $expectedPolls
} finally {
    Pop-Location
}
'Matched 12000 ordered polling decisions.'
```

## Inactivity after bound collection

Compare the existing [client activity model](../0.1.0-draft.2/authorisation-checks.md)
with the [Depot trial](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/921aeac8ae96a69234057d3c7777cf5e14e9b0d78cb5f3d894c8dae8d68141b0/docs/i0-trust.md#inactivity-after-bound-collection).
The client model starts at collection. Depot starts ten minutes into the service
timeline, then approves and collects five seconds later.

Two seconds before 30 days of inactivity, rotate twice. One second
later test a manual read, a scheduled empty read, a storage failure,
suspended access, the superseded issue, a repeated proof and renewal
alone. Only successful reads record activity. The client model applies
no successful event in the failure, suspension, replay and renewal-only
cases. Depot additionally checks the reason and the storage boundary.

Use independent grants to probe renewal one second before, at and one
second after both the original and the extended deadline. **I** denotes
a replacement and **R** retirement. Compare 42 decisions per client in
order. The service also tries to read through the resulting grant.

```powershell
function Get-InactivityTrace {
    $observations = foreach ($client in 'spurwerk-desktop','spurwerk-headless') {
        $readAt = $idleSeconds - 1
        $rotateAt = $readAt - 1
        foreach ($action in 'read','automatic','failed','suspended','superseded','replay','none') {
            foreach ($end in $idleSeconds,($readAt + $idleSeconds)) {
                foreach ($offset in -1,0,1) {
                    $grant = New-DepotGrant $client
                    foreach ($issue in 1,2) {
                        Assert-DepotStep (Invoke-DepotGrantStep $grant $client $rotateAt renew $issue) rotated
                    }
                    switch -CaseSensitive ($action) {
                        { $_ -cin 'read','automatic' } {
                            Assert-DepotStep (Invoke-DepotGrantStep $grant $client $readAt $action 3) visible
                        }
                        superseded {
                            Assert-DepotStep (Invoke-DepotGrantStep $grant $client $readAt read 2) denied
                        }
                        { $_ -cin 'failed','suspended','replay','none' } {
                            Assert-DepotStep $grant.lastUse 0
                        }
                        default { throw 'Unknown activity' }
                    }
                    $probe = Invoke-DepotGrantStep $grant $client ($end + $offset) renew 3
                    switch -CaseSensitive ($probe) {
                        rotated { 'I' }
                        idle { 'R' }
                        default { throw 'Unexpected expiry result' }
                    }
                }
            }
        }
    }
    $trace = $observations -join ''
    if ($trace -cne (('IIIIRR' * 2 + 'IRRRRR' * 5) * 2)) { throw 'Inactivity coverage' }
    $trace
}

$expectedActivity = Get-InactivityTrace
Push-Location -LiteralPath $depot
try {
    Compare-DepotCase inactivity bound_pairing 'activity::bound_inactivity' $expectedActivity
} finally {
    Pop-Location
}
'Matched 84 bound inactivity decisions.'
```

## Two grants after renewal

Run the [two-pairing sequences](../0.1.0-draft.2/comparison-checks.md#two-pairings-after-renewal)
after the poll comparison. This uses the same internal `binding-v1`
fixture for the two clients. The marker versions the test output only.
A fresh revocation proof from another signer gets the same empty
success as a matching proof. Verify the effect by checking the next
four reads for each of the 96 sequences. Neither the approval nor any
key material is shared with the comparison.

Require a separate report for every exercise. A skipped client, a
missing comparison or a duplicate result must fail the run.

```powershell
$expectedReports = @(
    foreach ($client in 'spurwerk-desktop','spurwerk-headless') {
        "$client polling passed"
        "$client grant checks passed"
        "$client sender binding decision cases passed"
    }
    'Both traces passed 480 ordered characters for sender binding.'
    'Matched 12000 ordered polling decisions.'
    'Checked 1200 advertised intervals and both omitted intervals.'
    'Matched 40040 polls with proof reservations.'
    'Matched 84 bound inactivity decisions.'
)
Assert-DepotReport grants $expectedReports @(Test-GrantStates $authorisation)
```

## Controls

In a disposable copy interchange two adjacent client decisions and
move one expiry a tick earlier while preserving the totals. Change
the version, shorten, extend, duplicate and omit the poll output.
Alter each of the 84 inactivity and 480 grant positions in turn. Remove each report
and repeat another in its place. Every change must fail. Verify the
original pair again. Keep live polling, concurrent transactions,
signature verification and platform storage outside this trial.

On 23 December 2026 on Windows x86-64, all seven altered poll
observations failed. Moving one deadline or swapping the clients
preserved the totals. At each grant position a wrong result failed
on the reference side, on Depot's side and on both together, giving
1,440 rejections. Sixteen missing or substituted reports failed.
The restored observations passed.
