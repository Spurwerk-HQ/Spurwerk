# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Collects the summary and profile of every run into one CSV, and optionally one row per cell.

.DESCRIPTION
One row per run: the latency quantiles to upload, to the return of present and to the GPU's
completion (the latter two only in the third pass), decode quantiles, the lowest and mean
presented rate per camera, drops while measuring, pictures superseded in the decoder queue and
the view, losses, the process's processor time, the other load in the mask, the busiest GPU
engine of the spike with its adapter LUID and whether run-reference.ps1 found the run valid.
Directories of runs that were moved aside as invalid are left out. With -Cells, runs named
<cell>-r<k> are combined: the median of their medians, the highest p95, the lowest frame rate.

.PARAMETER Cells
Path of the per-cell CSV; none when empty.
#>
param(
    [string] $Runs = (Join-Path $PSScriptRoot '..\results\runs'),
    [string] $Csv = (Join-Path $PSScriptRoot '..\results\matrix.csv'),
    [string] $Cells = ''
)

$ErrorActionPreference = 'Stop'
$culture = [System.Globalization.CultureInfo]::InvariantCulture

function Get-Number([string] $text, [string] $pattern) {
    if ($text -match $pattern) { return [double]::Parse($Matches[1].Replace(',', '.'), $culture) }
    return $null
}

function Get-Latency([string] $text, [string] $what, [string] $quantile) {
    if ($quantile -eq 'p95') { return Get-Number $text "latency arrival->$what ms: median [\d.]+, p95 ([\d.]+)" }
    return Get-Number $text "latency arrival->$what ms: median ([\d.]+)"
}

function Get-Median([object[]] $values) {
    $s = @($values | Where-Object { $null -ne $_ } | Sort-Object)
    if ($s.Count -eq 0) { return $null }
    return $s[[math]::Floor(($s.Count - 1) / 2)]
}

$rows = foreach ($d in Get-ChildItem $Runs -Directory | Where-Object Name -notmatch '\.invalid-' | Sort-Object Name) {
    $summaryFile = Join-Path $d.FullName 'summary.txt'
    $profileFile = Join-Path $d.FullName 'profile.txt'
    if (-not (Test-Path $summaryFile)) {
        [pscustomobject]@{ run = $d.Name; valid = $false; note = 'no summary: ' + ((Get-Content (Join-Path $d.FullName 'stderr.txt') -ErrorAction SilentlyContinue | Select-Object -Last 1) -join '') }
        continue
    }
    $s = Get-Content $summaryFile -Raw
    $p = if (Test-Path $profileFile) { Get-Content $profileFile -Raw } else { '' }
    $fps = [regex]::Matches($s, 'presented \d+ \(([\d.]+) fps\)') | ForEach-Object { [double]::Parse($_.Groups[1].Value, $culture) }
    $dropPattern = if ($s -match 'measured: received') { 'measured: received \d+ dropped (\d+)' } else { 'dropped before decoder (\d+)' }
    $dropped = ([regex]::Matches($s, $dropPattern) | ForEach-Object { [int]$_.Groups[1].Value } | Measure-Object -Sum).Sum
    $skipped = ([regex]::Matches($s, 'skipped at start (\d+)') | ForEach-Object { [int]$_.Groups[1].Value } | Measure-Object -Sum).Sum
    $lost = ([regex]::Matches($s, 'generations (\d+)') | ForEach-Object { [int]$_.Groups[1].Value - 1 } | Measure-Object -Sum).Sum
    $gpu = [regex]::Matches($p, 'luid (0x[0-9A-Fa-f_x]+), (\w+): mean ([\d,]+) %') |
        ForEach-Object { [pscustomobject]@{ engine = $_.Groups[1].Value + ' ' + $_.Groups[2].Value; mean = [double]::Parse($_.Groups[3].Value.Replace(',', '.'), $culture) } } |
        Sort-Object mean -Descending | Select-Object -First 1
    [pscustomobject]@{
        run = $d.Name
        valid = -not (Test-Path (Join-Path $d.FullName 'INVALID.txt'))
        cameras = $fps.Count
        upload_median_ms = Get-Latency $s 'upload' 'median'
        upload_p95_ms = Get-Latency $s 'upload' 'p95'
        present_returned_median_ms = Get-Latency $s 'present-returned' 'median'
        present_returned_p95_ms = Get-Latency $s 'present-returned' 'p95'
        gpu_done_median_ms = Get-Latency $s 'gpu-done' 'median'
        gpu_done_p95_ms = Get-Latency $s 'gpu-done' 'p95'
        decode_median_ms = Get-Number $s 'decode ms: median ([\d.]+)'
        decode_p95_ms = Get-Number $s 'decode ms: median [\d.]+, p95 ([\d.]+)'
        convert_median_ms = Get-Number $s 'convert ms: median ([\d.]+)'
        fps_min = ($fps | Measure-Object -Minimum).Minimum
        fps_mean = [math]::Round(($fps | Measure-Object -Average).Average, 2)
        dropped_measured = $dropped
        skipped_at_start = $skipped
        superseded_decoder = Get-Number $s 'superseded in decoder queue (\d+)'
        superseded_view = Get-Number $s 'superseded in view (\d+)'
        decode_errors = Get-Number $s 'decode errors (\d+)'
        generations_lost = $lost
        process_logical_processors = Get-Number $p 'measured seconds: ([\d,]+) logical processors'
        process_percent_of_mask = Get-Number $p 'logical processors, ([\d,]+) % of the'
        mask_busy_percent = Get-Number $p 'in the mask mean busy ([\d,]+) %'
        other_in_mask_percent = Get-Number $p 'less the spike''s share\): ([\d,]+) %'
        before_mask_busy_percent = Get-Number $p 'before the run: mask busy ([\d,]+) %'
        others_busy_percent = Get-Number $p 'others mean busy ([\d,]+) %'
        gpu_busiest_engine = $gpu.engine
        gpu_busiest_percent = $gpu.mean
        note = ''
    }
}
$rows | Export-Csv -Path $Csv

if ($Cells) {
    $rows | Where-Object { $_.valid -and $_.run -match '-r\d+$' } |
        Group-Object { $_.run -replace '-r\d+$', '' } |
        ForEach-Object {
            $g = $_.Group
            [pscustomobject]@{
                cell = $_.Name
                runs = $g.Count
                upload_median_ms = Get-Median $g.upload_median_ms
                present_returned_median_ms = Get-Median $g.present_returned_median_ms
                gpu_done_median_ms = Get-Median $g.gpu_done_median_ms
                gpu_done_p95_ms_max = ($g.gpu_done_p95_ms | Measure-Object -Maximum).Maximum
                decode_median_ms = Get-Median $g.decode_median_ms
                decode_p95_ms_max = ($g.decode_p95_ms | Measure-Object -Maximum).Maximum
                fps_min = ($g.fps_min | Measure-Object -Minimum).Minimum
                dropped_measured_max = ($g.dropped_measured | Measure-Object -Maximum).Maximum
                process_logical_processors = Get-Median $g.process_logical_processors
                other_in_mask_percent_max = ($g.other_in_mask_percent | Measure-Object -Maximum).Maximum
                gpu_busiest_percent = Get-Median $g.gpu_busiest_percent
            }
        } | Export-Csv -Path $Cells
}
$rows | Format-Table run, valid, upload_median_ms, gpu_done_median_ms, gpu_done_p95_ms, decode_median_ms, fps_min, dropped_measured, process_logical_processors, other_in_mask_percent -AutoSize | Out-String -Width 250
