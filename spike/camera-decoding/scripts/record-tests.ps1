# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Records each fake camera with each MP4 writer, once killed mid-recording, and validates every file.

.DESCRIPTION
Writes the recordings to the media directory and the validator outputs to results\recording. Each
file is checked with GPAC's MP4Box (-info, and -diso for the box tree) and with FFprobe
(-show_streams -count_frames and a full decode with -v error); the RTSP fake cameras
(fake-cameras.ps1) must be running.
#>
param(
    [string] $Media = 'D:\Coding\Agents\Temp\claude\camera-decoding-spike\media',
    [string] $Out = (Join-Path $PSScriptRoot '..\results\recording')
)

$ErrorActionPreference = 'Stop'
$exe = Join-Path $PSScriptRoot '..\target\release\spwk-spike-camera.exe'
$Out = [System.IO.Path]::GetFullPath($Out)
$rec = Join-Path $Media 'recordings'
New-Item -ItemType Directory -Force $Out, $rec | Out-Null

$jobs = @(
    @{ src = 'h264-high-1080p'; url = 'rtsp://127.0.0.1:8554/h264-high-1080p'; writers = 'muxide', 'mp4-atom' }
    @{ src = 'hevc-main10-2160p'; url = 'rtsp://127.0.0.1:8554/hevc-main10-2160p'; writers = 'muxide', 'mp4-atom' }
    @{ src = 'mjpeg-1080p'; url = 'http://127.0.0.1:8091/video.mjpeg'; writers = 'muxide', 'mp4-atom' }
)

function Test-Recording([string] $file) {
    $name = [System.IO.Path]::GetFileNameWithoutExtension($file)
    $leaf = Split-Path $file -Leaf
    $log = Join-Path $Out "$name.validation.txt"
    @(
        "file: $leaf, $((Get-Item $file).Length) bytes"
        '--- MP4Box -info'
        docker run --rm -v "${rec}:/r:ro" gpac/ubuntu:v26.07.0 MP4Box -info "/r/$leaf" 2>&1
        "exit $LASTEXITCODE"
        '--- MP4Box -diso (box tree; errors only on stderr)'
        docker run --rm -v "${rec}:/r" -w /r gpac/ubuntu:v26.07.0 MP4Box -diso "/r/$leaf" -out "/r/$name.diso.xml" 2>&1
        "exit $LASTEXITCODE"
        '--- ffprobe -show_streams -count_frames'
        docker run --rm -v "${rec}:/r:ro" --entrypoint ffprobe linuxserver/ffmpeg:9.0.2 -v error -count_frames `
            -show_entries 'stream=codec_name,profile,width,height,pix_fmt,nb_read_frames,r_frame_rate:format=format_name,duration' `
            -of default=nw=1 "/r/$leaf" 2>&1
        "exit $LASTEXITCODE"
        '--- ffmpeg full decode, errors only'
        docker run --rm -v "${rec}:/r:ro" linuxserver/ffmpeg:9.0.2 -v error -i "/r/$leaf" -f null - 2>&1
        "exit $LASTEXITCODE"
    ) | Set-Content $log
    $diso = Join-Path $rec "$name.diso.xml"
    if (Test-Path $diso) { Copy-Item $diso (Join-Path $Out "$name.diso.xml") }
}

$server = Start-Process -FilePath $exe -ArgumentList @('serve-mjpeg', '--file', (Join-Path $Media 'mjpeg-1080p.mjpeg'), '--port', '8091') -PassThru -WindowStyle Hidden
try {
    Start-Sleep -Seconds 2
    foreach ($j in $jobs) {
        foreach ($w in $j.writers) {
            $file = Join-Path $rec "$($j.src)-$w.mp4"
            & $exe record --url $j.url --writer $w --file $file --start-after 3.3 --seconds 10 *> (Join-Path $Out "$($j.src)-$w.record.txt")
            if (Test-Path $file) { Test-Recording $file }
        }
    }
    foreach ($j in $jobs | Where-Object src -ne 'mjpeg-1080p') {
      foreach ($w in $j.writers) {
        $file = Join-Path $rec "$($j.src)-$w-killed.mp4"
        $p = Start-Process -FilePath $exe -ArgumentList @('record', '--url', $j.url, '--writer', $w, '--file', $file, '--start-after', '3.3', '--seconds', '30') -PassThru -WindowStyle Hidden
        Start-Sleep -Seconds 9.5
        Stop-Process -Id $p.Id -Force
        "killed with Stop-Process -Force (TerminateProcess) 9.5 s after start, about 6 s into the recording" |
            Set-Content (Join-Path $Out "$($j.src)-$w-killed.record.txt")
        if (Test-Path $file) { Test-Recording $file }
      }
    }
    $j = $jobs[2]; $w = 'mp4-atom'
    $file = Join-Path $rec "$($j.src)-$w-killed.mp4"
    $p = Start-Process -FilePath $exe -ArgumentList @('record', '--url', $j.url, '--writer', $w, '--file', $file, '--start-after', '3.3', '--seconds', '30') -PassThru -WindowStyle Hidden
    Start-Sleep -Seconds 9.5
    Stop-Process -Id $p.Id -Force
    if (Test-Path $file) { Test-Recording $file }
}
finally {
    Stop-Process -Id $server.Id -ErrorAction SilentlyContinue
}
