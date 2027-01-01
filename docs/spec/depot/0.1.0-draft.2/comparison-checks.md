# Comparing Spurwerk and Depot decisions

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

Corrected 2027-01-01. Use the [draft.3 comparison](../0.1.0-draft.3/comparison-setup.md)
for joint offline checks, including the [transport checks](transport-comparison.md).
The focused draft.2 instructions below are historical. Obtain
[separate approval](wire-check/README.md#reproduce) before any standalone run.

Use PowerShell 7.7.1 with the [isolated package](authorisation-trial.md#reproduction) and a separate trusted
Depot checkout containing the [replay and page tests](https://github.com/Spurwerk-HQ/Spurwerk-Depot/pull/1).
Use reviewed local sources and a prepared Cargo cache. Set three absolute
paths in the session. `$trial` is the scratch package, `$depot` is the Depot
root and `$outputRoot` is a fresh temporary directory outside both projects.
The commands use different build directories. Neither project loads the
other's code. Record both Git revisions alongside the results.

Add the Rust blocks from [delivery](delivery-trial.md) and [pages](pages-trial.md)
to the scratch package as `tests/delivery.rs` and `tests/pages.rs`.

## Replay

Compare each position in order. The outer loop covers granted then revoked
access. For each, use the original then a restored generation. Within each
generation retry the same edit, then change just the operation kind, record,
base or bytes. The five ages for each request are zero, one minute, one
nanosecond before 24 hours, 24 hours and 25 hours. Each case starts with a
committed edit. A matching receipt is **C**, a different request under the
same key **K**, reconciliation **R** and denial **D**. Check the original
receipt and lookup count inside each test before reporting its decisions.

## Pages

Exercise the third page in four settings. First check a snapshot with
four pages available for the batch, then one with three. Repeat for
changes. In each setting run all eight replies below with current access,
then repeat them after withdrawal (**D**), restoration (**G**), a late
dispatch (**R**) and a different subscription (**R**). Each case starts
from independent state.

| Reply under current access | Snapshot | Changes |
|---|---|---|
| Expired | X | X |
| Final page still volatile | H | H |
| Saved final page with the original watermark | B | B |
| Recorded conflict on the final page with a later watermark | R | Z |
| Saved continuation with the original watermark | N or L | C or L |
| Saved continuation with a later watermark | R | C or L |
| Continuation to the current page | R | R |
| Continuation to the previous page | R | R |

**X** restarts the snapshot. **H** holds progress. **B** and **Z** read
changes from the original and later watermark respectively. **N** continues
the snapshot and **C** continues the changes. **L** stops at the three-page
limit. **R** discards the reply. **D** stops on lost access and **G** requires
fresh pairing and reconciliation. The Depot test also checks the unchanged
checkpoint for every refusal. The client example returns a decision without
mutating its inputs.

## Full queues

Follow the [outcome comparison](outcome-comparison.md#reproduction),
then the [full queue procedure](queue-comparison.md#reproduction).
Check local edits at capacity and out-of-order receipts from the two
installations. The pending limit covers new shared changes. Keep
reconciliation available while all 100 entries are occupied.

## Reading a confirmed selection

Run the [selection comparison](link-comparison.md) for two identical
coaches and one lot. Check the same 108 decisions in both client models
and the service. Refuse an unconfirmed match even if there is only one
visible name. Compare the [576 article readback decisions](link-comparison.md#article-readback)
independently of the 108 holding selections.

## Stopped reads

Add the [ordered page module](page-recovery.md#reproduction) alongside
the notes module before running the comparisons. A successful response
after expiry, withdrawal or restore cannot revive a stopped read. Check
[all 52 decisions](page-recovery.md#cases) separately from the 160
independent page cases. Both client models must agree before the test
prints a single trace.

On 22 December 2026 both readers agreed with Depot at `165cdd7` on all
52 decisions. Simply reusing the single-reply check allowed a late
success to advance an expired read. Seven altered copies failed at test
time. Four kept the dispatch after expiry, withdrawal, restore or success.
Three retired it on a stale reply, a foreign grant or an unsaved page.
The original passed again. PowerShell 7.7.1 also repeated the 100 replay,
160 page and 480 note decisions. All 19 tests in the focused package
passed with Rust 1.100.1 on Windows x86-64.

## Snapshot notes

Add the [note comparison](note-comparison.md#reproduction) to the pages
test before running the block below. Use the same fresh package for
the remaining comparisons. The block checks twelve Depot projections
before writing `notes.bin` once. It then verifies the existing page cases
and the two subscriptions' decisions against the [review table](note-comparison.md#cases).
On 21 December 2026 both subscriptions together passed 480 decisions on
Windows x86-64. The comparison rejected eight faulty copies, including
an omission treated as a clear, suppressed conflicts and a late reply
treated as current. All five page tests passed with the original code.
Include the [sixth page test](page-recovery.md) and the [search and continuation test](query-comparison.md#reproduction)
in the joint run below.

## Run both comparisons

Corrected 2026-12-22. Selecting a target directory by test name alone
could put both warranty checks in the same build directory. Use separate
directories for Depot, the temporary client models and the wire tests.
Pass `wire` after the empty package argument list for a wire test.

```powershell
function Get-DepotTrace([string]$Directory, [string]$Test, [string]$Case,
                        [string]$Prefix, [string[]]$PackageArgs,
                        [ValidateSet('model','wire')][string]$Client = 'model',
                        [ValidateSet('--test','--bin')][string]$TargetKind = '--test') {
    Push-Location -LiteralPath $Directory
    try {
        $project = if ($PackageArgs) { 'depot' } else { $Client }
        $target = Join-Path $outputRoot $project
        $log = cargo +1.101.0 test --locked --offline --target-dir $target @PackageArgs `
            $TargetKind $Test -- $Case --exact --quiet
        if ($LASTEXITCODE) { throw "Cargo failed for $Test" }
        $rows = @($log | Where-Object { $_.StartsWith($Prefix, [StringComparison]::Ordinal) })
        if ($rows.Count -ne 1) {
            throw "Missing or malformed result for $Test"
        }
        $passed = @($log | Where-Object { $_ -cmatch '^test result: ok\. 1 passed; 0 failed; 0 ignored;' })
        if ($passed.Count -ne 1) {
            throw "Expected one executed test for $Test"
        }
        return $rows[0].Substring($Prefix.Length)
    } finally {
        Pop-Location
    }
}

function Assert-DepotTraces([string]$Case, [string]$Client, [string]$Service, [string]$Expected) {
    foreach ($trace in $Client, $Service) {
        if ($trace.Length -ne $Expected.Length) { throw "Wrong result length for $Case" }
        for ($index = 0; $index -lt $Expected.Length; $index++) {
            if ($trace[$index] -cne $Expected[$index]) {
                throw "Unexpected $Case decision at position $($index + 1)"
            }
        }
    }
    "Both traces passed $($Expected.Length) ordered characters for $Case."
}
```

The [archived preparation](comparison-setup.md) used the original helper block.
Use the [draft.3 preparation](../0.1.0-draft.3/comparison-setup.md) for the
current comparison. The following focused draft.2 procedure requires
separate approval.

```powershell
$ErrorActionPreference = 'Stop'
if (!$trial -or !$depot -or !$outputRoot) { throw 'Set all three paths' }
function Write-DepotSample([string]$Name, [string]$Sample, [string]$Expected) {
    if (!$Sample.Equals($Expected, [StringComparison]::Ordinal)) {
        throw "Unexpected sample for $Name"
    }
    $fixture = Join-Path $trial $Name
    $stream = [IO.File]::Open($fixture, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write)
    try {
        $bytes = [Text.Encoding]::ASCII.GetBytes($Sample)
        $stream.Write($bytes, 0, $bytes.Length)
    } finally {
        $stream.Dispose()
    }
}

function Compare-DepotTrace($Case, $Prefix, $ClientTest, $ServiceTest, $Expected) {
    $client = Get-DepotTrace $trial $ClientTest $Case $Prefix @()
    $service = Get-DepotTrace $depot $ServiceTest $Case $Prefix @('-p', 'spwk-depot-inventory-policy')
    Assert-DepotTraces $Case $client $service $Expected
}

$replay = 'CCCRR' + ('K' * 20) + ('R' * 25) + ('D' * 50)
Compare-DepotTrace committed_edit_matrix 'replay-v1 ' delivery replay $replay

$blocked = ('D' * 8) + ('G' * 8) + ('R' * 16)
$pages = ('XHBRNRRR', 'XHBRLRRR', 'XHBZCCRR', 'XHBZLLRR' | ForEach-Object { $_ + $blocked }) -join ''
$notes = Get-DepotTrace $depot fields snapshot_notes 'snapshot-notes-v1 ' @('-p', 'spwk-depot-inventory-policy')
Write-DepotSample 'notes.bin' $notes ('COR' + ('-' * 9))
Compare-DepotTrace page_matrix 'pages-v1 ' pages checkpoint $pages
$stops = ('XRRRR' + ('DRRRR' * 2) + 'GRRRR' + 'DRDDGB') * 2
Compare-DepotTrace 'recovery::stopped_pages' 'stopped-pages-v1 ' pages checkpoint $stops
$queries = [char[]]('-' * 126)
foreach ($position in 1,7,10,16,44,108) { $queries[$position - 1] = 'A' }
Compare-DepotTrace 'query::page_queries' 'page-queries-v1 ' pages checkpoint ($queries -join '')
$reviews = Get-DepotTrace $trial pages 'notes::snapshot_notes' 'note-review-v1 ' @()
$current = 'CXKXKKKKSXXK' + ('K' * 36)
$reference = ($current + ('D' * 48) + ('G' * 48) + ('R' * 96)) * 2
if (!$reviews.Equals($reference, [StringComparison]::Ordinal)) {
    throw 'Unexpected snapshot note decisions'
}
'Both clients passed 480 snapshot note decisions.'
```

On 21 December 2026 both trials agreed at all 100 replay and 160 page
positions. Eight faulty result streams per comparison failed. The checks
covered wrong first or last decisions, a longer or shorter sequence, a
missing or duplicate sequence, a missing success line and both projects
giving the same wrong answer. The trials operate on decoded synthetic values. Run the joint
product scenarios and the publication checks separately.

## Original outcomes after delivery stops

In the same session [compare read-only outcomes](outcome-comparison.md#reproduction).
Create the sample before adding the extra save tests. Check all 125
positions on both clients. A matching receipt permits local review only.

## Private reads and local imports

[Compare the private example](private-comparison.md#reproduction) in the
same session. Create the sample before adding the extra save tests.
Exercise each pairing independently. Check omission after withdrawal
and explicit local removal on disconnection.

## Mixed movement history

In the same session [compare item and movement origins](history-comparison.md#reproduction).
Create the sample before adding the extra delivery test. Check both
subscriptions against 24 projections, including a local change after
two movements from different pairings with the same operation number.

## Distributed lot

Use the [lot comparison](lot-comparison.md#reproduction) to check all
eight JSON views of the track lot against the schema. Compare the 64
grant pairs with Depot, then exercise the two client subscriptions with
the checked sample. Run this before the full package test.

## Curve allowances

Run the [curve comparison](curve-comparison.md#reproduction) in the same
session for the measurement rules shared by both builds. Validate the
original profile before deriving the required offsets at each height.

## Lot arithmetic

Use the [quantity comparison](quantity-comparison.md#reproduction) for
both builds. After validating the JSON examples, check each decoded
remainder against independent decimal arithmetic and Depot.

## Receipt bodies

Add [the independent reader](receipt-trial.md) as `tests/receipt.rs` in
the same temporary package. Run this block in the same PowerShell session
after the comparisons above, with a fresh `$trial` directory for each run.
It requires the [Depot download test](https://github.com/Spurwerk-HQ/Spurwerk-Depot/pull/1).
Use the six ASCII bytes `abcdef`. First request suffixes starting at zero
through five with the current tag. Then request a previous version at
offsets one through seven. Each of those requests returns the complete
current representation. Compare the 63 bytes with the expected sequence
before passing them to the independent reader. The temporary file contains
only these synthetic bytes. The [complete comparison](comparison-suite.md#compare-the-clients)
also checks three recovered files against [independent SHA-256 values](receipt-trial.md#whole-file-digests-after-interruption).

```powershell
$sample = Get-DepotTrace $depot download receipt_responses 'receipt-v1 ' @('-p', 'spwk-depot-media-study')
$expected = 'abcdefbcdefcdefdefeff' + ('abcdef' * 7)
Write-DepotSample 'responses.bin' $sample $expected
Push-Location -LiteralPath $trial
try {
    $target = Join-Path $outputRoot 'receipt'
    $receipt = cargo +1.101.0 test --locked --offline --target-dir $target --test receipt
    if ($LASTEXITCODE) { throw 'Receipt recovery failed' }
    $success = @($receipt | Where-Object { $_ -cmatch '^test result: ok\. 4 passed; 0 failed; 0 ignored;' })
    if ($success.Count -ne 1 -or $receipt -cnotcontains 'test recover_depot_receipts ... ok') {
        throw 'Missing receipt recovery results'
    }
    'All four receipt tests passed'
} finally {
    Pop-Location
}
```

## Proof challenges

Prepare the [joint module](challenge-comparison.md#reproduction) and use
the same PowerShell session and fresh scratch package. Check Depot's
48 decisions against the specified rows before creating `challenges.bin`.
Then compare the client output with the expected 384 decisions. For each
client, the current generation can still retry at the first two ages.
Both generations require reconciliation at the deadline.

```powershell
$sample = Get-DepotTrace $depot replay 'challenges::proof_receipts' 'proof-receipts-v1 ' @('-p', 'spwk-depot-inventory-policy')
Write-DepotSample 'challenges.bin' $sample ('CDCDGDGDCDCDGDGDRDRDGDGD' * 2)
$actual = Get-DepotTrace $trial save 'challenge::joint::proof_receipts' 'challenges-v1 ' @()
$live = '12SS12SS1RSSRSSS' * 2
$closed = 'RSSS' * 8
$expected = ($live + $closed + $live + ($closed * 3)) * 2
if (!$actual.Equals($expected, [StringComparison]::Ordinal)) {
    throw 'Unexpected challenge decisions'
}
'Both clients passed 96 sequences of four challenges.'
```

On 21 December 2026 the Windows x86-64 trial with Depot `f99396b`
permitted 40 retries in 96 sequences. Sixteen sequences allowed two,
eight allowed one and 72 allowed none. The comparison rejected 436
faulty sequences. These covered a wrong value at each of the 48 server
and 384 client positions and both shorter and longer results for each
side. An existing sample could not be overwritten.

## Purchase precision and warranty dates

Run the [offline record checks](record-checks.md) and the [comparison helpers](#run-both-comparisons)
in this session. Use the private example with financial and warranty read
permission. Exercise unknown, year-only, month-only and three day-precision
purchases. A dash in the **test output** means that the date field must be
absent from the record. The example retains its price. Never send a dash,
an empty string or a null day. For warranty periods vary the end first
over the same four bounds as the start. Only reversed periods fail.

```powershell
$calendar = Get-DepotTrace $depot calendar private_record_dates 'calendar-v1 ' @('-p', 'spwk-depot-purchase')
```

In the [joint comparison](comparison-suite.md#record-controls), use the
checked calendar observation in place of the command above. Run this
block after the record boundary cases.

```powershell
$sample = Read-DepotSample 'read-private'
$bounds = @($null, '0001-01-01', '2000-02-29', '9999-12-31')
$expectedDays = @('-', '-', '-') + $bounds[1..3]
$expectedPeriods = 'AAAAAAAAARAAARRA'
$reference = ($expectedDays -join '|') + '|' + $expectedPeriods
if (!$calendar.Equals($reference, [StringComparison]::Ordinal)) { throw 'Calendar projection' }
$results = $calendar.Split('|')
foreach ($day in $results[0..5]) {
    $sample.purchase.Remove('purchased')
    if ($day -cne '-') { $sample.purchase.purchased = $day }
    if (!(Test-DepotDates $sample)) { throw 'Invalid purchase day' }
}
$periods = foreach ($start in $bounds) {
    foreach ($end in $bounds) {
        $sample.warranty.Remove('start')
        $sample.warranty.Remove('end')
        if ($null -ne $start) { $sample.warranty.start = $start }
        if ($null -ne $end) { $sample.warranty.end = $end }
        if (Test-DepotDates $sample) { 'A' } else { 'R' }
    }
}
Assert-DepotTraces 'warranty' ($periods -join '') $results[6] $expectedPeriods
```

The [Rust calendar trial](wire-check/README.md#calendar-days) checks the
same six purchases and sixteen warranty periods in the joint run. Only
Depot sees whether a missing day represents an unknown, year-only or
month-only purchase. Each produces the same absence for both clients.
In a separate test, change one date at a time in each of 99 positions
on a single read and the last item of a full page. All 198 changes to
29 February 2100 must fail. Also check the first and middle items.

Corrected 2026-12-23. Independent review found that comparing only years
or only years and months passed the initial Rust cases. Check both orders
of two days in February and of dates in different months of the same year.
On Windows x86-64 all 17 altered copies failed, including both shortened
comparisons. The unchanged eight tests passed before and after the trial.

These decisions check dates in an authorised read. They do not prove
that a client preserves its own copy after omission or that a writer
enforces grants. Repeat those checks in both builds.

## Two pairings after renewal

Run all blocks in the [authorisation checks](authorisation-checks.md) from
the Spurwerk root and the [comparison helpers](#run-both-comparisons)
in the same session. Use a Depot checkout containing the
[grant sequences](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/cab3178caf031eea7d441bd32db70f262296cd3d6c25b4e99f0d0726beac0a77/crates/inventory-policy/tests/sender/binding.rs).
The reference uses the existing sender and grant decisions. Both sides
use inert numbers after simulated verification. All decisions take
place within one acceptance window.

For desktop then headless, test a history with five slots then four.
Each sequence starts with two pairings and one successful renewal of
the first pairing using proof 1. Try its spent then current issue. For
each, try a read, renewal then revocation. Repeat each with no proof,
proof 2 from the second signer, repeated proof 1 and fresh proof 2.

Each row starts with the requested action's decision. Then try four reads.

| Pairing | Proof | Issue | What this checks |
|---|---|---|---|
| First | 2 | Latest | Only a matching proof can reserve the number, even if the operation fails. |
| Second | 2 | Original | Only a revocation with this signer's proof 2 makes this a replay. The grant remains active. |
| First | 3 | First replacement | A second rotation or retirement prevents access. |
| First | 4 | Latest | A rotated grant works, a retired grant fails and a full history refuses either. |

**U** means unbound, **D** duplicate, **F** full, **N** denied read,
**V** visible, **T** rotated, **B** rejected revocation proof (400)
and **X** retirement or an empty revocation reply (200). The later reads reveal the effect of revocation in the fixture.
The actual revocation endpoint discloses no such decision.

For a focused run, first obtain the service trace below. The
[joint run](comparison-suite.md#device-controls) supplies the same trace
from its checked observations. Use the second block in both cases.

```powershell
$service = Get-DepotTrace $depot sender 'binding::grant_decisions' 'binding-v1 ' @('-p', 'spwk-depot-inventory-policy')
```

```powershell
function Get-GrantSequence($Client, $Capacity, $Issue, $Action, $Evidence) {
    $worker = @{ history = @{}; capacity = $Capacity }
    $first = @{ key = 11; grant = New-DepotGrant $Client }
    $second = @{ key = 12; grant = New-DepotGrant $Client }
    Assert-DepotStep (Invoke-DepotBoundStep $worker $first $Client 11 1 renew 1) rotated

    $result = Invoke-DepotBoundStep $worker $first $Client $Evidence.key $Evidence.id $Action $Issue
    $initial = switch -CaseSensitive ($result) {
        'empty-200' { 'X' }
        'invalid-400' { 'B' }
        'unbound' { 'U' }
        'repeated' { 'D' }
        'denied' { 'N' }
        'visible' { 'V' }
        'rotated' { 'T' }
        'revoked' { 'X' }
        default { throw 'Unexpected action decision' }
    }
    $latest = $first.grant.current
    $reads = @(
        Invoke-DepotBoundStep $worker $first $Client 11 2 read $latest
        Invoke-DepotBoundStep $worker $second $Client 12 2 read 1
        Invoke-DepotBoundStep $worker $first $Client 11 3 read 2
        Invoke-DepotBoundStep $worker $first $Client 11 4 read $latest
    )
    $suffix = switch -CaseSensitive ($reads) {
        'visible' { 'V' }
        'repeated' { 'D' }
        'revoked' { 'N' }
        'denied' { 'N' }
        'full' { 'F' }
        default { throw 'Unexpected read decision' }
    }
    $initial + ($suffix -join '')
}

$proofs = @(
    @{ key = 11; id = 0 }
    @{ key = 12; id = 2 }
    @{ key = 11; id = 1 }
    @{ key = 11; id = 2 }
)
$rows = foreach ($client in 'spurwerk-desktop', 'spurwerk-headless') {
    foreach ($capacity in 5, 4) {
        foreach ($issue in 1, 2) {
            foreach ($action in 'read', 'renew', 'revoke') {
                foreach ($evidence in $proofs) {
                    Get-GrantSequence $client $capacity $issue $action $evidence
                }
            }
        }
    }
}
$available = 'UVVVVUVVVVDVVVV'
$withdrawal = 'BVVVVXVDVVBVVVVXDVNN'
$room = $available + 'NDVVV' + $available + 'XDVNN' + $withdrawal +
    $available + 'VDVVV' + $available + 'TDVNV' + $withdrawal
$full = $room -creplace '(.{4}).', '$1F'
$expected = ($room + $full) * 2
if ($rows.Count -ne 96 -or $expected.Length -ne 480) { throw 'Grant case count' }
Assert-DepotTraces 'sender binding' ($rows -join '') $service $expected
```

On 21 December 2026 both implementations matched all 480 positions on
Windows x86-64. The comparison rejected 1,446 faulty pairs. Change each
position, truncate or extend the result on the client alone, on Depot
alone and on both sides identically. Check concurrent requests, restart
and actual key verification separately.
