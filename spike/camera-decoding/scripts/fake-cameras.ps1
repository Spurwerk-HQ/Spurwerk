# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Starts or stops the fake RTSP cameras of the camera spike in Docker.

.DESCRIPTION
MediaMTX listens on 127.0.0.1:8554 only. One FFmpeg container per test stream shares its network
namespace and publishes the stream by stream copy, looping in real time, to the path named like
the file (for example rtsp://127.0.0.1:8554/h264-main-1080p). Clients read RTP interleaved over
TCP. Several cameras of a run read the same path, so their pictures arrive at the same moments.

.PARAMETER Media
Directory with the streams of make-streams.ps1.

.PARAMETER Stop
Removes the containers instead.

.PARAMETER MediaMtxOnly
Starts MediaMTX without publishers; run-pass3.ps1 publishes the stream of each cell itself.
#>
param(
    [string] $Media = 'D:\Coding\Agents\Temp\claude\camera-decoding-spike\media',
    [switch] $Stop,
    [switch] $MediaMtxOnly
)

$ErrorActionPreference = 'Stop'
$names = Get-ChildItem $Media -Filter *.mkv | ForEach-Object { $_.BaseName }
if ($Stop) {
    $names | ForEach-Object { docker rm -f "spwk-pub-$_" 2>$null | Out-Null }
    docker rm -f spwk-mediamtx 2>$null | Out-Null
    return
}
docker run -d --name spwk-mediamtx -p 127.0.0.1:8554:8554 bluenviron/mediamtx:1.22.1 | Out-Null
Start-Sleep -Seconds 2
if ($MediaMtxOnly) { $names = @() }
foreach ($n in $names) {
    docker run -d --name "spwk-pub-$n" --network container:spwk-mediamtx -v "${Media}:/media:ro" `
        linuxserver/ffmpeg:9.0.2 -hide_banner -loglevel error -re -stream_loop -1 -i "/media/$n.mkv" `
        -c copy -f rtsp -rtsp_transport tcp "rtsp://127.0.0.1:8554/$n" | Out-Null
}
Start-Sleep -Seconds 3
docker ps --filter name=spwk- --format '{{.Names}} {{.Status}}'
