# Inventory state comparisons for draft.3

> **Doc type:** Living spec — isolated checks for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Joint run](comparison-suite.md) · [Assembly](comparison-setup.md) · [Inherited rules](README.md#inherited-rules)

## Observations

Run these blocks only through the joint procedure. Assemble the
[dependency-free models](../0.1.0-draft.2/comparison-suite.md#assemble-the-models)
and require all 39 [Depot observations](../0.1.0-draft.2/comparison-suite.md#check-the-service-observations)
to reproduce their reviewed digests. Check the eleven fixture files
against the corresponding observations before running the models and
again after the final test. Keep the recovered queue journal separate.

The synthetic transport decisions use fixed results. They open no
connections. The authorisation module supplies the existing decoded
fixtures. Check newly issued credentials under draft.3 only. The
older JSON reader and the thirteen comparisons that require it are
outside this run. A service digest alone cannot establish client agreement.

```powershell
function Assert-Samples {
    if ($inputs.Count -ne 11) { throw 'Incomplete model inputs' }
    foreach ($entry in $inputs.GetEnumerator()) {
        $path = Join-Path $trial "$($entry.Key).bin"
        $expectedHash = Get-ReceiptHash $observed[$entry.Value]
        if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -cne $expectedHash) {
            throw "Changed model input $($entry.Key)"
        }
    }
}
Assert-Samples
'Checked 39 Depot results and 11 model inputs.'

$base = $contract
[IO.File]::AppendAllText((Join-Path $trial 'src/lib.rs'), [char]10 + 'mod responses;' + [char]10)
Add-ExampleModule save/challenge signing signing-checks
Add-ExampleModule save/challenge inventory inventory-replies
Add-ExampleModule save/queue recovery recovery-checks
New-ExampleModule recovery-cases save/recovery_cases
New-ExampleModule collection-cases save/collection_cases
[IO.File]::WriteAllText((Join-Path $trial 'src/responses.rs'), (Get-ExampleBlock reply-checks rust))
[IO.File]::WriteAllText((Join-Path $trial 'src/response_cases.rs'), (Get-ExampleBlock reply-cases rust))

if ($observed.outcome -cne ('CRDDD' + ('D' * 15) + ('R' * 5) + ('D' * 75) + ('R' * 25))) {
    throw 'Original outcome decisions'
}
if ($observed['proof-receipts'] -cne ('CDCDGDGDCDCDGDGDRDRDGDGD' * 2)) {
    throw 'Proof receipt decisions'
}
$proofs = Get-DepotTrace $trial save 'challenge::joint::proof_receipts' 'challenges-v1 ' @()
$live = '12SS12SS1RSSRSSS' * 2
$closed = 'RSSS' * 8
if ($proofs -cne (($live + $closed + $live + ($closed * 3)) * 2)) { throw 'Challenge decisions' }
'Both clients passed 96 sequences of four challenges.'
```

## Ordered client results

The assembler selects the ten [model comparisons](../0.1.0-draft.2/comparison-suite.md#compare-the-clients)
for committed edits, paging, stopped reads, query choices, selected
records, article names, the queue, quantities, description edits and
curve allowances. Each must match the corresponding checked service
result, including decision order. Compare the second queue observation
with the first. Verify both subscriptions' note handling and recovered
receipt bodies against the complete representation digests.

```powershell
if ($service -cne $observed.queue) { throw 'Queue drift' }
$reviews = Get-DepotTrace $trial pages 'notes::snapshot_notes' 'note-review-v1 ' @()
$current = 'CXKXKKKKSXXK' + ('K' * 36)
$reference = ($current + ('D' * 48) + ('G' * 48) + ('R' * 96)) * 2
if ($reviews -cne $reference) { throw 'Snapshot note decisions' }
'Checked ten model comparisons and 480 snapshot note decisions.'

$recovered = Get-DepotTrace $trial receipt recover_depot_receipts 'recovered-v1 ' @()
Assert-ReceiptRecovery $observed.recovery $recovered
'Checked three recovered receipts against whole-file SHA-256.'
```

## Interrupted upload

Use the [maximum document case](../0.1.0-draft.2/upload-comparison.md).
Both clients must send only the forty remaining blocks after a 10 MiB
interruption. Compute the digest over all fifty blocks. Reject the old
declaration under both the complete schema and the upload role. Change
only the synthetic version marker in memory and require both checks to
pass. Reject an oversized or empty document, a truncated digest and a
photo category on a PDF. Never relabel a received message.

```powershell
function Test-UploadDeclaration {
    $suffix = Get-DepotTrace $trial save 'upload::document_suffix' 'suffix-v1 ' @()
    $fixture = Get-DocumentDeclaration $observed.document $suffix | ConvertFrom-Json -AsHashtable
    $exchange = Get-Content "$base/exchange.json" -Raw
    $role = @{ '$ref' = '#/$defs/upload'; '$defs' = $schemas['exchange.json'].'$defs' }
    $upload = ConvertTo-Json $role -Depth 100 -Compress
    if ($fixture.context.version -cne '0.1.0-draft.2') { throw 'Unexpected source version' }
    foreach ($shape in $exchange, $upload) {
        Assert-DepotShape $fixture $shape $false
    }
    $fixture.context.version = $version
    foreach ($shape in $exchange, $upload) {
        Assert-DepotShape $fixture $shape $true
        foreach ($change in @(
            @('size', (50MB + 1)),
            @('size', 0),
            @('sha256', $fixture.sha256.Substring(1)),
            @('category', 'photo')
        )) {
            if ($change.Count -ne 2) { throw 'Expected field and replacement' }
            $invalid = @{} + $fixture
            $invalid[$change[0]] = $change[1]
            Assert-DepotShape $invalid $shape $false
        }
    }
}
Test-UploadDeclaration
'Checked the 50 MiB declaration, both 40-piece suffixes and ten rejections.'
```

## Negative controls

On 23 December 2026 on Windows x86-64, the focused offline run with
[Depot at 3797f46](https://github.com/Spurwerk-HQ/Spurwerk-Depot/tree/3797f46f2db5492bde9f02fd68cdf2c34cd759e78039041ee49ca7a2c4fb227f)
passed all 103 Rust tests. Repeat the controls in a disposable copy.

- Empty and extend each service result. All 78 changes failed.
- Change one byte or empty each input file. All 22 changes failed.
- Alter the service result for each direct model comparison. All ten
  mismatches failed. Omitting each call or switching it to the wire
  project failed at assembly in all twenty cases.
- Damage each recovered receipt, change either suffix, shift the resume
  position by one byte or alter the document digest. All seven failed.
- Restore the originals and rerun. Keep the 50 MiB success and the
  one-byte excess distinct. Check both the upload and complete schemas.
