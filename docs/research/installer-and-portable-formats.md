# Installer and portable formats per platform (O-25)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/17; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Which options build installers and portable versions per platform and architecture today: MSI with the WiX Toolset, Inno Setup and others for Windows on x86-64 and arm64 with per-user installs and upgrades; DMG or PKG and a portable app for macOS, and how its data folder can sit next to the app under Gatekeeper's app translocation; the AppImage type 2 runtime (dated release or continuous build, signed binary or a build from source for R-SEC-12); each with version and licence?

## Answer

- **Windows, MSI with WiX Toolset 7.0.1** (2026-10-26) is the one option found that covers
  everything in the question (inference):
  - native MSI for x64 and arm64;
  - per-user installs through `Scope="perUser"`, or the dual-purpose `perUserOrMachine` scope,
    which sets `ALLUSERS=2` and `MSIINSTALLPERUSER=1`;
  - `MajorUpgrade`.
  - The source is under MS-RL. The binaries are under the OSMF EULA v1.1, which v7 makes you
    accept explicitly. The fee applies only to users whose revenue-generating use reaches
    US$10,000 gross revenue a year. Self-compiled binaries are outside the EULA, and WiX's
    documentation says the MSI it produces normally falls outside MS-RL.
  - The hosted Windows runners preinstall only WiX 3.14.1. WiX v3 has had no community support
    since 2025-02-06, and v7 is a .NET 8 tool installed from NuGet.
- **Inno Setup 7.1.1** (2026-10-28; 6.7.4 is maintained alongside it) installs per user with
  `PrivilegesRequired=lowest` and installs x64 and Arm64 programs.
  - Setup itself is built only as x86 or x64, so on Arm64 Windows it runs under emulation.
  - Its licence allows any use, commercial use included. The website, not the licence, asks
    commercial users to buy a licence.
  - Binary redistribution must keep Inno Setup's copyright notice and web addresses.
- **NSIS 3.13** (2026-09-27) is under zlib/libpng, with bzip2 and CPL-1.0 compression modules. Its
  only Arm64 item is "preliminary" Arm64 support (3.12).
- **None of the Rust wrappers fits as it is (inference):**
  - `cargo-wix` 0.3.9, `cargo-dist` 0.34.0 (through `cargo-wix`) and `cargo-packager` 0.11.8 drive
    WiX v3.
  - `cargo-packager` also downloads WiX 3.11.2, NSIS 3.09, `create-dmg` and linuxdeploy while it
    builds.
  - `cargo-bundle` 0.12.0 marks its MSI support experimental and builds no DMG.
- **MSIX:** Windows still requires a signature that chains to a trusted root. Unsigned packages
  are for testing only, and a package with executable content then needs an administrator
  (re-checked, unchanged).
- **Windows has a new blocker for unsigned programs (outside O-25, it bears on O-11):** Smart App
  Control blocks unsigned apps it cannot classify, and Microsoft states that no app can be
  exempted individually.
- **macOS:**
  - An ad-hoc signature is enough to run on Apple Silicon.
  - An un-notarised app opens on macOS 26 only after a failed first attempt, then Privacy &
    Security > Open Anyway within about an hour, with the login password. Control-click no longer
    overrides Gatekeeper since macOS 15.
  - Gatekeeper also checks installer packages. A PKG can install into the user's home as that
    user.
  - Tools: `hdiutil`, `ditto`, `pkgbuild` and `productbuild` come with macOS and Xcode;
    `create-dmg` 1.3.0 is under MIT.
- **Translocation:** Apple Developer Technical Support says:
  - there is no supported way to detect translocation or to find the app's original path;
  - files next to the app "won't work if the app is translocated";
  - moving the app with the Finder clears the state.
  - A data folder next to the app therefore works only after the user has moved the portable
    folder with the Finder. Otherwise the app has to ask for a folder or fall back (inference).
- **AppImage runtime:**
  - There is exactly one dated release, 20251108 (published 2025-12-08), and a `continuous` build
    (2026-10-19, marked Latest, not a pre-release). Both have GPG-signed runtimes for x86_64,
    i686, armhf and aarch64.
  - A project member states that dated releases get no updates; only `continuous` is supported.
  - `continuous` holds two fixes that 20251108 lacks: extraction directories with mode 0700 in
    the extract-and-run fallback, and bit-identical builds.
  - The source build runs on Alpine 3.21, whose support ended on 2026-11-01. It installs
    unpinned packages, and the upstream issue on reproducible builds is still open.
  - The runtime is under MIT. It statically links libfuse 3.15.0 (LGPL-2.1), squashfuse 0.5.2
    (BSD-2-Clause), musl, libzstd and zlib.
  - **appimagetool 1.9.1** (MIT) downloads the `continuous` runtime unless `--runtime-file` is
    given.
- **Contradiction C4:** the plan's "stable dated release" exists only as an unmaintained,
  non-reproducible snapshot. The choice is a pinned digest of `continuous`, or a build from a
  pinned commit at or after `fedfad5` with a pinned build environment (inference). @greluc
  decides.

| Tool | Version, date (2026-12-08) | Licence | Builds | Arm64 | Per-user | Hosted runner |
|---|---|---|---|---|---|---|
| WiX Toolset | 7.0.1, 2026-10-26 | MS-RL; binaries OSMF EULA v1.1 | MSI, bundles | yes (`ARM64` platform) | `perUser`, `perUserOrMachine` | v3.14.1 preinstalled; v7 via NuGet (.NET 8) |
| Inno Setup | 7.1.1 and 6.7.4, 2026-10-28 | own licence, any use | Setup EXE | installs Arm64 apps; Setup x86/x64 only | `PrivilegesRequired=lowest` | 6.7.1 (x64 images), 6.6.1 (arm64 image) |
| NSIS | 3.13, 2026-09-27 | zlib/libpng; bzip2; CPL-1.0 (LZMA) | Setup EXE | "preliminary" (3.12) | not checked | 3.10 on Windows 2022 and arm64 images |
| cargo-wix | 0.3.9, 2025-03-13 | MIT/Apache-2.0 | MSI via WiX v3 | not stated | not stated | needs WiX v3 |
| cargo-dist | 0.34.0, 2026-11-02 | MIT OR Apache-2.0 | MSI via cargo-wix; no DMG, no .app | not stated | not stated | — |
| cargo-packager | 0.11.8, 2025-11-27 | Apache-2.0 OR MIT | MSI (WiX 3.11.2), NSIS 3.09, .app, DMG, deb, AppImage | not checked | not checked | downloads its tools |
| cargo-bundle | 0.12.0, 2026-09-20 | MIT OR Apache-2.0 | .app, deb, rpm, AppImage, MSI (experimental) | — | — | — |
| create-dmg | 1.3.0, 2026-07-02 | MIT | DMG (shell script over `hdiutil`) | — | — | macOS runner |
| appimagetool | 1.9.1, 2025-11-18; continuous 2026-11-06 | MIT | AppImage | aarch64 build | — | Linux runner |
| type2 runtime | 20251108 (pub. 2025-12-08); continuous 2026-10-19 | MIT + LGPL-2.1, BSD-2-Clause and others linked statically | runtime ELF | aarch64, armhf | — | upstream builds on `ubuntu-24.04-arm` |

## Findings

### 1. WiX Toolset

- **Releases:** v7.0.1 is marked Latest, published 2026-10-26. v7.0.0 came out on 2026-04-06 and
  v6.0.2 on 2025-08-28. The release notes say "Use of this binary release requires adherence to
  the OSMF EULA" ([releases](https://github.com/wixtoolset/wix/releases), 2026-12-08). The NuGet
  package `wix` 7.0.1 targets .NET 8.0 ([nuget.org/packages/wix](https://www.nuget.org/packages/wix)).
- **Licence:** `LICENSE.TXT` at tag `v7.0.1` is MS-RL. `OSMFEULA.txt` at the same tag says:
  - the fee applies only to users who use WiX in revenue-generating activities and have an
    annual gross revenue of at least US$10,000; users below that are exempt;
  - the agreement covers only the Binary Release; users may compile binaries from the source
    without it;
  - non-payment may only suspend "access to the Binary Release".
- **Explicit acceptance:** v7 adopts OSMF EULA v1.1 and "requires explicit acceptance"
  ([what's new](https://docs.firegiant.com/wix/whatsnew/)). The CLI has `eula accept <eulaId>`
  (`src/wix/WixToolset.Core/CommandLine/EulaCommand.cs`), and FireGiant's OSMF page names the ID
  `wix7` ([docs.firegiant.com/wix/osmf](https://docs.firegiant.com/wix/osmf/), undated).
- **Output:** FireGiant's documentation says "the installer packages generated by WiX will normally
  fall outside the scope of the MS-RL" ([docs.firegiant.com/wix](https://docs.firegiant.com/wix/)).
  - Since v6, WixUI includes no custom actions by default (what's new).
  - So an MSI with WixUI and `MajorUpgrade` need carry no WiX-compiled code (inference).
- **Arm64:** the compiler's `Platform` enum has `X86`, `X64` and `ARM64`
  (`src/api/wix/WixToolset.Data/Platform.cs`, `main`).
- **Scopes** (`src/xsd/wix/PackageScopeType.xsd`, `main`):
  - `perMachine` sets `ALLUSERS=1`.
  - `perUser` "does not require elevated privileges" and sets `InstallPrivileges="limited"`.
  - `perUserOrMachine` is dual-purpose, defaults to per-user and sets `ALLUSERS=2` and
    `MSIINSTALLPERUSER=1`.
  - New in v7: `perMachineOrUser`, dual-purpose with per-machine as the default (`ALLUSERS=2`).
  - The default scope is per-machine
    ([Package element](https://docs.firegiant.com/wix/schema/wxs/package/)).
  - For new packages, the documentation recommends the `Id` attribute over `UpgradeCode`.
- **MajorUpgrade:** it "Simplifies authoring for major upgrades, including support for preventing
  downgrades". Downgrades are blocked by default. The default `Schedule` is
  `afterInstallValidate`, which removes the old product before installing the new one
  ([MajorUpgrade element](https://docs.firegiant.com/wix/schema/wxs/majorupgrade/)).
- **Windows Installer**
  ([Single Package Authoring](https://learn.microsoft.com/en-us/windows/win32/msi/single-package-authoring),
  updated 2025-03-11):
  - a per-user dual-purpose package needs Windows Installer 5.0, with `ALLUSERS=2` and
    `MSIINSTALLPERUSER=1`;
  - files go to `%LocalAppData%\Programs`;
  - later updates, repairs and the removal stay in the installation context of the first install.
- **Support lifecycle:** FireGiant's post of 2025-02-06 announces "no future public releases of WiX
  v3, even if a security vulnerability is discovered". Its policy is that "security updates are
  provided for the current major version and the previous major version"
  ([FireGiant blog](https://www.firegiant.com/blog/2025/2/6/wix-v3-and-wix-v4-are-no-longer-in-community-support/)).
- **Hosted runners:**
  - The Windows Server 2025 image 20261129.346.1 lists "WiX Toolset 3.14.1.8722", InnoSetup 6.7.1,
    no NSIS, and .NET SDKs 8.0 to 11.0. The Windows Server 2022 image adds NSIS 3.10
    (actions/runner-images `Windows2025-Readme.md`, `Windows2022-Readme.md`).
  - The Windows 11 arm64 image readme (image 20260105.41.1, `win11-25h2-ent`) lists InnoSetup 6.6.1,
    NSIS 3.10 and .NET SDKs up to 10.0 (actions/partner-runner-images `arm-windows-11-image.md`).

### 2. Inno Setup

- **Version:** 7.1.1 of 2026-10-28, with 6.7.4 of the same date. The page says "The x64 and Arm64
  architectures are both supported" and offers "Extensive support for both administrative and non
  administrative installations" ([isinfo](https://jrsoftware.org/isinfo.php)).
- **History:** 7.0 introduced 64-bit installers through `SetupArchitecture`. 6.5.0 introduced
  commercial licences. 6.7.x carries "Fixes backported from Inno Setup 7"
  ([is7-whatsnew](https://jrsoftware.org/files/is7-whatsnew.htm)).
- **`SetupArchitecture`:** the valid values are `x86` (the default) and `x64`; there is no Arm64
  value. x86 Setup runs on Arm64 Windows 10 and 11 "via emulation", and x64 Setup on Arm64
  Windows 11 the same way
  ([SetupArchitecture](https://jrsoftware.org/ishelp/topic_setup_setuparchitecture.htm)). The
  identifier `arm64` "Matches systems running Arm64 Windows"
  ([architecture identifiers](https://jrsoftware.org/ishelp/topic_archidentifiers.htm)).
- **Per user:** with `PrivilegesRequired=lowest`, Setup does not request administrative privileges
  and always uses non-administrative install mode
  ([PrivilegesRequired](https://jrsoftware.org/ishelp/topic_setup_privilegesrequired.htm)).
- **Licence** ([license.txt](https://jrsoftware.org/files/is/license.txt), copyright to 2026):
  - permission to "use this software for any purpose, including commercial applications";
  - binary redistributions keep the copyright notice and "web site addresses that are currently in
    place (for example, in the About boxes)".
  - The purchase request appears only on the website ("All commercial users of Inno Setup are
    requested to purchase a commercial license").
  - Each Inno Setup installer is a redistribution of Inno's compiled Setup program, so it carries
    these notices, and its Setup stub is third-party native code inside our artefact (inference).

### 3. NSIS and the Rust wrappers

- **NSIS:**
  - 3.13 was released on 2026-09-27 and 3.12 on 2026-04-19. 3.12 lists "Preliminary ARM64 support in
    makensis.nsi"; no Arm64 stub is mentioned
    ([changelog](https://nsis.sourceforge.io/Docs/AppendixF.html)).
  - Licence: zlib/libpng, except the compression modules. bzip2 is under its own licence, and LZMA
    under CPL-1.0 with an exception that lets code link to it without becoming subject to the CPL
    ([Appendix I](https://nsis.sourceforge.io/Docs/AppendixI.html)).
- **cargo-wix** 0.3.9 (crates.io, 2025-03-13, MIT/Apache-2.0): its README runs WiX's `candle.exe`
  and `light.exe`, which are the WiX v3 tools.
- **cargo-dist** 0.34.0 (crates.io, 2026-11-02, MIT OR Apache-2.0):
  - its MSI uses cargo-wix and the WiX v3 toolchain; "WiX v4 isn't yet supported"
    ([dist book, MSI](https://axodotdev.github.io/cargo-dist/book/installers/msi.html));
  - "macOS dmg / app" is listed as requested, not implemented
    ([installers](https://axodotdev.github.io/cargo-dist/book/installers/index.html)).
- **cargo-packager** 0.11.8 (crates.io, 2025-11-27, Apache-2.0 OR MIT). Its source on `main`
  downloads at build time:
  - `wix311-binaries.zip` from the `wixtoolset/wix3` release `wix3112rtm`;
  - `nsis-3.09.zip` and NSIS plug-ins from the Tauri organisation's binary releases;
  - the `create-dmg` script at a fixed commit;
  - linuxdeploy and its `continuous` AppImage plug-in.
- **cargo-bundle** 0.12.0 (crates.io, 2026-09-20, MIT OR Apache-2.0): formats `deb`, `ios`, `msi`,
  `wxsmsi`, `osx`, `rpm` and `appimage`. iOS and Windows support is "still experimental", and it has
  no DMG format.
- **cargo-appimage** 2.4.0 (crates.io, 2025-11-24) is under GPL-3.0.
- Downloads of unpinned or `continuous` tools at build time cannot meet R-SEC-12 or the supply-chain
  rules without pinning by digest (inference).

### 4. MSIX and Windows protections

- **Signing:** "Windows requires MSIX packages to be signed with a valid code signing
  certificate", and the certificate "has to chain to one of the trusted roots on the device"
  ([signing overview](https://learn.microsoft.com/en-us/windows/msix/package/signing-package-overview),
  updated 2026-10-12).
- **Unsigned packages** need a special publisher OID and `Add-AppxPackage -AllowUnsigned`. They are
  meant for testing ("Don't use this feature to distribute your app widely"), and one with
  executable content "must be installed for all users", as administrator
  ([unsigned package](https://learn.microsoft.com/en-us/windows/msix/package/unsigned-package),
  updated 2026-04-15).
- **Smart App Control** ([FAQ](https://support.microsoft.com/en-us/windows/smart-app-control-frequently-asked-questions-285ea03d-fa88-4d56-882e-6698afdb7003),
  undated):
  - if the cloud service cannot classify an app and the app is unsigned, Smart App Control "will
    consider it untrusted and block it";
  - "There is currently no way to bypass Smart App Control protection for individual apps";
  - recent Windows updates let users switch Smart App Control on without a clean installation.
  - On such machines, a new unsigned release would be blocked rather than warned about (inference).

### 5. macOS: Gatekeeper, signing, formats

- **Signature:** on Apple Silicon every executable must be signed before it runs, and "a simple
  ad-hoc signature is sufficient" (macOS Big Sur 11.0.1 Universal Apps release notes, Apple
  developer documentation). Rosetta-translated x86 binaries are exempt.
- **Opening an un-notarised app on macOS 26**
  ([Mac User Guide for macOS Tahoe 26](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unknown-developer-mh40616/26/mac/26)):
  - after a first attempt, the user goes to System Settings > Privacy & Security > Security and
    clicks Open Anyway, which "is available for about an hour after you try to open the app";
  - the user enters the login password;
  - the app "is saved as an exception to your security settings".
  - The macOS 27 page gives the same steps. Apple's support article
    ([102445](https://support.apple.com/en-us/102445), published 2026-05-27) describes the same
    Open Anyway route, without the time window or the password.
- **macOS 15:** "users will no longer be able to Control-click to override Gatekeeper"
  ([Apple developer news](https://developer.apple.com/news/?id=saqachfa), 2024-08-06).
- **Installer packages** ([Apple Platform Deployment](https://support.apple.com/guide/platform-support/gatekeeper-and-runtime-protection-supbb8762b42/web),
  published 2026-10-21):
  - Gatekeeper checks software downloaded from outside the App Store, installer packages
    included, for an identified developer, notarisation and integrity;
  - "When necessary, Gatekeeper opens apps from randomized, read-only locations". The Apple
    Platform Security guide (published 2024-12-19) has the same sentence.
- **Per-user PKG:** the Distribution XML `domains` element allows `enable_currentUserHome`. Such an
  installation runs as the current user, "not as `root`", and cannot write outside the home
  directory; the default is `false`
  ([Distribution Definition XML reference](https://developer.apple.com/library/archive/documentation/DeveloperTools/Reference/DistributionDefinitionRef/Chapters/Distribution_XML_Ref.html),
  archived, updated 2012-12-13).
- **Apple's tools** ([Packaging Mac software for distribution](https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution),
  undated):
  - a ZIP is built with `ditto -c -k --keepParent` ("You can't sign zip archives, but you can sign
    their contents");
  - a PKG with `productbuild`; for more complex packages the page points to the Installer man
    pages;
  - a DMG with `hdiutil create -srcFolder`.
  - Its signing steps assume Developer ID identities. Whether an unsigned PKG can be opened through
    Open Anyway was not confirmed (see below).
- **create-dmg** 1.3.0 (2026-07-02, MIT, `create-dmg` organisation): a shell script over `hdiutil`,
  with optional `--codesign` and `--notarize`, AppleScript window layout and `--skip-jenkins`.

### 6. macOS: app translocation and a data folder next to the app

- **Apple's notes**
  ([App Translocation Notes](https://developer.apple.com/forums/thread/724969), Developer
  Technical Support, February 2023):
  - translocation runs "a newly downloaded app" from a randomised path, and the exact rules are
    undocumented and have changed over time;
  - "There is no supported way to detect if your app is being run translocated";
  - "There is no supported way to determine the original (untranslocated) path of your app";
  - a `Templates/` folder next to `MyApp.app` "won't work if the app is translocated";
  - moving the app in the Finder "has cleared the state that triggered app translocation";
  - recommended: embed the resources in the app, or "add your own UI".
- **A later answer** ([thread 852702](https://developer.apple.com/forums/thread/852702), October
  2026) covers the same case, a ZIP with shared resources beside the `.app`. Developer Technical
  Support again points to the bundle and the `Bundle` API.
- **Options for the macOS portable version (inference):**
  1. The user moves the unpacked portable folder out of Downloads with the Finder before the first
     start; the user guide says so. The app tests whether the folder beside it is writable and is
     not a temporary path; if not, it stops and explains, without writing anywhere.
  2. At first start the app asks for the data folder. But the choice must be stored somewhere,
     which breaks "writes nothing outside its folder" unless it is stored in the folder itself.
  3. The data folder sits inside the bundle. This is not viable: changing the bundle invalidates
     its signature, and a translocated copy is read-only.
  4. macOS gets only the installer (ADR-0015 rule 4).
- A test in CI must set the quarantine attribute itself, because a file a CI job downloads with a
  command-line tool is not quarantined the way a browser download is (inference, not verified).

### 7. AppImage type 2 runtime

- **Releases** (GitHub API, 2026-12-08):
  - `continuous`, "Continuous build": target `fedfad5`, published 2026-10-19, `prerelease: false`,
    marked Latest.
  - `20251108`, "Release 20251108": target `dd6cebe`, tag created 2025-11-07, published
    2025-12-08.
  - `old`: fuse2 and fuse3 runtimes from 2022 and 2023.
  - Each current release has `runtime-{x86_64,i686,armhf,aarch64}`, a `.debug` and a `.sig` for
    each, and `signing-pubkey.asc` (the same digest in both).
  - The runtime digests differ between the two releases, for example x86_64 `2fca8b44…` in
    20251108 and `617aa773…` in continuous.
- **Release scheme:**
  - `build.yaml` builds on every push and pull request, with aarch64 and armhf on
    `ubuntu-24.04-arm`. It signs when the secret is present
    (`gpg2 --sign --detach`, `scripts/sign.sh`) and uploads with pyuploadtool, using
    `GITHUB_CONTINUOUS_RELEASE_TYPE=stable`. So `continuous` is a moving tag whose assets are
    replaced.
  - README: "Release builds are signed automatically using GnuPG."
- **Support of dated releases** ([issue #140](https://github.com/AppImage/type2-runtime/issues/140),
  open):
  - on 2025-12-04 a project member proposed tagging occasional tested builds and warned that "the
    released version receive no support/updates, only “continuous” does";
  - the member did not want automated tags on every commit;
  - 20251108 was published four days later.
- **Fixes after 20251108**, compared to `main`, which is 6 commits ahead, 4 of them Actions bumps:
  - `8f39b89` (2026-09-28) creates extraction directories with mode 0700. With
    `APPIMAGE_EXTRACT_AND_RUN`, mode 0755 in `/tmp` let "all users on the system … read the
    extracted AppImage contents".
  - `fedfad5` (2026-10-19) adds `-ffile-prefix-map`: "separate builds produce bit-identical
    runtime and .debug files (tested for x86_64 and i686)".
  - Both are in `continuous` and missing from 20251108.
- **Building from source:**
  - `BUILD.md` describes a Docker build (`scripts/docker/build-with-docker.sh`) and a chroot build.
  - The Dockerfile is `FROM alpine:3.21` (a tag, not a digest) with unpinned `apk add`. libfuse
    3.15.0 and squashfuse 0.5.2 are downloaded and checked by SHA-256. CI writes the commit URL
    into `src/runtime/version`.
  - Alpine 3.21's main repository reached end of support on 2026-11-01
    ([alpinelinux.org/releases](https://alpinelinux.org/releases/)).
  - [Issue #133](https://github.com/AppImage/type2-runtime/issues/133) ("docker runtime build is not
    reproducible") is still open. A contributor wrote on 2026-10-20 that the Alpine repository
    does not serve older pinned packages, so older releases are hard to reproduce.
- **Licence** (`LICENSE`):
  - the runtime's own code is under MIT;
  - it "contains statically linked code from" musl libc, libfuse, squashfuse, libzstd and zlib.
  - libfuse's `LICENSE` puts `include/` and `lib/` under LGPL 2.1 and the rest under GPL 2.
  - squashfuse's licence is BSD-2-Clause in substance (read in the squashfuse repository).
  - The latest libfuse is 3.18.3 (2026-09-08); the runtime uses 3.15.0 (2023-06-09), with a patch.
- **FUSE:** the static runtime looks in `PATH` for a `fusermount` or `fusermountN` that is setuid
  root (`find_fusermount`, `runtime.c`). The host therefore needs its distribution's FUSE utilities,
  though not `libfuse2` (inference). The AppImage FUSE page (© 2018–2022) documents
  `--appimage-extract-and-run` and `APPIMAGE_EXTRACT_AND_RUN=1`.
- **Finding the folder next to the file:**
  - the runtime sets `APPIMAGE` (the absolute path of the AppImage, with symlinks resolved),
    `APPDIR`, `ARGV0` and `OWD`, in both mount and extract-and-run modes (`runtime.c`;
    [docs](https://docs.appimage.org/packaging-guide/environment-variables.html));
  - an existing, writable `<file>.home` or `<file>.config` beside the AppImage becomes `$HOME` or
    `$XDG_CONFIG_HOME`.
  - With `.home`, an unset `$XDG_DATA_HOME` resolves inside that folder; with `.config` it does
    not (inference).

### 8. appimagetool and alternatives

- **appimagetool** (AppImage organisation, MIT; "this license does NOT apply to the contents of
  AppImages"):
  - releases 1.9.1 (2025-11-18) and `continuous` (2026-11-06), both with aarch64 builds;
  - it "downloads the latest AppImage runtime" from `…/type2-runtime/releases/download/continuous/`
    (`src/appimagetool_fetch_runtime.cpp`) unless `--runtime-file` or `APPIMAGETOOL_RUNTIME_FILE`
    is given;
  - on `main` it passes `-root-owned`, and `-mkfs-time 0` unless `SOURCE_DATE_EPOCH` is set.
- **linuxdeploy** (MIT): the latest release is `1-alpha-20251107-1`, and `continuous` is a
  pre-release.
- **appimage-builder** (MIT) offers only `continuous` releases (2026-11-09).

## Differences from the plan

| What the plan says (document, section) | What the source says | Effect |
|---|---|---|
| **C4.** Three documents disagree: 04 §11, AppImage row, allows "the dated release 20251108 or the continuous build"; ADR-0014 rule 3 says "a stable dated release"; 05 M0a, AppImage spike, says "a dated release" | There is one dated release, 20251108. A project member says dated releases get no updates and only `continuous` is supported. `continuous` alone has the 0700 extraction fix and the bit-identical build | A "stable dated release" pins a runtime without later fixes that cannot be rebuilt bit-identically (R-SEC-12). The real choice is a pinned `continuous` digest or a build from a pinned commit at or after `fedfad5` (inference); @greluc decides and the three texts are aligned |
| ADR-0014 Context: "It has dated releases (the latest is 20251108)" | Only one dated release exists, besides `old` | Wording |
| 04 §11, runtime row: "Licence: Read in its own files when it is verified" | MIT for the runtime; libfuse (LGPL-2.1), squashfuse (BSD-2-Clause), musl, libzstd and zlib statically linked | The AppImage carries LGPL-2.1 code, which brings source and relinking obligations (inference); notices and a 06 §7 row are needed |
| O-25, ADR-0014 rule 3 and 04 §8: AppImage "needs FUSE" and "no `libfuse2`" | True, but the runtime needs a setuid `fusermount` or `fusermountN` in `PATH`. The fallback extracts into `$TMPDIR`, readable by all users with 20251108 | The M0 FUSE test needs a host without FUSE utilities, and the runtime choice decides the fallback's privacy |
| ADR-0015 Context and O-25: Inno Setup's "own licence asks commercial users to buy a licence" | The licence allows any use, commercial use included; the request is on the website | Correction |
| ADR-0015 rule 3 and ADR-0014 rule 1 (no emulation) | Inno Setup's Setup is x86 or x64 only and runs emulated on Arm64; WiX MSIs run in the OS's Windows Installer | Whether rule 1 covers the installer is for @greluc (inference) |
| O-25 and ADR-0015 Context: WiX 7.0.1 "binaries under the OSMF EULA", "a fee only from US$10,000 annual revenue" | Confirmed. v7 also requires explicit EULA acceptance, and the exemption covers self-compiled binaries. Hosted runners preinstall only WiX 3.14.1; v3 has had no security fixes since 2025-02-06. `cargo-wix`, `cargo-dist` and `cargo-packager` use v3 | Accepting the EULA in CI, or building WiX from source, is an owner decision. The Rust wrappers do not fit |
| ADR-0015 rule 4 and 05 M0b: "M0 checks whether Gatekeeper's randomised read-only locations hide the data folder" | Apple says there is no supported detection, files beside a translocated app "won't work", and a Finder move clears the state | The check's outcome is largely known; O-25 can choose among the options in finding 6 now |
| O-11, 04 §8, ADR-0015 Context: "Windows SmartScreen … warn on first start" | Smart App Control blocks unsigned apps it cannot classify, with no per-app bypass (undated FAQ) | Unsigned installers and executables may be blocked outright on such machines. This affects O-11 and the user guide, outside O-25 |
| ADR-0015 Context: "opens after 'Open Anyway'" | Confirmed for macOS 26, with the about-one-hour window and the login password | The user guide can state the steps |

## Not reached or uncertain

- **Unsigned PKG on macOS 26:** whether an unsigned or un-notarised installer package offers Open
  Anyway was not confirmed. A forum thread (developer.apple.com/forums/thread/817887) reports that a
  notarised PKG was rejected on 26.3; it was not read. The `pkgbuild`, `productbuild` and `hdiutil`
  man pages were not read, so whether `pkgbuild` builds without `--sign` rests on inference.
- **Translocation edge cases:** whether an app started from a mounted DMG is translocated, and
  whether an Open Anyway exception ends translocation, is not in Apple's sources. Third-party
  write-ups were not used.
- **Mark of the Web:** no Microsoft primary source was found on its propagation when a ZIP is
  extracted, or on SmartScreen for the portable ZIP.
- **Smart App Control:** both Microsoft pages are undated and do not name MSI files.
- **NSIS:** whether 3.13 can build native Arm64 installers was not confirmed, and NSIS's per-user
  support was not checked.
- **pyuploadtool** is hosted under a personal account and was not read. Whether `continuous` is
  updated only from `main` is inferred from the workflow, not confirmed.
- **Reproducibility of the outputs:**
  - no `SOURCE_DATE_EPOCH` handling was found by code search in WiX or Inno Setup; that is not proof
    of absence;
  - whether MSI, Inno and NSIS EXEs and DMGs build bit-identically was not checked;
  - how squashfs-tools handles file timestamps inside the AppImage was not read.
- **Version gaps:**
  - The WiX v7 `-acceptEula` build option and the v6 end-of-support date (2027-02-05) come only from
    a search summary; the policy sentence comes from FireGiant's blog.
  - Inno Setup's commercial licence terms and price were not read.
  - The Windows 11 arm64 runner readme is for image 20260105 and may be stale.
- **Shared rows:** the appimagetool behaviour on `main` may differ from 1.9.1. The type2-runtime
  findings are on `main` at `fedfad5`.
- **Not in this ticket:** the RPM build tool (also O-25), Flatpak and DEB tooling, the Microsoft
  Store and winget.

## Sources

- <https://github.com/wixtoolset/wix/releases> and the GitHub API for `wixtoolset/wix`: v7.0.1
  (2026-10-26). `LICENSE.TXT` and `OSMFEULA.txt` at `v7.0.1`; `PackageScopeType.xsd`,
  `Compiler_Package.cs`, `Platform.cs` and `EulaCommand.cs` on `main` (2026-12-08).
- <https://docs.firegiant.com/wix/whatsnew/>, `/wix/osmf/`, `/wix/schema/wxs/package/`,
  `/wix/schema/wxs/majorupgrade/`, `/wix/`: v7 changes, OSMF, Scope, MajorUpgrade, the MS-RL
  scope of outputs (undated).
- <https://www.firegiant.com/blog/2025/2/6/wix-v3-and-wix-v4-are-no-longer-in-community-support/>
  (2025-02-06); <https://www.firegiant.com/blog/2026/4/6/wix-v7-heatwave-and-heatwave-build-tools-are-released/>
  (2026-04-06).
- <https://www.nuget.org/packages/wix>: 7.0.1, .NET 8.0. <https://opensourcemaintenancefee.org/consumers/faq/>:
  US$10,000 threshold, the source alternative (undated).
- Microsoft Learn: Single Package Authoring (updated 2025-03-11); Sign an MSIX package (updated
  2026-10-12); Create an unsigned MSIX package (updated 2026-04-15).
- Microsoft Support: Smart App Control FAQ and "What is Smart App Control" (undated).
- <https://jrsoftware.org/isinfo.php>, `/files/is/license.txt`, `/files/is7-whatsnew.htm`, and the
  `/ishelp/` topics SetupArchitecture, architecture identifiers and PrivilegesRequired: 7.1.1 and
  6.7.4 (2026-10-28).
- <https://nsis.sourceforge.io/Main_Page>, `/Docs/AppendixF.html`, `/Docs/AppendixI.html`: 3.13
  (2026-09-27), licence.
- GitHub `actions/runner-images` (`Windows2025-Readme.md` image 20261129.346.1,
  `Windows2022-Readme.md` 20261129.381.1) and `actions/partner-runner-images`
  (`arm-windows-11-image.md`, 20260105.41.1).
- crates.io API and READMEs for `cargo-wix` 0.3.9, `cargo-packager` 0.11.8, `cargo-dist` 0.34.0,
  `cargo-bundle` 0.12.0 and `cargo-appimage` 2.4.0. `crabnebula-dev/cargo-packager` source
  (`package/{wix,nsis,appimage,dmg}/mod.rs`, `main`).
- <https://axodotdev.github.io/cargo-dist/book/installers/msi.html> and `…/installers/index.html`
  (undated).
- Apple Support: <https://support.apple.com/en-us/102445> (2026-05-27); Mac User Guide mh40616 for
  macOS 26 and 27; Apple Platform Security, Gatekeeper (2024-12-19); Apple Platform Deployment,
  Gatekeeper (2026-10-21).
- Apple developer pages: <https://developer.apple.com/news/?id=saqachfa> (2024-08-06); macOS Big Sur
  11.0.1 Universal Apps release notes (JSON); Packaging Mac software for distribution (JSON,
  undated); Distribution Definition XML reference (2012-12-13); forum threads 724969 (2023-02) and
  852702 (2026-10).
- <https://github.com/create-dmg/create-dmg>: v1.3.0 (2026-07-02), MIT, script options.
- <https://github.com/AppImage/type2-runtime>: releases and asset digests (API); `README.md`,
  `BUILD.md`, `LICENSE`, `build.yaml`, `scripts/sign.sh`, `install-dependencies.sh`, the Dockerfile,
  `chroot_build.sh` and `src/runtime/runtime.c` on `main`; commits `8f39b89` and `fedfad5`; issues
  #133 and #140.
- <https://github.com/AppImage/appimagetool>: releases, README, `LICENSE`,
  `src/appimagetool_fetch_runtime.cpp`, `src/appimagetool.c`, `ci/build.sh`.
- <https://docs.appimage.org/packaging-guide/environment-variables.html> and
  `/user-guide/troubleshooting/fuse.html` (revision b29179c, © 2018–2022).
- <https://github.com/libfuse/libfuse>: `LICENSE`, releases 3.18.3 and 3.15.0. The squashfuse
  repository (named in words): `LICENSE`. <https://alpinelinux.org/releases/>: Alpine 3.21 support
  ended 2026-11-01.
- <https://github.com/linuxdeploy/linuxdeploy> and <https://github.com/AppImageCrafters/appimage-builder>:
  releases and licences.
