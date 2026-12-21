# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Runs the camera spike's view once in the reference profile of 03 §4.17 and records how each
setting was applied.

.DESCRIPTION
The steps of docs/runbook/reference-profile.md §4, as in the plan canvas spike's script: activates
the power scheme of the reference profile, starts the spike, limits its process to the affinity
mask, samples the processor counters, the GPU engines of the process and its processor time once a
second, and switches back to the power scheme that was active before, also after an error. The
spike picks the integrated GPU and sets its window to 1920 x 1080 pixels at 100 % scale. Writes
profile.txt, counters.csv, gpu.csv and process.csv next to the spike's summary.

.PARAMETER Name
Name of the run; the results go to <Out>\<Name>.

.PARAMETER SpikeArgs
Arguments of the spike's view after --run and --out.

.PARAMETER Warmup
Seconds before the spike measures; the processor time of the process is taken over the
measured seconds only.

.PARAMETER Seconds
Seconds the spike measures.
#>
param(
    [Parameter(Mandatory)] [string] $Name,
    [string[]] $SpikeArgs = @(),
    [int] $Warmup = 5,
    [int] $Seconds = 20,
    [UInt64] $Affinity = 0x00FF0000,
    [string] $Scheme = 'Spurwerk reference profile',
    [string] $Out = (Join-Path $PSScriptRoot '..\results\runs')
)

$ErrorActionPreference = 'Stop'
$guidPattern = '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}'
$exe = Join-Path $PSScriptRoot '..\target\release\spwk-spike-camera.exe'
$Out = [System.IO.Path]::GetFullPath($Out)
$dir = Join-Path $Out $Name
New-Item -ItemType Directory -Force $dir | Out-Null
$maskThreads = [System.Numerics.BitOperations]::PopCount($Affinity)

$line = powercfg /list | Where-Object { $_ -match "($guidPattern)\s+\($([regex]::Escape($Scheme))\)" }
if (-not $line) {
    throw "Power scheme '$Scheme' not found."
}
$schemeGuid = $Matches[1]
if ((powercfg /getactivescheme) -notmatch "($guidPattern)") {
    throw 'No active power scheme found.'
}
$previous = $Matches[1]
$boost = (powercfg /qh $schemeGuid SUB_PROCESSOR PERFBOOSTMODE | Select-String '0x[0-9a-f]+' | Select-Object -First 1).Matches.Value

$samples = [System.Collections.Generic.List[object]]::new()
$gpu = [System.Collections.Generic.List[object]]::new()
$proc = [System.Collections.Generic.List[object]]::new()
$watched = @(0..31 | ForEach-Object { "0,$_" }) + '_Total'
try {
    powercfg /setactive $schemeGuid
    Start-Sleep -Seconds 2
    $active = powercfg /getactivescheme
    $arguments = @('view', '--run', $Name, '--out', $Out, '--warmup', "$Warmup", '--seconds', "$Seconds") + $SpikeArgs
    $p = Start-Process -FilePath $exe -ArgumentList $arguments -PassThru `
        -RedirectStandardOutput (Join-Path $dir 'stdout.txt') -RedirectStandardError (Join-Path $dir 'stderr.txt')
    $p.ProcessorAffinity = [IntPtr][Int64]$Affinity
    $p.Refresh()
    $applied = [UInt64]$p.ProcessorAffinity.ToInt64()
    $t0 = Get-Date
    while (-not $p.HasExited) {
        $t = ((Get-Date) - $t0).TotalSeconds
        try {
            $p.Refresh()
            $proc.Add([pscustomobject]@{ t = [math]::Round($t, 2); cpu_s = $p.TotalProcessorTime.TotalSeconds })
        } catch {
            Write-Warning "process sample failed: $_"
            break
        }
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
$restored = powercfg /getactivescheme

$samples | Export-Csv -Path (Join-Path $dir 'counters.csv')
$gpu | Export-Csv -Path (Join-Path $dir 'gpu.csv')
$proc | Export-Csv -Path (Join-Path $dir 'process.csv')
$t1 = $Warmup + 1
$t2 = $Warmup + $Seconds - 1
$window = $proc | Where-Object { $_.t -ge $t1 -and $_.t -le $t2 }
$cpuLine = 'process processor time: not enough samples'
if ($window.Count -ge 2) {
    $a = $window[0]; $b = $window[-1]
    $cpuPerSecond = ($b.cpu_s - $a.cpu_s) / ($b.t - $a.t)
    $cpuLine = 'process processor time over the measured seconds: {0:N2} logical processors, {1:N1} % of the {2} in the mask' -f $cpuPerSecond, (100 * $cpuPerSecond / $maskThreads), $maskThreads
}
$gpuLines = $gpu | Where-Object { $_.t -ge $t1 -and $_.t -le $t2 } | Group-Object luid, engine | ForEach-Object {
    $mean = ($_.Group | Measure-Object utilization_percent -Average).Average
    if ($mean -ge 1) { 'GPU engine of the spike: luid {0}, {1}: mean {2:N1} %' -f $_.Group[0].luid, $_.Group[0].engine, $mean }
}
$memoryLines = Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory | ForEach-Object {
    'adapter memory: {0}: dedicated {1:N0} MiB, shared {2:N0} MiB' -f $_.Name, ($_.DedicatedUsage / 1MB), ($_.SharedUsage / 1MB)
}
$inMask = { param($s) if ($s.processor -eq '_Total') { return $false }; $i = [int]($s.processor.Split(',')[1]); (($Affinity -shr $i) -band 1) -eq 1 }
$measured = $samples | Where-Object { $_.t -ge $t1 -and $_.t -le $t2 }
$mine = $measured | Where-Object { & $inMask $_ }
$others = $measured | Where-Object { $_.processor -ne '_Total' -and -not (& $inMask $_) }
$busy = ($mine | Measure-Object busy_percent -Average).Average
$busyOthers = ($others | Measure-Object busy_percent -Average).Average
$perfMax = ($mine | Where-Object busy_percent -gt 20 | Measure-Object performance_percent -Maximum).Maximum
$freqMax = ($mine | Where-Object busy_percent -gt 20 | Measure-Object frequency_mhz -Maximum).Maximum

@(
    "run: $Name, exit code $exitCode"
    "power scheme: $Scheme ($schemeGuid), PERFBOOSTMODE $boost; active during the run: $active"
    "previous scheme $previous restored: $restored"
    ('affinity requested 0x{0:X8}, applied 0x{1:X8}' -f $Affinity, $applied)
    ('measured seconds: logical processors in the mask mean busy {0:N1} %; others mean busy {1:N1} % (MediaMTX and FFmpeg run in Docker''s WSL VM outside the mask)' -f $busy, $busyOthers)
    ('in the mask while busy over 20 %: processor performance max {0} %, frequency max {1} MHz' -f $perfMax, $freqMax)
    $cpuLine
    $gpuLines
    $memoryLines
) | Set-Content -Path (Join-Path $dir 'profile.txt')
Get-Content (Join-Path $dir 'profile.txt')
