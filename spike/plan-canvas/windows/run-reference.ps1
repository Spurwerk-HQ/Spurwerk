# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Runs a spike in the reference profile of 03 §4.17 and records how each setting was applied.

.DESCRIPTION
Activates the power scheme of the reference profile (processor boost off), starts the spike, limits
its process to four cores with eight threads, samples the processor counters once a second while it
runs, and switches back to the power scheme that was active before, also after an error. The
spike itself picks the integrated GPU and sets its window to 1920 x 1080 pixels at 100 % scale.
Writes profile.txt and counters.csv next to the spike's own results.

.PARAMETER Name
Name of the run; the results go to <Out>\<Name>.

.PARAMETER SpikeArgs
Further arguments for the spike, such as '--pieces','10000'.

.PARAMETER Affinity
Logical processors the spike may use. The default 0x00FF0000 is cores 8 to 11 with both threads
each, on the CCD without 3D V-Cache of the Ryzen 9 9950X3D (cpu-topology.ps1).

.PARAMETER Scheme
Name of the power scheme made by new-reference-scheme.ps1.

.PARAMETER Out
Directory that receives one folder per run.

.PARAMETER Interactive
Starts the spike without its script: the window stays open for use by hand until it is closed,
and only profile.txt and the counters are written.

.PARAMETER Exe
The spike program to run; the default is the plan canvas spike. Any spike that takes --run and
--out works.
#>
param(
    [Parameter(Mandatory)] [string] $Name,
    [string[]] $SpikeArgs = @(),
    [UInt64] $Affinity = 0x00FF0000,
    [string] $Scheme = 'Spurwerk reference profile',
    [string] $Out = (Join-Path $PSScriptRoot '..\results'),
    [switch] $Interactive,
    [string] $Exe = (Join-Path $PSScriptRoot '..\target\release\spwk-spike-plan-canvas.exe')
)

$ErrorActionPreference = 'Stop'
$guidPattern = '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}'
$dir = Join-Path $Out $Name
New-Item -ItemType Directory -Force $dir | Out-Null

$line = powercfg /list | Where-Object { $_ -match "($guidPattern)\s+\($([regex]::Escape($Scheme))\)" }
if (-not $line) {
    throw "Power scheme '$Scheme' not found; create it with new-reference-scheme.ps1."
}
$schemeGuid = $Matches[1]
if ((powercfg /getactivescheme) -notmatch "($guidPattern)") {
    throw 'No active power scheme found.'
}
$previous = $Matches[1]
$boost = (powercfg /qh $schemeGuid SUB_PROCESSOR PERFBOOSTMODE | Select-String '0x[0-9a-f]+' | Select-Object -First 1).Matches.Value

$samples = [System.Collections.Generic.List[object]]::new()
$gpu = [System.Collections.Generic.List[object]]::new()
$watched = @(0..31 | ForEach-Object { "0,$_" }) + '_Total'
try {
    powercfg /setactive $schemeGuid
    Start-Sleep -Seconds 2
    $arguments = if ($Interactive) { $SpikeArgs } else { @('--run', $Name, '--out', $Out) + $SpikeArgs }
    $p = Start-Process -FilePath $exe -ArgumentList $arguments -PassThru `
        -RedirectStandardOutput (Join-Path $dir 'stdout.txt') -RedirectStandardError (Join-Path $dir 'stderr.txt')
    $p.ProcessorAffinity = [IntPtr][Int64]$Affinity
    $p.Refresh()
    $applied = [UInt64]$p.ProcessorAffinity.ToInt64()
    $t0 = Get-Date
    while (-not $p.HasExited) {
        $t = ((Get-Date) - $t0).TotalSeconds
        Get-CimInstance Win32_PerfFormattedData_Counters_ProcessorInformation |
            Where-Object { $watched -contains $_.Name } |
            ForEach-Object {
                $samples.Add([pscustomobject]@{
                    t = [math]::Round($t, 1)
                    processor = $_.Name
                    busy_percent = $_.PercentProcessorTime
                    performance_percent = $_.PercentProcessorPerformance
                    frequency_mhz = $_.ProcessorFrequency
                })
            }
        Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine |
            Where-Object { $_.Name -like "pid_$($p.Id)_*" } |
            ForEach-Object {
                if ($_.Name -match 'luid_(0x[0-9a-f]+_0x[0-9a-f]+).*engtype_(\w+)') {
                    $gpu.Add([pscustomobject]@{
                        t = [math]::Round($t, 1)
                        luid = $Matches[1]
                        engine = $Matches[2]
                        utilization_percent = $_.UtilizationPercentage
                    })
                }
            }
        Start-Sleep -Milliseconds 1000
    }
    $p.WaitForExit()
    $exitCode = $p.ExitCode
}
finally {
    powercfg /setactive $previous
}

$samples | Export-Csv -Path (Join-Path $dir 'counters.csv')
$gpu | Export-Csv -Path (Join-Path $dir 'gpu.csv')
$gpuLines = $gpu | Group-Object luid, engine | ForEach-Object {
    $mean = ($_.Group | Measure-Object utilization_percent -Average).Average
    if ($mean -ge 1) { 'GPU engine of the spike: luid {0}, {1}: mean {2:N1} %' -f $_.Group[0].luid, $_.Group[0].engine, $mean }
}
$memoryLines = Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory | ForEach-Object {
    'adapter memory: {0}: dedicated {1:N0} MiB, shared {2:N0} MiB' -f $_.Name, ($_.DedicatedUsage / 1MB), ($_.SharedUsage / 1MB)
}
$inMask = { param($s) if ($s.processor -eq '_Total') { return $false }; $i = [int]($s.processor.Split(',')[1]); (($Affinity -shr $i) -band 1) -eq 1 }
$mine = $samples | Where-Object { & $inMask $_ }
$others = $samples | Where-Object { $_.processor -ne '_Total' -and -not (& $inMask $_) }
$busy = ($mine | Measure-Object busy_percent -Average).Average
$busyOthers = ($others | Measure-Object busy_percent -Average).Average
$perfMax = ($mine | Where-Object busy_percent -gt 20 | Measure-Object performance_percent -Maximum).Maximum
$freqMax = ($mine | Where-Object busy_percent -gt 20 | Measure-Object frequency_mhz -Maximum).Maximum

@(
    "run: $Name, exit code $exitCode"
    "power scheme: $Scheme ($schemeGuid), PERFBOOSTMODE $boost; previous scheme $previous restored"
    ('affinity requested 0x{0:X8}, applied 0x{1:X8}' -f $Affinity, $applied)
    ('logical processors in the mask: mean busy {0:N1} %; others: mean busy {1:N1} %' -f $busy, $busyOthers)
    ('in the mask while busy over 20 %: processor performance max {0} %, frequency max {1} MHz' -f $perfMax, $freqMax)
    $gpuLines
    $memoryLines
) | Set-Content -Path (Join-Path $dir 'profile.txt')
Get-Content (Join-Path $dir 'profile.txt')
