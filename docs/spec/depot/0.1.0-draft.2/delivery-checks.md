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

Use this PowerShell 7.7.1 example to check the review rule with a two-case,
one-platform matrix. The input labels represent synthetic revisions. The in-memory
rows are only test data. A real review starts with the required matrix from the
milestone plan, independently of the rows received. It also checks the underlying
logs, commits and digests before counting a result.

Corrected 2026-12-21. PowerShell can compare a list as if it were the
expected text and ignore some characters in text comparisons. Require
exactly the sample columns with their original spelling. Every value must
be one non-blank string. Compare the revision labels and result ordinally.
These rules apply to this in-memory example. They define no exchange format.

```powershell
$ErrorActionPreference = 'Stop'
$baseline = @{
    milestone = 'M6'
    platform = 'sample-platform'
    spurwerk = 'sample-client'
    depot = 'sample-service'
    contract = '0.1.0-draft.2'
    inputs = 'sample-digests'
    fixtures = 'sample-corpus'
}

function Test-DepotPair($expected, $rows) {
    $missing = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($build in 'desktop', 'headless') {
        foreach ($case in 'save', 'restore') {
            if (!$missing.Add("$build/$case")) { throw 'Duplicate requirement' }
        }
    }
    $names = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($key in @($expected.Keys) + @('build','case','result','reviewer','run')) {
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
        if (!$missing.Remove("$($row.build)/$($row.case)")) { return $false }
    }
    return $missing.Count -eq 0
}

$complete = @(
    $baseline + @{ build='desktop'; case='save';    result='pass'; run='a'; reviewer='test' }
    $baseline + @{ build='desktop'; case='restore'; result='pass'; run='a'; reviewer='test' }
    $baseline + @{ build='headless'; case='save';   result='pass'; run='b'; reviewer='test' }
    $baseline + @{ build='headless'; case='restore'; result='pass'; run='b'; reviewer='test' }
)
if (!(Test-DepotPair $baseline $complete)) { throw 'Complete sample rejected' }
if (Test-DepotPair $baseline $complete[0..1]) { throw 'Missing build accepted' }
if (Test-DepotPair $baseline $complete[0..2]) { throw 'Missing case accepted' }
if (Test-DepotPair $baseline ($complete + $complete[0])) { throw 'Duplicate accepted' }
if (!(Test-DepotPair $baseline $complete[3..0])) { throw 'Order changed the result' }

function Assert-DepotPairRejected($candidate, $label) {
    if (Test-DepotPair $baseline (@($candidate) + $complete[1..3])) {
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
'One complete matrix passed and 69 incomplete or inconsistent matrices failed.'
```
