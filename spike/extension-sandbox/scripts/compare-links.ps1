<#
.SYNOPSIS
Runs scenarios over the local socket and over the standard streams at the same time, so that both
see the same load, and writes the results as provisional.
.PARAMETER Runs
Scenarios with their arguments, for example 'start ext-1_1.wasm 5'.
.PARAMETER Repeat
How often each scenario runs.
#>
param([Parameter(Mandatory)] [string[]] $Runs, [int] $Repeat = 1)
$root = Split-Path $PSScriptRoot
$program = Join-Path $root 'target\release\spwk-spike-sandbox.exe'
foreach ($run in $Runs) {
    foreach ($round in 1..$Repeat) {
        $started = foreach ($link in 'socket', 'pipes') {
            $file = Join-Path $root "results\link-$($run -replace '[^\w-]+', '-')-$link-$round.md"
            $process = Start-Process $program -ArgumentList ($run -split ' ') -PassThru -NoNewWindow -RedirectStandardOutput $file -Environment @{ SPWK_SPIKE_LINK = $link }
            $null = $process.Handle
            [pscustomobject]@{ Process = $process; File = $file }
        }
        foreach ($one in $started) {
            $one.Process.WaitForExit()
            Add-Content $one.File "`nProvisional run on a busy machine, not in the reference profile; exit code $($one.Process.ExitCode)."
        }
    }
}