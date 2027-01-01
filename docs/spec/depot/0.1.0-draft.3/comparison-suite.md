# Joint offline comparison for draft.3

> **Doc type:** Living spec — offline comparison for draft.3. Last reviewed: 2027-01-01.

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

Use a fresh output directory. Each standalone run checks the Spurwerk
revision and both draft directories. For the joint run
require two clean checkout roots. Compare
the unfiltered bytes of both draft directories and the complete tracked
Depot tree with the named Git revisions before building and before
reporting success. This includes the [inherited helpers](../0.1.0-draft.2/comparison-suite.md#contract-inputs).
The current draft gets an ordered digest per file. Use the Spurwerk
revision as the fixture revision. An ignored file or a change restored
between observations is outside this check.

```powershell
param(
    [Parameter(Mandatory)][string]$spurwerkCommit,
    [Parameter(Mandatory, ParameterSetName='Pair')][string]$depot,
    [Parameter(Mandatory, ParameterSetName='Pair')][string]$depotCommit,
    [Parameter(Mandatory, ParameterSetName='Fixtures')][switch]$FixturesOnly,
    [Parameter(Mandatory, ParameterSetName='Contract')][switch]$ContractOnly
)
$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion -ne [version]'7.7.1') { throw 'Expected PowerShell 7.7.1' }
if ($PSCmdlet.ParameterSetName -eq 'Fixtures' -and !$FixturesOnly) { throw 'Expected fixture mode' }
if ($PSCmdlet.ParameterSetName -eq 'Contract' -and !$ContractOnly) { throw 'Expected contract mode' }
$paired = $PSCmdlet.ParameterSetName -eq 'Pair'
$work = $PSScriptRoot
$spurwerk = $PWD.Path
$roots = @($spurwerk)
if ($paired) {
    if (![IO.Path]::IsPathFullyQualified($depot)) { throw 'Absolute Depot root required' }
    $depot = (Resolve-Path -LiteralPath $depot).Path
    $roots += $depot
}
$contract = Join-Path $spurwerk 'docs/spec/depot/0.1.0-draft.3'
$legacy = Join-Path $spurwerk 'docs/spec/depot/0.1.0-draft.2'
$outputRoot = Join-Path $work 'draft3-results'
$trial = Join-Path $outputRoot 'scratch'
foreach ($repo in $roots) {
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
    if ((Get-ReviewedHead $spurwerk) -cne $spurwerkCommit) { throw 'Unexpected revision' }
    $prior = @(Get-VerifiedPaths $legacy $spurwerkCommit)
    $current = @(Get-ContractDigests $contract $spurwerkCommit)
    $procedure = (Get-FileHash -LiteralPath $PSCommandPath -Algorithm SHA256).Hash
    if (!$paired) {
        "Spurwerk $spurwerkCommit"
        "Tracked files: $($prior.Count) inherited, $($current.Count) draft.3"
    } else {
        if ((Get-ReviewedHead $depot) -cne $depotCommit) { throw 'Unexpected revision' }
        $service = @(Get-VerifiedPaths $depot $depotCommit)
        "Spurwerk $spurwerkCommit Depot $depotCommit"
        "Tracked files: $($service.Count) Depot, $($prior.Count) inherited, $($current.Count) draft.3"
    }
    if (!$FixturesOnly) {
        $schema = (Get-FileHash -LiteralPath (Join-Path $work 'oas.json') -Algorithm SHA256).Hash
        "OpenAPI schema $schema"
    }
    "Procedure $procedure"
    $current
}
```

## Assemble the models

The [earlier authorisation module](../0.1.0-draft.2/authorisation-trial.md#reproduction)
supplies decoded fields and six base tests. Use the [six inventory test targets](state-checks.md#inventory-comparisons)
in a separate temporary workspace. Add the [draft.3 replies](reply-checks.md),
[signing limit](signing-checks.md) and [fresh pairing cases](recovery-checks.md).
Check the [standard input example](stdin-check.md) in all three modes.
Separate the Depot and client target directories. The two checkouts
exchange only checked synthetic observations.

```powershell
$before = @(Get-PairEvidence)
$null = New-Item -ItemType Directory -Path $outputRoot
$inventoryTrial = New-InventoryWorkspace
Test-LocalPackage $inventoryTrial wire '68,3,2,101,3,3,2,0'
Test-StandardInput
$base = $legacy
$wire = Join-Path $legacy 'wire-check'
if ($ContractOnly) { Test-Profile }
```

Use the [model and service checks](state-checks.md) for all 39 service
results. The assembled procedure next verifies [outcome access](../0.1.0-draft.2/outcome-comparison.md),
[proof retries](../0.1.0-draft.2/challenge-comparison.md) and the original
and [recovered queues](collection-cases.md#journal-comparison). Only
the checked journal can supply the [interruption trial](restart-checks.md).

## Standalone contract check

Use [contract mode](comparison-setup.md#run) to check the contract without
a Depot checkout. It runs the same 182 Rust fixture tests, six standard input tests
and six process checks, then verifies
the pinned local OpenAPI schema before validation. Check the 15 operations,
OAuth responses, inventory refusals, the four current examples and the
[38 inherited examples](exchange-checks.md). Compare 378 request decisions
and 512 coordinate decisions against the Rust results. Record the schema
digest before and after the checks. The command produces neither a Depot
revision nor a compatibility result.

On 24 December 2026 on Windows x86-64, all 13 contract reports passed.
Only the wire build and inventory workspace appeared in the results
directory. Repeat with no schema and with `{}` in its place. Each must
fail. Reject an explicitly false switch, both switches together and
either switch alongside a Depot revision and checkout. Each of the five
invalid selections failed before building. Checked PowerShell 7.7.1 against
[parameter sets](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_parameter_sets)
and [Test-Json](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/test-json).

## Require all cases

Check 12 library tests and 107 integration tests with no ignored or
filtered tests. Include six [callback checks](dispatch-cases.md) for
the outstanding send. Also require 14 [envelope tests](state-checks.md#json-envelope-checks)
and 114 inventory tests across six targets, including eight
[read envelope checks](raw-reads.md), eight [field checks](read-cases.md)
and eight [write checks](raw-writes.md). Fourteen [sequence tests](page-cases.md)
include a second comparison of the [160 page decisions](page-matrix.md).
The record target includes four
[receipt budget checks](receipt-fields.md#token-limits-before-decoding),
seven [mutation receipt checks](raw-receipts.md), seven [upload checks](raw-uploads.md)
and nine [request and response checks](write-receipts.md). Compare
[48 decisions on record access](write-receipts.md#record-access) for
both direct responses and lookups in the joint run.
The fixture run also checks
eight [OAuth replies](raw-replies.md), nine [inventory refusals](raw-inventory.md),
eight [upload progress checks](upload-progress.md),
four [OpenAPI checks](surface.md), four [request checks](request-checks.md#independent-request-comparison),
four [proof structure tests](proof-shape.md), five [proof input tests](proof-input.md)
and the same twelve library tests. Only the joint run
checks the integration model and service agreement. The seven additional
[download cases](download-cases.md) check fields against the same 13
response bodies, including a replacement after a change of version.
The 12 include the six base tests. The two
[Collection tests](checks.md#local-purchase-data) check extension
visibility before and after editing a retained value. Require all sixteen
writer exits and the damaged fixture. Compare the inventory responses,
[exchange examples and rejection controls](exchange-checks.md),
[378 request decisions](request-checks.md#independent-request-comparison),
[512 coordinate decisions](proof-shape.md#coordinate-comparison),
[27 upload positions and conflicts plus six lifetime observations](upload-progress.md#joint-comparison),
[inventory challenges](inventory-controls.md),
[decoded OAuth replies](reply-cases.md)
and [service decisions](pairing-checks.md) separately. Require all
[12,000 polling, 84 inactivity and 480 grant decisions](device-states.md) and
[40,040 polls with proof reservations](polling-capacity.md) from the same
pair of revisions. Check the [version-pair matrices](delivery-checks.md)
against this draft and both source revisions.

```powershell
$null = New-Item -ItemType Directory -Path (Join-Path $trial 'tests/receipt')
Add-ExampleModule receipt ranges download-fields
Add-ExampleModule receipt download download-cases
$digest = 'sha-256=:' + [Convert]::ToBase64String([Convert]::FromHexString((Get-ReceiptHash 'abcdef'))) + ':'
[IO.File]::WriteAllText((Join-Path $trial 'digest.txt'), $digest)
Add-ExampleModule save/queue restart restart-checks
New-ExampleModule checkpoint-cases save/checkpoint
New-ExampleModule checks disclosure
Test-LocalPackage $trial model '12,8,2,3,7,1,11,8,64,3,0'
$folders = @(Get-ChildItem -LiteralPath $trial -Directory -Filter 'interruption-*')
if ($folders.Count -ne 17) { throw 'Incomplete interruption evidence' }
'Checked 16 writer exits and the damaged fixture.'
Test-Profile $observed['upload-recovery']
$env:CARGO_TARGET_DIR = Join-Path $outputRoot 'depot'
Test-Pairing
Assert-Samples
Assert-DepotReport matrix @('Checked 185 M2, 200 M6 and 385 M9 synthetic rows in both orders.') @(Test-VersionPairs)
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
if ($FixturesOnly) {
    'Completed the isolated 0.1.0-draft.3 fixtures only.'
} elseif ($ContractOnly) {
    'Completed the isolated 0.1.0-draft.3 contract only.'
} else {
    'Completed the isolated 0.1.0-draft.3 comparison.'
}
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
Repeat on any input change. Standalone validators for external messages,
signature verification, production storage, real clients and
cross-platform review remain separate.
