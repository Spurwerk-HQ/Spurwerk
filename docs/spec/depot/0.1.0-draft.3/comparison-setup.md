# Prepare the draft.3 comparison

> **Doc type:** Living spec — offline comparison for draft.3. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run and scope](comparison-suite.md) · [Checks by topic](checks.md)

## Inputs

Use a fresh PowerShell 7.7.1 process on Windows x86-64 at the root of
the reviewed Spurwerk checkout. For a joint run use a second reviewed checkout for Depot.
Prefer detached worktrees of both commits. Do not mix line endings or
replace local work to make a run pass. All modes require Rust 1.101.0 with rustfmt and Clippy,
the locked Cargo cache, cargo-deny and a local advisory database.
Prepare them [before the run](../0.1.0-draft.2/wire-check/README.md#reproduce).
The [dependency approval](../../../plan/04-architecture.md#11-native-code-exception-register)
covers this isolated comparison until the next version change or I0 completion,
whichever comes first.
No dependency is installed here.

Keep the checkouts, compiler, build configuration and private scratch
area under the control of the reviewer throughout. Set `$work` to an
empty absolute temporary directory outside both checkouts. Point
`TEMP` and `TMP` there. Set `$spurwerkCommit` to the reviewed 64-digit
revision ID. For contract and joint runs place the [pinned schema](checks.md)
there as `oas.json`. Only the joint run needs `$depot` set to the absolute
Depot root and `$depotCommit` set to its reviewed 64-digit revision ID.

Read the [interruption test precautions](restart-checks.md#reproduction).
The comparison builds Rust examples from Markdown and executes commands
from the reviewed checkouts. Verify all examples and scripts before use.
The hashes identify inputs. Trust in their origin requires separate review.

## Assemble for inspection

Save this block alone as `prepare.ps1` in `$work`. It selects the complete
checks, ten model and thirteen inventory calls and named functions from the [previous comparison](../0.1.0-draft.2/comparison-suite.md)
and the [current procedure](comparison-suite.md). It checks the assembled
UTF-8 bytes before creating a new file. No extracted command runs during
preparation. Keep the two scripts outside the project.

```powershell
$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion -ne [version]'7.7.1') { throw 'Expected PowerShell 7.7.1' }
$contract = (Resolve-Path -LiteralPath 'docs/spec/depot/0.1.0-draft.3').Path
$legacy = (Resolve-Path -LiteralPath 'docs/spec/depot/0.1.0-draft.2').Path

function Get-Sections($Folder, $Document, $Count) {
    $source = [IO.File]::ReadAllText((Join-Path $Folder "$Document.md"))
    $blocks = [regex]::Matches($source.Replace([string][char]13,''), '(?ms)^\x60{3}powershell\n(.*?)\n^\x60{3}$')
    if ($blocks.Count -ne $Count) { throw "Unexpected sections in $Document" }
    foreach ($block in $blocks) { $block.Groups[1].Value }
}

function Get-Statements([string]$Source) {
    $errors = $null
    $ast = [Management.Automation.Language.Parser]::ParseInput($Source, [ref]$null, [ref]$errors)
    if ($errors.Count) { throw 'Invalid source' }
    $ast.EndBlock.Statements
}

function Get-Helpers([string]$Source, [string[]]$Names) {
    $statements = @(Get-Statements $Source)
    foreach ($name in $Names) {
        $items = @($statements | Where-Object {
            $_ -is [Management.Automation.Language.FunctionDefinitionAst] -and $_.Name -ceq $name
        })
        if ($items.Count -ne 1) { throw "Expected one helper $name" }
        $items[0].Extent.Text
    }
}

function Get-ClientComparisons([string]$Source, [ValidateSet('model','wire')][string]$Project) {
    $cases = @(Get-Statements $Source | Where-Object {
        $_.Extent.Text -cmatch "^Compare-ClientCase [a-z-]+ $Project "
    })
    $expected = if ($Project -ceq 'model') { 10 } else { 13 }
    if ($cases.Count -ne $expected) { throw "Incomplete $Project comparisons" }
    foreach ($case in $cases) {
        $case.Extent.Text.Replace(' wire record_retry ', ' wire record_values ')
    }
}

$common = @(Get-Sections $legacy comparison-suite 6)
$traces = @(Get-Sections $legacy comparison-checks 8)
$device = @(Get-Sections $legacy authorisation-checks 5)
$states = @(Get-Sections $contract device-states 3)
$checks = @(Get-Sections $contract state-checks 4)
$controls = @(Get-Sections $contract inventory-controls 2)
$delivery = @(Get-Sections $legacy delivery-checks 2)
$matrix = @(Get-Sections $contract delivery-checks 2)
$run = @(Get-Sections $contract comparison-suite 4)
$sections = @(
    $run[0]
    Get-Helpers $common[0] Get-ReviewedHead
    Get-Helpers $common[1] Get-VerifiedPaths,Get-ContractDigests
    Get-Helpers $common[4] Compare-ClientCase,Get-ReceiptHash,Assert-ReceiptRecovery,Get-DocumentDeclaration
    Get-Helpers $common[5] Assert-SuiteTotals,Test-LocalPackage,Assert-DepotReport
    Get-Helpers $traces[1] Write-DepotSample
    $traces[0]
    'function Test-Profile([string]$uploadTrace) {'
    Get-Sections $contract checks 2
    Get-Sections $contract exchange-checks 1
    $checks[2]
    $controls[0]
    'if ($paired) {'
    $controls[1]
    '}'
    Get-Sections $contract request-checks 2
    Get-Sections $contract proof-shape 1
    'if ($paired) {'
    Get-Sections $contract upload-progress 1
    '}'
    Get-Sections $contract reply-checks 1
    'if ($paired) {'
    Get-Sections $contract reply-cases 1
    '}'
    '}'
    'function Test-GrantStates($profile) {'
    $device[1]
    $device[3]
    $device[4]
    $states[0]
    Get-Sections $contract polling-capacity 1
    $states[1]
    $traces[6]
    $traces[7]
    '}'
    'function Test-Pairing {'
    Get-Sections $contract pairing-checks 2
    $states[2]
    '}'
    'function Test-VersionPairs {'
    'function Get-BaseRequirements($milestone) {'
    Get-Helpers $delivery[1] Get-DepotRequirements
    'Get-DepotRequirements $milestone'
    '}'
    Get-Helpers $delivery[1] Test-DepotPair
    $matrix[0]
    $matrix[1]
    '}'
    Get-Helpers (Get-Sections $contract exchange-checks 1) Get-ExchangeExample
    'function New-InventoryWorkspace {'
    Get-Helpers $common[2] Get-ExampleBlock
    '$base = $contract'
    $checks[3]
    '}'
    (Get-Sections $contract stdin-check 2)[1]
    $run[1]
    'if ($paired) {'
    $common[2]
    $common[3]
    $checks[0]
    Get-Sections $legacy queue-comparison 1
    Get-Sections $contract collection-cases 1
    Get-Sections $contract restart-checks 1
    Get-ClientComparisons $common[4] model
    '$wire = $inventoryTrial'
    Get-ClientComparisons $common[4] wire
    $checks[1]
    $run[2]
    '}'
    $run[3]
)
$bytes = [Text.Encoding]::UTF8.GetBytes(($sections -join [char]10) + [char]10)
$hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
$expected = '9B365B6ABA1F5E38FC1DEEACD5E518F34F19EDF9E4C40BA0B8D038D8AE49B51A'
if ($hash -cne $expected) { throw "Unexpected comparison $hash" }
$file = Join-Path $PSScriptRoot 'compare-draft3.ps1'
$stream = [IO.File]::Open($file, 'CreateNew', 'Write')
try { $stream.Write($bytes) } finally { $stream.Dispose() }
if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -cne $expected) { throw 'Written bytes' }
"Prepared $file with SHA-256 $hash"
```

## Run

Run `& (Join-Path $work 'prepare.ps1')` from the Spurwerk root. Inspect
the resulting script. Run the next block only after review. Use a fresh
scratch directory for every run. Remove the disposable outputs and
worktrees after recording the results.

For a standalone check, keep the hash and exit checks below. Replace
only the invocation with the corresponding command in the table.
Neither standalone mode reads a Depot checkout. No mode accepts external
messages. Only a joint run can provide evidence for a pair of revisions.

| Scope | Invocation | Required result |
|---|---|---|
| Rust fixtures without the OpenAPI schema | `& $file -FixturesOnly -spurwerkCommit $spurwerkCommit` | `Completed the isolated 0.1.0-draft.3 fixtures only.` |
| [Contract and schema checks](comparison-suite.md#standalone-contract-check) | `& $file -ContractOnly -spurwerkCommit $spurwerkCommit` | `Completed the isolated 0.1.0-draft.3 contract only.` |
| Both projects | Use the block unchanged | `Completed the isolated 0.1.0-draft.3 comparison.` |

```powershell
$ErrorActionPreference = 'Stop'
$file = Join-Path $work 'compare-draft3.ps1'
if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -cne
    '9B365B6ABA1F5E38FC1DEEACD5E518F34F19EDF9E4C40BA0B8D038D8AE49B51A') { throw 'Comparison changed' }
& $file -depot $depot -spurwerkCommit $spurwerkCommit -depotCommit $depotCommit
if ($LASTEXITCODE) { throw 'Comparison failed' }
```

## Review changes

On any input change review the diff before recomputing the script
digest. Inspect both the order and the full commands. Repeat the
negative controls in a disposable copy. Remove a block, add one,
substitute another, swap adjacent blocks and reduce an expected test
count. Also remove the Collection module and then restore it with one
expected test instead of two. Omit each download module and change
the digest input or receipt test count separately. Omit the shared receipt
reader, each receipt module and the paired cases, then change their
digests in separate runs. Omit each page module,
change its digest and lower the inventory test count. Omit each of the
read and write fixture modules and change their digests separately.
Omit the upload progress module, change its digest and remove its joint
comparison separately. Omit each proof module and change each digest
in separate runs. Omit the dispatch module, move it to the wrong parent and reduce its
expected test count in three separate trials. Remove the second
page comparison or switch its project. Omit the receipt access call,
change its project or substitute a read-only kind for the split. Remove each inherited inventory call or change its
project and verify that preparation stops. Each change must fail before creating an
executable comparison.
Omit the contract call, each of the two inventory control blocks and the
schema digest line separately. Swap the two standalone success messages.
Remove the standard input call and change its expected count in separate trials.
Restore the original text and reproduce the reviewed digest. Keep
the expected hash in both blocks in step.
