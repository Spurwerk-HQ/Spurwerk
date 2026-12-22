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
profile.txt, counters.csv, gpu.csv and process.csv next to the spike's summary. A run without
the spike's summary, with a non-zero exit code, the wrong scheme or affinity, too few processor
samples, or foreign load that may have reached the mask gets INVALID.txt with the reason; a failed sample is logged in
sampling-errors.txt and does not end the sampling.

.PARAMETER Name
Name of the run; the results go to <Out>\<Name>.

.PARAMETER SpikeArgs
Arguments of the spike's view after --run and --out.

.PARAMETER Warmup
Seconds before the spike measures; the processor time of the process is taken over the
measured seconds only.

.PARAMETER Seconds
Seconds the spike measures.

.PARAMETER Exe
The spike's executable.

.PARAMETER Before
A line about the machine's load before the run, recorded in profile.txt.

.PARAMETER ForeignLimit
Most foreign load, in logical processors, during the measured seconds of a valid run, unless
the other load in the mask stays at most -MaxOtherPercent.

.PARAMETER MaxSingle
Most load, in logical processors, of any single foreign process during a valid run.

.PARAMETER MinSamples
Fewest processor-time and processor-counter samples in the measured seconds of a valid run.

.PARAMETER NoScheme
Leaves the power scheme alone, for smoke tests of the harness; such a run is not a result.
#>
param(
    [Parameter(Mandatory)] [string] $Name,
    [string[]] $SpikeArgs = @(),
    [int] $Warmup = 5,
    [int] $Seconds = 20,
    [UInt64] $Affinity = 0x00FF0000,
    [string] $Scheme = 'Spurwerk reference profile',
    [string] $Out = (Join-Path $PSScriptRoot '..\results\runs'),
    [string] $Exe = (Join-Path $PSScriptRoot '..\target\release\spwk-spike-camera.exe'),
    [string] $Before = '',
    [double] $ForeignLimit = 0.8,
    [double] $MaxOtherPercent = 10,
    [double] $MaxSingle = 0.7,
    [int] $MinSamples = 3,
    [switch] $NoScheme
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'load.ps1')
$guidPattern = '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}'
$Out = [System.IO.Path]::GetFullPath($Out)
$Exe = [System.IO.Path]::GetFullPath($Exe)
$dir = Join-Path $Out $Name
New-Item -ItemType Directory -Force $dir | Out-Null
Remove-Item -LiteralPath (Join-Path $dir 'INVALID.txt') -ErrorAction SilentlyContinue
$errorsFile = Join-Path $dir 'sampling-errors.txt'
Remove-Item -LiteralPath $errorsFile -ErrorAction SilentlyContinue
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
$exitCode = $null
$applied = 0
try {
    if (-not $NoScheme) {
        powercfg /setactive $schemeGuid
        Start-Sleep -Seconds 2
    }
    $active = powercfg /getactivescheme
    $arguments = @('view', '--run', $Name, '--out', $Out, '--warmup', "$Warmup", '--seconds', "$Seconds") + $SpikeArgs
    $p = Start-Process -FilePath $Exe -ArgumentList $arguments -PassThru `
        -RedirectStandardOutput (Join-Path $dir 'stdout.txt') -RedirectStandardError (Join-Path $dir 'stderr.txt')
    $null = $p.Handle
    $p.ProcessorAffinity = [IntPtr][Int64]$Affinity
    $p.Refresh()
    $applied = [UInt64]$p.ProcessorAffinity.ToInt64()
    $t0 = Get-Date
    $split = $null
    $splitStart = $null
    $splitT = 0
    while (-not $p.HasExited) {
        $t = ((Get-Date) - $t0).TotalSeconds
        if ($null -eq $splitStart -and $t -ge $Warmup + 1) { $splitStart = Get-ProcessTimes; $splitT = $t }
        if ($null -ne $splitStart -and $null -eq $split -and $t -ge $Warmup + $Seconds - 1) {
            $split = Measure-Split $splitStart (Get-ProcessTimes) ($t - $splitT) $PID
        }
        try {
            $cpu = [System.Diagnostics.Process]::GetProcessById($p.Id).TotalProcessorTime.TotalSeconds
            $proc.Add([pscustomobject]@{ t = [math]::Round($t, 2); cpu_s = $cpu })
        } catch {
            Add-Content $errorsFile ('{0:N1} s process: {1}' -f $t, $_)
        }
        try {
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
        } catch {
            Add-Content $errorsFile ('{0:N1} s counters: {1}' -f $t, $_)
        }
        Start-Sleep -Milliseconds 1000
    }
    $p.WaitForExit()
    $exitCode = $p.ExitCode
}
finally {
    if (-not $NoScheme) { powercfg /setactive $previous }
}
$restored = powercfg /getactivescheme

$samples | Export-Csv -Path (Join-Path $dir 'counters.csv')
$gpu | Export-Csv -Path (Join-Path $dir 'gpu.csv')
$proc | Export-Csv -Path (Join-Path $dir 'process.csv')
$t1 = $Warmup + 1
$t2 = $Warmup + $Seconds - 1
$window = @($proc | Where-Object { $_.t -ge $t1 -and $_.t -le $t2 })
$cpuLine = 'process processor time: not enough samples'
$ownPercent = $null
if ($window.Count -ge 2) {
    $a = $window[0]; $b = $window[-1]
    $cpuPerSecond = ($b.cpu_s - $a.cpu_s) / ($b.t - $a.t)
    $ownPercent = 100 * $cpuPerSecond / $maskThreads
    $cpuLine = 'process processor time over the measured seconds: {0:N2} logical processors, {1:N1} % of the {2} in the mask' -f $cpuPerSecond, $ownPercent, $maskThreads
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
$otherInMask = if ($null -ne $ownPercent -and $null -ne $busy) { [math]::Max(0, $busy - $ownPercent) } else { $null }

$reasons = @()
if (-not (Test-Path (Join-Path $dir 'summary.txt'))) { $reasons += 'no summary from the spike' }
if ($exitCode -ne 0) { $reasons += "exit code $exitCode" }
if ($NoScheme) { $reasons += 'smoke test without the power scheme' }
elseif ($active -notmatch $schemeGuid) { $reasons += 'reference scheme not active' }
if ($applied -ne $Affinity) { $reasons += ('affinity 0x{0:X8} applied' -f $applied) }
if ($null -eq $split) { $reasons += 'no process split of the measured seconds' }
elseif ($split.foreign -gt $ForeignLimit -and ($null -eq $otherInMask -or $otherInMask -gt $MaxOtherPercent)) {
    $reasons += ('foreign load {0:N2} logical processors ({1}) and other load in the mask {2:N1} %' -f $split.foreign, $split.top, $otherInMask)
}
if ($null -ne $split -and $split.largest -gt $MaxSingle) { $reasons += ('one foreign process above {0:N2} logical processors ({1})' -f $MaxSingle, $split.top) }
if ($window.Count -lt $MinSamples) { $reasons += "$($window.Count) processor-time samples in the measured seconds" }
$counterTimes = @($measured | Select-Object -ExpandProperty t -Unique).Count
if ($counterTimes -lt $MinSamples) { $reasons += "$counterTimes processor counter samples in the measured seconds" }

@(
    "run: $Name, exit code $exitCode"
    "executable: $([System.IO.Path]::GetRelativePath((Join-Path $PSScriptRoot '..'), $Exe))"
    "before the run: $Before"
    "power scheme: $Scheme ($schemeGuid), PERFBOOSTMODE $boost; active during the run: $active"
    "previous scheme $previous restored: $restored"
    ('affinity requested 0x{0:X8}, applied 0x{1:X8}' -f $Affinity, $applied)
    ('measured seconds: logical processors in the mask mean busy {0:N1} %; others mean busy {1:N1} % (MediaMTX and FFmpeg run in Docker''s WSL VM outside the mask)' -f $busy, $busyOthers)
    ('other load in the mask during the measured seconds (mask busy less the spike''s share): {0:N1} %' -f $otherInMask)
    $(if ($split) { 'processes over the measured seconds: own {0:N2} logical processors (spike, WSL VM, Docker, WMI, harness), foreign {1:N2}; largest foreign: {2}' -f $split.own, $split.foreign, $split.top } else { 'processes over the measured seconds: not measured' })
    ('in the mask while busy over 20 %: processor performance max {0} %, frequency max {1} MHz' -f $perfMax, $freqMax)
    $cpuLine
    $gpuLines
    $memoryLines
    $(if ($reasons) { 'INVALID: ' + ($reasons -join '; ') } else { 'valid' })
) | Set-Content -Path (Join-Path $dir 'profile.txt')
if ($reasons) {
    $reasons -join "`n" | Set-Content -Path (Join-Path $dir 'INVALID.txt')
}
Get-Content (Join-Path $dir 'profile.txt')
