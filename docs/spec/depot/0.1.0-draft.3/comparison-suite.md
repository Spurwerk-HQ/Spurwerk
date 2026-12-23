# Joint offline comparison for draft.3

> **Doc type:** Living spec — offline comparison for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Preparation](comparison-setup.md) · [Contract](README.md) · [Individual checks](checks.md)

Follow the preparation page to assemble these four blocks with the
reviewed checks in dependency order. A successful run ties the results
to the same pair of source revisions. It does not publish a version
pair or establish agreement between running products.

## Check the inputs

Require two clean checkout roots and a fresh output directory. Compare
the unfiltered bytes of both draft directories and the complete tracked
Depot tree with the named Git revisions before building and before
reporting success. This includes the [inherited helpers](../0.1.0-draft.2/comparison-suite.md#contract-inputs).
The current draft gets an ordered digest per file. Use the Spurwerk
revision as the fixture revision. An ignored file or a change restored
between observations is outside this check.

```powershell
param(
    [Parameter(Mandatory)][string]$depot,
    [Parameter(Mandatory)][string]$spurwerkCommit,
    [Parameter(Mandatory)][string]$depotCommit
)
$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion -ne [version]'7.7.1') { throw 'Expected PowerShell 7.7.1' }
if (![IO.Path]::IsPathFullyQualified($depot)) { throw 'Absolute Depot root required' }
$work = $PSScriptRoot
$spurwerk = $PWD.Path
$depot = (Resolve-Path -LiteralPath $depot).Path
$contract = Join-Path $spurwerk 'docs/spec/depot/0.1.0-draft.3'
$legacy = Join-Path $spurwerk 'docs/spec/depot/0.1.0-draft.2'
$outputRoot = Join-Path $work 'draft3-results'
$trial = Join-Path $outputRoot 'scratch'
foreach ($repo in $depot, $spurwerk) {
    $relative = [IO.Path]::GetRelativePath($repo, $work)
    if ($relative -eq '.' -or (![IO.Path]::IsPathRooted($relative) -and
        !$relative.StartsWith('..' + [IO.Path]::DirectorySeparatorChar, [StringComparison]::Ordinal))) {
        throw 'Keep the trial outside both checkouts'
    }
}
if ($env:SPWK_RESTART_FIXTURE) { throw 'Unexpected interruption marker' }
$env:CARGO_NET_OFFLINE = 'true'
$env:RUSTFLAGS = '-D warnings'
$env:RUSTDOCFLAGS = '-D warnings'
$env:CARGO_TARGET_DIR = Join-Path $outputRoot 'model'

function Get-PairEvidence {
    if ((Get-ReviewedHead $spurwerk) -cne $spurwerkCommit -or
        (Get-ReviewedHead $depot) -cne $depotCommit) { throw 'Unexpected revision' }
    $service = @(Get-VerifiedPaths $depot $depotCommit)
    $prior = @(Get-VerifiedPaths $legacy $spurwerkCommit)
    $current = @(Get-ContractDigests $contract $spurwerkCommit)
    $schema = (Get-FileHash -LiteralPath (Join-Path $work 'oas.json') -Algorithm SHA256).Hash
    $procedure = (Get-FileHash -LiteralPath $PSCommandPath -Algorithm SHA256).Hash
    "Spurwerk $spurwerkCommit Depot $depotCommit"
    "Tracked files: $($service.Count) Depot, $($prior.Count) inherited, $($current.Count) draft.3"
    "OpenAPI schema $schema"
    "Procedure $procedure"
    $current
}
```

## Assemble the models

The [earlier authorisation module](../0.1.0-draft.2/authorisation-trial.md#reproduction)
supplies decoded fields and six base tests. No Cargo invocation builds
the draft.2 wire package. Add the [draft.3 replies](reply-checks.md),
[signing limit](signing-checks.md) and [fresh pairing cases](recovery-checks.md).
Separate the Depot and client target directories. The two checkouts
exchange only checked synthetic observations.

```powershell
$before = @(Get-PairEvidence)
$null = New-Item -ItemType Directory -Path $outputRoot
foreach ($folder in 'src','tests/save') {
    $null = New-Item -ItemType Directory -Path (Join-Path $trial $folder)
}
$base = $legacy
[IO.File]::WriteAllText((Join-Path $trial Cargo.toml), (Get-ExampleBlock authorisation-trial toml))
[IO.File]::WriteAllText((Join-Path $trial Cargo.lock), (Get-ExampleBlock authorisation-trial toml 1))
$source = [IO.File]::ReadAllText((Join-Path $legacy 'wire-check/src/authorisation.rs'))
$library = $source.TrimEnd() + [char]10 + [char]10 + 'mod responses;' + [char]10
[IO.File]::WriteAllText((Join-Path $trial 'src/lib.rs'), $library)
New-ExampleModule save-trial save
Add-ExampleModule save outcome outcome-comparison
Add-ExampleModule save/outcome queue queue-comparison
Add-ExampleModule save challenge challenge-trial
Add-ExampleModule save/challenge joint challenge-comparison

$base = $contract
Add-ExampleModule save/challenge signing signing-checks
Add-ExampleModule save/challenge inventory inventory-replies
Add-ExampleModule save/queue recovery recovery-checks
New-ExampleModule recovery-cases save/recovery_cases
New-ExampleModule collection-cases save/collection_cases
[IO.File]::WriteAllText((Join-Path $trial 'src/responses.rs'), (Get-ExampleBlock reply-checks rust))
[IO.File]::WriteAllText((Join-Path $trial 'src/response_cases.rs'), (Get-ExampleBlock reply-cases rust))
```

The assembled procedure next verifies [outcome access](../0.1.0-draft.2/outcome-comparison.md),
[proof retries](../0.1.0-draft.2/challenge-comparison.md) and the original
and [recovered queues](collection-cases.md#journal-comparison). Only
the checked journal can supply the [interruption trial](restart-checks.md).

## Require all cases

Check 11 library tests and 41 integration tests with no ignored or
filtered tests. The 11 include the six base tests. Require all sixteen
writer exits and the damaged fixture. Compare the inventory responses,
[proof binding](request-checks.md), [inventory challenges](inventory-controls.md),
[decoded OAuth replies](reply-cases.md)
and [service decisions](pairing-checks.md) separately. Require all
[12,000 polling and 480 grant decisions](device-states.md) from the
same pair of revisions. The grant checks use the current device profile.

```powershell
Add-ExampleModule save/queue restart restart-checks
New-ExampleModule checkpoint-cases save/checkpoint
Test-LocalPackage $trial model '11,41,0'
$folders = @(Get-ChildItem -LiteralPath $trial -Directory -Filter 'interruption-*')
if ($folders.Count -ne 17) { throw 'Incomplete interruption evidence' }
'Checked 16 writer exits and the damaged fixture.'
Test-Profile
$env:CARGO_TARGET_DIR = Join-Path $outputRoot 'depot'
Test-Pairing
```

## Record the result

Accept the comparison only on successful exit with the final line
below. Retain the source revisions, procedure and schema digests, ordered
file digests and case results. Exclude local paths and raw Cargo logs
from any external report. Apply the [release evidence procedure](../0.1.0-draft.2/delivery-checks.md#publishing-evidence-for-a-tested-pair)
separately before publishing any compatibility claim.

```powershell
$after = @(Get-PairEvidence)
if (![string]::Equals(($before -join [char]10), ($after -join [char]10), [StringComparison]::Ordinal)) {
    throw 'Input or revision drift'
}
$after
'Completed the isolated 0.1.0-draft.3 comparison.'
```

## Trial evidence

On 23 December 2026 on Windows x86-64, the assembled procedure was
tested against Spurwerk `9984167381e67b1edde1f56f82276ae4368cbe76d527ff21ef2d75f3cb9e957c`
and Depot `0d8bb218c135b7ab18a9e7214d5d6f9614a29337f6ba8ebad2f05830145db89d`
before adding these instructions. All 46 tests passed. Both queue
comparisons matched 200 receipts each. The clients agreed with the
reference on 96 proof challenge sequences. The run matched 792 response
cases, 14 pairing decisions and 28 renewal decisions. It checked the
15 operations and 38 inventory examples.

The first run refused a working file with mixed line endings even
though the checkout appeared clean. A separate checkout of the same
commit matched the tracked bytes. Both wrong revisions, a nested root,
an inherited child marker and reuse of the results directory were refused.
All five [preparation controls](comparison-setup.md#review-changes) failed
as intended. The intact copy reproduced the expected procedure digest.

Checked Git for Windows 2.56.1, Cargo 1.100.1 and PowerShell 7.7.1 on that
date against [tree listings](https://git-scm.com/docs/git-ls-tree),
[unfiltered hashing](https://git-scm.com/docs/git-hash-object),
[Cargo tests](https://doc.rust-lang.org/cargo/commands/cargo-test.html)
and [file hashes](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/get-filehash).
Repeat on any input change. Independent validation of raw draft.3
messages, signature verification, production storage, real clients and
cross-platform review remain separate.
