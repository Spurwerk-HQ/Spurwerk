# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Runs the camera spike's measurement matrix in the reference profile, one run per cell.

.DESCRIPTION
Decoder x stream x camera count, each through run-reference.ps1. The RTSP fake cameras must be
running (fake-cameras.ps1); the MJPEG cameras are started here as the spike's own HTTP server, a
process outside the affinity mask, and stopped afterwards.

.PARAMETER Filter
Runs only the cells whose name matches this regular expression.

.PARAMETER Counts
Camera counts.

.PARAMETER Out
Directory of the runs.
#>
param(
    [string] $Filter = '.',
    [int[]] $Counts = @(1, 4, 9),
    [string] $Media = 'D:\Coding\Agents\Temp\claude\camera-decoding-spike\media',
    [string] $Out = (Join-Path $PSScriptRoot '..\results\runs')
)

$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot '..\target\release\spwk-spike-camera.exe'
$cells = [System.Collections.Generic.List[object]]::new()
foreach ($res in '1080p', '2160p') {
    foreach ($stream in 'h264-main', 'h264-high') {
        foreach ($d in 'rust_h264', 'rusty_h264') {
            $cells.Add(@{ name = "$d-$stream-$res"; url = "rtsp://127.0.0.1:8554/$stream-$res"; codec = 'h264'; decoder = $d })
        }
    }
    foreach ($stream in 'hevc-main', 'hevc-main10') {
        foreach ($d in 'rust_h265', 'rusty_h265') {
            $cells.Add(@{ name = "$d-$stream-$res"; url = "rtsp://127.0.0.1:8554/$stream-$res"; codec = 'h265'; decoder = $d })
        }
    }
    $port = if ($res -eq '1080p') { 8091 } else { 8092 }
    $cells.Add(@{ name = "zune-jpeg-mjpeg-$res"; url = "http://127.0.0.1:$port/video.mjpeg"; codec = 'jpeg'; decoder = 'zune-jpeg' })
}

$servers = foreach ($r in @(@('1080p', 8091), @('2160p', 8092))) {
    Start-Process -FilePath $exe -ArgumentList @('serve-mjpeg', '--file', (Join-Path $Media "mjpeg-$($r[0]).mjpeg"), '--port', "$($r[1])") -PassThru -WindowStyle Hidden
}
try {
    Start-Sleep -Seconds 3
    foreach ($c in $cells) {
        foreach ($n in $Counts) {
            $name = "$($c.name)-x$n"
            if ($name -notmatch $Filter) { continue }
            Write-Host "== $name"
            & (Join-Path $PSScriptRoot 'run-reference.ps1') -Name $name -Out $Out -SpikeArgs @(
                '--url', $c.url, '--codec', $c.codec, '--decoder', $c.decoder, '--cameras', "$n") | Out-Null
            $s = Join-Path $Out "$name\summary.txt"
            if (Test-Path $s) { Get-Content $s | Select-String 'latency|decode ms' | ForEach-Object { "   $($_.Line)" } }
        }
    }
}
finally {
    $servers | ForEach-Object { Stop-Process -Id $_.Id -ErrorAction SilentlyContinue }
    powercfg /getactivescheme
}
