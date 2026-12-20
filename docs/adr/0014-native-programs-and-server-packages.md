# ADR-0014 — Native programs per platform; Flatpak, AppImage, DEB and RPM for the Linux desktop; the server variant as DEB package and OCI image

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-20.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-NF-4 · R-NF-9 · R-NF-12 · R-NF-13 · R-NF-14 · R-CTL-13 · R-SEC-5 · R-SEC-6 ·
  R-SAFE-2 · R-SAFE-8 to R-SAFE-11 · R-UI-24 · R-UI-26 · O-12 · O-25 · O-40 · O-41 · O-44 · O-46 ·
  O-48 · O-49 · O-58 · O-68 · O-75 · O-90 ·
  ADR-0001 · ADR-0007 · ADR-0011 · ADR-0015 · ADR-0017 · ADR-0032 · ADR-0035 · ADR-0037 ·
  [03](../plan/03-requirements.md) §4.17 · [04](../plan/04-architecture.md) §5.2, §8, §12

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
  - Later that day, deciding O-40: the minimum versions are Windows 11, macOS 26, Debian 13 and
    Ubuntu 26.04, and Red Hat Enterprise Linux 10 and Rocky Linux 10. The last two install
    software as RPM packages, so the Linux desktop app also ships as an RPM package.
- **2026-12-19:**
  - After the Flatpak permissions spike (O-49), the Flatpak also gets `--talk-name=org.a11y.Bus`,
    so that screen readers reach the app.
  - After the AppImage spike (O-25), the AppImage takes the `continuous` release of the type 2
    runtime, pinned by its digest, instead of a dated release.
  - Deciding O-25 (ADR-0035): macOS gets no portable version; no further Linux format for 1.0; the
    AppImage is built with `appimagetool`, the desktop DEB package with `dpkg-deb`, the RPM package
    with `rpmbuild` under Fedora's Packaging Guidelines and the Flatpak with `org.flatpak.Builder`;
    every package gets an SBOM of its own.

The app already has the pieces: the `headless` feature set of `app` builds the operation runtime,
the backends and `server` without a window (ADR-0007, R-NF-9), and `server` offers the network
services (R-CTL-3, R-CTL-4, R-CTL-13, the integration API of ADR-0009).

Corrected 2026-12-20: before 1.0 the `headless` set builds the headless build for the Depot
workflow, without backends and without `server`; the server variant adds both after 1.0 (ADR-0007
rule 4, ADR-0025).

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
    build, each for x86-64 and arm64 among others. Corrected 2026-12-08: 20251108 is the only dated
    release; the project supports only the continuous build, and dated releases get no updates
    (O-25).
  - Without working FUSE, `--appimage-extract-and-run` extracts the AppImage, runs it and removes
    the extracted files afterwards. Corrected 2026-12-19: the runtime does not fall back to it by
    itself, and no runtime removes the extracted files (the AppImage spike below).
  - Portable mode: a folder next to the AppImage named after it plus `.home` or `.config` becomes
    the app's `$HOME` or `$XDG_CONFIG_HOME`.
  - Checked on 2026-12-19 in the [AppImage spike (O-25)](https://github.com/Spurwerk-HQ/Spurwerk/issues/40)
    (branch `spike/appimage`, never merged), with a console program packed into AppImages for
    x86-64 and arm64, on the hosted runners `ubuntu-24.04` and `ubuntu-24.04-arm`, in containers
    of Debian 13, Ubuntu 26.04 and Rocky Linux 10 with and without FUSE, and on Debian 13 with
    GNOME 48 on Wayland:
    - Both released runtimes match their pinned digests and carry good signatures of the
      runtime's own key; 20251108 embeds commit `dd6cebe`, `continuous` commit `fedfad5`. GitHub
      lists `continuous` as the latest release, not as a pre-release; the runtime's CI uploads
      each new build to that tag, replacing the files there. A build of `fedfad5` with the
      runtime's own Docker script behaves the same but is not identical to the release of that
      commit.
    - With FUSE 3 (`fusermount3`) the AppImage starts mounted with every runtime. Without
      `fusermount` it stops with exit code 127 and runs only when the user asks for
      `--appimage-extract-and-run`, which needs no FUSE. Every runtime then leaves the extracted
      folder `$TMPDIR/appimage_extracted_<md5>` behind: it calls musl's `nftw` with a descriptor
      limit of 0, and musl then walks nothing
      ([AppImage/type2-runtime#166](https://github.com/AppImage/type2-runtime/issues/166)). The
      folder has mode 0755 with 20251108 and 0700 with `continuous`.
    - The runtime sets `APPIMAGE` to the real path of the file, also when it is started through a
      symbolic link, and the program finds the folder next to it through that variable.
    - GNOME Files starts an executable AppImage, but does nothing with one that lacks the execute
      permission, as a browser saves a download. A FAT32 drive that udisks mounts gives no file
      the execute permission, so the AppImage cannot start there; on exFAT and NTFS it starts.
- **OCI:**
  - The latest releases are the Image Format Specification v1.1.1, the Runtime Specification v1.3.0
    and the Distribution Specification v1.1.1.
  - An image index lists one manifest per platform, with architectures such as `amd64` and `arm64`.
  - Docker's `image`, `registry` and `oci` build exporters default to OCI media types.
  - `docker run --device` and `podman run --device` add a host device, and Docker notes that
    `--device` cannot be used safely with ephemeral devices.
  - `docker run -p` without an address publishes on all interfaces; `-p 127.0.0.1:…` publishes on
    the host's loopback address only.

Checked at the sources on 2026-12-08 (O-40, with the
[research findings](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/minimum-os-versions/docs/research/minimum-os-versions.md)):

- **Windows 11** (Windows 11 release information):
  - Version 24H2 is build 26100. It gets updates until 2027-10-12 for Enterprise and Education
    and until 2029-10-09 as Enterprise LTSC 2024; for Home and Pro they have ended.
  - Windows Server 2025 is build 26100 as well.
  - The hosted Windows runners are Windows Server 2022 and 2025 on x86-64 and Windows 11 25H2 on
    arm64.
- **macOS:** Apple publishes no support dates; its security releases of 2026-11-09 cover macOS 27,
  26 and 15. The hosted Apple Silicon runners offer macOS 15 and 26. Corrected 2026-12-08: the
  runner label `xcode-27` also offers macOS 27 to public repositories, and the macOS 15 images are
  deprecated from 2027-08-02 and retired on 2027-11-29 (O-68).
- **Debian and Ubuntu:** Debian 13 (glibc 2.41) has security support until 2028-08-09 and LTS
  until 2030-06-30. Ubuntu 26.04 (glibc 2.43) has standard support until May 2031 and hosted
  runners on x86-64 and arm64.
- **Red Hat Enterprise Linux 10** (Red Hat product life cycles): released 2025-05-20, full support
  until 2030-05-31, maintenance support until 2035-05-31. It ships no X server apart from Xwayland
  (Red Hat blog).
- **Rocky Linux 10** (its release notes, its package repository and its website):
  - Released 2025-06-11, with general support until 2030-05-31 and security support until
    2035-05-31.
  - Built for x86-64 at the x86-64-v3 level and for arm64, with glibc 2.39 and rpm 4.19.1.1.
  - Rocky Linux is "designed to be 100% bug-for-bug compatible" with Red Hat Enterprise Linux.
  - Docker Hub has the image `rockylinux/rockylinux:10` for amd64 and arm64.
- **RPM** (rpm.org): rpm 4.x uses the v4 package format. The v6 format of rpm 6.x is a draft,
  which rpm 4.x reads only with limitations. Fedora's documentation site, which serves the RPM
  packaging guidelines, answered an automated read only with a bot check.
- **Flatpak:** the Freedesktop SDK runtimes 25.08 (glibc 2.42) and 26.08 (glibc 2.44) are current;
  24.08 reached its end of life on 2026-10-03.

Checked on 2026-12-19 in the [Flatpak permissions spike (O-49)](https://github.com/Spurwerk-HQ/Spurwerk/issues/39)
(branch `spike/flatpak`, never merged): a Flatpak with the permissions of rule 3 as they stood then
(display, GPU, network, serial devices), on the Freedesktop runtime 26.08, with eframe 0.38.1 and
ashpd 0.14.3, on Debian 13 with GNOME 48.7 on Wayland, Flatpak 1.16.6 and xdg-desktop-portal
1.20.3:

- **File-chooser portal:** a Project, a "save as" file, a backup folder and the stand-ins of an
  XTrackCAD and a JMRI installation, chosen once in the portal's dialog, stay readable and writable
  across app restarts and reboots. Atomic save works next to the file; backups are written and the
  oldest deleted inside the chosen folder. Every grant is read-write: the portal has no read-only
  choice.
- **Opened from the file manager:** a file handed over through `flatpak run --file-forwarding`
  is readable in that session, but its grant is gone after a reboot (O-90).
- **Settings portal:** light or dark, contrast and GNOME's text scaling, animation and
  high-contrast settings are readable, and their changes arrive, without a further permission.
- **Accessibility bus:** AccessKit (`accesskit_unix` 0.24.2) registers with AT-SPI only once
  `org.a11y.Status` on the session bus reports it enabled, and the sandbox hides that service.
  Orca therefore heard nothing of the window until the app also had `--talk-name=org.a11y.Bus`;
  with it, Orca read every control, as outside the sandbox. AccessKit's maintainers recommend this
  permission over connecting at once in a sandbox
  ([AccessKit/accesskit#817](https://github.com/AccessKit/accesskit/pull/817), closed unmerged).
- **On the host:** the portal's dialog adds every chosen file and folder to the host's
  recently-used list, and the document portal's entries with their host paths stay after
  `flatpak uninstall --delete-data`.

## Decision

1. **Desktop variant.**
   - We ship native programs for Windows and Linux (Wayland and X11), each on x86-64 and arm64,
     and for macOS on Apple Silicon, from the first release.
   - Each is built from the same source for a Tier 1 Rust target of its platform and architecture.
   - No emulation or compatibility layer (such as Rosetta 2, Windows' x64 emulation on Arm or WSL)
     and no browser shell. Intel Macs are not a target.
   - Each platform gets an installer; Windows and Linux also get a portable version, macOS does not
     (R-NF-13, ADR-0015, ADR-0035).
2. **Minimum versions.**
   - Every operating system of either variant has a minimum version in the platform table of
     03 §4.17.
   - @greluc fixed them for the desktop variant on 2026-12-08 (O-40); the server variant's are
     fixed with R-NF-9 (O-75). Each comes from the vendors' support lifecycles and the floors of
     the Rust toolchain and the graphics stack, read at the source at that time.
   - A minimum version is raised with the first release after its vendor ends security updates
     for it. Debian's LTS counts, and so does Windows 11 Enterprise LTSC 2024 for version 24H2.
   - Every minimum version is re-checked before every release (O-40).
3. **Linux desktop as Flatpak, AppImage, DEB package and RPM package.**
   - The Linux desktop app ships in four formats, each for x86-64 and arm64 and each with the same
     program: a Flatpak, an AppImage, a DEB package and an RPM package (O-58).
   - The program in the AppImage, the DEB package and the RPM package needs at most glibc 2.39,
     the C library of Red Hat Enterprise Linux 10 and Rocky Linux 10 (O-40).
   - **Flatpak:**
     - It runs on the Freedesktop runtime 26.08 and moves to a newer stable runtime before that one
       reaches its end of life (O-40).
     - Its permissions are only the display (Wayland, X11 as fallback), the GPU (`--device=dri`),
       the network for LAN hardware and JMRI (`--share=network`), serial devices
       (`--device=all`) and the accessibility bus for screen readers
       (`--talk-name=org.a11y.Bus`, R-UI-24).
     - Projects, the backup folder and the folders of an import are chosen through the
       file-chooser portal, without broad file system access; its grants last, so recent Projects
       and automatic backups need no dialog again (O-49). A Project the file manager hands over
       keeps its access only until the next reboot (O-90).
     - The data root lies in `~/.var/app/org.spurwerk.spurwerk` (ADR-0015, ADR-0017).
   - **AppImage:**
     - One file that runs without installation, named `Spurwerk-<version>-<arch>.AppImage`
       (ADR-0017).
     - It is built by `appimagetool` (ADR-0035 rule 4) with the signed `continuous` release of the
       type 2 runtime, pinned by its SHA-256 for each architecture. The build checks the digest and
       the signature and records the runtime's commit in the SBOM (rule 8); a newer runtime comes
       in only by moving the pin (O-25).
     - The data root is `$XDG_DATA_HOME/spurwerk`, or the data folder next to the AppImage when it
       is used as the portable version (ADR-0015 rule 4).
     - Without FUSE it runs only when started with `--appimage-extract-and-run`, and its runtime
       then leaves the extracted files in the temporary folder until a runtime with the fix is
       pinned (ADR-0015 rule 9). The user guide names the FUSE package of each supported
       distribution, this fallback and that folder; the user guide and the release notes say how
       to make the downloaded file executable. Verified in M0 on 2026-12-19 on x86-64 and arm64
       (O-25).
     - The runtime is third-party C code inside the artefact. It gets a row in the native-code
       register ([04](../plan/04-architecture.md) §11) and @greluc's approval before M0b builds it.
   - **DEB package:**
     - It uses the binary format and Debian Policy of rule 5, without a service or a system user.
     - It installs machine-wide with administrator rights, as the format requires, and registers
       the launcher entry and the file types `.spwk` and `.spwkpkg` (ADR-0024).
     - The data root is `$XDG_DATA_HOME/spurwerk` of each user (ADR-0015).
     - Its package name is `spurwerk` (ADR-0017). It supports Debian 13 and Ubuntu 26.04 (O-40).
   - **RPM package:**
     - It uses the RPM v4 package format, which the rpm of Enterprise Linux 10 reads, is built with
       `rpmbuild` and follows Fedora's Packaging Guidelines, which @greluc reads at the source when
       it is first built (ADR-0035 rule 4). It has no service and no system user.
     - It installs machine-wide with administrator rights, as the format requires, and registers
       the launcher entry and the file types `.spwk` and `.spwkpkg` (ADR-0024).
     - The data root is `$XDG_DATA_HOME/spurwerk` of each user (ADR-0015).
     - It supports Red Hat Enterprise Linux 10 and Rocky Linux 10 (O-40); its package name is
       `spurwerk` (ADR-0017).
   - The distribution channels are O-41, decided on 2026-12-08: for now every package is an
     artefact of a GitHub release. No further Linux format is planned for 1.0 (ADR-0035).
4. **Server variant.** The server variant is the `headless` build of `app`: a native Linux program
   for x86-64 and arm64, used through the network services of `server`, the web control panel
   (R-CTL-13) among them. How it is set up without a window is designed with R-NF-9. It is packaged
   as a DEB package and an OCI container image, not as a Flatpak.
5. **DEB package.**
   - It uses the binary format 2.0 of `deb(5)` and follows the Debian Policy current at build time.
   - It is named `spurwerk-server` (ADR-0017), carries a systemd service unit named after the
     package and runs as an unprivileged system user of its own.
   - The Debian releases it supports are part of O-75.
6. **OCI container image.**
   - It is named `spurwerk-server` (ADR-0017) and conforms to the OCI Image Format Specification
     in the latest edition at build time.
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
     control on every page of the web interface, the handheld throttles, the stop devices and the
     stops the hardware reports (ADR-0032), plus the runtime watchdog and the command station's
     connection watchdog.
   - The server variant switches track power on only while at least one stop input that a person
     operates is enabled: a connected web page with the stop control, a connected handheld
     throttle, a stop device, or a device or command station that counts under ADR-0032 rule 6.
     The watchdogs do not count, because nobody operates them.
   - An ordered shutdown by systemd or the container runtime sends the emergency stop before the
     runtime ends.
8. **Release and CI.**
   - Every package of either variant is a signed release artefact with an SBOM of its own
     (R-SEC-6, ADR-0035 rule 6), with the components that Cargo does not know, which
     `cargo xtask sbom` adds from a list in the repository: the AppImage and Flatpak runtimes, the
     container base image by digest, and the bundled fonts and icon sets (O-46). The packaging
     tools are those of ADR-0035 and the RPM checks of ADR-0037, part of the tool set of O-12;
     another needs @greluc's approval. The RPM package ships the same program as the AppImage and
     the DEB package (ADR-0037).
   - CI builds and tests natively on each desktop platform and architecture, including the
     Flatpak, the AppImage, the desktop DEB package and the RPM package, each with the install,
     update, uninstall and leftover checks of ADR-0015 rule 9. Containers of Debian 13 and Rocky
     Linux 10 run these checks for the releases that no hosted runner offers (03 §4.17).
   - The runners are GitHub's hosted standard runners under fixed labels, never a `-latest` label:
     `windows-2025`, `windows-11-arm`, `ubuntu-26.04`, `ubuntu-26.04-arm` and `macos-26`. The Linux
     programs are built in a Rocky Linux 10 container with glibc 2.39 (rule 3, O-68).
   - Once the server variant exists, CI also builds both server packages for x86-64 and arm64 and
     smoke-tests each against the virtual layout: install, start, a request on loopback, stop.
   - The installer and portable formats for Windows and macOS, the build tools of every desktop
     package and the release pipeline's checks are ADR-0035.

## Consequences

- **One code base serves both variants.** The server variant adds packaging and its smoke tests,
  but no second program.
- **Native builds cost CI capacity.**
  - Five desktop targets (Windows and Linux on x86-64 and arm64, macOS on Apple Silicon) and two
    server architectures each need runners that build and test on that architecture; the runners
    are named in rule 8 (O-68).
  - Every native-code dependency, such as the bundled `libzstd`, must build for all of them.
- **No Intel Macs.** Users with an Intel Mac cannot run the desktop variant; Rust supports
  `x86_64-apple-darwin` only at Tier 2.
- **Four Linux desktop formats serve different users.**
  - The Flatpak fits the desktop app: Flathub accepts graphical apps, and Flatpak keeps the data
    root in one folder that `--delete-data` removes. Serial devices need the broad `--device=all`
    permission, and screen readers `--talk-name=org.a11y.Bus`, which a Flathub review would have
    to accept. The portal's grants are read-write, also for an XTrackCAD or JMRI installation the
    app only reads. Outside the data root the portals leave entries the app does not write itself
    (the recently-used list, the document store), which the user guide lists (R-NF-14).
  - The AppImage runs without installation and without administrator rights. It needs FUSE or the
    slower extract-and-run fallback, and it carries third-party C code in its runtime.
  - The fallback must be asked for and leaves files behind, a downloaded AppImage must first be
    made executable, and on Linux the portable version does not run from a FAT32 drive
    (R-NF-13). The `continuous` runtime is replaced under the same name with every upstream build,
    so its download fails the digest check until the pin is moved; the runtime of an AppImage
    already released stays the head of that file.
  - The DEB package needs administrator rights and fits Debian-based systems. It has no sandbox,
    so file and serial access follow the user's own rights. Removing it leaves each user's data
    root, which the app's removal command deletes (ADR-0015 rule 6).
  - The RPM package does the same for Red Hat Enterprise Linux and Rocky Linux. Both ship no X
    server apart from Xwayland, so the app runs there on Wayland.
  - CI builds and checks four Linux formats on two architectures.
- **Recent minimum versions.** Windows 10, macOS 15 and older, Debian 12, Ubuntu 24.04 and older
  and Enterprise Linux 9 and older cannot run the desktop variant.
- **One minimum version is not tested.** No test machine runs Windows 11 24H2 on arm64; each
  release's notes say so. Red Hat Enterprise Linux 10 is tested only through Rocky Linux 10.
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
  With the minimum versions he added an RPM package, the system package of Red Hat Enterprise
  Linux and Rocky Linux.
- **Red Hat Enterprise Linux and Rocky Linux through the Flatpak and the AppImage only** — not
  chosen: @greluc asked for a system package there as well (O-40).
- **Older minimum versions, such as Windows 10, Debian 12 or Ubuntu 24.04** — not chosen by
  @greluc (O-40). Windows 10 gets only paid Extended Security Updates, and no hosted runner offers
  it.
- **A Flatpak without the accessibility-bus permission** — rejected by @greluc on 2026-12-19:
  AccessKit does not register there, so screen readers hear nothing of the app (R-UI-24), and
  AccessKit's maintainers declined to connect at once inside a sandbox, because every sandboxed
  app would then expose its tree, at a cost in performance, with no screen reader running (O-49).
- **The server variant as a Flatpak** — dropped by @greluc on 2026-12-08. Flatpak targets desktop
  apps, exports no systemd service, needs `--device=all` for serial ports, and Flathub does not
  accept console software.
- **The server variant as a container only** — rejected: @greluc asked for a DEB package as well,
  which suits hosts without a container runtime, such as a single-board computer at the layout.
- **The server variant on Windows and macOS** — not asked for. The code stays portable
  ([04](../plan/04-architecture.md) §8), so this needs a new decision, not a rewrite.
- **Further package formats for the server (RPM, Snap, AppImage)** — not asked for; each needs a
  new decision.
- **The dated runtime release 20251108 for the AppImage** — rejected by @greluc on 2026-12-19
  after the AppImage spike: it gets no updates, so it would never get the fix for the extracted
  files it leaves behind, and it extracts them readable for other accounts (mode 0755) (O-25).
- **A runtime built from a pinned commit** — rejected by @greluc on 2026-12-19: the spike's build
  of `fedfad5` was not identical to the signed release of that commit, so it would add a
  native-code build of our own without making the result checkable against that signature (O-25).
