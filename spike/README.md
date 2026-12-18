# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`plan-canvas/`](plan-canvas/) | Plan canvas spike (R-NF-1) | R-NF-1, O-7 (part), the reference profile of 03 §4.17 |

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
  for panning and zooming by hand in the reference profile.
- The spike itself renders on the adapter whose name contains `Radeon` (`--adapter`), on DX12
  (`--backend`), with 4× MSAA (`--msaa`) and without vsync, and sets its window to 1920 × 1080
  physical pixels at 100 % scale (`--native-window` leaves it).
- `--egui-tracks` draws the tracks as egui shapes, tessellated in every frame, for comparison;
  `--shots <dir>` saves a PNG at the end of each phase (not a measurement).

[`results/`](plan-canvas/results/) holds `summary.txt` and `profile.txt` of every run of
2026-12-18 and three screenshots.
