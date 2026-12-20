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
when the notice band appears. `--name-window` gives the window's root node the window title as
its name, which egui leaves empty. `--describe-selected` gives a selected canvas object the
description "Selected", the cue of design system 08 §2. `--tour-from <n>` starts the tour at
step n. F12 saves a screenshot to `live-shots/`.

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
[`linux/atspi-watch.py`](accesskit/linux/atspi-watch.py) logs the AT-SPI tree and events of the
spike's window beside it, found by the spike's process id, through `gi.repository.Atspi`, which
Orca already needs. `PACE` sets the step time in ms:

```sh
PACE=5000 linux/a11y-test.sh wayland --stable-live-ids
```

[`linux/results/`](accesskit/linux/results/) holds one run each in GNOME on Wayland and GNOME on
Xorg (the third X11 run; the first two ran before the watcher found the spike's window), and three
more on Wayland after the VM moved to kernel 6.12.122: with `--fallback-roles`, with
`--name-window`, and with `--name-window --describe-selected`:
`orca-speech.txt` is Orca's speech, the `SPEECH OUTPUT` lines of its debug log;
`atspi-events.txt` and `atspi-tree-<n>.txt` are the watcher's events and tree dumps (at the start,
after the emergency stop, with the dialog open); `spike-log.txt` is the spike's own log and
`session.txt` the session, versions and screen-reader status. The VM ran Debian 13 with GNOME
48.7, Orca 48.1 and AT-SPI2 2.56.2 on 1 vCPU under VirtualBox 7.2.24.

#### Drop-down list's choice

`--combo-choice` sets where the inspector's drop-down list puts its current choice besides the
value egui sets, which accesskit_unix 0.24.2 passes to no AT-SPI interface
([AccessKit/accesskit#824](https://github.com/AccessKit/accesskit/issues/824)): `value` (only
egui's value), `child` (a selected `MenuListOption` child holding the choice while the list is
closed), `child-per-choice` (the same child with an id of its own for each choice, so that a new
choice replaces the node and AccessKit reports a selection change on the combo box) or
`description` (the combo box's description). The tour has three steps for it after focusing the
drop-down list: a new choice with the focus left on it, the list opened and the list closed. The
watcher's tree dumps for these runs are taken at the start, after the new choice, with the list
open, after the emergency stop and with the dialog open, and its tree lines name a combo box's
selected children.

The four `wayland-combo-<choice>` folders hold one run of each on Wayland, all with
`--stable-live-ids --name-window --describe-selected` and a pace of 5000 ms.

#### Drop-down list by keyboard

`--combo-list ui-kit` builds the inspector's open list as design system 11 §5 describes it: the
list named by the field's label, its entries `ListBoxOption`s, Alt+Down on the closed field opens
it, Enter on an entry chooses it and closes the list, and the focus returns to the field whenever
the list closes. `--combo-open-focus` sets where the focus goes when the list opens: `field`
(egui's own behaviour; the first Down enters the list) or `choice` (the current choice).
`--combo-selected` sets which entry of the open list carries the selected state: `choice` (the
current choice) or `focus` (the focused entry). `--combo-list egui` keeps egui's own list.
`--focus <tour key>` focuses a widget one pace after the window opens, and every key press is
logged.

[`linux/combo-keys.sh`](accesskit/linux/combo-keys.sh) focuses the drop-down list with Orca
writing its debug log and sends, 3 s apart, Space, Down, Down, Up, Escape, Alt+Down, Down, Down,
Return, Return, Escape through Mutter's remote-desktop interface
([`linux/keys.py`](accesskit/linux/keys.py)), which needs no extra package and works in both
sessions. [`linux/build.sh`](accesskit/linux/build.sh) builds the spike in the VM,
[`linux/agent.sh`](accesskit/linux/agent.sh) runs the host's jobs in the logged-in session,
[`linux/set-session.sh`](accesskit/linux/set-session.sh) switches between GNOME on Wayland and on
Xorg without sudo, and [`host/serve.py`](accesskit/host/serve.py) serves the files and stores the
results on the host:

```sh
linux/combo-keys.sh wayland-combo-keys-choice --combo-list ui-kit \
  --combo-choice child-per-choice --name-window --combo-open-focus choice
```

The `<session>-combo-keys-<variant>` folders hold one run of each variant in GNOME on Wayland and
GNOME on Xorg, all with `--combo-list ui-kit --combo-choice child-per-choice --name-window`:
`choice` adds `--combo-open-focus choice`, `field` adds `--combo-open-focus field`, `follow` adds
`--combo-open-focus choice --combo-selected focus`. `keys.txt` is the time each key was sent; the
watcher's tree dumps are taken with the list open, after Escape, after a choice and with the list
open again.

[`windows/combo-keys.ps1`](accesskit/windows/combo-keys.ps1) sends the same keys on Windows
without a screen reader; [`windows/results/`](accesskit/windows/results/) holds the spike's log
of one run of each variant.
