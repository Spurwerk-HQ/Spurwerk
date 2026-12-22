# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Runs the offline decode benchmark of every decoder and stream in the reference profile.

.DESCRIPTION
Extracts each test stream once as Annex B with an access unit delimiter before every access unit
(FFmpeg's mp4toannexb and metadata bitstream filters, stream copy), then decodes it on one
thread, three times over, with affinity 0x00FF0000 and the reference power scheme, restoring the
previous scheme afterwards, also after an error. The processor time of the process per picture
does not depend on other load on the machine the way wall time does; both go to -Csv.

.PARAMETER Exe
The spike's executable.

.PARAMETER Only
Runs only the cells whose "<stream> <decoder>" matches this regular expression.
#>
param(
    [string] $Media = 'D:\Coding\Agents\Temp\claude\camera-decoding-spike\media',
    [string] $Csv = (Join-Path $PSScriptRoot '..\results\bench.csv'),
    [UInt64] $Affinity = 0x00FF0000,
    [string] $Scheme = 'Spurwerk reference profile',
    [int] $Rounds = 3,
    [string] $Exe = (Join-Path $PSScriptRoot '..\target\release\spwk-spike-camera.exe'),
    [string] $Only = '.'
)

$ErrorActionPreference = 'Stop'
$guidPattern = '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}'
$exe = [System.IO.Path]::GetFullPath($Exe)
$culture = [System.Globalization.CultureInfo]::InvariantCulture

$es = Join-Path $Media 'es'
New-Item -ItemType Directory -Force $es | Out-Null
foreach ($f in Get-ChildItem $Media -Filter *.mkv) {
    $h265 = $f.BaseName -like 'hevc*'
    $ext = if ($h265) { 'h265' } else { 'h264' }
    $target = Join-Path $es "$($f.BaseName).$ext"
    if (Test-Path $target) { continue }
    $bsf = if ($h265) { 'hevc_mp4toannexb,hevc_metadata=aud=insert' } else { 'h264_mp4toannexb,h264_metadata=aud=insert' }
    $muxer = if ($h265) { 'hevc' } else { 'h264' }
    docker run --rm -v "${Media}:/media" linuxserver/ffmpeg:9.0.2 -hide_banner -loglevel error -i "/media/$($f.Name)" `
        -c copy -bsf:v $bsf -f $muxer "/media/es/$($f.BaseName).$ext"
}

$cells = foreach ($res in '1080p', '2160p') {
    foreach ($s in 'h264-main', 'h264-high') {
        foreach ($d in 'rust_h264', 'rusty_h264') { @{ file = Join-Path $es "$s-$res.h264"; codec = 'h264'; decoder = $d; stream = "$s-$res" } }
    }
    foreach ($s in 'hevc-main', 'hevc-main10') {
        foreach ($d in 'rust_h265', 'rusty_h265') { @{ file = Join-Path $es "$s-$res.h265"; codec = 'h265'; decoder = $d; stream = "$s-$res" } }
    }
    @{ file = Join-Path $Media "mjpeg-$res.mjpeg"; codec = 'jpeg'; decoder = 'zune-jpeg'; stream = "mjpeg-$res" }
}

$null = (powercfg /list | Where-Object { $_ -match "($guidPattern)\s+\($([regex]::Escape($Scheme))\)" })
$schemeGuid = $Matches[1]
$null = (powercfg /getactivescheme) -match "($guidPattern)"
$previous = $Matches[1]
$rows = [System.Collections.Generic.List[object]]::new()
try {
    powercfg /setactive $schemeGuid
    Start-Sleep -Seconds 2
    foreach ($c in $cells | Where-Object { "$($_.stream) $($_.decoder)" -match $Only }) {
        $out = New-Item -ItemType File -Force (Join-Path $Media 'bench-stdout.txt')
        $p = Start-Process -FilePath $exe -ArgumentList @('bench', '--file', $c.file, '--codec', $c.codec, '--decoder', $c.decoder, '--rounds', "$Rounds") `
            -PassThru -RedirectStandardOutput $out.FullName -RedirectStandardError "$($out.FullName).err"
        $p.ProcessorAffinity = [IntPtr][Int64]$Affinity
        $null = $p.Handle
        $p.WaitForExit()
        $line = Get-Content $out.FullName -Raw
        $err = Get-Content "$($out.FullName).err" -Raw
        Remove-Item $out.FullName, "$($out.FullName).err"
        $busy = (Get-CimInstance Win32_PerfFormattedData_Counters_ProcessorInformation -Filter "Name='_Total'").PercentProcessorTime
        if ($line -match '(\d+) access units x (\d+), (\d+) pictures, wall ([\d.]+) s, per access unit ms: median ([\d.]+), p95 ([\d.]+), max ([\d.]+)') {
            $pictures = [double]$Matches[3]
            $cpu = $p.TotalProcessorTime.TotalSeconds
            $rows.Add([pscustomobject]@{
                stream = $c.stream; decoder = $c.decoder; access_units = [int]$Matches[1] * [int]$Matches[2]; pictures = $pictures
                wall_s = [double]::Parse($Matches[4], $culture)
                wall_median_ms = [double]::Parse($Matches[5], $culture); wall_p95_ms = [double]::Parse($Matches[6], $culture)
                cpu_s = [math]::Round($cpu, 2); cpu_ms_per_picture = [math]::Round(1000 * $cpu / [math]::Max($pictures, 1), 2)
                max_fps_one_thread = [math]::Round($pictures / [math]::Max($cpu, 0.001), 1)
                machine_busy_percent_after = $busy; error = ''
            })
        } else {
            $rows.Add([pscustomobject]@{
                stream = $c.stream; decoder = $c.decoder; access_units = $null; pictures = $null; wall_s = $null
                wall_median_ms = $null; wall_p95_ms = $null; cpu_s = $null; cpu_ms_per_picture = $null; max_fps_one_thread = $null
                machine_busy_percent_after = $busy; error = ($err + $line).Trim()
            })
        }
        Write-Host "$($c.stream) $($c.decoder): $($rows[-1].cpu_ms_per_picture) ms processor per picture $($rows[-1].error)"
    }
}
finally {
    powercfg /setactive $previous
}
"affinity 0x{0:X8}; scheme {1} during the runs; restored: {2}" -f $Affinity, $Scheme, (powercfg /getactivescheme)
$rows | Export-Csv -Path $Csv
