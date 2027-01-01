# Delivery and version pairs for draft.2

> **Doc type:** Living spec — synthetic review cases. Last reviewed: 2026-12-22.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Conformance](checks.md) · [Fields](fields.md)

Run the [explicit save trial](save-trial.md) before the lost reply cases.
Only entries on the approved list qualify after a successful Collection save.

## A lost reply

Use PowerShell 7.7.1 at the repository root after the [fixture checks](checks.md#offline-validator).
The following reference exercise uses a single synthetic installation, inventory and
actor. Repeat the trace with independent data roots for desktop and headless. Reviewers
can compare transitions before either product has a transport. An actual implementation
must test the joint transaction, concurrent requests, access filtering and durable
outcomes separately.

1. In a fresh inventory, approve the [lot creation](examples/create.json) at explicit
   Collection save. Drop the reply after commit. Advance the clock by one minute.
2. Repeat the same bytes. Compare the returned record and the number of effects.
   Try changed bytes, a revoked grant and a changed generation separately.
3. Keep the saved operation after the replay window. Query its outcome under current
   rights before deciding whether a new operation is appropriate.

```powershell
$ErrorActionPreference = 'Stop'
$sample = 'docs/spec/depot/0.1.0-draft.2/examples/create.json'
$body = Get-Content -LiteralPath $sample -Raw
$lot = $body | ConvertFrom-Json -AsHashtable
if ($lot.kind -cne 'lot' -or $lot.initial.amount -cne '12' -or
    $lot.initial.unit -cne 'piece') { throw 'Expected the twelve-piece fixture' }

function Invoke-DepotAttempt($session, $request, $access, $elapsed) {
    if ($access -cne 'authorised') { return 'denied' }
    if ($request.generation -cne $session.generation) { return 'reconcile' }
    $session.lookups++
    $saved = $session.outcomes[$request.operation]
    if ($null -ne $saved) {
        foreach ($part in 'method', 'target', 'condition', 'body') {
            if (![string]::Equals($saved[$part], $request[$part], [StringComparison]::Ordinal)) {
                return 'key-reuse'
            }
        }
        if ($elapsed -ge [timespan]::FromHours(24)) { return 'reconcile' }
        return $saved.record
    }
    $entry = $request.Clone()
    $entry.record = 'sample-lot'
    $session.outcomes[$request.operation] = $entry
    $session.effects++
    return $entry.record
}

foreach ($build in 'desktop', 'headless') {
    $session = @{
        generation = $lot.context.generation
        outcomes = [hashtable]::new([StringComparer]::Ordinal)
        lookups = 0
        effects = 0
    }
    $request = @{
        operation = $lot.operation
        generation = $lot.context.generation
        method = 'POST'
        target = 'records'
        condition = ''
        body = $body
    }
    $minute = [timespan]::FromMinutes(1)
    $day = [timespan]::FromHours(24)
    $first = Invoke-DepotAttempt $session $request 'authorised' ([timespan]::Zero)
    $retry = Invoke-DepotAttempt $session $request 'authorised' $minute
    if ($first -cne 'sample-lot' -or $retry -cne $first) { throw "$build lost the receipt" }

    foreach ($part in 'method', 'target', 'condition', 'body') {
        $other = $request.Clone()
        $other[$part] += ' '
        if ((Invoke-DepotAttempt $session $other 'authorised' $minute) -cne 'key-reuse') {
            throw "$build changed $part"
        }
    }
    if ((Invoke-DepotAttempt $session $request 'authorised' $day) -cne 'reconcile') {
        throw "$build replayed outside the window"
    }
    $reads = $session.lookups
    if ((Invoke-DepotAttempt $session $request 'revoked' $minute) -cne 'denied') {
        throw "$build exposed the receipt"
    }
    $session.generation = 'restored'
    if ((Invoke-DepotAttempt $session $request 'authorised' $minute) -cne 'reconcile') {
        throw "$build replayed across a restore"
    }
    if ($session.lookups -ne $reads -or $session.effects -ne 1 -or $session.outcomes.Count -ne 1) {
        throw "$build performed an extra lookup or creation"
    }
    "$build reference trace passed"
}
```

The differences above exercise equality **after** request validation. In particular
the extra whitespace in the body changes bytes even though the JSON value is identical.
The reference has no authorisation server, HTTP parser, database or real client. Its
two runs isolate state. Neither constitutes evidence for a product build.

Repeat the [independent edit trace](delivery-trial.md) with a changed base,
a revoked permission and a new generation.
[Compare both ordered traces](delivery-trial.md#comparing-both-replay-decisions)
before recording the separate joint product results.

## Publishing evidence for a tested pair

Use the [milestone cases](checks.md) for the applicable gate. The release reviewer in
Spurwerk collects results from both repositories before publishing compatibility.

1. Identify both exact product versions and full source commit IDs, the milestone and
   the immutable contract version. List SHA-256 digests of the published OpenAPI
   document, payload schema, validators and synthetic examples by relative path.
   Record the fixture revision. Compare these inputs across both builds before
   combining any results. A different input starts another report.
2. For every supported platform and build, list each applicable case, result,
   test run and reviewer. Include a separate desktop and headless result for each
   required case, even where a shared adapter passed unit tests. Use fresh synthetic
   inventories and independent grants. Keep credentials, paths, local IDs and
   personal data out of reports.
3. Mark a pair incomplete for a missing build, skipped case, duplicate or conflicting
   result, missing evidence or mixed version. A failed required case blocks the pair.
   Keep the last published compatible pair available until a replacement passes.
4. Only after independent checks and release approval, publish the report beside
   that contract version in Spurwerk's versioned specifications (ADR-0016). Link to
   the report from both pre-release notes. Preserve earlier evidence. Re-run the
   applicable suite on a new product or contract version and again at M9.

The [joint input check](comparison-suite.md#contract-inputs) prints the
draft file digests alongside the two source revisions. Compare the ordered
rows before combining offline observations. The draft includes validator
source. Verify the actual published validators separately at release.
No compatible version pair has been established by these offline exercises.

### Offline completeness check

Use PowerShell 7.7.1 to check the review procedure with the five desktop
[OS and CPU combinations](../../../plan/03-requirements.md) of R-NF-4.
The desktop packages include both clients under ADR-0014. The example
uses synthetic revision labels, test groups and observations. It runs in
memory during the [joint comparison](comparison-suite.md#version-pair-controls).

| [Roadmap gate](../../../plan/05-roadmap.md) | Groups per platform | Sample rows |
|---|---|---|
| M2 | Ten per build plus the two headless console checks | 110 |
| M6 | Twenty per build including both directions of creation and editing | 200 |
| M9 | Repeat both sets with the release candidates | 310 |

Derive the expected set before reading any results. Use one
[tuple](https://learn.microsoft.com/en-us/dotnet/api/system.tuple-3.equals?view=net-10.0)
per platform, build and case and [remove](https://learn.microsoft.com/en-us/dotnet/api/system.collections.generic.hashset-1.remove?view=net-10.0)
it once. Both .NET 10 references were checked on 22 December 2026.
Compare both product versions and both source revisions separately. The
input label stands for the ordered digest list. A result from M2 or M6
cannot replace a repeat at M9.

For a real review expand each group into the applicable individual cases
and platform variants, including package, display and Depot host coverage.
Check the underlying logs, commits, fixtures and digests before counting a
result. A complete sample establishes no product compatibility.

Corrected 2026-12-21. PowerShell can compare a list as if it were the
expected text and ignore some characters in text comparisons. Require
exactly the sample columns with their original spelling. Every value must
be one non-blank string. Compare the revision labels and result ordinally.
These rules apply to this in-memory example. They define no exchange format.

```powershell
function Get-DepotRequirements($milestone) {
    if ($milestone -cnotin 'M2','M6','M9') { throw 'Unknown Depot gate' }
    $targets = 'windows-amd64','windows-arm64','linux-amd64','linux-arm64','macos-arm64'
    foreach ($target in $targets) {
        foreach ($build in 'desktop','headless') {
            $cases = @(
                if ($milestone -cne 'M6') {
                    'disabled','pairing','credential-store','portable-refusal','separate-accounts'
                    'search','private-preview','confirmed-link-restart','stock-unchanged','write-refusal'
                    if ($build -ceq 'headless') { 'console-owner','console-exclusive' }
                }
                if ($milestone -cne 'M2') {
                    'concurrent-grants','spurwerk-create-depot-edit','depot-create-spurwerk-edit','clearance','restricted-fields'
                    'save','autosave','retry-after-restart','restore','competing-moves'
                    'revoke-pending','unlink','upload-resume','upload-integrity','download-resume'
                    'private-read-only','cursor-expiry','offline-edit','load','emergency-stop'
                }
            )
            foreach ($case in $cases) { @{ platform=$target; build=$build; case=$case } }
        }
    }
}

function Test-DepotPair($expected, $rows) {
    $missing = [Collections.Generic.HashSet[tuple[string,string,string]]]::new()
    foreach ($slot in Get-DepotRequirements $expected.milestone) {
        $key = [tuple[string,string,string]]::new($slot.platform, $slot.build, $slot.case)
        if (!$missing.Add($key)) { throw 'Duplicate requirement' }
    }
    $names = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($key in @($expected.Keys) + @('platform','build','case','result','reviewer','run')) {
        if (!$names.Add($key)) { throw 'Duplicate column in the review definition' }
    }
    foreach ($row in $rows) {
        if ($row -isnot [Collections.IDictionary] -or $row.get_Count() -ne $names.Count) {
            return $false
        }
        foreach ($key in $row.get_Keys()) {
            if ($key -isnot [string] -or !$names.Contains($key) -or
                $row[$key] -isnot [string] -or [string]::IsNullOrWhiteSpace($row[$key])) {
                return $false
            }
        }
        foreach ($key in $expected.Keys) {
            if (![StringComparer]::Ordinal.Equals($row[$key], $expected[$key])) { return $false }
        }
        if (![StringComparer]::Ordinal.Equals($row.result, 'pass')) { return $false }
        $slot = [tuple[string,string,string]]::new($row.platform, $row.build, $row.case)
        if (!$missing.Remove($slot)) { return $false }
    }
    return $missing.Count -eq 0
}

$ErrorActionPreference = 'Stop'
$baseline = @{
    spurwerk = 'sample-client'
    depot = 'sample-service'
    spurwerkCommit = 'sample-client-revision'
    depotCommit = 'sample-service-revision'
    contract = '0.1.0-draft.2'
    inputs = 'sample-digests'
    fixtures = 'sample-corpus'
}

$counts = [ordered]@{ M2 = 110; M6 = 200; M9 = 310 }
foreach ($milestone in $counts.Keys) {
    $baseline.milestone = $milestone
    $complete = @(foreach ($slot in Get-DepotRequirements $milestone) {
        $baseline + $slot + @{ result='pass'; run="sample-$($slot.build)"; reviewer='test' }
    })
    $size = $counts[$milestone]
    if ($complete.Count -ne $size -or !(Test-DepotPair $baseline $complete)) {
        throw "Expected $size rows for $milestone"
    }
    if (!(Test-DepotPair $baseline $complete[($size-1)..0])) { throw 'Order changed the result' }
    foreach ($missing in 'headless', 'desktop', 'linux-arm64', 'windows-amd64', 'macos-arm64',
                          'linux-amd64', 'windows-arm64') {
        $partial = @($complete | Where-Object { $_.platform -cne $missing -and $_.build -cne $missing })
        if (!$partial.Count -or $partial.Count -eq $size -or (Test-DepotPair $baseline $partial)) {
            throw "Expected a missing $missing result for $milestone"
        }
    }
    if (Test-DepotPair $baseline $complete[1..($size-1)]) { throw 'Missing case accepted' }
    if (Test-DepotPair $baseline ($complete + $complete[0])) { throw 'Extra result accepted' }
    $duplicate = $complete.Clone()
    $duplicate[-1] = $complete[0]
    if (Test-DepotPair $baseline $duplicate) { throw 'Duplicate hid a missing result' }
}
foreach ($case in 'console-owner', 'console-exclusive') {
    $index = [array]::IndexOf($complete.case, $case)
    if ($index -lt 0 -or $complete[$index].build -cne 'headless') { throw 'Console coverage' }
    $wrongBuild = $complete.Clone()
    $wrongBuild[$index] = $complete[$index].Clone()
    $wrongBuild[$index].build = 'desktop'
    if (Test-DepotPair $baseline $wrongBuild) { throw 'Desktop substituted for console' }
}
$earlier = $complete.Clone()
$earlier[-1] = $complete[-1].Clone()
$earlier[-1].milestone = 'M6'
if (Test-DepotPair $baseline $earlier) { throw 'Earlier result counted for M9' }

function Assert-DepotPairRejected($candidate, $label) {
    if (Test-DepotPair $baseline (@($candidate) + $complete[1..($complete.Count-1)])) {
        throw "Accepted an invalid $label"
    }
}

foreach ($key in $complete[0].Keys) {
    foreach ($fault in 'different','missing','number','array','capitalised') {
        $changed = $complete[0].Clone()
        switch ($fault) {
            different { $changed[$key] = if ($key -in 'reviewer','run') { ' ' } else { 'different' } }
            missing { $changed.Remove($key) }
            number { $changed[$key] = 1 }
            array { $changed[$key] = @($changed[$key]) }
            capitalised {
                $changed.Remove($key)
                $changed[$key.ToUpperInvariant()] = $complete[0][$key]
            }
        }
        Assert-DepotPairRejected $changed "$fault $key"
    }
}
foreach ($outcome in 'failed', 'skipped', ('pa' + [char]0x00ad + 'ss')) {
    $changed = $complete[0].Clone()
    $changed.result = $outcome
    Assert-DepotPairRejected $changed 'outcome'
}
$changed = $complete[0].Clone()
$changed.contract += [char]0x00ad
Assert-DepotPairRejected $changed 'contract'
Assert-DepotPairRejected ($complete[0] + @{ extra = 'synthetic' }) 'column'
Assert-DepotPairRejected 'synthetic' 'row'
'Checked 110 M2, 200 M6 and 310 M9 synthetic rows in both orders.'
```
