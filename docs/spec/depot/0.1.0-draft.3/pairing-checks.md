# Bound pairing and renewal for 0.1.0-draft.3

> **Doc type:** Living spec — offline pre-release draft. Last reviewed: 2026-12-25.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Schema checks](checks.md)

Use PowerShell 7.7.1 at the Spurwerk root and run the two blocks in
order. Use only the synthetic fixtures. The [service comparison](#joint-service-comparison)
also requires a reviewed Depot checkout. No credentials, real requests
or signing keys enter these tests.

## Renewal decisions

The synthetic model starts after verification. Ages and skew are
whole seconds. The challenge cases assume an otherwise valid proof
and an explicit nonce challenge. Capacity exhaustion prevents any
credential lookup. Reuse of a spent credential with fresh evidence
and replay of the same proof have different outcomes.

```powershell
$ErrorActionPreference = 'Stop'
$base = 'docs/spec/depot/0.1.0-draft.3'
$authorisation = Get-Content "$base/authorisation.json" -Raw | ConvertFrom-Json -AsHashtable
if ($authorisation.'$id' -cne 'https://spurwerk.org/schemas/depot/0.1.0-draft.3/authorisation.json') {
    throw 'Unexpected device profile'
}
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
    if ($client -cnotin $authorisation.'$defs'.client.enum) { throw 'Public client' }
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

## Bound device attempts

Use a fresh approved attempt for each public client. Reserve proof 1 at
start. At the first permitted poll, try the same proof again (**D**),
then proof 2 from the other build and from another signer (**U** each).
Try a proof with the same identifier at its exclusive deadline (**E**). None of these
requests may consume the approval or slow the next poll. Fresh proof 2
from the original sender must collect the grant (**I**). The proof
numbers are synthetic. No rejected proof 2 reached reservation.

Next, revoke the issue first with a foreign key and then with the
original key. Use fresh proofs for both. In each case require the same
empty success. Only a separate authorised read distinguishes access
retained (**V**) from access withdrawn (**X**). Compare the internal
outcomes locally. Never expose them in the revocation response.

For the [joint procedure](comparison-suite.md) also compare the
[ordered poll and grant decisions](device-states.md). The two blocks
here alone cover the 42 decisions below.

## Joint service comparison

For SYNC-01, compare the service observations for both trials above.
The final two renewal cases exercise a missing nonce and an earlier service epoch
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
`CARGO_TARGET_DIR` outside both trees and the approved Rust 1.101.0 trial
toolchain. Run in the same session as the first block.

```powershell
function Assert-DepotTrace([string]$Name, [string[]]$Lines, [string]$Expected) {
    $observed = @($Lines | Where-Object { $_.StartsWith("$Name-", [StringComparison]::Ordinal) })
    if ($observed.Count -ne 1 -or
        ![string]::Equals($observed[0], "$Name-v3 $Expected", [StringComparison]::Ordinal)) {
        throw "Unexpected $Name observations"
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
function Compare-DepotCase($Name, $Target, $Test, $Expected) {
    Assert-DepotRevision
    $output = @(cargo +1.101.0 test --locked --offline -p spwk-depot-inventory-policy `
        --test $Target $Test -- --exact --nocapture)
    if ($LASTEXITCODE -or @($output -cmatch '^test result: ok\. 1 passed; 0 failed;').Count -ne 1) {
        throw "Depot $Name test"
    }
    Assert-DepotRevision
    Assert-DepotTrace $Name $output $Expected
}
$expectedPairing = ''
foreach ($client in 'spurwerk-desktop','spurwerk-headless') {
    $other = if ($client -ceq 'spurwerk-desktop') { 'spurwerk-headless' } else { 'spurwerk-desktop' }
    $held = [Collections.Generic.HashSet[int]]::new()
    if (!$held.Add(1)) { throw 'Device request' }
    $issued = $false
    foreach ($poll in @(
        @{client=$client; key=1; id=1; age=5}
        @{client=$other;  key=1; id=2; age=0}
        @{client=$client; key=2; id=2; age=0}
        @{client=$client; key=1; id=2; age=60}
        @{client=$client; key=1; id=2; age=0}
    )) {
        if ($issued) { throw 'Approval consumed early' }
        if ($poll.age -ge 60) { $expectedPairing += 'E' }
        elseif ($poll.client -cne $client -or $poll.key -ne 1) { $expectedPairing += 'U' }
        elseif (!$held.Add($poll.id)) { $expectedPairing += 'D' }
        else { $issued = $true; $expectedPairing += 'I' }
    }
    foreach ($signer in 2,1) {
        if ($signer -eq 1) { $issued = $false }
        $expectedPairing += if ($issued) { 'V' } else { 'X' }
    }
}
if ($expectedPairing -cne ('DUUEIVX' * 2)) { throw 'Pairing projection' }
Push-Location -LiteralPath $depot
try {
    Compare-DepotCase pairing bound_pairing only_the_initial_sender_can_collect_and_revoke $expectedPairing
    Compare-DepotCase renewal sender 'renewal::renewal_decisions' $expectedService
} finally {
    Pop-Location
}
'Compared 14 pairing and 28 renewal decisions with Depot.'
```

Change each of the 42 positions separately. Delete or duplicate the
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

On 23 December 2026 on Windows x86-64, a fresh run against the
[bound attempts at fd90e4d](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/fd90e4dd649b476ff13cdc766abe6e5121de8185b5d3040e207c479c541c8eb3/crates/inventory-policy/tests/bound_pairing.rs)
matched all fourteen pairing and 28 renewal decisions. Altering any of
the 42 positions failed. Missing, duplicate, wrong-version and extended
results also failed for each sequence. This comparison checks the serial
model. Verify signatures, polling over HTTPS and multi-worker transactions
separately.
