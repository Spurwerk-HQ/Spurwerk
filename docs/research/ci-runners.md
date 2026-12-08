# CI runners per platform and architecture (O-68)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/11; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Which GitHub-hosted runners exist for Windows on x86-64 and arm64, Linux on x86-64 and arm64 and macOS on Apple Silicon, with their images, limits and cost for a public repository of a Free organisation; where can the independent second build of R-SEC-12 run; and which security rules apply to a self-hosted runner (for reference-hardware benchmarks) on a public repository?

## Answer

- **All five desktop targets have a GitHub-hosted standard runner, generally available and free without a minute limit in a public repository.** Labels: `windows-2025`, `windows-11-arm`, `ubuntu-26.04`, `ubuntu-26.04-arm`, `macos-26`. A Free organisation runs at most 20 jobs at once, at most 5 of them on macOS. A job may run 6 hours.
- **Containers run only on the Linux runners**, on x86-64 and arm64 alike. Debian 13 and Rocky Linux 10 publish arm64 images, so their containers fit the arm64 runner. Windows arm64 and macOS runners have no Docker.
- **No standard runner has a GPU.** Linux has Xvfb (X11) preinstalled and no Wayland compositor. Windows runs an interactive desktop session, but on `windows-11-arm` a process cannot take the foreground. On macOS, user reports show a GUI session with a paravirtual Metal device.
- **Independent second build (R-SEC-12):** on GitHub, four of the five targets have a second image on another OS version. Windows arm64 has only one. Every hosted image comes from the same `actions/runner-images` source and the same provider. Larger runners need GitHub Team. Azure Pipelines uses the same images and has retired public projects. GitLab treats SHA-256 projects as an experiment. The infrastructure outside GitHub that the project has today is the reference desktop and its Linux VM, for Windows x86-64 and Linux x86-64 only (inference).
- **Self-hosted runner on a public repository:** GitHub says such runners "should almost never be used for public repositories". If one is used anyway, the controls are: a repository-level runner or a runner group that admits only this repository; no pull-request triggers; approval for all outside contributors; ephemeral or just-in-time registration on a machine wiped after each job; no secrets on the machine; optionally an environment with required reviewers. GitHub notes that environments and reviews do not isolate the runner. A recorded run per milestone avoids the risk (inference).

| Target | Label (2026-12-08) | Image and OS | Public-repo hardware | Status | Cost (public) | Containers | Display / GPU |
|---|---|---|---|---|---|---|---|
| Windows x86-64 | `windows-2025` (= `windows-latest`); `windows-2022` | Windows Server 2025, 10.0.26100 build 33828, image 20261129.326.1 | 4 vCPU, 16 GB, 14 GB SSD | GA | Free | Docker 29.7.2 (Windows); no job or service containers | Interactive session; no GPU |
| Windows arm64 | `windows-11-arm` | Windows 11 Enterprise, 10.0.26200 build 9974, image 20261127.230.1 | 4 vCPU, 16 GB, 14 GB SSD | GA | Free | No Docker (removed 2026-08-31) | Interactive session, no foreground activation; no GPU |
| Linux x86-64 | `ubuntu-26.04` (= `ubuntu-latest`); `ubuntu-24.04` | Ubuntu 26.04.1 LTS, kernel 7.0.0-1020-azure or 7.0.0-1018-aws, image 20261129.15.1 | 4 vCPU, 16 GB, 14 GB SSD | GA since 2026-09-17 | Free | Docker 29.4.2, Podman 5.7.0; job and service containers | Xvfb; no GPU |
| Linux arm64 | `ubuntu-26.04-arm`; `ubuntu-24.04-arm` | Ubuntu 26.04.1 LTS, kernel 7.0.0-1020-azure, image 20261129.201.1 | 4 vCPU, 16 GB, 14 GB SSD | GA since 2026-09-17 | Free | Docker 29.4.2, Podman 5.7.0; job and service containers | Xvfb; no GPU |
| macOS arm64 | `macos-26` (= `macos-latest`); `macos-15`; `xcode-27` | macOS 26.7.2 (25G332), image 20261130.0538.1; `xcode-27` is macOS 27.0.1 | 3 vCPU (M1), 7 GB, 14 GB SSD | GA since 2026-02-26 | Free | No Docker; no nested virtualisation | GUI session; paravirtual Metal (user reports) |

## Findings

### 1. Standard runners for public repositories

Source: GitHub Docs, [GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), read 2026-12-08 (the page shows no date).

- Standard runners in public repositories are free and unlimited. Each job gets a new VM, except `ubuntu-slim` (1 vCPU, a container, 15-minute job limit).
- Public-repository specifications:
  - Linux x64 (`ubuntu-latest`, `ubuntu-26.04`, `ubuntu-24.04`, `ubuntu-22.04`): 4 vCPU, 16 GB RAM, 14 GB SSD.
  - Windows x64 (`windows-latest`, `windows-2025`, `windows-2025-vs2026`, `windows-2022`): 4 vCPU, 16 GB, 14 GB.
  - Linux arm64 (`ubuntu-26.04-arm`, `ubuntu-24.04-arm`, `ubuntu-22.04-arm`): 4 vCPU, 16 GB, 14 GB.
  - Windows arm64 (`windows-11-arm`, `windows-11-vs2026-arm`): 4 vCPU, 16 GB, 14 GB.
  - macOS arm64 (`macos-latest`, `macos-15`, `macos-26`, `xcode-27`): 3 vCPU (M1), 7 GB, 14 GB.
  - Private repositories get half the vCPU and RAM on Linux and Windows.
- The page gives no preview label for any of these labels.
- Linux and macOS have passwordless `sudo`. Windows runs as administrator with UAC off.
- arm64 macOS: no nested virtualisation (Apple's Virtualization Framework); no static UDID.
- During high demand, macOS jobs may start later.
- Eligible Linux runners use a multi-cloud pool, so their IP addresses are not only Azure ranges.
- GPU runners exist only as larger runners. Larger runners are for GitHub Team and Enterprise Cloud ([larger runners reference](https://docs.github.com/en/actions/reference/runners/larger-runners), read 2026-12-08). The GPU size there is 4 vCPU with one Tesla T4, on Ubuntu or Windows.

Source: [`actions/runner-images` README](https://github.com/actions/runner-images), last changed 2026-11-27 (commit `c61a863212b9`), read 2026-12-08.

- Image table: `ubuntu-latest` and `ubuntu-26.04` map to Ubuntu 26.04 (x64), and `ubuntu-26.04-arm` to Ubuntu 26.04 Arm64. `windows-latest`, `windows-2025` and `windows-2025-vs2026` map to Windows Server 2025. `windows-11-arm` and `windows-11-vs2026-arm` map to "Windows 11 Arm64 with Visual Studio 2026". `macos-latest` and `macos-26` map to macOS 26 Arm64.
- The README began mapping `ubuntu-latest` to Ubuntu 26.04 on 2026-11-24 (commit `e015a08e7601`).
- Image status badges (hosted-runners-images-bot gist), read 2026-12-08: every image listed below was "Deployed". Image versions: ubuntu26 20261129.15, ubuntu26-arm64 20261129.201, win25-vs2026 20261129.326, win11-vs2026-arm64 20261127.230, macos-26-arm64 20261130.0538, macos-15-arm64 20261130.0572, xcode-27-arm64 20261123.0387.

Image readmes (in `actions/runner-images/images/`), read 2026-12-08:

- [Windows Server 2025 VS2026](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-VS2026-Readme.md) (changed 2026-12-07): OS 10.0.26100 build 33828. Image 20261129.326.1. WSL 2, Docker 29.7.2, Git 2.56.1, Rust 1.100.1, Inno Setup 6.7.1, WiX 3.14.1.
- [Windows 11 Arm64 VS2026](https://github.com/actions/runner-images/blob/main/images/windows/Windows11-VS2026-Arm64-Readme.md) (changed 2026-12-07): Windows 11 Enterprise, OS 10.0.26200 build 9974. Image 20261127.230.1. Git 2.56.1, Rust 1.100.1, NSIS 3.10, Inno Setup 6.7.1. Docker itself is not listed.
- [Ubuntu 26.04](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2604-Readme.md) (changed 2026-12-07): 26.04.1 LTS. Kernel 7.0.0-1020-azure, or 7.0.0-1018-aws on AWS. Image 20261129.15.1. Docker 29.4.2, Podman 5.7.0, Buildah 1.42.1, Git 2.56.1, Rust 1.100.1, dpkg 1.23.7, rpm 6.0.1, xvfb 21.1.22.
- [Ubuntu 26.04 Arm64](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2604-Arm64-Readme.md) (changed 2026-12-04): same OS, kernel 7.0.0-1020-azure. Image 20261129.201.1. Same container tools, Git, Rust, rpm and xvfb.
- Neither Ubuntu readme lists Weston, Mutter, Mesa, Vulkan drivers or a FUSE package. Both list `dbus`.
- [macOS 26 Arm64](https://github.com/actions/runner-images/blob/main/images/macos/macos-26-arm64-Readme.md) (changed 2026-12-04): macOS 26.7.2 (25G332), Darwin 25.6.0. Image 20261130.0538.1. Git 2.56.1, Rust 1.100.1. No Docker is listed.
- [Xcode 27 Arm64](https://github.com/actions/runner-images/blob/main/images/macos/xcode-27-arm64-Readme.md): macOS 27.0.1 (26A434), image 20261123.0387.2.

Status history (runner-images announcements and GitHub Changelog):

- macOS 26 GA on 2026-02-26 ([#13739](https://github.com/actions/runner-images/issues/13739)). `macos-latest` moved to macOS 26 between 2026-06-15 and 2026-07-15 ([#14167](https://github.com/actions/runner-images/issues/14167)).
- Ubuntu 26.04 and Ubuntu 26.04 Arm64 GA on 2026-09-17 ([#14747](https://github.com/actions/runner-images/issues/14747)). `ubuntu-latest` moved from 2026-10-19 to 2026-11-19 ([#14748](https://github.com/actions/runner-images/issues/14748)).
- arm64 Linux and Windows runners: GA and free for public repositories since 2025-08-07 ([changelog](https://github.blog/changelog/2025-08-07-arm64-hosted-runners-for-public-repositories-are-now-generally-available/)).
- GitHub took over the arm64 images from Arm in May 2026 ([#14100](https://github.com/actions/runner-images/issues/14100)). [`actions/partner-runner-images`](https://github.com/actions/partner-runner-images) is archived.
- Windows 11 Arm64 with VS2026 GA on 2026-08-19 ([#14592](https://github.com/actions/runner-images/issues/14592)). It became the image behind `windows-11-arm` between 2026-09-21 and 2026-09-30 ([#14602](https://github.com/actions/runner-images/issues/14602)).
- Xcode 27 image GA on 2026-11-23 ([#15397](https://github.com/actions/runner-images/issues/15397)).
- Visual Studio 2027 images are available. The labels `windows-2025-vs2026` and `windows-11-vs2026-arm` began deprecation on 2026-12-01; `windows-latest`, `windows-2025` and `windows-11-arm` stay ([#15373](https://github.com/actions/runner-images/issues/15373), 2026-11-20).
- Since 2026-11-30, the Windows D: drive uses ReFS ([#15315](https://github.com/actions/runner-images/issues/15315)). The Windows 11 Arm64 workspace moved to D: ([#15314](https://github.com/actions/runner-images/issues/15314)).

### 2. Limits of the Free plan

Source: GitHub Docs, [Actions limits](https://docs.github.com/en/actions/reference/limits), read 2026-12-08.

- Concurrent jobs on standard hosted runners, GitHub Free: 20 in total, at most 5 on macOS. The macOS limit is shared with macOS larger runners. GitHub Support can raise concurrency.
- Job execution time on hosted runners: 6 hours. Workflow run time: 35 days, waiting and approvals included. Environment approval wait: 30 days.
- Matrix: 256 jobs per workflow run. Re-runs: 50 per run. Workflow file: 500 KB.
- Self-hosted runners: job execution up to 5 days. A queued job is cancelled after 24 hours.
- Cache: 200 uploads and 1,500 downloads per minute per repository.
- Storage table, GitHub Free for organisations: 500 MB artifact storage, USD 12 included compute per month, 10 GB cache per repository. Support cannot raise storage limits.

Source: GitHub Docs, [GitHub Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions), read 2026-12-08.

- Standard hosted runners in public repositories and self-hosted runners are free. They do not draw on the included compute.
- Larger runners are billed even for public repositories and need a payment method.
- Artifact storage is shared with GitHub Packages. Cache storage is a separate 10 GB per repository.

Source: GitHub Docs, [dependency caching reference](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching), read 2026-12-08.

- A cache entry not accessed for 7 days is removed. Above 10 GB per repository, the oldest-accessed entries are evicted. Raising the limit needs a payment method.

Source: GitHub Docs, [retention period for an organisation](https://docs.github.com/en/organizations/managing-organization-settings/configuring-the-retention-period-for-github-actions-artifacts-and-logs-in-your-organization), read 2026-12-08.

- Default retention: 90 days. Public repositories can set 1 to 90 days.
- From 2026-10-01 the retention also applies to checks, workflow runs and commit statuses.

Source: issue [#15233](https://github.com/actions/runner-images/issues/15233) (2026-11-03, open, user report): a Docker build ran out of disk on `ubuntu-latest` during the 26.04 rollout. The documented SSD is 14 GB.

### 3. Image update and deprecation policy

Source: [`actions/runner-images` README](https://github.com/actions/runner-images), sections "Image Definitions", "Software and Image Support", "Image Deprecation Policy", read 2026-12-08.

- Images get weekly updates. A deployment takes 2–3 days. The image version used appears in the "Set up job" log.
- At most 2 GA images and 1 beta image per OS. The oldest label starts deprecation once a new OS version reaches GA.
- Deprecation: an announcement with a date, then scheduled brownouts (jobs fail for some hours), then removal.
- `-latest` points to the newest GA image. A move is announced in advance and rolls out over 1–2 months. Pinning a version label avoids the move.
- Tools are typically removed 6 months after deprecation or end of life. A default-version change is announced 2 weeks ahead, up to 1 month for risky ones.
- Beta images are not covered by the SLA ([GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)).

Observed lifetimes:

- Ubuntu 22.04: deprecation from 2026-09-17, the day 26.04 reached GA; retirement 2027-04-17 ([#14254](https://github.com/actions/runner-images/issues/14254)).
- macOS 14: deprecation from 2026-07-06; retired on GitHub Actions on 2026-11-02 ([#13518](https://github.com/actions/runner-images/issues/13518)).
- macOS 15 (Intel and arm64): deprecation from 2027-08-02, brownouts in November 2027, retirement 2027-11-29 ([#15456](https://github.com/actions/runner-images/issues/15456), 2026-12-03).

Inferences:

- With two GA Ubuntu images at a time, `ubuntu-26.04` should stay until the second Ubuntu LTS after it reaches GA, then pass through about seven months of deprecation (inference).
- `windows-2025` should likewise stay until a second newer Windows Server image is GA (inference).
- `windows-11-arm` names no Windows 11 version. The feature update under it can change without a label change (inference). The OS build is 26200 today.
- `macos-26` deprecation follows the next macOS image's GA. macOS 15's notice came about 8 months ahead (inference).

### 4. Docker, job containers and service containers

- GitHub Docs, [Docker service containers](https://docs.github.com/en/actions/tutorials/use-containerized-services/use-docker-service-containers), read 2026-12-08: Docker container actions, job containers and service containers need a Linux runner. On GitHub-hosted runners that means an Ubuntu runner. No architecture is excluded.
- [Run jobs in a container](https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/run-jobs-in-a-container): the default shell inside a job container is `sh`, not `bash`.
- Linux x64 and arm64: both Ubuntu 26.04 readmes list Docker Server 29.4.2 and Podman 5.7.0 (§1).
- Windows x64: Docker 29.7.2 is installed (§1), but job and service containers are Linux-only.
- Windows arm64: Docker was removed on 2026-08-31 ([#14632](https://github.com/actions/runner-images/issues/14632)). The reasons given: no nested virtualisation, so Docker never worked there, and a Docker security issue.
- macOS: no Docker in the readme, and no nested virtualisation on arm64 (§1).
- Debian 13 on Docker Hub (`debian:13`, `debian:trixie`, updated 2026-11-24) has `linux/arm64/v8` and `linux/amd64` images ([Docker Hub API](https://hub.docker.com/v2/repositories/library/debian/tags/13), read 2026-12-08).
- Rocky Linux 10 has `linux/arm64/v8` and `linux/amd64` images in `rockylinux/rockylinux:10` (updated 2026-11-16) and in the official `rockylinux:10` (updated 2026-11-18) ([Docker Hub API](https://hub.docker.com/v2/repositories/rockylinux/rockylinux/tags/10)).
- Conclusion on arm64: GitHub's rule (Ubuntu runner, Docker installed) plus native arm64 images means Debian 13 and Rocky Linux 10 job containers on `ubuntu-26.04-arm` fit the documented model (inference). GitHub names no supported container distributions.
- Rocky Linux 10 on x86-64 needs the x86-64-v3 level ([Rocky Linux 10.0 release notes](https://docs.rockylinux.org/10/releases/release_notes/10_0/), dated 2026-03-30). GitHub does not document runner CPU models. Issue [#15409](https://github.com/actions/runner-images/issues/15409) (2026-11-25, open) shows the Ubuntu 26.04 x64 image installs `amd64v3` packages, so the x64 runners run x86-64-v3 code (inference).
- A maintainer in #15409 (2026-11-26) said Ubuntu 26.04 cloud images use `amd64v3` packages by default. Binaries linked against libraries from that host may need x86-64-v3. For baseline builds, the maintainer suggested `ubuntu-24.04`.

### 5. GPU and display for UI tests

- GPU: standard runners have none; GPU runners are larger runners only (§1).
- Windows: WARP is a software rasteriser shipped with Windows. It supports Direct3D 12 feature levels 12_0 and 12_1 since Windows 10 1709, and runs on Windows on ARM64 ([Microsoft Learn, WARP guide](https://learn.microsoft.com/en-us/windows/win32/direct3darticles/directx-warp), ms.date 2026-12-02). Using it for wgpu tests on Windows runners is an inference.
- Linux: `xvfb` 21.1.22 is preinstalled on both Ubuntu 26.04 images (§1). No Wayland compositor and no Mesa or Vulkan package is listed. Whether Weston is installable from the Ubuntu 26.04 archive was not verified (see "Not reached").
- Linux runners have hardware acceleration for Android emulation ([GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)). Issue [#15441](https://github.com/actions/runner-images/issues/15441) (2026-12-01, open) shows KVM guests on `ubuntu-24.04`, with failures under load on AWS-hosted machines only.
- Windows arm64: in [#14049](https://github.com/actions/runner-images/issues/14049), a maintainer wrote on 2026-08-07:
  - The `windows-11-arm` session is interactive (`WinSta0`, `UserInteractive=True`).
  - A process there cannot take the system foreground (`SetForegroundWindow` fails), so `Form.ActiveForm` reads null.
  - The cause lies below the image, so `runner-images` cannot change it.
  - The reporter's activation test passed on `windows-latest`.
- macOS (user reports, not GitHub documentation):
  - [#14840](https://github.com/actions/runner-images/issues/14840) (2026-10-05, open): WebGL on macOS 15 and 26 Arm64 runners reports an "Apple Paravirtual device" Metal renderer.
  - [#14751](https://github.com/actions/runner-images/issues/14751) (2026-09-18, open): macOS 26 Intel has a per-user GUI session and an Apple paravirtualised graphics device.
- Screen resolution: GitHub documents none for any runner. The latest maintainer statement found is from 2024: there is little control over resolution on the VMs ([#9345](https://github.com/actions/runner-images/issues/9345)). It is too old to rely on.

### 6. Where an independent second build can run

GitHub-hosted, same provider:

- A second image of the same architecture exists for:
  - Linux x64: `ubuntu-26.04` and `ubuntu-24.04`;
  - Linux arm64: `ubuntu-26.04-arm` and `ubuntu-24.04-arm`;
  - Windows x64: `windows-2025` and `windows-2022`;
  - macOS arm64: `macos-26`, `macos-15` and `xcode-27` (macOS 27).
- Windows arm64 has only `windows-11-arm`, plus its deprecating VS2026 alias (§1).
- The Linux x64 pool spans Azure and AWS since 2026-10-28 ([changelog](https://github.blog/changelog/2026-10-28-github-actions-adds-multi-cloud-compute-to-improve-reliability/)). This covers standard 2- and 4-core Linux runners, not Windows. Free and Team plans cannot choose the cloud.
- Issue #15441 says the "Set up job" log names the cloud (user report).
- All hosted images are built from one repository's source, and the README notes that a rebuild from a tag is not guaranteed to succeed. So a second hosted build is independent of the first image, but not of GitHub or of the image source (inference).
- Larger runners give other hardware, but only on GitHub Team or Enterprise Cloud, billed even for public repositories (§1, §2).

Other CI providers:

- Azure Pipelines' Microsoft-hosted agents are built from the same `actions/runner-images` source ([README](https://github.com/actions/runner-images), "About").
- Azure DevOps has retired public projects: no new ones, and existing ones convert to private in 2027. The private free tier is one job of up to 60 minutes and 1,800 minutes a month, after linking an Azure subscription ([Microsoft Learn, parallel jobs](https://learn.microsoft.com/en-us/azure/devops/pipelines/licensing/concurrent-jobs?view=azure-devops), updated 2026-12-03).
- GitLab: creating a SHA-256 project is an experiment behind the flag `support_sha256_repositories`, off by default, introduced in GitLab 16.7 ([GitLab docs, Create a project](https://docs.gitlab.com/user/project/), read 2026-12-08).
- GitHub states that Git cannot push or fetch between repositories of different hash algorithms ([About repositories](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories), read 2026-12-08). Any outside CI therefore needs SHA-256 support to mirror the repository (inference).

Self-hosted or the project's own machines:

- The reference desktop is x86-64 Windows with a Debian 13 VM (03 §4.17). It could rebuild the Windows x86-64 and Linux x86-64 artefacts outside GitHub, but not arm64 or macOS (inference).
- Run as an Actions runner, it falls under §7. Run as a manual or scripted rebuild that compares checksums with the published release, it does not (inference).

Reproducible Builds project, read 2026-12-08 (its pages show no dates):

- The homepage defines the practices as an "independently-verifiable path from source to binary code" ([reproducible-builds.org](https://reproducible-builds.org/), latest monthly report 2026-12-06).
- [Definitions](https://reproducible-builds.org/docs/definition/): "any party" can recreate bit-identical artefacts from the same source, build environment and instructions; verification compares hashes. It sets no rule on separate machines or organisations.
- [Sharing certifications](https://reproducible-builds.org/docs/sharing-certifications/): Debian considers letting several developers sign attestations that they reproduced a build (buildinfo). Binary transparency logs are named as related work.
- [Rust](https://reproducible-builds.org/docs/rust/):
  - commit `Cargo.lock` and build with `--locked`;
  - match the toolchain version and normalise build paths;
  - find differences by building twice and comparing `target/` with diffoscope.
- [Variations in the build environment](https://reproducible-builds.org/docs/env-variations/): lists variations a build must not depend on, among them build path, timestamps, locale, file-system order, hostname, user and kernel information.
- [Tools](https://reproducible-builds.org/tools/): reprotest (builds in varied environments and compares), diffoscope, disorderfs, and rebuilderd (an independent verification system for binary packages).
- GitHub Docs: no page on verifying reproducible builds was found (web search limited to docs.github.com, 2026-12-08). Artifact attestations are a different mechanism and are excluded by O-12.

### 7. Security rules for a self-hosted runner on a public repository

GitHub Docs, [Secure use reference](https://docs.github.com/en/actions/reference/security/secure-use), section "Hardening for self-hosted runners", read 2026-12-08:

- Hosted runners are ephemeral, clean VMs. Self-hosted runners have no such guarantee and can be persistently compromised by workflow code.
- Self-hosted runners are to be avoided almost entirely on public repositories, because anyone can open a pull request.
- Environments and required reviews do not isolate a self-hosted runner; the same risks remain.
- Keep sensitive data on the machine minimal: no SSH keys or tokens, and no access to sensitive network services.
- Destroying the runner after each job is not a full defence: GitHub cannot guarantee a runner takes only one job, and one job can read another job's command-line secrets.
- JIT runners: the REST API creates ephemeral runners that take at most one job and are then removed. Reusing the hardware can leak data, so automation must give each JIT runner a clean environment.

[Self-hosted runners reference](https://docs.github.com/en/actions/reference/runners/self-hosted-runners), read 2026-12-08:

- GitHub recommends ephemeral runners (`--ephemeral`): they take one job and are then de-registered, and automation then wipes the machine.
- Runner logs of ephemeral runners should be forwarded to external storage.
- The runner application updates itself by default.
- Supported self-hosted operating systems include Windows 11 64-bit. ARM64 is in public preview for Linux, macOS and Windows.

[REST: create a JIT runner configuration for a repository](https://docs.github.com/en/rest/actions/self-hosted-runners), read 2026-12-08:

- It needs admin access to the repository: the `repo` scope, or the fine-grained "Administration" write permission.
- Required fields: the runner name, a runner group ID and at least one label.

Fork pull requests ([repository Actions settings](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository), read 2026-12-08):

- The setting "Approval for running fork pull request workflows from contributors" has three levels: first-time contributors new to GitHub; first-time contributors; all external contributors. The default requires approval for all first-time contributors.
- After one merged commit or pull request, a contributor no longer counts as first-time. GitHub warns that a trivial accepted change can meet this bar.
- `pull_request_target` workflows always run, whatever the approval setting.
- GitHub warns that these policies limit compute use on hosted runners. On self-hosted runners, approved or exempt code runs automatically, and the hardening rules still apply.
- Approval is given by a user with write access, after reviewing the change, especially in `.github/workflows/` ([Approve runs from forks](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/approve-runs-from-forks)). Runs awaiting approval expire after 30 days.
- `actions/checkout` v7.0.0 blocks checking out a fork pull request under `pull_request_target` and `workflow_run` ([CHANGELOG](https://github.com/actions/checkout/blob/main/CHANGELOG.md), read 2026-12-08).

Runner groups ([Managing access with groups](https://docs.github.com/en/actions/how-tos/manage-runners/self-hosted-runners/manage-access); [REST runner groups](https://docs.github.com/en/rest/actions/self-hosted-runner-groups), read 2026-12-08):

- GitHub recommends self-hosted runners only for private repositories.
- By default a runner group admits only private repositories; an owner can override this. REST: `allows_public_repositories`, default false.
- A group can be restricted to selected workflows: `restricted_to_workflows` with `selected_workflows`.
- Every organisation has one default group. Whether a Free organisation can create more groups is unclear (see "Not reached").

Organisation policy ([Disabling or limiting GitHub Actions for your organisation](https://docs.github.com/en/organizations/managing-organization-settings/disabling-or-limiting-github-actions-for-your-organization), read 2026-12-08):

- Owners can forbid repository-level self-hosted runners. Existing ones are then shown as "Disabled" and get no jobs.

Environments ([Deployments and environments reference](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments), read 2026-12-08):

- On Free, Pro and Team plans, required reviewers and wait timers are available for public repositories. Up to six reviewers can be listed.
- Deployment branch and tag rules are available for all public repositories.

[Compromised runners](https://docs.github.com/en/actions/concepts/security/compromised-runners):

- Workflows from forks under `pull_request` get a read-only token and no secrets.
- An attacker on a runner can still take the job's `GITHUB_TOKEN` while the job runs and send data out over the network.

Benchmarks:

- GitHub's documentation says nothing specific about using a self-hosted runner for benchmarks.
- [Self-hosted runners concept](https://docs.github.com/en/actions/concepts/runners/self-hosted-runners): self-hosted runners allow custom hardware, need no clean instance per job, and are free to use.
- A benchmark workflow on such a runner could limit its triggers to `push` on `main`, `workflow_dispatch` and `schedule`, never pull requests, and run only on a repository-level runner (inference). A runner that keeps state between jobs also affects measurement repeatability (inference).

### 8. SHA-256 repositories and hosted runners

- `actions/checkout`: v6.0.3 fixed checkout initialisation for SHA-256 repositories (PR #2439) and extended the merge-commit regex to 64 characters (PR #2414). The latest release is v7.0.1, published 2026-07-20 ([CHANGELOG](https://github.com/actions/checkout/blob/main/CHANGELOG.md), read 2026-12-08).
- Open issue [actions/checkout#2160](https://github.com/actions/checkout/issues/2160) (2025-04-27) reports `mismatched algorithms: client sha1; server sha256`. It predates v6.0.3 (inference: likely fixed by it).
- `actions/runner` PR [#4347](https://github.com/actions/runner/pull/4347), merged 2026-05-04, made the runner's commit-hash regex accept 64-character hashes.
- Git on the images: 2.56.1 on Windows Server 2025, Windows 11 Arm64, Ubuntu 26.04 (both architectures) and macOS 26 (§1). GitHub asks for Git 2.30 or later, and 2.41 to clone an empty SHA-256 repository.
- Clones and forks keep the hash algorithm of the original repository ([About repositories](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories)).
- The [changelog of 2026-12-03](https://github.blog/changelog/2026-12-03-sha-256-git-repositories-are-now-in-public-preview/) names no Actions limitation. It asks tools to accept both object-ID lengths.

## Differences from the plan

1. **ADR-0014, Context, "macOS" bullet:** it says the hosted Apple Silicon runners offer macOS 15 and 26.
   - The `xcode-27` label, listed for public repositories, runs macOS 27.0.1 and has been GA since 2026-11-23.
   - macOS 15 runner images begin deprecation on 2027-08-02 and retire on 2027-11-29.
   - The decision is unaffected; the context is incomplete.
2. **ADR-0014 rules 3 and 8; 03 §4.17; 04 §12:** the Linux program must need at most glibc 2.39. ADR-0014's own context gives Ubuntu 26.04 glibc 2.43, and the Ubuntu 26.04 x64 runner installs `amd64v3` packages (#15409, confirmed by a maintainer).
   - A Linux release build linked on the Ubuntu 26.04 host would need glibc 2.43 and may need x86-64-v3 (inference).
   - The plan names the Debian 13 and Rocky Linux 10 containers only for install and leftover checks. It does not say where the Linux build runs. A glibc-2.39 environment, such as a Rocky Linux 10 container, fits the ceiling (inference).
   - The host's rpm is 6.0.1, while ADR-0014 requires the RPM v4 format, so the RPM build environment needs the same check (inference).
3. **03 §4.17, test-machine table (Windows arm64 row) and "Hosted CI runners run ... UI tests":** on `windows-11-arm` a process cannot take the system foreground (#14049, maintainer).
   - UI tests that depend on window activation or system focus, such as parts of the focus-order checks of R-UI-27, may fail only there.
   - The label names no Windows 11 version. The "25H2" in the plan is today's build 26200 and can change under the same label (inference).
4. **04 §12 and 05 §2, benchmarks "as a self-hosted runner":** GitHub says self-hosted runners should almost never serve public repositories, and runner groups admit only private repositories by default.
   - The plan offers the option without naming these rules. If it is chosen, the controls in §7 apply, and some risk remains.
5. **03 R-SEC-12 and O-51, "independent second build":** no source used here defines "independent".
   - On GitHub-hosted runners, Windows arm64 has only one image, so no second hosted image exists for that target.
   - All hosted images share one source, and Free plans cannot choose the cloud for Linux.
   - The requirement needs a definition of independence before M0b (inference).

Checked and consistent:

- O-40 and ADR-0014: Windows Server 2025 runner on build 26100; Windows 11 arm64 runner on build 26200.
- O-63: hosted images ship Git 2.56 (2.56.1).
- ADR-0016 and 04 §12: `actions/checkout` detects SHA-256 since v6.0.3, and v7.0.1 is current.
- ADR-0014: `rockylinux/rockylinux:10` exists for amd64 and arm64.

## Not reached or uncertain

- `packages.ubuntu.com` timed out from both the shell and WebFetch, and the Launchpad API answered 403. Whether Weston or another Wayland compositor and Mesa's software Vulkan driver install from the Ubuntu 26.04 archive is unverified.
- Artifact storage quota for public repositories: the billing page frames storage under private repositories but does not say whether the 500 MB of a Free organisation applies to public ones.
- Runner groups on a Free organisation: one GitHub page says Free and Team organisations can create more groups, and another says the Team plan. Whether `restricted_to_workflows` works on Free was not tested.
- Visual Studio 2027: #15373 says the Windows Server 2025 and Windows 11 Arm64 images now carry VS2027. The README tables and image readmes still list VS2026 images (readmes changed 2026-12-07).
- The larger-runners page marks `macos-15-xlarge` as "(latest)", while the runner-images README maps `macos-latest` to macOS 26.
- GPU and graphics on macOS standard runners and screen resolution on all runners are not documented by GitHub. The statements above come from user reports or old issues.
- Runner CPU models are undocumented. That the x64 runners meet x86-64-v3 (needed by Rocky Linux 10 x86-64) is inferred from #15409.
- Which `actions/runner` release first shipped PR #4347, and whether every hosted runner runs it, was not checked.
- Whether GitLab.com enables `support_sha256_repositories` was not found.
- The Reproducible Builds pages carry no dates, so their version is "as served on 2026-12-08".
- Multi-cloud placement of arm64 Linux runners: the changelog names standard 2- and 4-core Linux runners without saying whether arm64 is included.

## Sources

All read on 2026-12-08.

- https://docs.github.com/en/actions/reference/runners/github-hosted-runners — public and private runner specifications, labels, admin rights, multi-cloud IPs, macOS arm64 limits.
- https://docs.github.com/en/actions/reference/runners/larger-runners — larger runner sizes, GPU runner (T4), macOS xlarge labels.
- https://docs.github.com/en/actions/reference/limits — concurrency per plan, job and run time limits, storage table, cache rates.
- https://docs.github.com/en/billing/concepts/product-billing/github-actions — free use in public repositories, larger runners billed, storage model.
- https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching — 10 GB cache, 7-day eviction.
- https://docs.github.com/en/organizations/managing-organization-settings/configuring-the-retention-period-for-github-actions-artifacts-and-logs-in-your-organization — retention defaults.
- https://docs.github.com/en/actions/tutorials/use-containerized-services/use-docker-service-containers — containers need Linux (Ubuntu) runners.
- https://docs.github.com/en/actions/how-tos/write-workflows/choose-where-workflows-run/run-jobs-in-a-container — job containers.
- https://docs.github.com/en/actions/reference/security/secure-use — self-hosted hardening, JIT runners.
- https://docs.github.com/en/actions/reference/runners/self-hosted-runners — ephemeral runners, supported OS, job limits.
- https://docs.github.com/en/actions/concepts/runners/self-hosted-runners — what self-hosted runners offer.
- https://docs.github.com/en/actions/concepts/security/compromised-runners — impact of a compromised runner.
- https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository — fork approval settings.
- https://docs.github.com/en/actions/how-tos/manage-workflow-runs/approve-runs-from-forks — approving fork runs, 30-day expiry.
- https://docs.github.com/en/actions/how-tos/manage-runners/self-hosted-runners/manage-access — runner groups, private-only default, warning.
- https://docs.github.com/en/actions/concepts/runners/runner-groups — runner groups concept (Team plan wording).
- https://docs.github.com/en/rest/actions/self-hosted-runner-groups — `allows_public_repositories`, `restricted_to_workflows`.
- https://docs.github.com/en/rest/actions/self-hosted-runners — JIT configuration endpoint.
- https://docs.github.com/en/organizations/managing-organization-settings/disabling-or-limiting-github-actions-for-your-organization — repository-level runner policy.
- https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments — required reviewers on public repositories.
- https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories — SHA-256 repository rules.
- https://github.com/actions/runner-images (README, image readmes, issues #13518, #13739, #14049, #14100, #14167, #14254, #14592, #14602, #14632, #14747, #14748, #14751, #14840, #15233, #15314, #15315, #15373, #15397, #15409, #15441, #15456, #9345) — images, versions, policies, announcements, maintainer statements.
- https://gist.githubusercontent.com/hosted-runners-images-bot/79267492faab096d04cdd25ce7014cec/raw/ — image deployment badges.
- https://github.com/actions/partner-runner-images — archived; arm64 images moved to runner-images.
- https://github.com/actions/checkout/blob/main/CHANGELOG.md and releases — SHA-256 fixes, v7 fork checks, latest versions.
- https://github.com/actions/runner/pull/4347 — 64-character commit hashes in the runner.
- https://github.blog/changelog/2025-08-07-arm64-hosted-runners-for-public-repositories-are-now-generally-available/ — arm64 GA for public repositories.
- https://github.blog/changelog/2026-01-01-reduced-pricing-for-github-hosted-runners-usage/ — public repositories stay free.
- https://github.blog/changelog/2026-10-28-github-actions-adds-multi-cloud-compute-to-improve-reliability/ — Azure and AWS pool for Linux.
- https://github.blog/changelog/2026-12-03-sha-256-git-repositories-are-now-in-public-preview/ — SHA-256 preview considerations.
- https://github.blog/changelog/2024-01-30-github-actions-introducing-the-new-m1-macos-runner-available-to-open-source/ — M1 runner origin (no GPU statement).
- https://hub.docker.com/v2/repositories/library/debian/tags/13 and …/rockylinux/rockylinux/tags/10, …/library/rockylinux/tags/10 — image architectures.
- https://docs.rockylinux.org/10/releases/release_notes/10_0/ — x86-64-v3 baseline.
- https://learn.microsoft.com/en-us/windows/win32/direct3darticles/directx-warp — WARP capabilities.
- https://learn.microsoft.com/en-us/azure/devops/pipelines/licensing/concurrent-jobs?view=azure-devops — Azure Pipelines free tier, public projects retired.
- https://docs.gitlab.com/user/project/ — SHA-256 projects experimental.
- https://reproducible-builds.org/, /docs/, /docs/definition/, /docs/sharing-certifications/, /docs/rust/, /docs/env-variations/, /tools/ — definition, verification, Rust advice, tools.
