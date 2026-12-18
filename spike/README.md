# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`plan-canvas/`](plan-canvas/) | Plan canvas spike (R-NF-1) | R-NF-1, O-7 (part), the reference profile of 03 §4.17 |
| [`view3d/`](view3d/) | 3D view spike (R-NF-21) | The frame rate behind R-NF-21 (O-52), O-7 (part) |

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
