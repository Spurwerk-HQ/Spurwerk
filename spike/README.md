# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`flatpak/`](flatpak/) | Flatpak permissions spike (O-49) | O-49, ADR-0014 rule 3, ADR-0015 rule 7, R-NF-14, R-NF-15, R-NF-17, R-UI-24, R-UI-26 |

## flatpak

A console program with an eframe 0.38.1 window, packed into a Flatpak on the Freedesktop 26.08
runtime with exactly the permissions of ADR-0014 rule 3: `--socket=wayland`,
`--socket=fallback-x11`, `--device=dri`, `--share=network` and `--device=all`. Nothing in it
talks to railway hardware; it only counts the serial devices it can see.

- **Commands** (`src/main.rs`): `env` lists what the sandbox shows; `a11y-bus` tries the
  accessibility bus; `open-project`, `save-as`, `choose-backup` and `choose-import` open the
  file-chooser portal and record the chosen paths in the data root; `save`, `backup`, `import`
  and `reopen` use the recorded paths in a later process without a dialog; `open-arg` takes paths
  that the desktop forwards; `settings` and `watch-settings` read the settings portal; `gui`
  opens the window. Every command appends to `spike-log.txt` in the data root.
- **Portals** (`src/portal.rs`, ashpd 0.14.3 on zbus 6): `OpenFile` with a `*.spwk` filter, with
  `directory` for one folder or several, and `SaveFile`; the Documents portal's `GetHostPaths`
  names the host path behind a `/run/user/<uid>/doc/<id>/` path.
- **Files** (`src/files.rs`): atomic save writes `.<name>.spike-tmp-<pid>` next to the target,
  syncs it, renames it over the target and syncs the folder; a backup is written the same way
  into the chosen folder, which keeps the two newest and deletes older ones; the import walks a
  chosen folder with limits of depth 8 and 20,000 entries, reads one file and tries to create
  one (the write probe).
- **Window** (`src/gui.rs`): a heading, the buttons Open Project, Save Project and Emergency
  stop, a tick box Track power, a text field Project name and a status label. After 6 s the
  window moves its own focus every 3 s, so a screen reader announces each control without input.
- **Desktop integration** (`flatpak/`): the manifest, a desktop file with
  `Exec=spwk-spike-flatpak open-arg %F` and a MIME type for `*.spwk`.

The test machine was the Debian 13 VM `spwk-test-debian13` (VirtualBox 7.2.24 on Hyper-V, one
vCPU, no GPU, kernel 6.12.122), GNOME Shell 48.7 on Wayland with Nautilus 48.3,
xdg-desktop-portal 1.20.3, xdg-desktop-portal-gnome 48.0, xdg-desktop-portal-gtk 1.15.3,
at-spi2-core 2.56.2 and Orca 48.1, Flatpak 1.16.6, flatpak-builder 1.4.4, bubblewrap 0.12.0 and
xdg-dbus-proxy 0.1.6 from Debian, and the Freedesktop 26.08 runtime and SDK
(`freedesktop-sdk-26.08.6`) from Flathub. Rust 1.100.1 built the binary in the VM; the manifest
copies it in, because no Rust SDK extension was installed. Stand-ins, all synthetic and none of
them XTrackCAD or JMRI data:

- an XTrackCAD installation in `/usr/share/xtrkcad`, where Debian's `xtrkcad-common` puts its
  data, owned by root;
- a JMRI installation unpacked into `~/JMRI` and JMRI's user folder `~/.jmri`;
- `~/Documents/Spurwerk/spike-project.spwk` to open, `opened-from-files.spwk` to open from Files,
  and an empty `~/Backups`.

```sh
sudo sh linux/root-setup.sh
```

```sh
sh linux/user-setup.sh && sh linux/build.sh
```

```sh
sh linux/run.sh 11-open-project open-project
```

```sh
sh linux/a11y-check.sh 07-a11y-gui-talk 30 --talk-name=org.a11y.Bus
```

```sh
sh linux/settings-check.sh 03-settings
```

- `linux/root-setup.sh` installs Flatpak and flatpak-builder from Debian and lays out the
  XTrackCAD stand-in; `linux/user-setup.sh` installs the runtime and SDK for the test account and
  lays out the other stand-ins; `linux/build.sh` builds the binary and the Flatpak, exports it as
  a single-file bundle and installs that.
- `linux/run.sh <label> <command>` runs one command in the Flatpak and records the host's
  recently-used list and the document store's entries for the app before and after;
  `FLATPAK_RUN_OPTS` adds options to `flatpak run`.
- `linux/a11y-check.sh <label> <seconds> [flatpak run options]` turns Orca on, opens the window
  and records Orca's speech and, through `linux/atspi-dump.py`, the window's accessibility tree
  and focus events as the host sees them; `SPIKE_NATIVE=1` runs the same binary outside the
  sandbox.
- `linux/settings-check.sh <label>` switches GNOME's colour scheme, high contrast, text scaling and
  animations while the spike watches the settings portal, and restores them.
- `host/serve.py` on the Windows host serves the scripts and stores the results;
  `linux/agent.sh` in the VM's terminal runs each numbered job the host offers and sends its
  output back. `linux/press.py` presses a dialog button through AT-SPI where the portal dialog
  showed no keyboard focus.

### Results of 2026-12-19

| Question | With the permissions of rule 3 | Runs |
|---|---|---|
| Open a Project through the portal | Pass. The app gets `/run/user/1000/doc/<id>/spike-project.spwk`; `GetHostPaths` names the host path | 11 |
| Save atomically next to the user's file | Pass. The temporary file is created in the document's folder in the portal, renamed over the target and the folder synced; no temporary file is left on the host | 12, 14, 27 |
| Save as | Pass, through `SaveFile`; the new file gets a document of its own | 13 |
| Recent Projects in a later process | Pass. Every path chosen in the portal is read or listed by a new process without a dialog, after the app restarted and after two reboots | 23, 26, 32 |
| Backups to a chosen folder | Pass. Backups are written atomically inside the folder, and the oldest is deleted when a third is written, also after a reboot | 15 to 18, 28 |
| Import from an XTrackCAD or JMRI installation | Pass. All three folders are walked and read, `~/.jmri` reached by typing its path in the dialog. Every grant is read-write: the write probe creates a file in `~/JMRI` and `~/.jmri`, and only Unix permissions refuse it in `/usr/share/xtrkcad` | 19 to 22, 29 |
| Open a `.spwk` from Files | Pass for the session: `gio open` starts the app through `flatpak run --file-forwarding`, which hands it a document path it can read and record. After a reboot that document is gone: no host path, the file not found | job 11, 30, 32 |
| Accessibility bus | **Fail.** `AT_SPI_BUS_ADDRESS` points at a proxy the app can reach, but the session bus hides `org.a11y.Bus` (`ServiceUnknown`). AccessKit never registers: Orca says nothing of the window, which is missing from the host's application list. With `--talk-name=org.a11y.Bus` Orca speaks every control, as outside the sandbox | 02, 04 to 10, 24, 25, 31 |
| Settings portal | Pass. Version 2: `color-scheme`, `contrast` and `accent-color`, and GNOME's `text-scaling-factor`, `enable-animations` and `high-contrast`, are readable, and every change arrives as `SettingChanged`, each twice. `reduced-motion` gives `NotFound` on GNOME 48 | 03 |

The accessibility result follows from AccessKit 0.25 (`accesskit_unix` 0.24.2): the adapter
connects to the accessibility bus only once `org.a11y.Status` `IsEnabled` on the session bus is
true, and inside the sandbox that service is not visible. The tree itself is complete: with the
permission, and outside the sandbox, the host sees application `spwk-spike-flatpak`, toolkit
AccessKit, and a frame with the heading, the three buttons, the tick box, the field and the label.
The frame and the text field have no accessible name in this spike.

What the portals leave on the host, outside the app's data root:

- The portal's file chooser adds every chosen file and folder to the host's
  `~/.local/share/recently-used.xbel`.
- `flatpak uninstall --delete-data` removes `~/.var/app/<app-id>` and the desktop file, and the
  permission store then holds no permission of the app. But the six document entries with their
  host paths stay in `~/.local/share/flatpak/db/documents`, the running document portal still
  listed them for the app, and the `background` table keeps its entry, without an app (job 13,
  job 14).

The first build failed because flatpak-builder found no `eu-strip` (elfutils was left out by
`--no-install-recommends`); the manifest turns stripping and debuginfo off instead. Installing the
runtime and SDK also pulled in `GL.default//26.08-extra` (470.0 MB), `codecs-extra` (45.7 MB) and
the Locale extensions; installed sizes were Platform 724.5 MB, GL.default 469.9 MB, SDK 1.8 GB.
Rendering fell back to software (Mesa warnings), and eframe reported no system theme on Wayland,
as in O-34; neither comes from the sandbox.

[`results/`](flatpak/results/) holds one folder per run, numbered as above, with `host.txt`,
`stdout.txt` and the run's lines of `spike-log.txt`, and for the window runs `orca-speech.txt`,
`atspi-events.txt` and `atspi-tree.txt`; `setup/` and `build/` the installation, `jobs/` the
output of each job. Not tested: whether the app can make a forwarded document lasting itself, and
whether revoking its own permissions before an uninstall clears the document entries.
