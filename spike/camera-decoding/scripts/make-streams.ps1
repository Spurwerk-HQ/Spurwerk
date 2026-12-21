# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Generates the synthetic test streams of the camera spike with FFmpeg in Docker.

.DESCRIPTION
Each stream is 20 s at 25 fps with a key frame every 2 s and no B-frames, as IP cameras send them:
FFmpeg's testsrc2 pattern, a box moving across the picture and temporal noise standing in for
sensor noise. Writes H.264 Main and High, HEVC Main and Main 10 in Matroska and MJPEG as a file of
concatenated JPEG pictures, each at 1080p and 2160p.

.PARAMETER Out
Directory that receives the streams.

.PARAMETER Seconds
Length of each stream.
#>
param(
    [string] $Out = 'D:\Coding\Agents\Temp\claude\camera-decoding-spike\media',
    [int] $Seconds = 20
)

$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
$image = 'linuxserver/ffmpeg:9.0.2'
$sizes = @{ '1080p' = '1920x1080'; '2160p' = '3840x2160' }
$rates = @{
    '1080p' = @{ avc = '6M'; hevc = '4M' }
    '2160p' = @{ avc = '16M'; hevc = '10M' }
}
$codecs = [ordered]@{
    'h264-main'   = { param($r) @('-c:v', 'libx264', '-profile:v', 'main', '-pix_fmt', 'yuv420p', '-preset', 'veryfast', '-bf', '0', '-b:v', $r.avc, '-maxrate', $r.avc, '-bufsize', $r.avc) }
    'h264-high'   = { param($r) @('-c:v', 'libx264', '-profile:v', 'high', '-pix_fmt', 'yuv420p', '-preset', 'veryfast', '-bf', '0', '-b:v', $r.avc, '-maxrate', $r.avc, '-bufsize', $r.avc) }
    'hevc-main'   = { param($r) @('-c:v', 'libx265', '-profile:v', 'main', '-pix_fmt', 'yuv420p', '-preset', 'veryfast', '-b:v', $r.hevc, '-x265-params', 'bframes=0:keyint=50:min-keyint=50:scenecut=0:repeat-headers=1:log-level=error') }
    'hevc-main10' = { param($r) @('-c:v', 'libx265', '-profile:v', 'main10', '-pix_fmt', 'yuv420p10le', '-preset', 'veryfast', '-b:v', $r.hevc, '-x265-params', 'bframes=0:keyint=50:min-keyint=50:scenecut=0:repeat-headers=1:log-level=error') }
    'mjpeg'       = { param($r) @('-c:v', 'mjpeg', '-pix_fmt', 'yuvj420p', '-q:v', '6') }
}
foreach ($res in $sizes.Keys) {
    $size = $sizes[$res]
    $src = "testsrc2=size=${size}:rate=25,drawbox=x='mod(t*480,iw-200)':y='ih/2-100':w=200:h=200:color=yellow@0.9:t=fill,noise=alls=6:allf=t"
    foreach ($name in $codecs.Keys) {
        $ext = if ($name -eq 'mjpeg') { 'mjpeg' } else { 'mkv' }
        $file = "$name-$res.$ext"
        if (Test-Path (Join-Path $Out $file)) { continue }
        $enc = & $codecs[$name] $rates[$res]
        $fmt = if ($name -eq 'mjpeg') { @('-f', 'mjpeg') } else { @('-g', '50', '-keyint_min', '50', '-sc_threshold', '0', '-f', 'matroska') }
        $args = @('run', '--rm', '-v', "${Out}:/media", $image, '-hide_banner', '-loglevel', 'error',
            '-f', 'lavfi', '-i', $src, '-t', "$Seconds", '-r', '25') + $enc + $fmt + @("/media/$file")
        Write-Host "encoding $file"
        & docker @args
        if ($LASTEXITCODE -ne 0) { throw "ffmpeg failed for $file" }
    }
}
Get-ChildItem $Out | Select-Object Name, Length
