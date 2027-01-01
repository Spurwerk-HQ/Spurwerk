# Prepare the joint offline comparison

> **Doc type:** Living reference — archived procedure for draft.2. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

Corrected 2027-01-01. For R-COL-11 to R-COL-13 use the
[current draft.3 procedure](../0.1.0-draft.3/comparison-setup.md).
The instructions below document the [archived draft.2 comparison](https://github.com/Spurwerk-HQ/Spurwerk/tree/37dbdffdb01ecac8deef3e352272e7022d5e363b54edf5c3b3cfb8ad1b02cec2/docs/spec/depot/0.1.0-draft.2).
Only that revision was used to reproduce the historical digest here.
The [shared helpers](comparison-suite.md#preparation) changed with Rust 1.101.0.
Combining them with the old preparation block fails the digest check.
Do not replace the historical digest or run draft.2 separately without
[explicit approval](wire-check/README.md#reproduce).

The archived procedure collects the same
24 PowerShell blocks from eight documents for each reviewer. It writes one
local file for inspection. Preparing the file runs no extracted commands.

## Prepare

Start a fresh PowerShell 7.7.1 session at the root of the reviewed Spurwerk
checkout. Use the [isolated environment](comparison-suite.md#preparation).
Save only the block below as `prepare.ps1` in the empty temporary directory
designated by `$work` outside both repositories. Review that file. Run
`& (Join-Path $work 'prepare.ps1')` from the Spurwerk root.

```powershell
$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion -ne [version]'7.7.1') { throw 'Expected PowerShell 7.7.1' }
$draft = (Resolve-Path -LiteralPath 'docs/spec/depot/0.1.0-draft.2').Path

function Get-ComparisonBlocks([string]$Document, [int]$Count) {
    $source = Get-Content -LiteralPath (Join-Path $draft "$Document.md") -Raw -Encoding utf8
    $pattern = '(?ms)^\x60{3}powershell\n(.*?)\n^\x60{3}$'
    $blocks = [regex]::Matches($source.Replace("`r`n", "`n"), $pattern)
    if ($blocks.Count -ne $Count) { throw "Unexpected number of blocks in $Document" }
    foreach ($block in $blocks) { $block.Groups[1].Value }
}

$trace = @(Get-ComparisonBlocks comparison-checks 8)
$schemas = @(Get-ComparisonBlocks checks 10)
$records = @(Get-ComparisonBlocks record-checks 3)
$sections = @(
    'param('
    '    [Parameter(Mandatory)][string]$depot,'
    '    [Parameter(Mandatory)][string]$outputRoot'
    ')'
    '$ErrorActionPreference = ''Stop'''
    $trace[0]
    $schemas[0,3,5]
    'function Test-DepotDevices([string]$service) {'
    Get-ComparisonBlocks authorisation-checks 5
    Get-ComparisonBlocks admission-checks 2
    $trace[7]
    '}'
    $records[0]
    'function Test-DepotRecords([string]$calendar) {'
    $records[1,2]
    $trace[5]
    Get-ComparisonBlocks custom-checks 1
    '}'
    'function Test-DepotMatrices {'
    @(Get-ComparisonBlocks delivery-checks 2)[1]
    '}'
    Get-ComparisonBlocks comparison-suite 6
)
$bytes = [Text.Encoding]::UTF8.GetBytes(($sections -join [char]10) + [char]10)
$expected = '898CE0A8D8B9254A861DD8F6B7D012E16121430A7CBAFC3F5322E4BD88E90E59'
$actual = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
if ($actual -cne $expected) { throw 'Comparison differs from the reviewed procedure' }
$path = Join-Path $PSScriptRoot 'compare-depot.ps1'
$stream = [IO.File]::Open($path, 'CreateNew', 'Write')
try { $stream.Write($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }
if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -cne $expected) {
    throw 'Written comparison differs from the reviewed procedure'
}
"Prepared $path with SHA-256 $actual"
```

## Inspect and run

Inspect `compare-depot.ps1` in the same directory and verify its
[SHA-256](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/get-filehash)
against the reviewed value above. Use the absolute
path of the reviewed Depot checkout for `$depot`. Run the following
from the same Spurwerk root with a fresh results directory.

```powershell
$comparison = Join-Path $work 'compare-depot.ps1'
$outputRoot = Join-Path $work 'results'
& $comparison -depot $depot -outputRoot $outputRoot
```

Check the [required results](comparison-suite.md#check-completeness) and
the two revisions before accepting the report. Keep both checkouts and
the temporary directory private and unchanged for the duration. Never
evaluate the Markdown directly. Remove the temporary work after review.

## Reviewing changes

The digest covers UTF-8 bytes without a byte order mark, LF line endings
and one final LF. It includes the parameter list and both function wrappers.
The procedure selects whole blocks using zero-based indices
within each document. Review each change against its source and the expected decisions
before updating the digest. A different digest stops preparation before
file creation. The digest detects a different procedure. It cannot establish
the trustworthiness of a checkout or validate the Rust examples by itself.
Keep the [separate input checks](comparison-suite.md#contract-inputs).

| Source | Selected blocks |
|---|---|
| [Trace comparison](comparison-checks.md#run-both-comparisons) | 0 for shared functions, 7 for device history and 5 for dates |
| [Schema checks](checks.md#offline-validator) | 0 for examples, 3 for problems and 5 for stock |
| [Device checks](authorisation-checks.md#forms-and-endpoints) | All five |
| [Admission checks](admission-checks.md#response-checks) | Both |
| [Record checks](record-checks.md#record-value-helpers) | 0 for shared helpers, 1 and 2 inside the record check |
| [Custom fields](custom-checks.md#full-message-check) | The sole block |
| [Version pairs](delivery-checks.md#offline-completeness-check) | 1 for the three synthetic milestone matrices |
| [Comparison](comparison-suite.md) | All six |

On 22 December 2026 the prepared file matched the independently assembled
reference byte for byte on Windows x86-64. In disposable copies add a space
to each selected block in turn, then remove and duplicate the first block
in each document separately. All 40 cases stopped before file creation.
Changing surrounding prose and using CRLF gave the same prepared bytes.
[CreateNew](https://learn.microsoft.com/en-us/dotnet/api/system.io.filemode)
preserved an existing marker file. Repeat these controls when preparation
changes.
