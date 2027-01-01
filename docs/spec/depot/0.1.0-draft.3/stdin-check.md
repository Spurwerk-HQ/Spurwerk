# Standard input for the draft.3 structure check

> **Doc type:** Living spec — isolated comparison for #124. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

Both projects can use the same [Cargo example](stdin-check.rs) for
synthetic messages in the [temporary workspace](comparison-setup.md).
Supply one UTF-8 object through a pipe, close it and wait for the exit
status. Use only a trusted, finite producer. Input can block until EOF
or the first excess byte. Pass no arguments. Never use live data.

The [reader](../0.1.0-draft.2/wire-check/src/wire.rs) limits the body to
1 MiB including whitespace, with at most 16 nested containers, 26 members
per object and 128 elements per array. It checks decoded names for
duplicates and refuses trailing values. The size limit covers input bytes.
It gives no bound on total parser memory. Only the generic envelope is
checked. Even `{}` passes. Keep schema, exact numbers, authorisation and
operation checks separate. This grants no permission for external input.

The example writes one fixed JSON line to standard output. It does not
log, save or echo the message. Require both a zero exit status and
`{"structure":"valid"}`. Any other combination fails, including a missing
result. Failure values are `invalid`, `too-large`, `read-error` and `usage`.
The last covers a terminal or extra arguments.

## Run one example

After the [comparison](comparison-suite.md), from the Spurwerk root with
the same `$work`, run this PowerShell 7.7.1 example. The text pipeline
adds a line ending which counts towards the limit. Use a binary pipe for
exact boundary cases.

```powershell
$results = Join-Path $work 'draft3-results'
$manifest = Join-Path $results 'inventory/wire-check/Cargo.toml'
$target = Join-Path $results 'wire'
$sample = 'docs/spec/depot/0.1.0-draft.3/examples/create.json'
$result = @(Get-Content -Raw -Encoding utf8 -LiteralPath $sample -ErrorAction Stop |
    cargo +1.101.0 run --quiet --locked --offline --manifest-path $manifest `
        --target-dir $target --example stdin-check 2>&1)
if ($LASTEXITCODE -or $result.Count -ne 1 -or $result[0] -isnot [string] -or
    $result[0] -cne '{"structure":"valid"}') { throw 'Structure check failed' }
$result
```

## Comparison checks

Run the six unit tests separately. Also require the four example objects
and two refusals to give the expected status and only the fixed output.

```powershell
function Test-StandardInput {
    Push-Location -LiteralPath $inventoryTrial
    try {
        $target = Join-Path $outputRoot 'wire'
        $options = @('--locked','--offline','--target-dir',$target,'--example','stdin-check')
        $log = cargo +1.101.0 test @options
        if ($LASTEXITCODE) { throw 'Standard input tests' }
        Assert-SuiteTotals stdin-check $log '6'
        function Assert-ObjectResult([string]$Body, [int]$Code, [string]$Expected) {
            $lines = @($Body | cargo +1.101.0 run --quiet @options 2>&1)
            if ($LASTEXITCODE -ne $Code -or $lines.Count -ne 1 -or
                $lines[0] -isnot [string] -or $lines[0] -cne $Expected) {
                throw 'Unexpected standard input result'
            }
        }
        foreach ($name in 'create','device','document','nonce') {
            $body = [IO.File]::ReadAllText((Join-Path $contract "examples/$name.json"))
            Assert-ObjectResult $body 0 '{"structure":"valid"}'
        }
        Assert-ObjectResult '{"a":1,"\u0061":2}' 1 '{"structure":"invalid"}'
        Assert-ObjectResult '{}{}' 1 '{"structure":"invalid"}'
        'Standard input passed four examples and two refusals.'
    } finally { Pop-Location }
}
```
