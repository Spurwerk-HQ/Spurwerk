# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Runs scenarios of the sandbox spike in the reference profile and rejects disturbed runs.

.DESCRIPTION
Waits until the eight logical processors are quiet, switches to the power scheme of the reference profile, limits the
spike and its children to the eight logical processors of the profile, and restores the scheme that
was active before. A run counts only if other programs used at most 15 % of these processors on
average, and is repeated otherwise. Each kept run adds its output
and one line on its conditions to results\<Name>-<run>.md.

.PARAMETER Runs
A list of runs, each a name, a program (plain or variant) and the scenario's arguments.

.PARAMETER Repeat
Runs to keep of each.

.PARAMETER Loaded
Measures at once on a busy machine: keeps the active power scheme, rejects nothing and marks the
results as provisional.

.PARAMETER WaitMinutes
How long to wait in total for a quiet machine.
#>
param(
    [Parameter(Mandatory)] [string[]] $Runs,
    [int] $Repeat = 3,
    [switch] $Loaded,
    [double] $WaitMinutes = 120
)

$ErrorActionPreference = 'Stop'
$scheme = 'acba4247-6240-4b4c-a279-d422ff1191e7'
$affinity = [IntPtr][int64]0x00FF0000
$mask = 16..23 | ForEach-Object { "0,$_" }
$spike = 'spwk-spike-sandbox'
# Share of the mask that other programs may use during a kept run.
$allowed = 0.15
$root = Join-Path $PSScriptRoot '..'
$results = Join-Path $root 'results'
$deadline = (Get-Date).AddMinutes($WaitMinutes)

function Get-Snapshot {
    $counters = Get-CimInstance Win32_PerfRawData_Counters_ProcessorInformation | Where-Object { $mask -contains $_.Name }
    [pscustomobject]@{
        Idle = ($counters | Measure-Object PercentProcessorTime -Sum).Sum
        Time = ($counters | Measure-Object Timestamp_Sys100NS -Average).Average
        Own = (Get-Process $spike -ErrorAction SilentlyContinue | Measure-Object { $_.TotalProcessorTime.Ticks } -Sum).Sum
    }
}

function Measure-Mask($a, $b) {
    $elapsed = $b.Time - $a.Time
    $busy = $mask.Count - ($b.Idle - $a.Idle) / $elapsed
    $own = [math]::Max(0, ($b.Own - $a.Own) / $elapsed)
    [pscustomobject]@{ Own = $own; Foreign = [math]::Max(0, $busy - $own) / $mask.Count }
}

function Wait-Quiet {
    while ($true) {
        $a = Get-Snapshot; Start-Sleep 3
        if ((Measure-Mask $a (Get-Snapshot)).Foreign -le $allowed) { return }
        if ((Get-Date) -gt $deadline) { throw 'The mask stayed busy.' }
        Start-Sleep 5
    }
}
foreach ($run in $Runs) {
    $name, $program, $arguments = $run -split ' '
    $folder = if ($program -eq 'variant') { 'target\variant\release' } else { 'target\release' }
    $exe = Join-Path $root "$folder\spwk-spike-sandbox.exe"
    $kept = 0
    while ($kept -lt $Repeat) {
        if (-not $Loaded) { Wait-Quiet }
        $null = (powercfg /getactivescheme) -match '([0-9a-f]{8}-[0-9a-f-]{27})'
        $previous = $Matches[1]
        $out = [IO.Path]::GetTempFileName()
        $frequency = 0
        try {
            if (-not $Loaded) { powercfg /setactive $scheme }
            Start-Sleep 1
            $p = Start-Process $exe $arguments -PassThru -WindowStyle Hidden -RedirectStandardOutput $out
            $p.ProcessorAffinity = $affinity
            $start = Get-Date
            $last = Get-Snapshot
            $shares = [System.Collections.Generic.List[double]]::new()
            while (-not $p.WaitForExit(1000)) {
                $now = Get-CimInstance Win32_PerfFormattedData_Counters_ProcessorInformation -Filter "Name='0,16'"
                $frequency = [math]::Max($frequency, $now.ProcessorFrequency)
                $next = Get-Snapshot
                $shares.Add((Measure-Mask $last $next).Foreign)
                $last = $next
            }
            $seconds = ((Get-Date) - $start).TotalSeconds
            $foreign = if ($shares.Count) { ($shares | Measure-Object -Average).Average } else { 0 }        } finally { if (-not $Loaded) { powercfg /setactive $previous } }
        $good = $Loaded -or $foreign -le $allowed -and $frequency -le 4300
        $line = '{0:N1} s, other programs used {1:P0} of the eight logical processors, highest frequency {2} MHz, processor time of the app {3:N1} s' -f $seconds, $foreign, $frequency, $p.TotalProcessorTime.TotalSeconds
        if ($good) {
            $kept++
            Get-Content $out | Set-Content (Join-Path $results "$name-$kept.md")
            Add-Content (Join-Path $results "$name-$kept.md") "`n$(if ($Loaded) { "Provisional run $kept on a busy machine, not in the reference profile" } else { "Run $kept in the reference profile" }): $line; exit code $($p.ExitCode)."
        }
        "$(Get-Date -Format HH:mm:ss) $name $(if ($good) { "kept $kept" } else { 'rejected' }): $line"
        Remove-Item $out
        if ((Get-Date) -gt $deadline) { throw 'Out of time.' }
    }
}