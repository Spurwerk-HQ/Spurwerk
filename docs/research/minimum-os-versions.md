# Minimum operating-system versions at their sources (O-40)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/8; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Which support lifecycles and technical floors bound the minimum versions today: the Windows (client and server) and macOS vendor lifecycles; the Rust toolchain's floors per target; the floors of wgpu's backends (DirectX 12, Vulkan, Metal) and of eframe and winit (Wayland, X11); the current stable Flatpak runtimes; the Debian and Ubuntu releases in support; a glibc floor for the AppImage; container base images?

## Answer

Rust 1.100.1, the current stable release, still states the floors O-40 records: Windows 10 and Windows Server 2016; Linux kernel 3.2 (x86-64) or 4.1 (arm64) with glibc 2.17; macOS 11.0. No raise for these targets is announced on the Rust blogs. These floors sit far below what the vendors still patch, so on every platform the vendor lifecycle and the build host set the useful minimum, not the toolchain.

- **Windows.** Windows 10 ended on 2025-10-14. It lives on only through paid ESU for 22H2 (consumers until 2027-10-12, organisations for up to three years) and through LTSC and IoT channels (LTSC 2019 until 2029-01-09, IoT Enterprise LTSC 2021 until 2032-01-13).
  - Windows 11 in support: 25H2, 26H1 and 26H2 for Home and Pro; 24H2 is also still in support for Enterprise and Education; and LTSC 2024.
  - The same versions run on arm64. 26H1 (build 28000) comes only on new devices.
  - wgpu's DirectX 12 backend needs feature level 11_0 with resource binding tier 2 or higher. Without that it falls back to Vulkan or GL 3.3.
  - GitHub offers no hosted Windows 10 runner. Its x64 runners are Windows Server 2022 and 2025.
- **macOS.** Apple's security-release list shows fixes on 2026-11-09 for macOS 27, 26 and 15. macOS 14's last fix was on 2026-08-06. macOS 27 runs on every Apple-silicon Mac, and the hosted arm64 runners offer macOS 15 and 26. So macOS 15 is the oldest release that is both patched and testable on hosted runners.
- **Linux desktop (DEB, AppImage).** The glibc floor is that of the build base. The oldest releases still in standard support are Ubuntu 22.04 (glibc 2.35, until May 2027) and Debian 12 (glibc 2.36, LTS until 2028-06-30).
  - Building on Ubuntu 22.04 (hosted x64 and arm64 runners exist) gives a floor of glibc 2.35. That floor covers Debian 12 and 13 and Ubuntu 22.04 to 26.10 (inference).
  - Display floor: a Wayland compositor offering `wl_compositor`, `wl_shm` and `xdg_wm_base`, or an X server.
  - GPU floor: a conformant Vulkan 1.0 driver with two extensions, or Vulkan 1.1 or later; otherwise GLES 3.0.
- **Flatpak.** Freedesktop SDK 25.08 (glibc 2.42) and 26.08 (glibc 2.44) are current. 24.08 has been EOL since 2026-10-03. The Freedesktop runtime already ships the Vulkan loader and the Wayland, X11 and xkbcommon libraries, so the GNOME and KDE runtimes add nothing an egui/wgpu app needs (inference).
- **Server.** The DEB package can cover Debian 12 and 13.
  - Image base: `debian:trixie-slim` (glibc 2.41, arm64 available) or `gcr.io/distroless/cc-debian13`. Distroless describes the latter as a glibc runtime for Rust. It covers amd64 and arm64 and is supported until about one year after Debian 14.
  - Distroless no longer lists Debian 12 images.
  - A static musl build would be Tier 2, not Tier 1.
- **One plan error.** 04 §10 names wgpu 31.0.1, but egui 0.38 requires wgpu 30.x (30.0.2).

| Target | Binding lifecycle floor (2026-12-08) | Binding technical floor | Plan's current value |
|---|---|---|---|
| Windows x86-64 | Windows 11 24H2 (Enterprise/Education, until 2027-10-12) or 25H2 (Home/Pro, until 2027-10-12). Windows 10 only through 22H2 + paid ESU (consumers until 2027-10-12), LTSC 2019 (until 2029-01-09) or IoT LTSC 2021 (until 2032-01-13) | Rust: Windows 10+, Server 2016+. wgpu DX12: feature level 11_0 + resource binding tier 2, otherwise Vulkan or GL 3.3+ | 03 §4.17: "Fixed in M0 (O-40)"; O-40 orientation: Windows 10 / Server 2016 |
| Windows arm64 | Same Windows 11 versions. 26H1 (build 28000, own core) only on new devices, Home/Pro until 2028-03-14 | Rust Tier 1, Windows 10+. wgpu's static DXC is not available on Windows arm64 (default FXC is) | Same as above |
| Linux x86-64 / arm64, DEB and AppImage | Debian 12 (glibc 2.36, LTS until 2028-06-30), Debian 13 (2.41); Ubuntu 22.04 (2.35, standard until May 2027), 24.04 (2.39), 26.04 (2.43), 26.10 (2.44). ESM only: Ubuntu 20.04 (2.31), 18.04 (2.27) | Rust: kernel 3.2 / 4.1, glibc 2.17. In practice, the glibc of the build base. Wayland: `wl_compositor`, `wl_shm`, `xdg_wm_base`; X11: libX11/libxcb, libxkbcommon. GPU: conformant Vulkan 1.0 + `VK_KHR_maintenance1` + `VK_KHR_storage_buffer_storage_class` (or 1.1+), else GLES 3.0 | "Fixed in M0 (O-40): kernel, C library, graphics stack, …" |
| Linux Flatpak | Freedesktop 25.08 and 26.08 current; 24.08 EOL 2026-10-03. GNOME 50 and 51 current | Host needs only Flatpak. The runtime ships libc, the Vulkan loader, Wayland, X11, xkbcommon; Mesa comes through the GL extension | ADR-0014: "a current stable Flatpak runtime" |
| macOS arm64 | macOS 15, 26, 27 patched on 2026-11-09; macOS 14 last patched 2026-08-06 | Rust: 11.0 (Big Sur). macOS 27 runs on every Apple-silicon Mac. Hosted runners: macOS 15 and 26 | O-40 orientation: macOS 11.0 |
| Server DEB | Debian 12 (LTS until 2028-06-30), Debian 13 (until 2028-08-09, LTS until 2030-06-30); ELTS is a paid Freexian service | As Linux; glibc of the build base | "Fixed with R-NF-9" |
| Server OCI image | `debian:trixie-slim` / `bookworm-slim` (arm64v8 available); distroless `cc-debian13` (arm64, estimated EOL Debian 14 + 1 year); distroless Debian 12 tags deprecated | glibc of the base (2.41 trixie, 2.36 bookworm). The musl targets are Tier 2 (musl 1.2.5) | "Fixed with R-NF-9" |

## Findings

### 1. Windows (client and server)

**Windows 11 servicing** ([Windows 11 release information](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information), page dated 2026-11-19, checked 2026-12-08):

- Feature updates get 24 months of support for Home, Pro, Pro Education and Pro for Workstations, and 36 months for Enterprise and Education.
- Versions in the "current versions" table (end of updates for Home/Pro | Enterprise/Education/IoT):
  - 26H2 (2026-09-29, build 26300): 2028-10-10 | 2029-10-09.
  - 26H1 (2026-02-10, build 28000): 2028-03-14 | 2029-03-13. IoT Enterprise is not supported on 26H1.
  - 25H2 (2025-09-30, build 26200): 2027-10-12 | 2028-10-10.
  - 24H2 (2024-10-01, build 26100): "End of updates" | 2027-10-12.
  - 23H2: "End of updates" in both columns.
- LTSC: Windows 11 Enterprise LTSC 2024 (24H2) reaches end of updates on 2029-10-09. Only IoT Enterprise LTSC 2024 has extended support, until 2034-10-10.
- 26H1 is "scoped to support new devices" and is not offered as an in-place update from 24H2 or 25H2 (same page). Microsoft's IT-pro post says devices with Qualcomm Snapdragon X2 processors come with 26H1. It also says 26H1 is "based on a different Windows core" and that these devices cannot take the second-half-2026 feature update ([What to know about Windows 11, version 26H1](https://techcommunity.microsoft.com/blog/windows-itpro-blog/what-to-know-about-windows-11-version-26h1/4491941), checked 2026-12-08).

**Windows 10:**

- End of support was 2025-10-14 for Home, Pro, Enterprise and Education, version 22H2 being the last. Sources: [Windows 10 Home and Pro lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro) (retirement 2025-10-14) and [Windows 10 Enterprise and Education lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-enterprise-and-education) (retirement 2025-10-14), both checked 2026-12-08.
- **ESU for organisations** ([ESU program for Windows 10](https://learn.microsoft.com/en-us/windows/whats-new/extended-security-updates), ms.date 2026-11-10, checked 2026-12-08):
  - Eligible devices must run 22H2.
  - Paid per year. Year One starts in November 2025.
  - "a maximum of three years after end of support".
- **Consumer ESU** ([Windows 10 Consumer ESU](https://www.microsoft.com/en-us/windows/extended-security-updates), checked 2026-12-08):
  - "extended security updates through October 12, 2027", for version 22H2.
  - Enrolment options and timing "may vary by region, such as in the European Economic Area".
- The [Windows 10 release information](https://learn.microsoft.com/en-us/windows/release-health/release-information) page (dated 2026-11-19, checked 2026-12-08) still lists 22H2 builds through 19045.7850 of 2026-11-13. These are ESU updates.
- **LTSC and LTSB:**
  - Enterprise LTSC 2021 (21H2): mainstream end 2027-01-13 at 06:59 PT, that is 2027-01-12 as the release-information page gives it, followed by ESU years until 2030-01-08 ([lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-enterprise-ltsc-2021)).
  - IoT Enterprise LTSC 2021: extended support until 2032-01-13 (release-information page).
  - Enterprise LTSC 2019 (1809): extended end 2029-01-10 at 06:59 PT, that is 2029-01-09 ([lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-enterprise-ltsc-2019)).
  - 2016 LTSB: extended end 2026-10-14 at 06:59 PT, followed by paid ESU years until 2029-10-09 ([lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-2016-ltsb)).
  - All checked 2026-12-08.

**Windows on arm64.** Microsoft's servicing tables do not split by architecture. Rust documents Windows 10 or later for both `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` (section 3). The arm64-specific facts:

- 26H1 ships on new Snapdragon X2 devices.
- GitHub's Windows arm64 runner image is Windows 11 Enterprise 25H2, build 26200 ([arm-windows-11-image.md](https://github.com/actions/partner-runner-images/blob/main/images/arm-windows-11-image.md), checked 2026-12-08). The inventory lists Rust 1.92 and build 26200.7462, so it may be stale.

**Windows Server** ([Windows Server release information](https://learn.microsoft.com/en-us/windows/release-health/windows-server-release-info), page dated 2026-11-19, checked 2026-12-08):

| Version | Mainstream end | Extended end |
|---|---|---|
| Server 2025 (LTSC, build 26100) | 2029-11-13 | 2034-11-14 |
| Server 2022 (LTSC, build 20348) | ended | 2031-10-14 |
| Server 2019 (LTSC, build 17763) | ended | 2029-01-09 |
| Server 2016 (LTSB, build 14393) | ended | 2027-01-12 |

The same page names Windows Server 23H2 as the latest Annual Channel release. The [Annual Channel lifecycle page](https://learn.microsoft.com/en-us/lifecycle/products/windows-server-annual-channel) lists only the channel as "In Support" (Datacenter edition), with no per-version end date.

Why Windows Server matters:

- The desktop app does not target servers. But Rust's Windows floor names Server 2016, whose extended support ends on 2027-01-12.
- More importantly, GitHub's hosted Windows x64 runners are Windows Server 2025 and 2022 images, not client editions ([actions/runner-images](https://github.com/actions/runner-images), checked 2026-12-08). The only hosted Windows client image is Windows 11 arm64.
- So for x86-64, hosted CI tests on Server builds 26100 and 20348, and a client-edition check runs only on the Windows 11 desktop of 03 A2.
- Windows 10 has no hosted image at all. Testing a Windows 10 minimum therefore needs a virtual machine on the desktop.

### 2. macOS

Apple publishes no end-of-support dates for macOS. The evidence is the dated entries on [Apple security releases](https://support.apple.com/en-us/100100), checked 2026-12-08:

- The page states "The latest version of macOS is 27.2.1."
- 2026-11-09: macOS Golden Gate 27.2.1, macOS Tahoe 26.7.3 and macOS Sequoia 15.8.3.
- 2026-10-26: 27.2, 26.7.2 and 15.8.2.
- 2026-09-14: macOS 27 released, with 26.7 and 15.8.
- macOS Sonoma 14: last entry 14.8.9 on 2026-08-06; Safari 26.6.1 for Sonoma and Sequoia followed on 2026-08-18. No Sonoma entry since.
- So macOS 27, 26 and 15 receive security fixes today, and 14 has had none for four months. Reading 14 as out of support is an inference, because Apple states no policy.

**Oldest macOS on all Apple Silicon Macs:**

- macOS 11.0 (Big Sur) is the first macOS for Apple Silicon. It is Rust's floor for `aarch64-apple-darwin`, "ARM64 macOS (11.0+, Big Sur+)".
- "macOS 27 is compatible with any Mac with Apple silicon, which includes any Mac with an M-series chip or A-series chip" ([How to upgrade to macOS 27](https://support.apple.com/en-us/127455), checked 2026-12-08). The [compatibility list](https://support.apple.com/en-us/127255) includes the M1 Macs of 2020 and 2021 and names no Intel Mac.
- So every Apple Silicon Mac can run any minimum up to macOS 27 after updating.
- Newer Macs cannot run releases older than the one they shipped with. Which release each 2026 model shipped with was not verified (see "Not reached").

**Hosted runners.** GitHub offers `macos-15` and `macos-26` for arm64, plus an `xcode-27` label. There is no macOS 27 image ([actions/runner-images](https://github.com/actions/runner-images), checked 2026-12-08).

### 3. Rust toolchain

**Current release:**

- Rust 1.100.1, released 2026-11-27 ([Rust blog releases](https://blog.rust-lang.org/releases/)).
- The stable channel manifest names `1.100.1 (20ddd0171 2026-11-25)` with manifest date 2026-11-27 ([channel-rust-stable.toml](https://static.rust-lang.org/dist/channel-rust-stable.toml)).
- Both checked 2026-12-08.

**Tiers and floors** ([platform-support.md on main](https://github.com/rust-lang/rust/blob/main/src/doc/rustc/src/platform-support.md), identical to the [stable rustc book page](https://doc.rust-lang.org/stable/rustc/platform-support.html), checked 2026-12-08):

| Target | Tier | Floor stated by Rust |
|---|---|---|
| `x86_64-pc-windows-msvc` | 1 with host tools | "Windows 10+, Windows Server 2016+" |
| `aarch64-pc-windows-msvc` | 1 with host tools | Table: "ARM64 Windows MSVC". Target page: Windows 10+ for clients, Server 2016+ for servers |
| `x86_64-unknown-linux-gnu` | 1 with host tools | "kernel 3.2+, glibc 2.17+" |
| `aarch64-unknown-linux-gnu` | 1 with host tools | "kernel 4.1+, glibc 2.17+" |
| `aarch64-apple-darwin` | 1 with host tools | "11.0+, Big Sur+" |
| `x86_64-unknown-linux-musl` | 2 with host tools | "musl 1.2.5" |
| `aarch64-unknown-linux-musl` | 2 with host tools | "musl 1.2.5" |
| `x86_64-apple-darwin` (not a target) | 2 with host tools | "10.12+, Sierra+" |

Target pages, all on main and checked 2026-12-08:

- [windows-msvc.md](https://github.com/rust-lang/rust/blob/main/src/doc/rustc/src/platform-support/windows-msvc.md): "Windows 10 or higher is required for client installs, Windows Server 2016 or higher is required for server installs." This covers both MSVC targets. The minimum Visual Studio is 2017 (not tested in CI); the latest, VS 2026, is recommended.
- [apple-darwin.md](https://github.com/rust-lang/rust/blob/main/src/doc/rustc/src/platform-support/apple-darwin.md): macOS 11.0 on ARM64, also for the host tools. `MACOSX_DEPLOYMENT_TARGET` raises the floor of a binary. The minimum Xcode is 9.2.
- [aarch64-unknown-linux-gnu.md](https://github.com/rust-lang/rust/blob/main/src/doc/rustc/src/platform-support/aarch64-unknown-linux-gnu.md): "Linux 4.1+ programs using glibc 2.17+".

**Server libc choice.** The `-gnu` targets are Tier 1; the `-musl` targets are Tier 2 with host tools. ADR-0014 rule 1 requires Tier 1 for the desktop only, and nothing yet fixes the server's target.

**Raised floors announced:** none for these targets.

- The [Rust blog](https://blog.rust-lang.org/) posts of 2025–2026 on targets:
  - demoting `x86_64-apple-darwin` to Tier 2 (2025-08-19);
  - updating the musl targets to 1.2.5 (2025-12-05);
  - [demoting the i686 Windows targets](https://blog.rust-lang.org/2026/10/02/demoting-i686-windows-targets-to-std-only/) from Rust 1.100 (2026-10-02), which affects 32-bit Windows hosts only.
- The [Inside Rust blog](https://blog.rust-lang.org/inside-rust/) has no such post in 2025–2026.
- Checked 2026-12-08. Open compiler-team MCPs were not searched.

### 4. wgpu, eframe and winit

**Versions** (crates.io API, checked 2026-12-08):

- `eframe` 0.38.0 (2026-12-01, rust-version 1.95) ([api](https://crates.io/api/v1/crates/eframe)).
- `wgpu` 31.0.1 (2026-12-05) is the newest; 30.0.2 (2026-11-12) is the newest 30.x; rust-version 1.87.0 ([api](https://crates.io/api/v1/crates/wgpu)).
- `winit` 0.30.13 (2026-03-02) is the newest stable; 0.31.0-beta.4 (2026-10-24) is a pre-release ([api](https://crates.io/api/v1/crates/winit)).
- Dependencies:
  - `eframe` 0.38.0 requires `winit ^0.30.13` and `egui-wgpu ^0.38.0`, and on wasm32 `wgpu ^30.0` ([deps](https://crates.io/api/v1/crates/eframe/0.38.0/dependencies)).
  - `egui-wgpu` 0.38.0 requires `wgpu ^30.0` ([deps](https://crates.io/api/v1/crates/egui-wgpu/0.38.0/dependencies)).
  - **So the wgpu that goes with egui 0.38 is 30.0.2, not 31.0.1.**

**Default features:**

- eframe's defaults include `wgpu`, `wayland`, `x11`, `accesskit`, `clipboard` and `default_fonts`. `glow` is not a default ([eframe 0.38.0 features](https://docs.rs/crate/eframe/0.38.0/features)).
- egui-wgpu's default enables `wgpu/default` ([egui-wgpu 0.38.0 features](https://docs.rs/crate/egui-wgpu/0.38.0/features)).
- wgpu 30.0.2's defaults include `dx12`, `vulkan`, `metal` and `gles` ([wgpu 30.0.2 features](https://docs.rs/crate/wgpu/30.0.2/features)).
- egui-wgpu picks `wgpu::Backends::from_env().unwrap_or(wgpu::Backends::PRIMARY | wgpu::Backends::GL)` with a high-performance power preference ([setup.rs at 0.38.0](https://github.com/emilk/egui/blob/0.38.0/crates/egui-wgpu/src/setup.rs)).
- `PRIMARY` is Vulkan, Metal, DX12 and browser WebGPU; GL is the second tier, "may be unsupported/still experimental" ([Backends, wgpu 30.0.2](https://docs.rs/wgpu/30.0.2/wgpu/struct.Backends.html)).
- All checked 2026-12-08.

**wgpu platform table** ([README at v30.0.2](https://github.com/gfx-rs/wgpu/blob/v30.0.2/README.md), checked 2026-12-08):

- First-class support: Vulkan on Windows and Linux, DX12 on Windows, Metal on macOS.
- OpenGL is best effort: GL 3.3+ on Windows, GL ES 3.0+ on Linux.
- On macOS, GL needs ANGLE and Vulkan needs MoltenVK.
- The README states no minimum OS version, feature level or driver version. The floors below come from the backend code.

**DirectX 12** ([dx12/adapter.rs at v30.0.2](https://github.com/gfx-rs/wgpu/blob/v30.0.2/wgpu-hal/src/dx12/adapter.rs), checked 2026-12-08):

- wgpu creates the probe device at `D3D_FEATURE_LEVEL_11_0` and accepts 11_0 to 12_2.
- It rejects an adapter with resource binding tier 1: "We require Tier 2 or higher for the ability to make samplers bindless in all cases."
- It rejects a shader-model-5.1-only adapter only when a DXC maximum is set.
- The default shader compiler is FXC, which "doesn't require any additional .dlls" ([Dx12Compiler](https://docs.rs/wgpu/30.0.2/wgpu/enum.Dx12Compiler.html)).
  - Dynamic DXC needs `dxcompiler.dll` v1.8.2502 or later and WDDM 2.1 (Windows 10 version 1607).
  - Static DXC is "Not available on `windows-aarch64-pc-*` targets".
- Microsoft: "All Direct3D 12 drivers will be Feature Level 11_0 or better". At feature levels 11_0 and 11_1 resource binding tier 1 is the minimum and higher tiers are optional ([Hardware feature levels](https://learn.microsoft.com/en-us/windows/win32/direct3d12/hardware-feature-levels), checked 2026-12-08). So some 11_x GPUs fail wgpu's DX12 check and fall back to Vulkan or GL.
- Direct3D 12 is part of the Windows 10 SDK, with `D3d12.dll` in `System32` ([Direct3D 12 programming environment setup](https://learn.microsoft.com/en-us/windows/win32/direct3d12/directx-12-programming-environment-set-up), checked 2026-12-08).

**Vulkan** ([vulkan/adapter.rs at v30.0.2](https://github.com/gfx-rs/wgpu/blob/v30.0.2/wgpu-hal/src/vulkan/adapter.rs) and [vulkan/instance.rs on trunk](https://github.com/gfx-rs/wgpu/blob/trunk/wgpu-hal/src/vulkan/instance.rs), checked 2026-12-08):

- `expose_adapter` hides a device when:
  - its driver is not conformant ("Adapter is not Vulkan compliant, hiding adapter"), unless it is MoltenVK or a debug flag is set;
  - it is Vulkan 1.0 without `VK_KHR_storage_buffer_storage_class`;
  - it is below 1.1 without `VK_KHR_maintenance1`;
  - its first queue lacks graphics.
- `VK_KHR_swapchain` is required for presentation.
- The instance asks for API 1.3 when the loader reports 1.1 or later, and 1.0 otherwise. No minimum-version rejection exists.
- So the floor is a conformant Vulkan 1.0 driver with those two extensions, or Vulkan 1.1 or later. Missing features reduce capabilities rather than hide the adapter.

**Metal** ([metal/adapter.rs at v30.0.2](https://github.com/gfx-rs/wgpu/blob/v30.0.2/wgpu-hal/src/metal/adapter.rs), checked 2026-12-08):

- The backend rejects no device. It gates features by OS version: MSL 2.3 from macOS 11.0, MSL 3.0 from 13.0, 3.1 from 14.0, 3.2 from 15.0, 4.0 from 26.0.
- It gates features by GPU family as well: Metal3, Metal4, Apple7, Apple9, Mac2.
- So on Apple Silicon, Rust's macOS 11.0 is the binding floor, and newer macOS releases unlock features.

**eframe:**

- The eframe README at 0.38.0 states no minimum OS. It lists the Linux build packages `libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev` and says eframe "defaults to using wgpu" ([eframe README](https://github.com/emilk/egui/blob/0.38.0/crates/eframe/README.md), checked 2026-12-08).

**winit 0.30.13:**

- No document states a minimum Windows, macOS, X11 or Wayland version. The [README](https://github.com/rust-windowing/winit/blob/v0.30.13/README.md) gives only the MSRV 1.70. Neither [FEATURES.md](https://github.com/rust-windowing/winit/blob/v0.30.13/FEATURES.md) nor the [platform module docs](https://docs.rs/winit/0.30.13/winit/platform/index.html) give an OS floor. Checked 2026-12-08.
- **Wayland** ([wayland/state.rs](https://github.com/rust-windowing/winit/blob/v0.30.13/src/platform_impl/linux/wayland/state.rs), checked 2026-12-08):
  - Required globals: `wl_compositor`, `wl_shm` and `xdg_wm_base`.
  - Optional: `wl_subcompositor` (without it winit ignores client-side decorations), fractional scaling, viewporter, XDG activation, text input, relative pointer, pointer constraints, KWin blur.
- **Libraries** ([Cargo.toml](https://github.com/rust-windowing/winit/blob/v0.30.13/Cargo.toml), checked 2026-12-08):
  - libwayland is loaded at run time (default feature `wayland-dlopen`), and so is libxkbcommon (`xkbcommon-dl`).
  - X11 goes through `x11-dl` and `x11rb` with `dl-libxcb` and the `randr`, `xinput`, `xkb` and `resource_manager` features.
  - Default features: `x11`, `wayland`, `wayland-dlopen`, `wayland-csd-adwaita`.
  - Whether a missing RandR, XInput or XKB extension stops winit was not verified.

### 5. Flatpak runtimes

**Flathub's description** ([Flathub: Runtimes](https://docs.flathub.org/docs/for-app-authors/runtimes), checked 2026-12-08):

- Freedesktop is the base runtime of GNOME and KDE. Each branch is supported for "about 2 years". A new major version comes every August with "strict ABI/API stability in a major version".
- GNOME runtimes are "supported for an year" and EOL-ed when a new stable version is released.
- KDE adds the Qt stack.

**Freedesktop SDK releases** ([GitLab releases API](https://gitlab.com/api/v4/projects/freedesktop-sdk%2Ffreedesktop-sdk/releases?per_page=15), checked 2026-12-08):

- 26.08.0 on 2026-09-01, latest 26.08.6 on 2026-12-02. 26.08.5 carries `glibc-2.44` and Mesa 26.2.8.
- 25.08: latest 25.08.20 on 2026-11-17, with `glibc-2.42` and Mesa 26.2.7.
- 24.08.37 (2026-10-03): "This is the final release of freedesktop-sdk-24.08, it is now considered EOL."
- 25.08 and 26.08 are therefore the current stable branches. By Flathub's two-year rule and the 24.08 precedent, 25.08 should reach EOL around autumn 2027 and 26.08 around autumn 2028. These dates are derived; the project states none.

**Runtime contents (release/26.08):**

- [`elements/platform.bst`](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/blob/release/26.08/elements/platform.bst) lists `vulkan-icd-loader`, `libxkbcommon`, `wayland`, `xorg-lib-x11`, `xorg-lib-xcb`, `xorg-lib-xcursor`, `xorg-lib-xi`, `xorg-lib-xrandr`, `libglvnd` and `libdbus`.
- [`elements/flatpak-images/platform.bst`](https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/blob/release/26.08/elements/flatpak-images/platform.bst) declares the `org.freedesktop.Platform.GL` and `VulkanLayer` extensions, which bring the Mesa drivers.
- Checked 2026-12-08.

**GNOME** ([GNOME release calendar](https://release.gnome.org/calendar/), checked 2026-12-08):

- GNOME 51 is stable (2026-09-16) and GNOME 50 is old stable (2026-03-18). GNOME 52 is due 2027-03-17.
- "Once a new major stable release is available, the previous old stable branch is marked as EOL", and runtimes have a grace period until the .1 release.
- So GNOME 49 is EOL and GNOME 50 follows after GNOME 52.1 (derived).

**KDE** ([KDE Flatpak Runtime Update Policy](https://community.kde.org/Policies/Flatpak_Runtime_Update_Policy), last edited 2024-11-02, checked 2026-12-08):

- The latest two Qt minor releases are supported, and each runtime targets one Freedesktop SDK.
- The current KDE branches were not verified at a primary source.

**Which runtime suits an egui/wgpu app** (inference): `org.freedesktop.Platform`. Everything eframe, winit and wgpu load at run time (libwayland, libxkbcommon, libX11/libxcb, the Vulkan loader, the Mesa drivers through the GL extension) is in it or its extensions. GNOME adds GTK, and KDE adds Qt, which the app does not use. Prefer 26.08, which has the longest remaining support.

### 6. Debian and Ubuntu

**Debian** ([Debian releases](https://www.debian.org/releases/), checked 2026-12-08):

| Release | Status | End of regular support / LTS / ELTS | glibc |
|---|---|---|---|
| 13 trixie (13.8, 2026-11-21) | stable | 2028-08-09 / 2030-06-30 / 2035-06-30 | 2.41 (`2.41-12+deb13u5`) |
| 12 bookworm | oldstable, under LTS | 2026-07-11 / 2028-06-30 / 2033-06-30 | 2.36 (`2.36-9+deb12u14`) |
| 11 bullseye | archived, paid ELTS only | 2024-08-14 / 2026-08-31 / 2031-06-30 | 2.31 (`2.31-13+deb11u11`) |

- glibc versions are from the [Debian package tracker](https://tracker.debian.org/pkg/glibc), checked 2026-12-08. Testing and unstable (forky) carry 2.43-8.
- LTS architectures ([Debian LTS wiki](https://wiki.debian.org/LTS), checked 2026-12-08):
  - bookworm: i386, amd64, armhf, arm64, ppc64el;
  - trixie: "to be determined".
- The wiki gives bookworm's LTS period as starting 2026-06-11, while the releases page gives its regular EOL as 2026-07-11. Debian's two pages differ by a month.
- Extended LTS is a paid Freexian subscription, "at least amd64, others can be added on request". Freexian names ELTS end dates of 2031-06-30 for bullseye and 2033-06-30 for bookworm ([Freexian ELTS](https://www.freexian.com/lts/extended/), checked 2026-12-08).

**Ubuntu** ([Ubuntu release cycle](https://ubuntu.com/about/release-cycle), [release notes index](https://documentation.ubuntu.com/release-notes/), checked 2026-12-08):

| Release | Standard security maintenance | ESM / Legacy add-on | glibc ([Launchpad](https://launchpad.net/ubuntu/+source/glibc)) |
|---|---|---|---|
| 26.10 Stonking Stingray (interim) | Jul 2027 | — | 2.44 (`2.44-1ubuntu2.1`) |
| 26.04 LTS Resolute Raccoon | May 2031 | May 2036 / May 2041 | 2.43 (`2.43-2ubuntu2.7`) |
| 24.04 LTS Noble Numbat | May 2029 | May 2034 / May 2039 | 2.39 (`2.39-0ubuntu8.12`) |
| 22.04 LTS Jammy Jellyfish | May 2027 | May 2032 / May 2037 | 2.35 (`2.35-0ubuntu3.18`) |
| 20.04 LTS Focal Fossa | ended May 2025 | May 2030 / May 2035 | 2.31 |
| 18.04 LTS Bionic Beaver | ended May 2023 | May 2028 / May 2033 | 2.27 |
| 16.04 LTS Xenial Xerus | ended Apr 2021 | May 2026 (with Legacy) / May 2031 | 2.23 |

- ESM comes with Ubuntu Pro, "free for personal use on up to five machines".
- 25.10 Questing Quokka is archived.

### 7. AppImage glibc floor

**AppImage's guidance** ([AppImage best practices](https://docs.appimage.org/reference/best-practices.html), revision `b29179c`, copyright 2018–2022, checked 2026-12-08):

- "The ingredients used in your AppImage should not be built on a more recent base system than the oldest base system your AppImage is intended to run on."
- glibc is named as a library that breaks compatibility with older systems.
- Its example base is CentOS 7, "the oldest still-supported Linux distribution at the time of writing".
- Its libstdc++ rule names "the oldest still-supported LTS version of Ubuntu".
- It gives no glibc number. The rule applied today means:
  - with vendor standard support, Ubuntu 22.04 (glibc 2.35) and Debian 12 (2.36);
  - counting paid or ESM-only releases, down to Debian 11 / Ubuntu 20.04 (2.31) and Ubuntu 18.04 (2.27).

**The type 2 runtime:**

- It is "a statically linked runtime … built in a Alpine Linux chroot with musl libc", and "libfuse2 is no longer required on the target system" ([type2-runtime README](https://github.com/AppImage/type2-runtime), checked 2026-12-08). It therefore adds no glibc requirement; the app binary inside sets the floor.
- The README states no kernel floor and does not say which `fusermount` binary the runtime calls.
- The [releases page](https://github.com/AppImage/type2-runtime/releases) lists `continuous` (runtime-x86_64, runtime-aarch64, runtime-armhf, runtime-i686) and the dated `20251108`; the asset list of `20251108` failed to load (checked 2026-12-08).
- The [FUSE troubleshooting page](https://docs.appimage.org/user-guide/troubleshooting/fuse.html) still describes the libfuse2 setup (`libfuse2t64` on Ubuntu 24.04). It documents `--appimage-extract-and-run` as an expensive last resort.

**Consequence for O-40** (inference):

- A glibc 2.35 build base (Ubuntu 22.04, hosted runners `ubuntu-22.04` and `ubuntu-22.04-arm` exist) covers every Debian and Ubuntu release in standard support.
- A floor below 2.35 needs a build base that is itself out of standard support.
- Rust's 2.17 floor never binds.
- The same base fits the desktop DEB package.

### 8. Container base images

**Debian official image** ([Docker Hub: debian](https://hub.docker.com/_/debian), checked 2026-12-08):

- Tags `trixie-slim` (`13.8-slim`, `trixie-20261123-slim`) and `bookworm-slim` (`12.15-slim`, `bookworm-20261123-slim`).
- Architectures: amd64, arm32v5, arm32v7, arm64v8, i386, ppc64le, riscv64, s390x.
- The page states no support window. bookworm is still rebuilt (20261123) while it is in LTS, and EOL releases move to `debian/eol`.
- glibc is that of the release: 2.41 for trixie, 2.36 for bookworm.

**Distroless** ([distroless README](https://github.com/GoogleContainerTools/distroless), [SUPPORT_POLICY.md](https://github.com/GoogleContainerTools/distroless/blob/main/SUPPORT_POLICY.md), checked 2026-12-08):

- "Distroless images are based on Debian 13 (trixie)", and only `-debian13` images are listed: `static`, `base`, `base-nossl`, `cc` and others.
- `static`, `base`, `base-nossl` and `cc` cover amd64, arm64, arm, s390x, ppc64le and riscv64.
- "Any other tags are considered deprecated and are no longer updated." So no Debian 12 distroless image is maintained.
- Each image has the tags `latest`, `nonroot`, `debug` and `debug-nonroot`, which fits ADR-0014 rule 6 (non-root).
- Support: "Distroless currently tracks Debian on their standard support timeline". The estimated EOL for `static`, `base`, `base-nossl` and `cc` is "debian 14 release day + 1yr".
- [`cc`](https://github.com/GoogleContainerTools/distroless/blob/main/cc/README.md) is "a minimal Linux, glibc runtime for "mostly-statically compiled" languages like Rust and D", adding libgcc1 to `base`.
- [`base`](https://github.com/GoogleContainerTools/distroless/blob/main/base/README.md) holds glibc, libssl, ca-certificates, tzdata, `/etc/passwd` and `/tmp`; `static` has no glibc.
- A glibc build of the server fits `cc-debian13`. A static musl build (Tier 2) would fit `static-debian13`.

### 9. Floors side by side

| Platform | Rust floor (orientation in O-40, 2026-12-07) | Rust floor at source 2026-12-08 | Lifecycle floor 2026-12-08 | Other technical floor | Test-machine reach |
|---|---|---|---|---|---|
| Windows x86-64 | Windows 10, Server 2016 | Same | Windows 11 24H2 (Ent/Edu) / 25H2 (Home/Pro); Windows 10 22H2 only with paid ESU; LTSC 2019 / IoT LTSC 2021 | DX12 FL 11_0 + binding tier 2, else Vulkan 1.0+ext or GL 3.3 | Windows 11 desktop; hosted Server 2022/2025; no hosted Windows 10 |
| Windows arm64 | Windows 10 | Same | Same Windows 11 versions; 26H1 on new devices | No static DXC | Hosted Windows 11 arm64 25H2 (inventory) |
| Linux x86-64 | kernel 3.2, glibc 2.17 | Same | Ubuntu 22.04 (2.35), Debian 12 (2.36) oldest in standard support | glibc of build base; Wayland `xdg_wm_base` or X11; Vulkan 1.0+ext or GLES 3.0 | VM on the desktop; hosted Ubuntu 22.04/24.04/26.04 |
| Linux arm64 | kernel 4.1, glibc 2.17 | Same | Same | Same | Hosted Ubuntu 22.04/24.04/26.04 arm64 |
| Flatpak | — | — | Freedesktop 25.08 / 26.08 | Runtime carries libc and graphics libraries | Any of the above with Flatpak |
| macOS arm64 | 11.0 | Same | 15 (oldest patched), 26, 27 | Metal features grow with OS version | Hosted macOS 15 and 26 |
| Server DEB | glibc 2.17 | Same | Debian 12, 13 | glibc of build base | Hosted Ubuntu runners; Debian not hosted |
| Server OCI | — | — | `trixie-slim`, `cc-debian13` | glibc 2.41 in the image | Docker/Podman on hosted Linux runners |

## Differences from the plan

| Document and section | What it states | What the source states | Suggested correction |
|---|---|---|---|
| 04 §10, row "GPU" | `wgpu` 31.0.1, "Version follows egui" | `egui-wgpu` 0.38.0 and `eframe` 0.38.0 require `wgpu ^30.0`. The newest 30.x is 30.0.2 (2026-11-12). 31.0.0/31.0.1 appeared on 2026-12-04/05, after eframe 0.38.0 (2026-12-01) | "30.0.2 (the 30.x line egui-wgpu 0.38.0 requires; 31.0.1 is newer but not used by egui 0.38)", with a dated correction note |
| 04 §10 | No row for `winit` | `eframe` 0.38.0 requires `winit ^0.30.13`. Newest stable 0.30.13; 0.31 only in beta. winit sets the Wayland/X11 floor | Add "winit 0.30.13 (through eframe; 0.31 is pre-release)" |
| O-40, notes | Rust 1.100.1 floors "for orientation only"; no lifecycle values | Rust floors confirmed unchanged on 2026-12-08. Lifecycle values (sections 1, 2, 6) are stricter on every platform | Add a dated note with the lifecycle floors of section 9, or link these findings |
| 03 §4.17, test machines; O-40 notes | Hosted CI runners test Windows and Linux on arm64 and macOS; "which minimum versions they can run is part of this point" | Hosted runners offer macOS 15 and 26 (no 27), Windows 11 arm64 25H2 (no 26H1), Windows Server 2022/2025 for x64, Ubuntu 22.04/24.04/26.04 on both architectures, and no Windows 10 | Record these in O-40; a Windows 10 minimum needs a VM on the desktop |
| ADR-0014 rule 4 / 04 §8 (server) | "a native Linux program for x86-64 and arm64"; Tier 1 required only for the desktop (rule 1) | `-gnu` targets are Tier 1; `-musl` targets are Tier 2 (musl 1.2.5) | O-40 should name the server's target libc. `-gnu` keeps Tier 1 and fits `cc-debian13` |
| ADR-0014, context (Debian) | trixie 13.8 on 2026-11-21; bookworm under LTS until 2028-06-30 | Same | None |
| ADR-0015, context | "The latest release is macOS 27.2.1." | Apple: "The latest version of macOS is 27.2.1." | None |

## Not reached or uncertain

- **Freedesktop SDK lifecycle:** the project publishes no EOL dates that could be reached.
  - [freedesktop-sdk.io](https://freedesktop-sdk.io/) and its documentation page carry none, and the mailing-list archive returned HTTP 403.
  - The 25.08 and 26.08 EOL estimates are derived from Flathub's "about 2 years" and the 24.08 final release.
- **GNOME and KDE runtimes:** the Freedesktop base of GNOME 50 and 51 was not verified. Neither were the current KDE runtime branches; only a forum search result named them, and it is not cited.
- **macOS:** Apple states no support policy, so "macOS 14 is out of support" is an inference from the missing entries. Which macOS each 2026 Mac shipped with was not verified; the MacBook Neo spec pages name no version.
- **Windows 10 on Arm:** the ESU pages do not say whether ESU covers it.
- **Windows Server 23H2:** its own end date (Annual Channel) was not found.
- **winit:** documents no Windows, macOS, X11 or Wayland version floor. Whether the RandR, XInput and XKB extensions are mandatory, and the protocol versions smithay-client-toolkit binds, were not checked.
- **wgpu sources:**
  - The Vulkan instance code was read on trunk, not at v30.0.2. The adapter code was read at v30.0.2.
  - wgpu's own docs disagree about GL on Windows: the README says GL 3.3+ (WGL), while the `Backends::GL` doc says Windows via ANGLE.
- **AppImage:**
  - The docs predate the static runtime (libfuse2, CentOS 7 example, copyright 2018–2022).
  - The type2-runtime README does not say which `fusermount` it needs.
  - The 20251108 release's asset list did not load.
- **GitHub runners:**
  - The Windows 11 arm64 inventory may be stale (build 26200.7462, Rust 1.92).
  - The runner-images policy says "2 GA images and 1 beta image at a time" while three Ubuntu versions are listed, and no retirement date for `ubuntu-22.04` was read.
- **Docker Hub:** the Debian image page states no support window.
- **Distribution kernels:** not checked. That Rust's kernel floors (3.2 / 4.1) never bind is an inference.

## Sources

All checked 2026-12-08.

| Title | Publisher | Version / date named | URL |
|---|---|---|---|
| Platform Support (rustc book) | Rust project | main; stable book identical | https://doc.rust-lang.org/stable/rustc/platform-support.html ; https://github.com/rust-lang/rust/blob/main/src/doc/rustc/src/platform-support.md |
| windows-msvc target page | Rust project | main | https://github.com/rust-lang/rust/blob/main/src/doc/rustc/src/platform-support/windows-msvc.md |
| apple-darwin target page | Rust project | main | https://github.com/rust-lang/rust/blob/main/src/doc/rustc/src/platform-support/apple-darwin.md |
| aarch64-unknown-linux-gnu target page | Rust project | main | https://github.com/rust-lang/rust/blob/main/src/doc/rustc/src/platform-support/aarch64-unknown-linux-gnu.md |
| Stable channel manifest | Rust project | 1.100.1 (20ddd0171 2026-11-25), date 2026-11-27 | https://static.rust-lang.org/dist/channel-rust-stable.toml |
| Rust blog: releases | Rust project | 1.100.1, 2026-11-27 | https://blog.rust-lang.org/releases/ |
| Demoting i686 Windows targets to std-only | Rust project | 2026-10-02 | https://blog.rust-lang.org/2026/10/02/demoting-i686-windows-targets-to-std-only/ |
| Rust blog / Inside Rust index | Rust project | 2026-12-08 | https://blog.rust-lang.org/ ; https://blog.rust-lang.org/inside-rust/ |
| Windows 11 release information | Microsoft | 2026-11-19 | https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information |
| Windows 10 release information | Microsoft | 2026-11-19 | https://learn.microsoft.com/en-us/windows/release-health/release-information |
| ESU program for Windows 10 | Microsoft | ms.date 2026-11-10 | https://learn.microsoft.com/en-us/windows/whats-new/extended-security-updates |
| Windows 10 Consumer ESU | Microsoft | 2026-12-08 | https://www.microsoft.com/en-us/windows/extended-security-updates |
| Windows 10 Home and Pro lifecycle | Microsoft | 2024-09-17 | https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro |
| Windows 10 Enterprise and Education lifecycle | Microsoft | 2024-11-01 | https://learn.microsoft.com/en-us/lifecycle/products/windows-10-enterprise-and-education |
| Windows 10 Enterprise LTSC 2021 lifecycle | Microsoft | 2026-11-11 | https://learn.microsoft.com/en-us/lifecycle/products/windows-10-enterprise-ltsc-2021 |
| Windows 10 Enterprise LTSC 2019 lifecycle | Microsoft | 2022-10-25 | https://learn.microsoft.com/en-us/lifecycle/products/windows-10-enterprise-ltsc-2019 |
| Windows 10 2016 LTSB lifecycle | Microsoft | 2026-11-11 | https://learn.microsoft.com/en-us/lifecycle/products/windows-10-2016-ltsb |
| Windows Server release information | Microsoft | 2026-11-19 | https://learn.microsoft.com/en-us/windows/release-health/windows-server-release-info |
| Windows Server Annual Channel lifecycle | Microsoft | 2023-10-31 | https://learn.microsoft.com/en-us/lifecycle/products/windows-server-annual-channel |
| What to know about Windows 11, version 26H1 | Microsoft (Windows IT Pro Blog) | 2026 | https://techcommunity.microsoft.com/blog/windows-itpro-blog/what-to-know-about-windows-11-version-26h1/4491941 |
| Hardware Feature Levels (Direct3D 12) | Microsoft | 2025-04-15 | https://learn.microsoft.com/en-us/windows/win32/direct3d12/hardware-feature-levels |
| Direct3D 12 programming environment setup | Microsoft | 2025-03-11 | https://learn.microsoft.com/en-us/windows/win32/direct3d12/directx-12-programming-environment-set-up |
| Apple security releases | Apple | latest macOS 27.2.1 | https://support.apple.com/en-us/100100 |
| macOS 27 Golden Gate is compatible with these computers | Apple | 2026 | https://support.apple.com/en-us/127255 |
| How to upgrade to macOS 27 Golden Gate | Apple | 2026 | https://support.apple.com/en-us/127455 |
| actions/runner-images README | GitHub | 2026-12-08 | https://github.com/actions/runner-images |
| partner-runner-images, Windows 11 arm64 inventory | GitHub / Arm | 25H2, build 26200.7462 | https://github.com/actions/partner-runner-images/blob/main/images/arm-windows-11-image.md |
| crates.io API: wgpu, eframe, winit | crates.io | 31.0.1 / 30.0.2; 0.38.0; 0.30.13 | https://crates.io/api/v1/crates/wgpu ; https://crates.io/api/v1/crates/eframe ; https://crates.io/api/v1/crates/winit |
| crates.io API: dependencies of eframe 0.38.0 and egui-wgpu 0.38.0 | crates.io | 0.38.0 | https://crates.io/api/v1/crates/eframe/0.38.0/dependencies ; https://crates.io/api/v1/crates/egui-wgpu/0.38.0/dependencies |
| wgpu README | gfx-rs | v30.0.2 | https://github.com/gfx-rs/wgpu/blob/v30.0.2/README.md |
| wgpu-hal dx12/adapter.rs, vulkan/adapter.rs, metal/adapter.rs | gfx-rs | v30.0.2 | https://github.com/gfx-rs/wgpu/blob/v30.0.2/wgpu-hal/src/dx12/adapter.rs ; https://github.com/gfx-rs/wgpu/blob/v30.0.2/wgpu-hal/src/vulkan/adapter.rs ; https://github.com/gfx-rs/wgpu/blob/v30.0.2/wgpu-hal/src/metal/adapter.rs |
| wgpu-hal vulkan/instance.rs | gfx-rs | trunk, 2026-12-08 | https://github.com/gfx-rs/wgpu/blob/trunk/wgpu-hal/src/vulkan/instance.rs |
| wgpu docs: Dx12Compiler, Backends, features | docs.rs | 30.0.2 | https://docs.rs/wgpu/30.0.2/wgpu/enum.Dx12Compiler.html ; https://docs.rs/wgpu/30.0.2/wgpu/struct.Backends.html ; https://docs.rs/crate/wgpu/30.0.2/features |
| eframe and egui-wgpu features | docs.rs | 0.38.0 | https://docs.rs/crate/eframe/0.38.0/features ; https://docs.rs/crate/egui-wgpu/0.38.0/features |
| egui-wgpu setup.rs; eframe README | emilk/egui | 0.38.0 | https://github.com/emilk/egui/blob/0.38.0/crates/egui-wgpu/src/setup.rs ; https://github.com/emilk/egui/blob/0.38.0/crates/eframe/README.md |
| winit README, FEATURES.md, Cargo.toml, wayland/state.rs | rust-windowing | v0.30.13 | https://github.com/rust-windowing/winit/tree/v0.30.13 |
| winit platform module docs | docs.rs | 0.30.13 | https://docs.rs/winit/0.30.13/winit/platform/index.html |
| Flathub: Runtimes | Flathub | 2026-12-08 | https://docs.flathub.org/docs/for-app-authors/runtimes |
| freedesktop-sdk releases | Freedesktop SDK (GitLab) | 26.08.6, 25.08.20, 24.08.37 | https://gitlab.com/api/v4/projects/freedesktop-sdk%2Ffreedesktop-sdk/releases?per_page=15 |
| freedesktop-sdk platform elements | Freedesktop SDK (GitLab) | release/26.08 | https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/blob/release/26.08/elements/platform.bst ; https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/blob/release/26.08/elements/flatpak-images/platform.bst |
| GNOME release calendar | GNOME | 51 stable, 50 old stable | https://release.gnome.org/calendar/ |
| Flatpak Runtime Update Policy | KDE Community wiki | edited 2024-11-02 | https://community.kde.org/Policies/Flatpak_Runtime_Update_Policy |
| Debian releases | Debian | 13.8 (2026-11-21) | https://www.debian.org/releases/ |
| Debian LTS | Debian wiki | 2026-12-08 | https://wiki.debian.org/LTS |
| Extended LTS | Freexian | 2026-12-08 | https://www.freexian.com/lts/extended/ |
| glibc in Debian | Debian package tracker | 2.31 / 2.36 / 2.41 / 2.43 | https://tracker.debian.org/pkg/glibc |
| Ubuntu release cycle | Canonical | 2026-12-08 | https://ubuntu.com/about/release-cycle |
| Ubuntu release notes index | Canonical | 26.10, 26.04 LTS | https://documentation.ubuntu.com/release-notes/ |
| glibc in Ubuntu | Launchpad | 2.23 to 2.44 | https://launchpad.net/ubuntu/+source/glibc |
| AppImage best practices | AppImage project | revision b29179c | https://docs.appimage.org/reference/best-practices.html |
| AppImage FUSE troubleshooting | AppImage project | revision as served 2026-12-08 | https://docs.appimage.org/user-guide/troubleshooting/fuse.html |
| type2-runtime README and releases | AppImage project | continuous, 20251108 | https://github.com/AppImage/type2-runtime ; https://github.com/AppImage/type2-runtime/releases |
| Docker Hub: debian | Docker official images | trixie-20261123, bookworm-20261123 | https://hub.docker.com/_/debian |
| distroless README, SUPPORT_POLICY.md, base/README.md, cc/README.md | GoogleContainerTools | main, Debian 13 images | https://github.com/GoogleContainerTools/distroless |
