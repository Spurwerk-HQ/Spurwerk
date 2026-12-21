# Results of the camera decoding spike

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
