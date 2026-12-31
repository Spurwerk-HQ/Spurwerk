<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="branding/spurwerk-logo-on-dark.svg">
    <img alt="Spurwerk" src="branding/spurwerk-logo-on-light.svg" height="48">
  </picture>
</h1>

Spurwerk by greluc uses the [Flieder design system](docs/design/shared-components.md).
The primary button is lime in Dark and violet in Light and both high contrast themes.
Moving focus keeps the button width steady. Dimmed and personal themes keep their own colours.
An active toggle button has a line along its lower edge.
With system contrast enabled, the pointer highlights the whole check box including its label.
A magnifying glass marks the filters in Feedback and Protocol monitor.
The operation prototype starts in System with Dark as its fallback. It follows contrast
requests on Windows and Linux and uses the colours of Windows contrast themes. A fixed
theme keeps its colours. Text size, cursor width and reduced motion follow the settings
the desktop reports. Choose Light, Dark, either high-contrast mode, Dimmed or a personal
theme in Settings.
The independent emergency stop and track power controls keep their reserved symbols
and safety colours.

Settings show any safety colour replacements alongside other contrast warnings
for personal themes.

Tables report the current row position and total row count to assistive technology,
including when you sort the rows.

Flieder 0.11.1 distinguishes workspaces from local views. Hover over a shortened
workspace or panel title to read it in full. Choose the control size
in Settings. Automatic starts at Comfortable and uses Touch on confirmed touch
devices. On mixed devices you can also choose Compact or Comfortable.
In narrow panels the throttle and accessory controls wrap to keep their full size.

The offline guide and website keep a margin on narrow screens and wrap the
header controls. Choose screen and print colours separately and print in A4
portrait or landscape. The language link opens the same chapter even
when scripts are off. With scripts enabled, it also keeps the current section.

> Early development: the first code exists, but there is no release yet. Short form: SPWK.

Spurwerk is a planned open-source desktop application for model railways that covers a layout's
whole life in one tool:

- **Plan:** lay track from manufacturer libraries, shape flex track and add easements and helices.
  Set heights or grades on the plan or in 3D, see the resulting percentages and get a warning
  wherever a grade exceeds the limit for the Project or track gauge. Check the electrical design
  live for short circuits, wrong polarity, dead sections and reversing sections.
- **Simulate:** run the planned layout before building it: trains that brake like the real models,
  the wiring under load, signals, automation and timetables in fast-forward, and a mix of real and
  simulated hardware while the layout is being built.
- **Build:** parts and shopping lists, wiring, feeder and address lists, benchwork and roadbed
  documents, 1:1 templates, and a guided commissioning of the real layout.
- **Manage:** rolling stock, decoders and their CVs, maintenance records.
- **Operate and control:** control panel, throttles, routes, signals and interlocking, automatic
  operation, timetables and car forwarding, on real hardware or on a virtual layout.

It aims at the combined feature set of [XTrackCAD](https://xtrackcad.org/), LiveRail and
[JMRI](https://www.jmri.org/), offers the functions of the track planner AnyRail where
they fit its principles, and adds selected features of other tools. It is
local-first. Spurwerk requires no account or cloud service and sends no telemetry.

[Spurwerk Depot](https://github.com/Spurwerk-HQ/Spurwerk-Depot) is a separate, self-hosted
inventory application. Before 1.0, both desktop and headless Spurwerk must let users find and
link existing stock, create records and edit them from either application. The connection is
off by default. The local Collection works independently of Depot. See the
[requirements](docs/plan/03-requirements.md#48-collection-and-management-r-col) and
[roadmap](docs/plan/05-roadmap.md).

**Platforms (planned):** the desktop application runs natively on Windows and Linux (x86-64 and
arm64) and on macOS on Apple Silicon, installed or, on Windows and Linux, as a portable version;
on Windows as an MSI or a ZIP, on macOS as a ZIP with the app, on Linux as a Flatpak, an
AppImage, a DEB package or an RPM package. The minimum versions are Windows 11 24H2, macOS 26,
Debian 13, Ubuntu 26.04, Red Hat Enterprise Linux 10 and Rocky Linux 10.
It keeps everything it stores in one folder, so updates take over all settings and data, and
uninstalling can leave nothing behind. Undo and redo, a configurable autosave and backups of all
data and settings, with restore, protect the user's work. A later server variant runs the layout
control without a window on Linux, for example on a single-board computer at the layout, and is
used from a browser; it will ship as a DEB package and an OCI container image for Docker and
Podman.

Standard drop-down lists wrap at both ends. An outside click closes the list on release.
On Windows and Linux the menu bar has one Tab stop. A pointer opens a menu without
selecting a command. Use the arrow keys to select one before pressing Enter.

Personal themes use [Flieder schema 2](docs/adr/0074-portable-theme-profiles.md).
Each `profile.theme.toml` supplies one ID, four common palettes and a profile
default. Select a variant in the appearance settings. Native panel windows retain
their own layouts with the shared Flieder tiles adapter.

## Status

The plan is written and its first milestone, M0, is being built. `cargo run --locked` starts what
exists so far. Start with [`docs/README.md`](docs/README.md):

- [`docs/plan/00-initial-plan.de.md`](docs/plan/00-initial-plan.de.md) — the initial plan (German)
- [`docs/plan/01-review.md`](docs/plan/01-review.md) — its review
- [`docs/plan/03-requirements.md`](docs/plan/03-requirements.md),
  [`04-architecture.md`](docs/plan/04-architecture.md),
  [`05-roadmap.md`](docs/plan/05-roadmap.md) — the living plan
- [`docs/open-points.md`](docs/open-points.md) — what is still to be decided

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md), the [Contributor License Agreement](CLA.md) and the
[Code of Conduct](CODE_OF_CONDUCT.md). Report a vulnerability privately, as the
[security policy](SECURITY.md) describes.

## Licence

Licensed under the [GNU General Public License, version 3 or any later version](LICENSE.md)
(`GPL-3.0-or-later`, ADR-0004), except where a part states another licence. The project's
own Catalogue data, published as the open article database, will be licensed under the Open Database
License (ODbL, ADR-0028 rule 7). Track libraries, decoder definitions and other data of third-party
tools are not part of this repository and keep their own licences.
