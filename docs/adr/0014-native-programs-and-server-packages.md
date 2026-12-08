# ADR-0014 — Native programs per platform; Flatpak, AppImage and DEB for the Linux desktop; the server variant as DEB package and OCI image

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-08.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-NF-4 · R-NF-9 · R-NF-12 · R-NF-13 · R-CTL-13 · R-SEC-5 · R-SEC-6 · R-SAFE-2 ·
  R-SAFE-8 to R-SAFE-11 · O-12 · O-25 · O-40 · O-41 · O-44 · O-46 · O-48 · O-49 · O-58 ·
  ADR-0001 · ADR-0007 · ADR-0011 · ADR-0015 · [03](../plan/03-requirements.md) §4.17 · [04](../plan/04-architecture.md) §5.2, §8, §12

## Context

@greluc made these requests:

- **2026-12-07:**
  - The desktop variant runs on Windows, Linux and macOS on Apple Silicon.
  - The requirements state a minimum version for each operating system.
  - The app, when run as a server with a web interface, runs on Linux.
  - Every package runs the app as a native program on its system.
  - The server variant is packaged as a DEB package, a Flatpak and a container that follows the
    container standard, such as a Docker image.
  - Later that day: Windows and Linux must run on both AMD64 (x86-64) and ARM64.
- **2026-12-08:**
  - Flatpak is needed only for the Linux desktop app, not for the server.
  - Later that day: the Linux desktop app also ships as an AppImage and a DEB package, besides
    the Flatpak (O-58).

The app already has the pieces: the `headless` feature set of `app` builds the operation runtime,
the backends and `server` without a window (ADR-0007, R-NF-9), and `server` offers the network
services (R-CTL-3, R-CTL-4, R-CTL-13, the integration API of ADR-0009).

Checked at the sources on 2026-12-07:

- **Rust** 1.100.1 (2026-11-27), platform support page:
  - `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`,
    `aarch64-unknown-linux-gnu` and `aarch64-apple-darwin` are Tier 1 with host tools;
    `x86_64-apple-darwin` is Tier 2 with host tools.
  - The floors it states: Windows 10 and Windows Server 2016; Linux kernel 3.2 (x86-64) or 4.1
    (arm64) with glibc 2.17; macOS 11.0 on Apple Silicon.
- **Debian:**
  - The binary package format of `deb(5)` is version 2.0 (dpkg-dev 1.23.12).
  - Debian Policy 4.7.4.1 (2026-03-31) §9.3.1: systemd is the default init system. A package that
    starts a system service includes a systemd service unit, named after the package where it has
    one service.
  - The current stable release is Debian 13 "trixie" (13.8 on 2026-11-21); Debian 12 "bookworm"
    is oldstable under LTS until 2028-06-30.
- **Flatpak:**
  - The latest stable release is 1.18.6; 1.19 is the development series.
  - Flatpak describes itself as a framework for distributing desktop applications. Command-line
    applications also work, but it exports no systemd services to the host.
  - Network access needs `--share=network`, the GPU `--device=dri`. For serial ports it documents
    no permission narrower than `--device=all`.
  - Flathub accepts graphical desktop applications and does not accept console software.
  - A Flatpak can ship as a single-file bundle or from a repository of one's own. App data lives
    below `~/.var/app/<app-id>`.
- **AppImage** (checked 2026-12-08):
  - The runtime is the executable part of every AppImage; it mounts the payload through FUSE and
    starts the entry point. The type 2 runtime is C code, linked statically, so the target
    system needs no `libfuse2`. It has dated releases (the latest is 20251108) and a continuous
    build, each for x86-64 and arm64 among others.
  - Without working FUSE, `--appimage-extract-and-run` extracts the AppImage, runs it and removes
    the extracted files afterwards.
  - Portable mode: a folder next to the AppImage named after it plus `.home` or `.config` becomes
    the app's `$HOME` or `$XDG_CONFIG_HOME`.
- **OCI:**
  - The latest releases are the Image Format Specification v1.1.1, the Runtime Specification v1.3.0
    and the Distribution Specification v1.1.1.
  - An image index lists one manifest per platform, with architectures such as `amd64` and `arm64`.
  - Docker's `image`, `registry` and `oci` build exporters default to OCI media types.
  - `docker run --device` and `podman run --device` add a host device, and Docker notes that
    `--device` cannot be used safely with ephemeral devices.
  - `docker run -p` without an address publishes on all interfaces; `-p 127.0.0.1:…` publishes on
    the host's loopback address only.

## Decision

1. **Desktop variant.**
   - We ship native programs for Windows and Linux (Wayland and X11), each on x86-64 and arm64,
     and for macOS on Apple Silicon, from the first release.
   - Each is built from the same source for a Tier 1 Rust target of its platform and architecture.
   - No emulation or compatibility layer (such as Rosetta 2, Windows' x64 emulation on Arm or WSL)
     and no browser shell. Intel Macs are not a target.
   - Each platform gets an installer and a portable version (R-NF-13, ADR-0015).
2. **Minimum versions.**
   - Every operating system of either variant has a minimum version in the platform table of
     03 §4.17.
   - It is fixed for the desktop variant in M0 and for the server variant with R-NF-9, from the
     vendors' support lifecycles and the floors of the Rust toolchain and the graphics stack, each
     read at the source at that time.
   - It is re-checked before every release (O-40).
3. **Linux desktop as Flatpak, AppImage and DEB package.**
   - The Linux desktop app ships in three formats, each for x86-64 and arm64 and each with the same
     program: a Flatpak, an AppImage and a DEB package (O-58).
   - **Flatpak:**
     - It runs on a current stable Flatpak runtime.
     - Its permissions are only the display (Wayland, X11 as fallback), the GPU (`--device=dri`),
       the network for LAN hardware and JMRI (`--share=network`) and serial devices
       (`--device=all`).
     - Projects are opened and saved through the file-chooser portal, without broad file system
       access.
     - The data root lies in `~/.var/app/<app-id>` (ADR-0015).
   - **AppImage:**
     - One file that runs without installation, built with a stable dated release of the type 2
       runtime.
     - The data root is `$XDG_DATA_HOME/spurwerk`, or the data folder next to the AppImage when it
       is used as the portable version (ADR-0015 rule 4).
     - M0 verifies the arm64 build, the FUSE fallback and how the app finds the folder next to the
       AppImage file (O-25).
     - The runtime is third-party C code inside the artefact. It gets a row in the native-code
       register ([04](../plan/04-architecture.md) §11) and @greluc's approval before M0b builds it.
   - **DEB package:**
     - It uses the binary format and Debian Policy of rule 5, without a service or a system user.
     - It installs machine-wide with administrator rights, as the format requires, and registers
       the launcher entry and the file type `.spwk`.
     - The data root is `$XDG_DATA_HOME/spurwerk` of each user (ADR-0015).
     - Its package name differs from the server's (O-44). The distribution releases it supports
       are part of O-40.
   - The distribution channels (for the Flatpak Flathub, a repository of our own or a bundle) are
     O-41. Further Linux formats are O-25.
4. **Server variant.** The server variant is the `headless` build of `app`: a native Linux program
   for x86-64 and arm64, used through the network services of `server`, the web control panel
   (R-CTL-13) among them. How it is set up without a window is designed with R-NF-9. It is packaged
   as a DEB package and an OCI container image, not as a Flatpak.
5. **DEB package.**
   - It uses the binary format 2.0 of `deb(5)` and follows the Debian Policy current at build time.
   - It carries a systemd service unit named after the package and runs as an unprivileged system
     user of its own.
   - The Debian releases it supports are part of O-40.
6. **OCI container image.**
   - It conforms to the OCI Image Format Specification in the latest edition at build time.
   - It is an image index with one native image per CPU architecture, runs as a non-root user, and
     is tested with Docker and Podman.
   - Serial devices are passed with `--device`. The user guide shows how to handle a device that is
     unplugged and plugged in again.
7. **Safety and security in every server package.**
   - Network services stay off until configured (R-SEC-5). Inside a container they bind to the
     container's interface, and the documented start publishes their ports on the host's loopback
     address only.
   - No track power at start (R-SAFE-2).
   - The emergency-stop path of ADR-0011 is unchanged. Without a window its inputs are the stop
     control on every page of the web interface, the handheld throttles and the stop devices, plus
     the runtime watchdog and the command station's connection watchdog.
   - The server variant switches track power on only while at least one stop input that a person
     operates is enabled: a connected web page with the stop control, a connected handheld
     throttle or a stop device. The watchdogs do not count, because nobody operates them.
   - An ordered shutdown by systemd or the container runtime sends the emergency stop before the
     runtime ends.
8. **Release and CI.**
   - Every package of either variant is a signed release artefact listed in the SBOM (R-SEC-6).
     A packaging tool outside the minimal tool set of O-12 needs @greluc's approval (O-25).
   - CI builds and tests natively on each desktop platform and architecture, including the
     Flatpak, the AppImage and the desktop DEB package, each with the install, update, uninstall
     and leftover checks of ADR-0015 rule 9.
   - Once the server variant exists, CI also builds both server packages for x86-64 and arm64 and
     smoke-tests each against the virtual layout: install, start, a request on loopback, stop.
   - The installer formats for Windows and macOS stay O-25.

## Consequences

- **One code base serves both variants.** The server variant adds packaging and its smoke tests,
  but no second program.
- **Native builds cost CI capacity.**
  - Five desktop targets (Windows and Linux on x86-64 and arm64, macOS on Apple Silicon) and two
    server architectures each need runners that build and test on that architecture; the runners
    are chosen in M0.
  - Every native-code dependency, such as the bundled `libzstd`, must build for all of them.
- **No Intel Macs.** Users with an Intel Mac cannot run the desktop variant; Rust supports
  `x86_64-apple-darwin` only at Tier 2.
- **Three Linux desktop formats serve different users.**
  - The Flatpak fits the desktop app: Flathub accepts graphical apps, and Flatpak keeps the data
    root in one folder that `--delete-data` removes. Serial devices need the broad `--device=all`
    permission, and file access through the portal must work for every place the user keeps
    Projects.
  - The AppImage runs without installation and without administrator rights. It needs FUSE or the
    slower extract-and-run fallback, and it carries third-party C code in its runtime.
  - The DEB package needs administrator rights and fits Debian-based systems. It has no sandbox,
    so file and serial access follow the user's own rights. Removing it leaves each user's data
    root, which the app's removal command deletes (ADR-0015 rule 6).
  - CI builds and checks three Linux formats on two architectures.
- **The container image needs documentation.** The user guide covers passing serial devices,
  publishing ports on loopback, and that `--device` does not follow a re-plugged device.
- **The emergency-stop guarantees reach the server variant.** They also add the rule that track
  power waits for an enabled stop input.
- **Minimum versions have an owner and a date.** They are fixed from sources current at the time
  and checked before each release, not taken from memory.

## Alternatives considered

- **A web-view or Electron shell for the desktop** — rejected: not a native program (R-NF-4), and
  ADR-0001 chose a native Rust UI.
- **A universal macOS binary that includes Intel** — rejected: @greluc named Apple Silicon, and
  `x86_64-apple-darwin` is only Tier 2 in Rust.
- **Only a Flatpak for the Linux desktop** — widened by @greluc on 2026-12-08 to the Flatpak, an
  AppImage and a DEB package, for users without Flatpak or who want one file or a system package.
- **The server variant as a Flatpak** — dropped by @greluc on 2026-12-08. Flatpak targets desktop
  apps, exports no systemd service, needs `--device=all` for serial ports, and Flathub does not
  accept console software.
- **The server variant as a container only** — rejected: @greluc asked for a DEB package as well,
  which suits hosts without a container runtime, such as a single-board computer at the layout.
- **The server variant on Windows and macOS** — not asked for. The code stays portable
  ([04](../plan/04-architecture.md) §8), so this needs a new decision, not a rewrite.
- **Further package formats for the server (RPM, Snap, AppImage)** — not asked for; each needs a
  new decision.
