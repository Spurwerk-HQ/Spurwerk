# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Runs every configuration of the emergency-stop spike in the reference profile.

.DESCRIPTION
Calls the plan canvas spike's run-reference.ps1 once per configuration, which activates the
reference power scheme for the run, limits the process to cores 8 to 11 and restores the previous
scheme afterwards. Each run writes summary.txt, trials.csv, heartbeats.csv, profile.txt and
counters.csv to results\<name>.

.PARAMETER Only
Names of the configurations to run; all when empty.
#>
param(
    [string[]] $Only = @()
)

$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot '..\target\release\spwk-spike-emergency-stop.exe'
$out = Join-Path $PSScriptRoot '..\results'
$runner = Join-Path $PSScriptRoot '..\..\plan-canvas\windows\run-reference.ps1'

$watchdogs = @('--watchdog-trials', '10')
$load = @('--hogs', '16', '--watchdog-trials', '5')
$chosen = @('--design', 'handover', '--priority', 'highest', '--latch-timer', 'hires')
$runs = [ordered]@{
    'ref-single'                      = @('--design', 'single') + $watchdogs
    'ref-handover'                    = @('--design', 'handover') + $watchdogs
    'ref-mutex'                       = @('--design', 'mutex') + $watchdogs
    'ref-single-slow'                 = @('--design', 'single', '--peers', 'slow')
    'ref-handover-slow'               = @('--design', 'handover', '--peers', 'slow')
    'ref-mutex-slow'                  = @('--design', 'mutex', '--peers', 'slow')
    'ref-single-slow-unbounded'       = @('--design', 'single', '--peers', 'slow', '--window', 'none', '--trials', '50')
    'ref-mutex-slow-unbounded'        = @('--design', 'mutex', '--peers', 'slow', '--window', 'none', '--trials', '50')
    'ref-single-load'                 = @('--design', 'single') + $load
    'ref-single-load-highest'         = @('--design', 'single', '--priority', 'highest') + $load
    'ref-single-load-time-critical'   = @('--design', 'single', '--priority', 'time-critical') + $load
    'ref-handover-load'               = @('--design', 'handover') + $load
    'ref-handover-load-time-critical' = @('--design', 'handover', '--priority', 'time-critical') + $load
    'ref-mutex-load'                  = @('--design', 'mutex') + $load
    'ref-single-nagle'                = @('--design', 'single', '--tcp-nodelay', 'off', '--trials', '100')
    'ref-handover-nagle'              = @('--design', 'handover', '--tcp-nodelay', 'off', '--trials', '100')
    'ref-chosen'                      = $chosen + $watchdogs
    'ref-chosen-slow'                 = $chosen + @('--peers', 'slow')
    'ref-chosen-load'                 = $chosen + @('--hogs', '16') + $watchdogs
}

foreach ($name in $runs.Keys) {
    if ($Only.Count -gt 0 -and $Only -notcontains $name) {
        continue
    }
    Write-Host "=== $name"
    & $runner -Name $name -Exe $exe -Out $out -SpikeArgs $runs[$name]
}
