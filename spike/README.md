# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`docking/`](docking/) | Docking spike and the docking crate (O-16); XWayland, the drop heuristic and full screen on a chosen monitor in the docking spike (O-89) | O-16, R-UI-2 on Windows and Linux; O-89, R-UI-30 |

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
written at exit) and `--log` the event log (appended to). For O-89:

- `--x11` builds the event loop for X11 (`EventLoopBuilderExtX11::with_x11`) after a probe
  connection with `x11rb`; if the probe fails the spike starts natively. `--x11-unprobed` skips
  the probe and, when `run_native` fails, tries a second, native `run_native` in the same process.
- `--drop-wait-ms <ms>` resolves a release outside the window at an unknown position by the
  pointer's enter into another of the spike's windows (`src/watch.rs`), waiting up to that long
  before a new float opens.
- `--maximized` opens the main window maximised, so that its tabs sit at known places.
- Every window's toolbar has **Full screen** with **On monitor 0/1/2** (`ViewportCommand::SetMonitor`)
  and **Leave full screen**. The layout file keeps a full-screen window's monitor index, size and
  refresh rate; at the next start the window opens with `ViewportBuilder::with_monitor`, and the
  restore check leaves full screen when the monitor differs by more than 0.5 pt or 0.5 Hz
  (`src/fullscreen.rs`).
- [`linux/`](docking/linux/) holds the scripts the VM runs: `run.sh` starts a run,
  `pointer.py` drives pointer and keyboard through Mutter's remote-desktop D-Bus interface,
  `scale.py` sets the monitors' scale, `orca.sh` walks the main window with Orca's debug log on,
  `upload.sh`, `build.sh` and `agent.sh` move files and jobs; [`host/serve.py`](docking/host/)
  serves them from the host on 127.0.0.1.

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

### Results of 2026-12-20 (O-89)

[`results/linux/o89/`](docking/results/linux/o89/) holds the event log, layout file, session and
pointer script of every run, and Orca's speech where Orca ran. Same VM: GNOME Shell 48.7, two
guest displays of 1278 × 798 side by side, `egui_tiles`. XWayland means the spike built for X11
(`--x11`) in the GNOME Wayland session; X11 means the GNOME on Xorg session.

**XWayland** (`xw-dock`, `xw-dock2`, `xw-scale-*`, `xw-orca`)

| Check | Result |
|---|---|
| Backend | the probe connects, `X11 (Xlib)` window handles; Mutter draws the title bar |
| Float at the release point | asked (150, 300) on display 1, observed (150, 300); asked (1578, 300) on display 2, observed (1578, 300) |
| Drop on another of our windows | docks by position, e.g. Layers released at (350, 500) into the float |
| Restore after restart | exact for main window and float, (1278, 0) and (150, 300); (0, 32) and (1578, 300) |
| Shift+Escape in a float | stops |
| Orca 48.1 | speaks the same as for the native Wayland window: "Log geometry button", "Full screen button", "Emergency stop button", "Track power: on button", and after Shift+Escape "Track power: off button"; the first Tab speaks no control in either run |
| 100 % | 1 px/pt, as native |
| 150 %, `xwayland-native-scaling` on | 2 px/pt, monitor 852 × 532 pt; Mutter scales the buffer by 0.75; text slightly softer than the native window, but sharp |
| 150 %, `xwayland-native-scaling` off | 1 px/pt, monitor 852 × 532 pt; Mutter scales the buffer up by 1.5; text visibly blurred |
| Changing `xwayland-native-scaling` | takes effect only when Xwayland restarts (the guest was rebooted); changed while Xwayland runs, X11 windows get 1 px/pt in a 1704 × 1064 desktop |
| Refresh rate reported | 59.88 Hz at 100 %, 59.889 Hz at 150 % with `xwayland-native-scaling` and 59.775 Hz without, where Wayland and X11 report the mode's 59.998 Hz; 59.92 Hz on a 1024 × 768 display where they report 59.999 Hz |

**The X11 setting's fallback** (`x11-*`): with `DISPLAY` unset the probe fails ("$DISPLAY variable
not set") and with `DISPLAY=:99` it fails ("Connection refused"); both times the spike starts
natively on Wayland. Without the probe, the first `run_native` fails ("Failed to open connection
to X server") and the second fails with "EventLoop can't be recreated": winit 0.30.13 lets an event
loop be created once per process, even after a failed attempt, so the fallback has to decide before
the event loop is built.

**Drop by the pointer's enter, natively on Wayland** (`wl-drop`, `--drop-wait-ms 500`): the release
outside the window arrives in window-local coordinates, e.g. (1896, 340) or (−1411, 333), with the
window's position unknown. In 10 of 10 drops between the main window and a float (one single, one
back, then four round trips) the other window reported the pointer's enter in the same frame as the
release, 0.0 ms after it, and the panel docked there. A release over the empty desktop and over
GNOME's top bar reported no enter and opened a new float after 539.7 ms and 527.8 ms.

**Full screen on a chosen monitor** (`fs-wl`, `fs-xw`, `fs-x11`), the main window, the same on
Wayland, XWayland and X11:

| Check | Result |
|---|---|
| `SetMonitor(1)` | full screen on display 2 (monitor index 1 is display 2 on all three) |
| Restart with `with_monitor(1)` | full screen on display 2 again; size and refresh rate match the saved ones |
| Display 2 removed while the window is full screen there | the compositor moves it to display 1, still full screen; egui 0.38.1 reports the monitor's size and refresh rate, not its index, so the spike would save index 1 |
| Restart without display 2 | the index is out of range and ignored; the window opens as a normal window (on XWayland and X11 at (0, 32), not at the saved (1278, 0)) |
| Restart with display 2 at 1024 × 768 | the window opens full screen on display 2, the check sees 1023 × 768 (1024 × 768 on XWayland) instead of 1278 × 798 and leaves full screen; the window stays full screen for 2.1 to 2.3 s, as the spike checks after 30 frames, though the monitor is reported 0.56 s after start on Wayland |

Not checked: full screen of a float, and full screen at a fractional scale.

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
