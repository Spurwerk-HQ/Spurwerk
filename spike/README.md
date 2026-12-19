# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`docking/`](docking/) | Docking spike and the docking crate (O-16) | O-16, R-UI-2 on Windows and Linux |

## docking

An eframe 0.38.1 app whose main window holds five stand-in panels (Plan, Inspector, Layers,
Throttle, Messages) in a docking layout, built once with `egui_dock` 0.23.0 and once with
`egui_tiles` 0.19.0 behind one small `Dock` trait (`src/dock.rs`). Neither crate opens a native
window of its own, so undocking is the spike's own code, the same for both crates:

- **Native floats:** every floating group of panels is an egui immediate viewport
  (`show_viewport_immediate`, `ViewportId::from_hash_of`) with its own docking layout of the same
  crate. A panel gets there by its tab menu (**Float**), by being dragged out of its window and
  released outside it, or, with `egui_dock`, by its own **Eject** entry: the spike turns the
  egui window surface that `egui_dock` creates into a native float.
- **Back again:** **Move to** in the tab menu moves a panel to another window; a tab released over
  another of the spike's windows docks into that window's first tab group; closing a float docks
  its panels back into the main window; a float left without panels closes.
- **Release outside:** the tab being dragged is tracked through each crate's `on_tab_button`
  (`egui_tiles` also has `Tree::dragged_id`). A release outside the window is read from
  `PointerState::interact_pos`, not `latest_pos`: on X11 and Wayland the release outside arrives
  in the same frame as `PointerGone`, which clears `latest_pos` but keeps `interact_pos` (egui
  0.38.1, `input_state/mod.rs`). The window-local position plus the window's inner position gives
  the desktop point, which decides between docking into the window there and a new float there.
- **Every window carries the safety chrome:** emergency stop and track power in the toolbar,
  **Shift+Escape** as the emergency stop from any window (design system 16 §2), and the window's
  geometry in its status bar.
- **Layout file:** **Save layout**, and closing the main window, write one JSON file: per window
  its key, outer position (or `null` where the platform does not report it), inner size, scale
  and the crate's own serde form of its layout. At the next start the floats are opened at their
  saved position and size; 30 frames later the spike logs saved against observed positions.

```powershell
cargo build --locked --release
```

```powershell
.\target\release\spwk-spike-docking.exe --crate dock --fresh --layout layout-dock.json --log events-dock.log
```

```powershell
.\target\release\spwk-spike-docking.exe --crate tiles --layout layout-tiles.json --log events-tiles.log
```

`--crate dock|tiles` picks the crate, `--layout` the layout file (read at start unless `--fresh`,
written at exit) and `--log` the event log (appended to).

### Results of 2026-12-18 and 2026-12-19

[`results/`](docking/results/) holds the event logs, layout files and, for Linux, the session of
every run. Positions are in points; the Windows desktop has two 4K monitors at 150 %, 2560 × 1440
points each.

| Check | Windows 11 | GNOME 48.7 on X11 | GNOME 48.7 on Wayland |
|---|---|---|---|
| Drag a tab out: native float at the release point | yes, both crates | yes, both crates, at (1799, 399) on monitor 2 | float opens; GNOME centres it on the pointer's monitor |
| Float to the second monitor | dragged out there, or moved by the OS | dragged out there | by drag-out (GNOME's placement) or Super+Shift+Arrow |
| Shift+Escape in a float stops; release there | yes | yes | yes |
| Drop a tab on another of our windows docks it there | yes, both ways | yes, into the float on monitor 2 | no: positions are unknown, a new float opens |
| Restore after restart: panels per window | yes | yes | yes |
| Restore after restart: position and monitor | exact, e.g. (3184.7, 496.7) on monitor 2 | exact, (1799, 399) on monitor 2 | no: in both runs the float came back on the primary monitor |
| Move to, Float, close a float docks back | yes | not repeated | Float yes |

- **Windows:** winit captures the pointer during a drag, so positions outside the window arrive.
  The Windows runs used the spike's earlier release code, which read `latest_pos`; the
  `interact_pos` rule was added for Linux, and a re-run on Windows is not recorded.
- **X11:** outer positions are reported and `with_position` is honoured exactly. In the VM the
  windows repaint one interaction late, so screenshots lag; the event log is the record.
- **Wayland:** outer and inner positions are always unknown and `with_position` is not supported,
  by design of the protocol. The compositor places every new window; a drop on another of our
  windows cannot be resolved by position, and a restored float cannot return to its monitor.
  **Move to** still works there.
- **macOS:** not verified, no Mac available (O-74).
- **Two monitors in the VM:** VirtualBox 7.2.24 with a second guest display of 1280 × 800 to the
  right of the first; Debian 13, kernel 6.12.122, Rust 1.100.1.

### The crates

| | `egui_dock` 0.23.0 | `egui_tiles` 0.19.0 |
|---|---|---|
| Licence | MIT | MIT OR Apache-2.0 |
| Floating inside the window | egui window surfaces, menu entry **Eject** | none |
| Native windows | none | none |
| Release outside the window | ignored; the spike tracks the tab | docked at the nearest place inside; the spike takes the tab out first, found by `dragged_id` |
| Persistence | serde of `DockState` | serde of `Tree` |
| Size of `src/` | 7,379 lines | 4,683 lines |
| `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` in `src/` | 92, of them 2 `todo!` in the drag code | 31 |
| `forbid(unsafe_code)` | yes | yes |

The counts are lines matching that pattern in the published crate source, comments included.
