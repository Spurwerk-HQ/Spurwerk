# Architecture decision records

> **Doc type:** Living reference — current. Last reviewed: 2027-01-02.

Every architecturally significant decision is recorded here before or with the change that
depends on it ([`AGENTS.md`](../../AGENTS.md), "Requirements, decisions and open points").

- **File:** `NNNN-kebab-title.md`, copied from [`0000-template.md`](0000-template.md); the number
  is claimed against `origin/main` and the open pull requests at push time.
- **Status:** `Proposed` → `Accepted` (by @greluc) → `Superseded by ADR-NNNN` or `Deprecated`. An
  accepted ADR is never rewritten; a new ADR supersedes it, and only typos and status lines change
  in place.
- **Index:** every ADR has a row below, added in the same commit.

| ADR | Title | Status | Open points |
|---|---|---|---|
| [0001](0001-rust-egui-wgpu-desktop-stack.md) | Rust with egui/eframe and wgpu, no game engine | Accepted | O-7, O-28, O-34, O-37 |
| [0002](0002-crates-by-bounded-context-in-layers.md) | Crates by bounded context in five layers, one layout model | Accepted | O-7 |
| [0003](0003-hardware-abstraction-with-backends.md) | Hardware only behind a hardware abstraction, with JMRI as one backend | Accepted | O-21 |
| [0004](0004-licence-and-third-party-data.md) | Licence GPL-3.0-or-later; code from compatible sources after a check per source, everything else reimplemented | Accepted; its rule 12 superseded in part by ADR-0065 | O-55, O-56, O-60, O-62 |
| [0005](0005-project-file-zip-with-versioned-json.md) | Project file: ZIP container with versioned, Zstandard-compressed JSON parts | Accepted; the identifiers of rule 8 decided in ADR-0038 | – |
| [0006](0006-ui-languages-as-fluent-language-packs.md) | UI languages as Fluent language packs, loaded at run time and installable by users | Accepted | O-28, O-55 |
| [0007](0007-components-behind-extension-points.md) | Components behind extension points, composed explicitly in the binary | Accepted | – |
| [0008](0008-packages-and-sandboxed-extensions.md) | Packages for data, sandboxed extensions for code | Accepted; its rules 3, 6, 7 and 8 refined by ADR-0059 | – |
| [0009](0009-integration-api-for-companion-programs.md) | A local integration API for companion programs | Proposed | O-33 (design decided after 1.0) |
| [0010](0010-themes-as-token-based-theme-packs.md) | Themes as token-based theme packs, bundled and installable by users | Accepted, in part superseded by ADR-0072 and ADR-0074 | O-34, O-55 |
| [0011](0011-emergency-stop-on-an-independent-path.md) | Emergency stop on an independent path that nothing can impede | Accepted; on macOS its rules 1 and 6 superseded while a menu of the menu bar is open, and the question of its rule 11 for a quit from the Dock, by ADR-0056 | O-38, O-45, O-52, O-69 |
| [0012](0012-ui-from-researched-standards-and-one-design-system.md) | UI built on researched standards and one design system | Accepted | O-34, O-37 |
| [0013](0013-written-formats-follow-their-standards-pdf-2-0.md) | Written formats follow their standards; PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF | Accepted | – |
| [0014](0014-native-programs-and-server-packages.md) | Native programs per platform; Flatpak, AppImage, DEB and RPM for the Linux desktop; the server variant as DEB package and OCI image | Accepted; "X11 as fallback" in rule 3 superseded by ADR-0040, the USB portal in rule 3 by ADR-0042 | O-75 (after 1.0), O-89 |
| [0015](0015-one-data-root-and-a-clean-installation-lifecycle.md) | One data root; install, update and uninstall without leftovers; portable version, autosave, backup and restore | Accepted; the accepted leftovers of rules 2, 6 and 9 widened by ADR-0043 | O-43, O-44 |
| [0016](0016-one-main-repository-and-satellites.md) | One main repository; satellite repositories only for a separate lifecycle | Accepted; its rule 5 superseded in one point by ADR-0054 | O-56, O-61, O-62, O-63 |
| [0017](0017-application-identifiers-and-the-specification-address.md) | Application identifiers and the address of the published specifications | Accepted | O-41, O-44, O-61 |
| [0018](0018-fuzzing-with-cargo-fuzz-on-stable.md) | Fuzzing with cargo-fuzz on the stable toolchain, without a sanitizer | Accepted | O-15 |
| [0019](0019-user-guide-with-mdbook.md) | The user guide is built with mdBook and translated with gettext | Accepted; its one exception to "our own code is Rust only" superseded by ADR-0027 | O-39, O-47 |
| [0020](0020-third-party-data-and-our-own-catalogue-data.md) | Third-party data only from the user's side; our own Catalogue data from measurements and individual facts | Accepted; its rule 4 superseded by ADR-0028, its rule 1 in part by ADR-0061 | O-22, O-23, O-29, O-60 |
| [0021](0021-specifications-and-rule-sources-of-others.md) | Others' formats, protocols and rule sources only as far as their terms carry them without counsel | Accepted; its first consequence superseded by ADR-0025, and that again for the Z21 and JMRI backends by ADR-0031 | O-17, O-21, O-72 |
| [0022](0022-brand-assets-fonts-and-icon-sets.md) | Brand assets under CC BY-SA 4.0; fonts and icon sets only from cleared sources | Accepted | O-56, O-67, O-77, O-82 |
| [0023](0023-collection-as-a-container-of-json-parts.md) | The Collection as a container of JSON parts, saved explicitly, with its photos beside it | Accepted; the words "with its bytes unchanged" and the last sentence of rule 2 superseded by ADR-0041 | O-9, O-24, O-43, O-62 |
| [0024](0024-packages-pinned-by-hash-in-a-signed-index.md) | Packages as `.spwkpkg` files, pinned by hash in an index signed with minisign | Accepted; the last sentence of rule 3 (no IANA registration, platform names in M8b) superseded by ADR-0038; the signature format of rule 5 superseded by ADR-0045 | O-23, O-29, O-30, O-46 |
| [0025](0025-no-third-party-programs-or-command-stations-before-1-0.md) | No third-party programs or command stations before 1.0 | Accepted; rules 1 and 4 superseded for the Z21 and JMRI backends by ADR-0031, rule 5 in part by ADR-0032 | O-17, O-19, O-20, O-21, O-26, O-50, O-53 |
| [0026](0026-spurwerk-link-for-our-own-devices.md) | Spurwerk Link, the protocol of the devices built for Spurwerk | Accepted; the last sentence of rule 1 superseded by ADR-0031, the bullets of rule 16 on the packages, the USB portal and O-84 by ADR-0042 | O-45, O-50, O-85 |
| [0027](0027-wireshark-dissector-for-spurwerk-link.md) | A Wireshark dissector for Spurwerk Link, generated from the protocol crate | Accepted; the sentence of rule 4 on the test ID superseded by ADR-0042 | O-12, O-85 |
| [0028](0028-sources-of-our-own-catalogue-data.md) | Our own Catalogue data: sources per value, manufacturers' consent, vehicle articles and no prices | Accepted; its rule 2 superseded in one point by ADR-0030, and in two points for vehicle and set articles by ADR-0039; its rule 6 made specific by ADR-0039; its rule 4 superseded in one point each by ADR-0052 and ADR-0053; the delivery status of its rule 5 dropped by ADR-0055 | – |
| [0029](0029-spurwerk-depot-inventory-interface.md) | A dedicated inventory interface for Spurwerk Depot | Accepted | – |
| [0030](0030-track-systems-and-accessories-of-the-starter-set.md) | Track systems and accessories of the starter set | Accepted; its rule 5 superseded in one point and its rule 6 made specific by ADR-0053; its rule 8 superseded by ADR-0088 | O-23 |
| [0031](0031-z21-and-jmri-backends-before-1-0.md) | The Z21 and JMRI backends before 1.0, in milestone M0c | Accepted; the last sentence of rule 6 superseded in part by ADR-0032, rule 2 and the milestone of rule 5 by ADR-0067 | O-17, O-19, O-21, O-26, O-38, O-45, O-50, O-69 |
| [0032](0032-a-stop-the-hardware-latches-stops-the-whole-layout.md) | A stop the hardware latches stops the whole layout | Accepted | O-38, O-45, O-69 |
| [0033](0033-egui-tiles-and-floating-panel-windows-of-our-own.md) | `egui_tiles` for the docking layout, floating panel windows of our own | Accepted; its rule 7 superseded and its rule 6 added to by ADR-0040 | O-7, O-89 |
| [0034](0034-a-pdf-writer-of-our-own-checked-by-verapdf.md) | A PDF writer of our own on `pdf-writer`, checked by veraPDF | Accepted, together with ADR-0013 | – |
| [0035](0035-installer-and-portable-formats-and-the-release-checks.md) | Installer and portable formats of the desktop variant, their build tools and the release checks | Accepted; rule 2 on where the `PATH` helper lives and rule 6 on who creates the VirusTotal account superseded by ADR-0036, rule 4 on who reads Fedora's Packaging Guidelines and when by ADR-0037, the single registry value of rule 2 by ADR-0038, "its uninstall removes both" for the `PATH` entry and "no WiX extension that adds one" of rule 2 by ADR-0043, the linker's signature of rule 3 by ADR-0070 | O-51 |
| [0036](0036-the-path-helper-under-greluc-and-the-shared-virustotal-account.md) | The `PATH` helper under @greluc's account and the VirusTotal account shared with p4kx | Accepted | – |
| [0037](0037-the-rpm-package-and-fedoras-packaging-guidelines.md) | The RPM package and Fedora's Packaging Guidelines | Accepted | – |
| [0038](0038-media-types-and-file-type-identifiers-of-projects-and-packages.md) | Media types and the platforms' file-type identifiers of the Project file and packages | Accepted | – |
| [0039](0039-vehicle-articles-of-the-starter-set.md) | Vehicle articles of the starter set: own layouts and the track makers' starter packs | Accepted; the delivery status of its rule 8 dropped by ADR-0055 | – |
| [0040](0040-wayland-panel-windows-xwayland-and-full-screen-on-a-monitor.md) | Floating panel windows under Wayland, an XWayland setting and full screen on a chosen monitor | Accepted | O-89 |
| [0041](0041-photos-and-documents-of-the-collection.md) | Photos and documents of the Collection: formats, sizes and metadata | Accepted; supersedes part of ADR-0023 rule 2; part of rule 1 superseded by ADR-0051 | – |
| [0042](0042-usb-identifiers-of-spurwerk-link-devices.md) | USB identifiers of Spurwerk Link devices: pid.codes once published, test IDs behind a setting, no USB portal in the Flatpak | Accepted | – |
| [0043](0043-the-windows-msi-with-msi-path-guard-after-p4kx.md) | The Windows MSI with msi-path-guard 0.1.0, after p4kx's installer | Accepted | O-25, O-51 |
| [0044](0044-third-party-cameras-over-rtsp-and-mjpeg-on-the-trusted-lan.md) | Third-party cameras over RTSP 1.0 and MJPEG on the trusted LAN | Accepted | – |
| [0045](0045-index-signatures-with-slh-dsa.md) | The package index is signed with SLH-DSA in Minisign 2's format | Accepted; supersedes part of ADR-0024 rule 5 | O-29 |
| [0046](0046-tls-with-aws-lc-rs-and-the-platform-verifier.md) | TLS with the `aws-lc-rs` provider and the platform verifier | Accepted | – |
| [0047](0047-camera-video-decoded-in-rust-and-recorded-by-stream-copy.md) | Camera video decoded in Rust and recorded by stream copy | Accepted | O-93 |
| [0048](0048-camera-snapshots-and-recordings-in-a-folder-the-user-chooses.md) | Camera snapshots and recordings in a folder the user chooses | Accepted | – |
| [0049](0049-floating-panel-windows-without-a-screen-reader-tree-until-egui-supports-it.md) | Floating panel windows without a screen-reader tree until egui supports it | Accepted | – |
| [0050](0050-depot-credentials-bound-to-a-pairing-key.md) | Bind Depot credentials to a key per pairing with DPoP | Accepted | – |
| [0051](0051-heic-photos-kept-without-a-decoder-in-releases.md) | HEIC photos kept without a decoder in releases | Accepted; supersedes part of ADR-0041 rule 1 | O-93 |
| [0052](0052-automated-reading-of-product-pages-with-the-makers-permission.md) | Automated reading of product pages with the maker's permission | Accepted; its rule 1 superseded in one point by ADR-0053; the delivery status of its rule 4 dropped by ADR-0055 | – |
| [0053](0053-track-makers-that-do-not-consent.md) | Track makers that do not consent: sources after silence, conditions and later refusal | Accepted; its rule 6 completed by ADR-0055 | – |
| [0054](0054-catalogue-as-json-data-sets-per-manufacturer.md) | The Catalogue as JSON data sets, one per manufacturer, with a source at every value | Accepted; supersedes ADR-0016 rule 5 in one point; the delivery status of its rule 8 dropped by ADR-0055 | – |
| [0055](0055-article-database-open-to-contributions.md) | The article database open to contributions: sources, review, contents licence and withdrawal | Accepted; drops the delivery status of ADR-0028, ADR-0039, ADR-0052 and ADR-0054; completes ADR-0053 rule 6 | – |
| [0056](0056-native-menu-bar-on-macos-and-its-limits-for-the-emergency-stop.md) | The native menu bar on macOS with `muda`, and its limits for the emergency stop | Accepted; supersedes ADR-0011 rules 1, 6 and 11 in part, on macOS only | O-74 (checks on a Mac) |
| [0057](0057-extensions-as-webassembly-components-in-processes-of-their-own.md) | Extensions as WebAssembly components on `wasmtime` LTS, each in a process of its own, with a Python subset as the script language | Accepted; its rule 2 changed for the bundled interpreter, and its rules 3, 4 and 10 completed, by ADR-0058; its rules 8 and 9 completed by ADR-0059 | – |
| [0058](0058-monty-shipped-as-bytecode-and-extension-processes-on-a-local-socket.md) | Monty shipped as bytecode, and extension processes on a local socket | Accepted; its rule 8 completed by ADR-0059 | O-95 |
| [0059](0059-version-1-of-the-extension-interface.md) | Version 1 of the extension interface: stage 1 only, a typed view, proposed edits, scripts that take trains over, and the Python subset | Accepted | O-95 (values of the limits) |
| [0060](0060-analysis-of-the-wintrack-plan-format-before-1-0.md) | Analysis of the WinTrack plan format before 1.0, as a spike on the owner's own plan files | Accepted; its rule 3 superseded in part by ADR-0062 | O-21 |
| [0061](0061-a-project-embeds-the-geometry-of-an-imported-layout.md) | A Project embeds the geometry of an imported layout where no article matches | Accepted; supersedes ADR-0020 rule 1 in part | O-23 (notices in a Project) |
| [0062](0062-import-of-wintrack-plans-in-m1a-without-the-legal-review.md) | The import of WinTrack plans comes in M1a, without the legal review | Accepted; supersedes ADR-0060 rule 3 in part; its rule 4 superseded in part by ADR-0064 and its rule 1 by ADR-0069; an exception from its rule 5 in ADR-0068 | O-21, O-96 (plans of 9.0 and later) |
| [0063](0063-help-opens-the-guide-through-pages-that-lead-on.md) | The help command opens the guide through pages that lead on | Accepted; completes ADR-0019 rule 4 | O-74 (check on a Mac) |
| [0064](0064-the-wintrack-import-reads-format-7-1-first.md) | The WinTrack import reads format 7.1 first and does not wait for newer plans | Accepted; supersedes ADR-0062 rule 4 in part | O-96 (plans of 9.0 and later) |
| [0065](0065-the-appstream-file-under-mit.md) | The AppStream file of the Linux packages is licensed under MIT | Accepted; supersedes ADR-0004 rule 12 in part | O-41 (a screenshot for Flathub) |
| [0067](0067-z21-and-jmri-backends-in-m5-the-foundation-of-operation-in-m4.md) | The Z21 and JMRI backends in M5, the foundation of operation in M4 | Accepted; supersedes ADR-0031 rule 2 and the milestone of its rule 5 | O-45, O-69 |
| [0068](0068-import-of-anyrail-plans-in-m1a-from-plan-files-alone.md) | The import of AnyRail plans comes in M1a, learnt from plan files alone | Accepted; an exception from ADR-0021 rule 1 and ADR-0062 rule 5 | O-21 |
| [0069](0069-imported-layouts-keep-heights-structures-and-vehicles-from-m1a-on.md) | Imported layouts keep heights, buildings, bridges, benchwork and vehicles from M1a on | Accepted; supersedes ADR-0062 rule 1 in part | – |
| [0070](0070-the-macos-app-with-an-ad-hoc-signature-over-the-whole-bundle.md) | The app for macOS carries an ad hoc signature over the whole bundle | Accepted; supersedes one point of ADR-0035 rule 3 | O-74 (check on a Mac) |
| [0071](0071-flieder-ui.md) | Use Flieder UI with the Spurwerk design system | Accepted, in part superseded by ADR-0072 | – |
| [0072](0072-flieder-brand-and-media.md) | Flieder across Spurwerk and its publications | Accepted, in part superseded by ADR-0073 and ADR-0080 | – |
| [0073](0073-flieder-host-integration.md) | Integrate Flieder UI 0.3.0 with the Spurwerk host | Accepted, in part superseded by ADR-0074 and ADR-0079 | – |
| [0074](0074-portable-theme-profiles.md) | Use one portable theme profile per identity | Accepted, in part superseded by ADR-0075 | – |
| [0075](0075-flieder-menu-release.md) | Pin Flieder UI 0.4.1 for accessible menu integration | Accepted, in part superseded by ADR-0076 | – |
| [0076](0076-flieder-controls.md) | Use Flieder UI 0.5.0 for shared controls and print | Superseded by ADR-0077 | – |
| [0077](0077-flieder-menu-explanations.md) | Read long menu explanations with Flieder UI 0.5.1 | Partly superseded by ADR-0078 and ADR-0079 | – |
| [0078](0078-flieder-menu-accessibility.md) | Keep the full context menu accessible | Partly superseded by ADR-0079 | – |
| [0079](0079-flieder-context-menu.md) | Adopt Flieder UI 0.6.0 and the accessible context menu | Partly superseded by ADR-0080 | – |
| [0080](0080-flieder-lime.md) | Adopt Flieder UI 0.7.0 and lime actions | Partly superseded by ADR-0081 | – |
| [0081](0081-flieder-controls.md) | Adopt Flieder UI 0.8.0 for shared controls | Superseded by ADR-0082 | – |
| [0082](0082-flieder-workspaces.md) | Adopt Flieder UI 0.9.0 and Design D | Rule 1 superseded by ADR-0083 | – |
| [0083](0083-flieder-docks-and-publications.md) | Adopt Flieder 0.10.0 for docking and publications | Partly superseded by ADR-0084 | – |
| [0084](0084-flieder-panel-titles.md) | Adopt Flieder 0.11.0 and fit panel titles | Partly superseded by ADR-0085 | – |
| [0085](0085-flieder-workspace-tabs.md) | Adopt Flieder 0.11.1 for workspace tabs and reading order | Partly superseded by ADR-0086 | – |
| [0086](0086-flieder-document-paper.md) | Adopt Flieder 0.11.2 for document tables | Partly superseded by ADR-0087 | – |
| [0087](0087-flieder-details-focus.md) | Adopt Flieder 0.11.3 for focus after closing details | Partly superseded by ADR-0089 | – |
| [0088](0088-the-starter-set-in-a-milestone-of-its-own.md) | The track systems of the starter set in a milestone of their own | Accepted; supersedes ADR-0030 rule 8 | – |
| [0089](0089-flieder-catalogue-import.md) | Validate language packs with Flieder 0.12.0 | Accepted | – |

Decisions already scheduled for an ADR: how extensions run in the browser version (after 1.0,
ADR-0057 rule 11), web interface technology (O-48, after 1.0, before the web control panel or the
server variant), protocol drivers as extensions (after 1.0,
[08](../plan/08-extension-system.md) §9.3).

The column "Open points" lists the points of the register that the ADR's decision still waits
for; the ADR's own "Related" line names every point it touches, decided ones included.

Corrected 2026-12-08: the column listed O-9 for ADR-0005 and ADR-0015 and O-48 for ADR-0014,
although no rule of these ADRs depends on them (ADR-0005 names the Collection's storage as
decided separately); it lacked O-56 and O-62 for ADR-0004, O-61 and O-62 for ADR-0005 (the
published schemas) and O-49 for ADR-0015 (portal access for automatic backups). The Related lines
of ADR-0004, ADR-0005, ADR-0006, ADR-0010, ADR-0013 and ADR-0015 now name these points as well.
