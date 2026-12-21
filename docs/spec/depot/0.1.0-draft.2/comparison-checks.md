# Comparing Spurwerk and Depot decisions

> **Doc type:** Living spec — isolated checks for draft.2. Last reviewed: 2026-12-21.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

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

## Run both comparisons

```powershell
$ErrorActionPreference = 'Stop'
if (!$trial -or !$depot -or !$outputRoot) { throw 'Set all three paths' }
function Get-DepotTrace([string]$Directory, [string]$Test, [string]$Case,
                        [string]$Prefix, [string[]]$PackageArgs) {
    Push-Location -LiteralPath $Directory
    try {
        $target = Join-Path $outputRoot $Test
        $log = cargo +1.100.1 test --locked --offline --target-dir $target @PackageArgs `
            --test $Test -- $Case --exact --quiet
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
    foreach ($trace in $client, $service) {
        if ($trace.Length -ne $Expected.Length) { throw "Wrong result length for $Case" }
        for ($index = 0; $index -lt $Expected.Length; $index++) {
            if ($trace[$index] -cne $Expected[$index]) {
                throw "Unexpected $Case decision at position $($index + 1)"
            }
        }
    }
    "Both traces passed $($Expected.Length) ordered decisions for $Case."
}

$replay = 'CCCRR' + ('K' * 20) + ('R' * 25) + ('D' * 50)
Compare-DepotTrace committed_edit_matrix 'replay-v1 ' delivery replay $replay

$blocked = ('D' * 8) + ('G' * 8) + ('R' * 16)
$pages = ('XHBRNRRR', 'XHBRLRRR', 'XHBZCCRR', 'XHBZLLRR' | ForEach-Object { $_ + $blocked }) -join ''
Compare-DepotTrace page_matrix 'pages-v1 ' pages checkpoint $pages
```

On 21 December 2026 both trials agreed at all 100 replay and 160 page
positions. Eight faulty result streams per comparison failed. The checks
covered wrong first or last decisions, a longer or shorter sequence, a
missing or duplicate sequence, a missing success line and both projects
giving the same wrong answer. The trials operate on decoded synthetic values. Run the joint
product scenarios and the publication checks separately.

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
only these synthetic bytes.

```powershell
$sample = Get-DepotTrace $depot download receipt_responses 'receipt-v1 ' @('-p', 'spwk-depot-media-study')
$expected = 'abcdefbcdefcdefdefeff' + ('abcdef' * 7)
Write-DepotSample 'responses.bin' $sample $expected
Push-Location -LiteralPath $trial
try {
    $target = Join-Path $outputRoot 'receipt'
    $receipt = cargo +1.100.1 test --locked --offline --target-dir $target --test receipt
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
