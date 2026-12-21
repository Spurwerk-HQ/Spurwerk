# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Collects the summary and profile of every run into results\matrix.csv.

.DESCRIPTION
One row per run: latency and decode quantiles, the lowest and mean presented rate per camera,
drops before the decoder, pictures superseded in the decoder queue and the view, losses, the
process's processor time and the busiest GPU engine of the spike with its adapter LUID.
#>
param(
    [string] $Runs = (Join-Path $PSScriptRoot '..\results\runs'),
    [string] $Csv = (Join-Path $PSScriptRoot '..\results\matrix.csv')
)

$ErrorActionPreference = 'Stop'
$culture = [System.Globalization.CultureInfo]::InvariantCulture

function Get-Number([string] $text, [string] $pattern) {
    if ($text -match $pattern) { return [double]::Parse($Matches[1].Replace(',', '.'), $culture) }
    return $null
}

$rows = foreach ($d in Get-ChildItem $Runs -Directory | Sort-Object Name) {
    $summaryFile = Join-Path $d.FullName 'summary.txt'
    $profileFile = Join-Path $d.FullName 'profile.txt'
    if (-not (Test-Path $summaryFile)) {
        [pscustomobject]@{ run = $d.Name; note = 'no summary: ' + ((Get-Content (Join-Path $d.FullName 'stderr.txt') -ErrorAction SilentlyContinue | Select-Object -Last 1) -join '') }
        continue
    }
    $s = Get-Content $summaryFile -Raw
    $p = if (Test-Path $profileFile) { Get-Content $profileFile -Raw } else { '' }
    $fps = [regex]::Matches($s, 'presented \d+ \(([\d.]+) fps\)') | ForEach-Object { [double]::Parse($_.Groups[1].Value, $culture) }
    $dropped = ([regex]::Matches($s, 'dropped before decoder (\d+)') | ForEach-Object { [int]$_.Groups[1].Value } | Measure-Object -Sum).Sum
    $lost = ([regex]::Matches($s, 'generations (\d+)') | ForEach-Object { [int]$_.Groups[1].Value - 1 } | Measure-Object -Sum).Sum
    $gpu = [regex]::Matches($p, 'luid (0x[0-9A-Fa-f_x]+), (\w+): mean ([\d,]+) %') |
        ForEach-Object { [pscustomobject]@{ engine = $_.Groups[1].Value + ' ' + $_.Groups[2].Value; mean = [double]::Parse($_.Groups[3].Value.Replace(',', '.'), $culture) } } |
        Sort-Object mean -Descending | Select-Object -First 1
    [pscustomobject]@{
        run = $d.Name
        cameras = $fps.Count
        latency_median_ms = Get-Number $s 'latency arrival->upload ms: median ([\d.]+)'
        latency_p95_ms = Get-Number $s 'latency arrival->upload ms: median [\d.]+, p95 ([\d.]+)'
        latency_p99_ms = Get-Number $s 'latency arrival->upload ms: median [\d.]+, p95 [\d.]+, p99 ([\d.]+)'
        decode_median_ms = Get-Number $s 'decode ms: median ([\d.]+)'
        decode_p95_ms = Get-Number $s 'decode ms: median [\d.]+, p95 ([\d.]+)'
        convert_median_ms = Get-Number $s 'convert ms: median ([\d.]+)'
        fps_min = ($fps | Measure-Object -Minimum).Minimum
        fps_mean = [math]::Round(($fps | Measure-Object -Average).Average, 2)
        dropped_before_decoder = $dropped
        superseded_decoder = Get-Number $s 'superseded in decoder queue (\d+)'
        superseded_view = Get-Number $s 'superseded in view (\d+)'
        decode_errors = Get-Number $s 'decode errors (\d+)'
        generations_lost = $lost
        process_logical_processors = Get-Number $p 'measured seconds: ([\d,]+) logical processors'
        process_percent_of_mask = Get-Number $p 'logical processors, ([\d,]+) % of the'
        mask_busy_percent = Get-Number $p 'in the mask mean busy ([\d,]+) %'
        others_busy_percent = Get-Number $p 'others mean busy ([\d,]+) %'
        gpu_busiest_engine = $gpu.engine
        gpu_busiest_percent = $gpu.mean
        note = ''
    }
}
$rows | Export-Csv -Path $Csv -NoTypeInformation
$rows | Format-Table run, cameras, latency_median_ms, latency_p95_ms, decode_median_ms, decode_p95_ms, fps_min, dropped_before_decoder, process_logical_processors -AutoSize | Out-String -Width 250
