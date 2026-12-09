# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`accesskit/`](accesskit/) | AccessKit spike | O-37 |

## accesskit

An egui 0.38 window with a workbench built from egui's own widgets (menu bar, toolbar, object
table, layer tree, inspector, status bar, modal dialog) around a custom-drawn plan canvas. Each
canvas object is a node of its own in the AccessKit tree, with the roles of design system 14 §6
(`--fallback-roles` switches to the fallback). The status bar is a polite live region, the notice
band of the emergency stop an assertive one.

The tour (`--tour`, or the toolbar's "Start tour") moves the focus through the workbench and the
canvas and triggers the announcements, one step per pace; the status bar shows what each step
exposes. Every focus change and announcement is logged with a timestamp to `spike-log.txt`.

```powershell
cargo run --locked --release -- --tour --step-ms 4000 --stable-live-ids
```

`--stable-live-ids` gives the status bar's live region an explicit id; without it the id changes
when the notice band appears. `--tour-from <n>` starts the tour at step n. F12 saves a screenshot
to `live-shots/`.

`--probe` runs the Shift+Escape probe of design system 16 §5 instead: each scenario puts the
focus into a text field, onto a canvas object, into an open menu or a modal dialog, logs a ready
line with the keys to send, and logs the state again once they have arrived. The app takes
Shift+Escape at the start of each frame, before any widget.
[`windows/shift-escape-probe.ps1`](accesskit/windows/shift-escape-probe.ps1) sends the keys and
records NVDA's speech beside it.

### Windows

[`windows/uia.ps1`](accesskit/windows/uia.ps1) logs the window's UI Automation focus, live-region
and notification events and writes tree dumps at given times; the screen readers' own output came
from NVDA's log at level "input/output" and from listening to Narrator.

### Linux

[`linux/a11y-test.sh`](accesskit/linux/a11y-test.sh) runs the tour in the logged-in GNOME session
of the Debian 13 test VM with Orca writing its debug log, and
[`linux/atspi-watch.py`](accesskit/linux/atspi-watch.py) logs the AT-SPI tree and events beside it
(needs `python3-pyatspi`).
