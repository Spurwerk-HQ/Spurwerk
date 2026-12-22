# Results of the camera decoding spike

**Pass 3 (2026-12-22) is the result.** Passes 1 and 2 (2026-12-21, below) ran beside other
programs' builds and measured only up to the texture upload.

## Pass 3

`pass3/cells.csv` has one row per cell over three runs, `pass3/runs.csv` one row per run. All 75
runs are valid: reference scheme active, PERFBOOSTMODE 0, affinity 0x00FF0000 applied, processor
samples present. Folders named `invalid-…` are rejected runs and hold no results.

- **Latency** runs from the moment the RTSP or HTTP client hands over the complete access unit to
  three moments: the texture upload returned; the next frame started, an upper bound of present returned; the GPU finished
  the frame's work. Not included: the desktop composition, the copy from the Radeon to the RTX
  5090 that drives the monitors, and the scan-out.
- **Load gate**, set for this machine and not a project rule: a run starts and counts only while
  no foreign process uses more than 0.7 logical processors, and other load in the mask stays at
  most 15 % or foreign load at most 1.2 logical processors. The first two runs passed a limit of
  10 %. Other load in the mask during valid runs: 0 to 15 %.
- **`rusty_h265`** returns a picture only once the next access unit arrives, 40 ms later at 25
  frames per second. The spike ends each access unit with a cut-off slice;
  `examples/end_unit_check.rs` found all 500 pictures of each of four streams identical and none
  late. An end-of-sequence NAL unit does not work: the decoder then skips to the next key frame.
  `pass3-mistimed-rusty_h265/` holds the runs before this change and is not a result.
- **Limits** (`limits/`): 4096 x 2304 (H.264, JPEG) and 4096 x 2176 (H.265) are shown; 4112 x 2304
  and 4096 x 2192 are refused before a decoder sees them.
- **Not measured:** 60 frames per second, a recording across a lost connection, real cameras,
  Linux, macOS and arm64.

## Passes 1 and 2

Measured on 2026-12-21 on the reference machine, in the reference profile
(`docs/runbook/reference-profile.md`): power scheme "Spurwerk reference profile" with
PERFBOOSTMODE 0, affinity 0x00FF0000 for the spike only, the integrated Radeon on DX12, window
1920 x 1080 px at 1 pixel per point. Each run's `profile.txt` records the scheme active during the
run, the scheme restored after it, the requested and applied affinity, the busy share inside and
outside the mask, the maximum frequency and processor performance under load, the GPU engines of
the process and the adapter memory. MediaMTX, the FFmpeg publishers and Docker run in the WSL VM
outside the mask.

**Other load:** other programs (builds and test runs of other work) kept the machine busy during
both passes; the logical processors in the mask were busy 30 to 100 % although the spike's own
share was often below one of them. The wall-clock numbers are therefore upper bounds of latency
and decode time, and the 2160p cells where a decoder fell behind are pessimistic. `bench.csv`
gives the processor time of the decoder per picture, which other load affects far less.

| File | Contents |
|---|---|
| `matrix.csv`, `runs/` | First pass of the view matrix, one directory per run |
| `matrix-pass2.csv`, `runs-pass2/` | Second pass, same matrix, with less other load |
| `bench.csv` | Offline decode on one thread, three passes over each 20 s stream |
| `isolation/` | Panic and hang injected into camera 1 of 4 at its 100th access unit |
| `recording/` | Recorder output and validation (MP4Box 26.07 `-info` and `-diso`, FFprobe and a full FFmpeg decode) per writer and stream, normal and killed |

Columns of the matrix: latency from the access unit's arrival to the upload of its picture in the
frame that draws it (submit and present not included); decode is the decoder call; `fps_min` is
the slowest camera; `dropped_before_decoder` counts access units dropped while the decoder was
behind, up to the next key frame (every 2 s); `superseded_view` counts decoded pictures replaced
before a frame drew them; `process_logical_processors` is the process's processor time per second
over the measured seconds.

The own writer starts the track's decode time at the first received frame instead of the first
recorded one, so the recordings begin with an empty stretch (FFprobe's duration exceeds the
samples' duration); muxide starts at zero. The writer in Spurwerk rebases to the first recorded
sample.
