# Camera decoding spike

Throwaway measurement spike for ADR-0047 and issue #200: which pure-Rust H.264 and H.265 decoder,
which writer for fragmented MP4 recordings, and what performance target a camera view gets. It is
never merged; `results/` holds what it measured.

## What it does

- **Fake cameras** (`scripts/make-streams.ps1`, `scripts/fake-cameras.ps1`): FFmpeg 9.0.2 in Docker
  encodes 20 s synthetic streams at 25 fps without B-frames and a key frame every 2 s (H.264 Main
  and High, HEVC Main and Main 10, MJPEG; 1080p and 2160p). MediaMTX 1.22.1 serves the H.26x
  streams as RTSP 1.0 on `127.0.0.1:8554`, looping; clients use RTP interleaved over TCP. MJPEG is
  served by the spike itself (`serve-mjpeg`) as `multipart/x-mixed-replace` over HTTP on
  localhost, because RTP/JPEG (RFC 2435) cannot carry pictures wider than 2040 px. All cameras of
  a run read the same path, so their pictures arrive at the same moments: the worst case.
- **View** (`view`): one receive thread (retina 0.4.22 on a current-thread Tokio runtime, or the
  HTTP client) and one decode thread per camera. The receiver checks the picture size from the
  parameter sets or the JPEG header against the limits of ADR-0047 rule 5 before anything reaches
  a decoder, and drops up to the next key frame when the decoder's queue of 4 is full. The decode
  thread runs inside `catch_unwind`; the view treats a decode call longer than the budget (1 s)
  as a hang, abandons that thread, marks the camera lost and starts a new generation after 2 s.
  Pictures go as 8-bit Y, U and V planes to the GPU, where a WGSL shader converts them (BT.709
  limited range for H.26x, BT.601 full range for JPEG). The eframe 0.38.1 window is
  1920 x 1080 px at UI scale 1 on the integrated Radeon (DX12), without vsync.
- **Recorder** (`record`): stream copy into fragmented MP4 through `muxide` 0.5.0 or an own
  writer on `mp4-atom` 0.18.0, starting at the last held key frame (pre-roll) and writing one
  fragment per key-frame interval of at least 1 s, flushed to the file after each fragment. The
  own writer's track starts its decode time at the first recorded sample. Passes 1 and 2 used
  `mp4-atom` 0.17.1 (`results/recording`); pass 3 0.18.0 (`results/recording-pass3`).
- **Builds**: `rusty_h265` without default features in `target/release`, and with its `simd`
  feature (`--features h265-simd`) in `target/simd/release`; `results/builds-rusty_h265.txt` holds
  both feature trees.

## Measured

- **Latency** from retina (or the HTTP client) handing over the access unit to three moments of
  the frame that draws its picture: **upload**, when `write_texture` for the planes returned in
  egui's prepare step; **present-returned**, the start of the next `ui` call, the first moment after
  `Queue::submit` and `Queue::present` returned that eframe gives the app (an upper bound: the view
  asks for that frame at once); **GPU-done**, when a `Queue::on_submitted_work_done` callback
  registered then fired, on a thread blocked in `Device::poll`. Passes 1 and 2 measured upload
  only. None of them includes DWM composition, the copy from the Radeon to the display's GPU or
  scan-out.
- **Decode**: the decoder call for one access unit; **convert**: copying its output into 8-bit
  planes (0 where the decoder already gives them).
- **fps**: pictures per camera per second; **dropped**: access units the receiver dropped because
  the decoder was behind, counted over the measured seconds in pass 3; **skipped at start**: access
  units before a new decoder's first key frame (up to 2 s), which passes 1 and 2 counted as
  dropped; **superseded**: decoded pictures replaced before the view took them.
- **Processor and GPU**: the reference profile of `docs/runbook/reference-profile.md` through
  `scripts/run-reference.ps1`, which records in `profile.txt` what §4 step 5 asks, the load before
  the run, own and foreign process load over the measured seconds (`scripts/load.ps1`), and
  whether the run is valid.
- **Pass 3** (`scripts/run-pass3.ps1`): three runs per cell, one after another, each started only
  when the mask is quiet, with only the cell's stream published; invalid runs are repeated.

## How to run

PowerShell 7, Docker with the images `linuxserver/ffmpeg:9.0.2`, `bluenviron/mediamtx:1.22.1` and
`gpac/ubuntu:v26.07.0`, and the power scheme of the reference profile.

```powershell
cargo build --release --locked
./scripts/make-streams.ps1          # media into D:\Coding\Agents\Temp\claude\camera-decoding-spike\media
./scripts/fake-cameras.ps1          # MediaMTX and one publisher per stream
./scripts/run-matrix.ps1            # every cell in the reference profile, into results/runs
./scripts/summarise.ps1             # results/matrix.csv
./scripts/record-tests.ps1          # recordings, kills and validation, into results/recording
./scripts/fake-cameras.ps1 -Stop

# pass 3
cargo build --release --locked --features h265-simd --target-dir target\simd
./scripts/fake-cameras.ps1 -MediaMtxOnly
./scripts/run-pass3.ps1             # resumable; results/pass3 with runs.csv and cells.csv
./scripts/fake-cameras.ps1 -Stop
```

A single run: `./scripts/run-reference.ps1 -Name test -SpikeArgs '--url',
'rtsp://127.0.0.1:8554/h264-main-1080p', '--codec', 'h264', '--decoder', 'rust_h264', '--cameras',
'4'`; add `'--inject', 'panic@60'` or `'hang@60'` to break the first camera's decoder at its 60th
access unit.
