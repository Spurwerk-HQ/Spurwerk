# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`plan-canvas/`](plan-canvas/) | Plan canvas spike (R-NF-1) | R-NF-1, O-7 (part), the reference profile of 03 §4.17 |
| [`view3d/`](view3d/) | 3D view spike (R-NF-21) | The frame rate behind R-NF-21 (O-52), O-7 (part) |
| [`emergency-stop/`](emergency-stop/) | Emergency-stop path spike (O-45) | The time from a stop input to the wire against the budget of O-45, the design of ADR-0011 |

## plan-canvas

An egui 0.38.1 window whose canvas draws a synthetic large layout (03 A3: 5,000 H0 track pieces,
200 signals, 300 feeders, 300 feedback sections, 150 blocks) from retained wgpu buffers:

- **Layout:** cells of three concentric ovals with two turnouts, and yard ladders of eight 15°
  turnouts with their tracks, five by six cells of 2.4 × 1.2 m per level, further levels stacked
  with an offset.
- **Retained buffers:** lyon tessellates every piece once into tiles of 500 mm; a vertex holds
  the point on the path and lyon's stroke normal, and the shader picks the width per zoom, so one
  buffer serves every zoom. Sleepers are instanced quads.
- **Level of detail:** centre lines while the rails would lie closer than 3 dip (design system
  14 §5), rails from there, sleepers from 0.75 dip/mm; object and turnout labels from 0.8 dip/mm,
  every piece's label from 2 dip/mm.
- **Spatial index:** `rstar` R*-trees of the pieces and the labelled objects cull the labels and
  hit-test the pointer every frame; tiles are culled against their bounds.
- **Overlay:** rail A orange and solid, rail B turquoise and dashed (polarity, design system 14
  §5); a dot grid in the shader.

`--run <name>` plays a fixed script of 3,240 frames after 120 warm-up frames: fit view, zoom into
a yard to 4 dip/mm with sleepers, pan, zoom out to 0.6 dip/mm, pan, zoom and pan at 1.5 dip/mm,
zoom out, and three zoom bursts. It writes the interval of every frame to `frames.csv` and the
percentiles per phase to `summary.txt`, then closes. Without `--run` the window is interactive:
drag pans, Ctrl+wheel or the wheel zooms.

```powershell
cargo build --locked --release
```

```powershell
.\windows\new-reference-scheme.ps1
```

```powershell
.\windows\run-reference.ps1 -Name ref-5000
```

```powershell
.\windows\run-reference.ps1 -Name ref-20000-egui -SpikeArgs '--pieces','20000','--egui-tracks'
```

- `windows/cpu-topology.ps1` lists the cores and L3 caches with their logical-processor masks.
- `windows/new-reference-scheme.ps1` creates the power scheme `Spurwerk reference profile`, a copy
  of High performance with processor boost off.
- `windows/run-reference.ps1` activates that scheme, starts the spike, limits it to cores 8 to 11
  (`0x00FF0000`, the CCD without 3D V-Cache), samples the processor and GPU-engine counters, and
  switches back to the previous scheme. With `-Interactive` it starts the spike without its script,
  for use by hand in the reference profile; `-Exe` runs another spike, such as `view3d`.
- The spike itself renders on the adapter whose name contains `Radeon` (`--adapter`), on DX12
  (`--backend`), with 4× MSAA (`--msaa`) and without vsync, and sets its window to 1920 × 1080
  physical pixels at 100 % scale (`--native-window` leaves it).
- `--egui-tracks` draws the tracks as egui shapes, tessellated in every frame, for comparison;
  `--shots <dir>` saves a PNG at the end of each phase (not a measurement).

[`results/`](plan-canvas/results/) holds `summary.txt` and `profile.txt` of every run of
2026-12-18 and three screenshots.

## view3d

An eframe 0.38.1 window that draws the plan canvas spike's layout, extruded, with a wgpu 30
pipeline of its own: an egui paint callback renders the scene offscreen in `prepare` and blits it
into egui's pass in `paint`. Layout, geometry, adapter choice and window setup are the plan canvas
spike's modules, included by path.

- **Scene:** one chunk per cell of 2.4 × 1.2 m (75 at 5,000 pieces), each with its board at 900,
  1,300 or 1,700 mm, fascias, legs under level 0, a terrain height field on a 20 mm grid (flat
  within 45 mm of track, hills up to 140 mm), and ballast and rails extruded along the centre
  lines; 12 stand-in houses and 150 trees per cell, sleepers every 7.5 mm and the 200 signals as
  instanced unit meshes. In all 1.42 million mesh triangles and 155,280 sleepers.
- **Rendering:** 4× MSAA into an sRGB target, reverse-Z depth with an infinite far plane,
  hemisphere and sun light with fog; frustum culling per chunk, sleepers only within 3 m of the
  eye. Optionally a 4096 × 4096 shadow map of the sun with filtered comparison, rendered in every
  frame or once.
- **Script:** `--run <name>` plays 120 warm-up frames, then three phases of 900 frames: orbit
  round the whole layout from 3.6 m above the floor, fly 250 mm over level 1 across the layout,
  and walk at the eye height of an H0 figure (19.5 mm) beside a yard track, looking about. The
  outputs are those of the plan canvas spike, with the peak chunks, draws and triangles per phase.
  Without `--run` the window is interactive: drag turns, the wheel zooms, W A S D Q E move.

```powershell
cargo build --locked --release
```

```powershell
..\plan-canvas\windows\run-reference.ps1 -Exe .\target\release\spwk-spike-view3d.exe -Out .\results -Name ref-a
```

```powershell
..\plan-canvas\windows\run-reference.ps1 -Exe .\target\release\spwk-spike-view3d.exe -Out .\results -Name ref-shadows-a -SpikeArgs '--shadows','frame'
```

- `--shadows off|frame|once` and `--shadow-size <px>` set the shadow map; `--msaa`,
  `--sleeper-range <mm>|all`, `--terrain-grid <mm>`, `--houses`, `--trees` and `--pieces` vary the
  load. `--adapter`, `--backend`, `--vsync`, `--native-window` and `--shots <dir>` work as in the
  plan canvas spike; the shots are taken in the middle of each phase.

[`results/`](view3d/results/) holds `summary.txt` and `profile.txt` of every run of 2026-12-18,
and screenshots of the three phases without and with shadows.

## emergency-stop

A console program with the threads of the app around the stop path of ADR-0011, against three
fake peers in the same process. Nothing in it talks to real hardware.

- **Peers:** a UDP peer that takes 20-byte frames like a Z21, a TCP peer on one stream with
  `TCP_NODELAY` (`--tcp-nodelay off` clears it on the app's side) that takes 90-byte frames like
  JMRI's WebSocket, and a serial peer on an anonymous pipe that reads in 16-byte chunks and lets
  the bytes through at the line rate of 115,200 baud 8N1, standing in for the serial backends
  after 1.0. The UDP and TCP peers answer every drive
  frame with the bytes processed; every peer confirms a power-off frame. With `--peers slow` the
  UDP peer takes 2 ms and the TCP peer 5 ms per drive frame while the app sends one every
  millisecond.
- **Faults:** the runtime thread keeps every command queue full (64 frames); the UI thread blocks
  for 2 s at a time (`--ui blocked`); `--hogs <n>` starts busy threads that share the eight
  logical processors the process may use; the watchdog trials stop the UI or runtime heartbeat
  until its limit of O-45 (3 s, 1 s) runs out.
- **Latch:** one thread that sees the input slot, the watchdog deadlines and the connection
  heartbeat every 200 ms. A stop sets the latch once, fills each lane's slot and wakes it; the
  lane writes a locomotive stop and then a power-off frame, repeats both every 100 ms until the
  peer confirms, and drops every queued drive frame until the release. With `--latch-timer tick`
  the latch waits for its deadlines in a timed park; with `hires` a timer thread parks until
  shortly before the next deadline, sleeps the rest on a high-resolution timer and wakes it.
- **Designs** (`--design`): `single`, one writer thread per connection that checks the stop slot
  before every frame it takes from the queue; `handover`, a queue writer and a lane thread that
  takes the connection at the next frame boundary, as ADR-0011 is written; `mutex`, both threads
  writing through a shared `Mutex` around the socket.
- **Bytes below the app** (`--window`): each queue writer keeps at most this many drive frames
  sent but not processed by the peer, from its answers or, on serial, from the line rate;
  `--window none` leaves it to the OS buffers.
- `--priority normal|highest|time-critical` sets the priority of the latch and lane threads; the
  peers run at time-critical, since they stand in for other machines.

Each run takes `--trials` stops by input and `--watchdog-trials` stops by each watchdog, with
300 to 500 ms between them. It writes every trial to `trials.csv` (times in µs after the input:
latched, handed to the lane, picked up, given to the OS, locomotive stop and power off at the
peer, confirmed), every heartbeat's delay to `heartbeats.csv`, and the percentiles per source and
connection to `summary.txt`. The branch keeps `summary.txt` and `profile.txt` of every run in
`results/`, and those of the first series, which ran before a lost wake-up of the heartbeat in the
`handover` and `mutex` lanes was fixed, in `results/first-series/`.

```powershell
cargo build --locked --release
```

```powershell
.\windows\run-all.ps1
```

```powershell
.\windows\run-all.ps1 -Only ref-single,ref-mutex-slow
```

`windows/run-all.ps1` runs the configurations of 2026-12-19 through the plan canvas spike's
`run-reference.ps1`, in the reference power scheme on cores 8 to 11.

The `ref-chosen` runs measure the design that went into ADR-0011: `handover`, a window of two
frames, `highest` and `hires`. With the UI thread blocked and every queue full, the stop's
power-off reached the peers at most this long after the input:

| Run | UDP | TCP | Serial | Watchdog latched after its deadline |
|---|---|---|---|---|
| `ref-chosen` | 0.63 ms | 0.79 ms | 7.46 ms | 0.73 ms |
| `ref-chosen-slow` | 5.47 ms | 10.98 ms | 9.43 ms | — |
| `ref-chosen-load` | 1.01 ms | 1.89 ms | 4.83 ms | 0.64 ms |

No drive frame followed a stop, and no power-off came before its locomotive stop. A watchdog's
power-off reached the serial peer up to 15.67 ms after the deadline. What the other runs showed,
and why the other designs were not chosen, is in ADR-0011; the conditions are in the
[reference profile](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/runbook/reference-profile.md)
§7.
