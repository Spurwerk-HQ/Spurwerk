# Test machines

> **Doc type:** Living reference — current. Last reviewed: 2026-12-23.

Which machine, runner or container stands for each minimum version of the platform table in
[03](../plan/03-requirements.md) §4.17 (O-40, O-68), and where a gap is left. The table there is
the requirement; this one says how it is tested.

## 1. Minimum versions

| Platform and minimum version | Architecture | Stands for it | Gap |
|---|---|---|---|
| Windows 11 24H2 (build 26100) | x86-64 | Runner `windows-2025`: Windows Server 2025 has the same build 26100 | A server edition. Checks that need a desktop run on the owner's desktop, which has a newer Windows 11 |
| Windows 11 24H2 (build 26100) | arm64 | Runner `windows-11-arm`: Windows 11 25H2 | **No machine runs 24H2 on arm64**; the notes of each release say so. No process can take the foreground there |
| macOS 26 | arm64 | Runner `macos-26` | No Mac for checks by a person: VoiceOver, the menu bar and docking wait (O-74) |
| Debian 13 (DEB package) | x86-64 | A virtual machine on the owner's desktop, with GNOME on Wayland, X11 and Orca; a container on `ubuntu-26.04` | None |
| Debian 13 (DEB package) | arm64 | A container on `ubuntu-26.04-arm` | No window under Wayland |
| Ubuntu 26.04 (DEB package) | x86-64 and arm64 | Runners `ubuntu-26.04` and `ubuntu-26.04-arm` | X11 through Xvfb only, no Wayland compositor |
| Rocky Linux 10 (RPM package) | x86-64 and arm64 | A container on each Ubuntu runner; it also builds the Linux programs | No window under Wayland |
| Red Hat Enterprise Linux 10 (RPM package) | x86-64 and arm64 | Rocky Linux 10, designed to be bug-for-bug compatible | Never tested itself |
| AppImage: the four distributions above | x86-64 and arm64 | The same machines and containers | As above |
| Flatpak: Freedesktop runtime 26.08 | x86-64 and arm64 | The runtime on both Ubuntu runners; on x86-64 also the virtual machine | On arm64 no window under Wayland |
| Server variant | x86-64 and arm64 | Fixed with R-NF-9 (O-75) | **Not covered until then** |

No runner has a GPU: they render in software, and performance is measured only on the reference
hardware ([reference profile](reference-profile.md)).

## 2. What each one is for

| Machine | Used for |
|---|---|
| The five runners of O-68 | Every pull request: build, tests and `cargo xtask check`; every release: packages with install, update, uninstall and leftover checks |
| A second hosted image of the same architecture | The independent second build of a release (O-51); Windows arm64 has only one image, so a second job runs there |
| Containers of Debian 13 and Rocky Linux 10, pinned by digest | Building the packages, and installing them on the minimum version |
| The owner's Windows desktop (x86-64) | Performance and emergency-stop budget in the reference profile; NVDA and Narrator |
| The Debian 13 virtual machine | Windows under Wayland and X11, Orca |

## 3. Setting up the virtual machine

1. Install Debian 13 with the GNOME desktop and all updates. *Check: `/etc/os-release` names
   version 13, and the login screen offers a Wayland and an X11 session.*
2. Take a snapshot. *Check: restoring it gives the same state.*
3. Before a package check, restore the snapshot, install the package as a user would, and compare
   the files before and after uninstalling. *Check: only what ADR-0015 allows is left.*
4. For a check with Orca, start it with `Super`+`Alt`+`S` in the Wayland session. *Check: it reads
   the desktop.*

## 4. Before every release

1. Read the vendors' pages named in 03 §4.17 again and update its dates.
2. Compare the image versions of the runners with the first table: the build number of
   `windows-2025`, the Windows version of `windows-11-arm`, and the releases in the containers.
   *Check: the job log prints each version.*
3. A minimum version whose vendor has ended security updates is raised with this release (ADR-0014
   rule 2); 03 §4.17, this file and the CI matrix change in the same pull request.
4. Copy the gaps of section 1 into the release notes.

Only product names stand here. Serial numbers, host names and network addresses of machines never
enter the repository.
