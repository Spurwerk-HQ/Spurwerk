# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`text-and-theme/`](text-and-theme/) | Text layout and run-time theme spike | O-28, O-34 |

## text-and-theme

An egui 0.38 window with three views:

- **Text:** right-to-left, complex-script and fallback samples, a right-to-left text field and a
  mirrored row; `reference.html` renders the same texts in a browser for comparison.
- **Themes:** one of each common widget, with Dark, Light, an illustrative high-contrast theme,
  larger text and a second font switched at run time.
- **Platform:** what eframe reports next to what Windows reports when read directly.

Every change the window sees is logged with a timestamp to the window, standard output and
`spike-log.txt`.

```powershell
cargo run --locked --release -- --shots shots
```

```powershell
cargo run --locked --release -- --no-system-fonts --pack-font C:\Windows\Fonts\arial.ttf --pack-font C:\Windows\Fonts\Nirmala.ttc
```

F12 saves a screenshot to `live-shots/`.

### Linux

[`linux/`](text-and-theme/linux/) holds the scripts run in the Debian 13 test VM:
`root-setup.sh` (build packages, automatic login of the test account), `user-build.sh` (Rust
1.100.1 and the build), `set-session.sh` (GNOME on Wayland or on Xorg) and `linux-test.sh`, which
runs the spike in the logged-in session, switches the GNOME settings with `gsettings` and logs
what the settings portal reports.
