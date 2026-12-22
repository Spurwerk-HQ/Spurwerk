# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Runs the third, clean measuring pass of the camera spike: three runs per cell in the reference
profile, one after another, only on a quiet machine, resumable.

.DESCRIPTION
Cells: rusty_h264 on H.264 High, rusty_h265 on HEVC Main 10 with and without its SIMD feature
(two builds), rust_h265 on HEVC Main 10 and zune-jpeg on MJPEG; 1, 4 and 9 cameras at 1080p and
1 and 4 at 2160p; three runs each (O-52). Then the offline benchmark of rusty_h265 with and
without SIMD on HEVC Main and Main 10.

Only the stream a cell needs is published: MediaMTX runs throughout, and one FFmpeg publisher
(or, for MJPEG, the spike's own HTTP server) is started for the cell and stopped after it.

Before each run the script samples for five seconds the logical processors of the mask and the
processor time of every process. It starts the run when the mask is busy at most -MaxBusy
percent, or when the foreign processes (all but the spike, Docker and its WSL VM, the WMI
provider, the window manager and this script) used at most -MaxBusy percent of the mask's
logical processors; otherwise it waits and samples again, and stops after -MaxWaitMinutes,
naming the busiest foreign processes. Both loads go into the run's profile.txt.
run-reference.ps1 marks a run INVALID without processor samples, with the wrong scheme or
affinity, or with foreign load above the same limit during the measured seconds; such a run is
moved aside and repeated, at most twice. A valid run is skipped on the next start, so a stopped
pass resumes. run-reference.ps1 and run-bench.ps1 restore the previous power scheme in `finally`.

Needs both builds (`cargo build --release --locked` and
`cargo build --release --locked --features h265-simd --target-dir target\simd`) and MediaMTX
(`fake-cameras.ps1 -MediaMtxOnly`).

.PARAMETER Filter
Runs only the runs whose name matches this regular expression.

.PARAMETER MaxBusy
Highest busy percentage of the mask, or of foreign load relative to the mask, before a run.

.PARAMETER MaxSingle
Most load, in logical processors, of any single foreign process before and during a run. It keeps
out builds and other batch work, while the desktop's usual background stays below it.

.PARAMETER MaxWaitMinutes
How long to wait for a quiet machine before stopping.

.PARAMETER Smoke
Tests the harness: no power scheme, one run per cell, no repeats, no benchmark; not a result.
#>
param(
    [string] $Media = 'D:\Coding\Agents\Temp\claude\camera-decoding-spike\media',
    [string] $Out = (Join-Path $PSScriptRoot '..\results\pass3'),
    [UInt64] $Affinity = 0x00FF0000,
    [double] $MaxBusy = 15,
    [double] $MaxSingle = 0.7,
    [int] $MaxWaitMinutes = 5,
    [int] $Repeats = 3,
    [int] $Warmup = 4,
    [int] $Seconds = 12,
    [string] $Filter = '.',
    [switch] $Smoke
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'load.ps1')
$Out = [System.IO.Path]::GetFullPath($Out)
New-Item -ItemType Directory -Force $Out | Out-Null
$plain = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\target\release\spwk-spike-camera.exe'))
$simd = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\target\simd\release\spwk-spike-camera.exe'))
foreach ($e in $plain, $simd) {
    if (-not (Test-Path $e)) { throw "Build missing: $e" }
}
if (-not (docker ps --filter name=spwk-mediamtx --format '{{.Names}}')) {
    throw 'MediaMTX is not running; start scripts\fake-cameras.ps1 -MediaMtxOnly first.'
}
$maskThreads = [System.Numerics.BitOperations]::PopCount($Affinity)
$foreignLimit = $maskThreads * $MaxBusy / 100
if ($Smoke) { $Repeats = 1 }
$log = Join-Path $Out 'pass3.log'

<# .SYNOPSIS Writes a time-stamped line to the pass's log and the console. #>
function Write-Log([string] $text) {
    $line = '{0:yyyy-MM-dd HH:mm:ss} {1}' -f (Get-Date), $text
    Add-Content $log $line
    Write-Host $line
}

$watched = 0..31 | ForEach-Object { "0,$_" }

<# .SYNOPSIS Samples five seconds: mean busy share of the mask, and own and foreign process load. #>
function Get-Load {
    $mask = @()
    $first = Get-ProcessTimes
    $start = Get-Date
    foreach ($k in 1..5) {
        Get-CimInstance Win32_PerfFormattedData_Counters_ProcessorInformation |
            Where-Object { $watched -contains $_.Name } |
            ForEach-Object {
                $i = [int]$_.Name.Split(',')[1]
                if ((($Affinity -shr $i) -band 1) -eq 1) { $mask += $_.PercentProcessorTime }
            }
        Start-Sleep -Seconds 1
    }
    $split = Measure-Split $first (Get-ProcessTimes) ((Get-Date) - $start).TotalSeconds $PID
    [pscustomobject]@{ mask = ($mask | Measure-Object -Average).Average; own = $split.own; foreign = $split.foreign; top = $split.top; largest = $split.largest }
}

<# .SYNOPSIS Waits until the machine is quiet; returns the line recorded with the run, or stops the pass. #>
function Wait-Quiet {
    $deadline = (Get-Date).AddMinutes($MaxWaitMinutes)
    while ($true) {
        $l = Get-Load
        $text = 'mask busy {0:N1} %; own processes {1:N2} logical processors, foreign {2:N2} ({3}) over 5 s' -f $l.mask, $l.own, $l.foreign, $l.top
        if ($l.largest -le $MaxSingle -and ($l.mask -le $MaxBusy -or $l.foreign -le $foreignLimit)) { return $text }
        if ((Get-Date) -gt $deadline) {
            Write-Log "stopped: foreign load stayed above the limits ($MaxBusy % of the mask, $MaxSingle logical processors per process) for $MaxWaitMinutes min ($text). Run the script again when it is quiet; it resumes."
            throw "Machine busy: $($l.top)"
        }
        Write-Log "waiting: $text"
        Start-Sleep -Seconds 20
    }
}

<# .SYNOPSIS Starts the one stream a cell needs; returns how to stop it. #>
function Start-Stream($cell) {
    if ($cell.codec -eq 'jpeg') {
        $server = Start-Process -FilePath $plain -ArgumentList @('serve-mjpeg', '--file', (Join-Path $Media "$($cell.stream).mjpeg"), '--port', '8091') -PassThru -WindowStyle Hidden
        Start-Sleep -Seconds 2
        return { Stop-Process -Id $server.Id -ErrorAction SilentlyContinue }.GetNewClosure()
    }
    $name = "spwk-pub-$($cell.stream)"
    docker rm -f $name 2>$null | Out-Null
    docker run -d --name $name --network container:spwk-mediamtx -v "${Media}:/media:ro" linuxserver/ffmpeg:9.0.2 `
        -hide_banner -loglevel error -re -stream_loop -1 -i "/media/$($cell.stream).mkv" -c copy -f rtsp -rtsp_transport tcp `
        "rtsp://127.0.0.1:8554/$($cell.stream)" | Out-Null
    Start-Sleep -Seconds 3
    return { docker rm -f $name 2>$null | Out-Null }.GetNewClosure()
}

$cells = [System.Collections.Generic.List[object]]::new()
foreach ($res in '1080p', '2160p') {
    $counts = if ($res -eq '1080p') { 1, 4, 9 } else { 1, 4 }
    $kinds = @(
        @{ label = 'rusty_h264'; decoder = 'rusty_h264'; codec = 'h264'; stream = "h264-high-$res"; exe = $plain }
        @{ label = 'rusty_h265-nosimd'; decoder = 'rusty_h265'; codec = 'h265'; stream = "hevc-main10-$res"; exe = $plain }
        @{ label = 'rusty_h265-simd'; decoder = 'rusty_h265'; codec = 'h265'; stream = "hevc-main10-$res"; exe = $simd }
        @{ label = 'rust_h265'; decoder = 'rust_h265'; codec = 'h265'; stream = "hevc-main10-$res"; exe = $plain }
        @{ label = 'zune-jpeg'; decoder = 'zune-jpeg'; codec = 'jpeg'; stream = "mjpeg-$res"; exe = $plain }
    )
    foreach ($k in $kinds) {
        $k.url = if ($k.codec -eq 'jpeg') { 'http://127.0.0.1:8091/video.mjpeg' } else { "rtsp://127.0.0.1:8554/$($k.stream)" }
        foreach ($n in $counts) { $cells.Add($k + @{ cameras = $n }) }
    }
}

Write-Log ("pass 3 started{0}: warm-up {1} s, measured {2} s, {3} runs per cell" -f $(if ($Smoke) { ' as smoke test' } else { '' }), $Warmup, $Seconds, $Repeats)
foreach ($c in $cells) {
    $names = 1..$Repeats | ForEach-Object { '{0}-{1}-x{2}-r{3}' -f $c.label, $c.stream, $c.cameras, $_ }
    $todo = @($names | Where-Object {
            $dir = Join-Path $Out $_
            $_ -match $Filter -and -not ((Test-Path (Join-Path $dir 'summary.txt')) -and -not (Test-Path (Join-Path $dir 'INVALID.txt')))
        })
    if (-not $todo) { continue }
    $stop = Start-Stream $c
    try {
        foreach ($name in $todo) {
            $dir = Join-Path $Out $name
            foreach ($attempt in 1..3) {
                if (Test-Path $dir) {
                    Move-Item -LiteralPath $dir -Destination "$dir.invalid-$(Get-Date -Format yyyyMMddHHmmss)"
                }
                $before = Wait-Quiet
                Write-Log "run $name (attempt $attempt), before: $before"
                & (Join-Path $PSScriptRoot 'run-reference.ps1') -Name $name -Out $Out -Exe $c.exe -Before $before `
                    -Affinity $Affinity -Warmup $Warmup -Seconds $Seconds -ForeignLimit $foreignLimit -MaxOtherPercent $MaxBusy -MaxSingle $MaxSingle -NoScheme:$Smoke -SpikeArgs @(
                    '--url', $c.url, '--codec', $c.codec, '--decoder', $c.decoder, '--cameras', "$($c.cameras)") | Out-Null
                $invalid = Join-Path $dir 'INVALID.txt'
                if (-not (Test-Path $invalid)) { break }
                Write-Log "invalid: $((Get-Content $invalid) -join '; ')"
                if ($Smoke) { break }
            }
        }
    }
    finally {
        & $stop
    }
}
Write-Log "power scheme after the runs: $(powercfg /getactivescheme)"

$benchCsv = Join-Path $Out 'bench-rusty_h265.csv'
if (-not $Smoke -and -not (Test-Path $benchCsv)) {
    $rows = foreach ($e in @(@('nosimd', $plain), @('simd', $simd))) {
        $before = Wait-Quiet
        Write-Log "bench rusty_h265 $($e[0]), before: $before"
        $csv = Join-Path $Out "bench-rusty_h265-$($e[0]).csv"
        & (Join-Path $PSScriptRoot 'run-bench.ps1') -Exe $e[1] -Only '^hevc-.* rusty_h265$' -Csv $csv -Affinity $Affinity | Out-Null
        Import-Csv $csv | ForEach-Object { $_ | Add-Member build $e[0] -PassThru | Add-Member before $before -PassThru }
    }
    $rows | Export-Csv -Path $benchCsv
}
& (Join-Path $PSScriptRoot 'summarise.ps1') -Runs $Out -Csv (Join-Path $Out 'runs.csv') -Cells (Join-Path $Out 'cells.csv') | Out-Null
Write-Log "done; power scheme: $(powercfg /getactivescheme)"
