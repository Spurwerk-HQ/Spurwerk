# Spikes

Throwaway code of the M0a spikes. This branch is never merged; each spike's result goes as text
into the register row or ADR it answers.

| Spike | Ticket | Answers |
|---|---|---|
| [`appimage/`](appimage/) | AppImage spike (O-25) | O-25, ADR-0014 rule 3, ADR-0015 rule 4, R-NF-13, R-SEC-12, contradiction C4 |

## appimage

A console program on the Rust standard library alone, packed into AppImages for x86-64 and arm64
with three type 2 runtimes: the dated release 20251108, the `continuous` release (commit
`fedfad5`) pinned by digest, and a build of our own from commit `fedfad5` with the project's
Docker build. Nothing in it talks to railway hardware.

- **Program** (`appimage/src/`): finds out whether it runs as a plain program, from a mounted
  AppImage or from an extracted one, and trusts `APPIMAGE` only when its own executable lies inside
  `APPDIR`; resolves the data root as ADR-0015 rules 1 and 4 describe (`--data-root`, then
  `SPWK_DATA_ROOT`, then `spurwerk.portable` next to the AppImage file selecting `spurwerk-data`
  beside it, then `$XDG_DATA_HOME/spurwerk`); creates it, counts the starts that found it in
  `starts.txt`, probes whether `APPDIR` can be written, and prints every fact as `key=value`, the
  same lines it writes to `report.txt` in the data root.
- **AppImage** (`appimage/ci/build-appimage.sh`): the program as `AppRun` in a zstd squashfs
  image, with the runtime in front, the layout appimagetool writes; no desktop file, icon or
  update information, and appimagetool is not used.
- **Runtimes** (`appimage/ci/fetch-runtime.sh`, `build-runtime-from-source.sh`): the released
  runtimes are checked against their pinned SHA-256 and their OpenPGP signature; the build from
  source is compared byte for byte with the `continuous` runtime.
- **Runs** (`.github/workflows/spike-appimage.yml`): one job each on the hosted runners
  `ubuntu-24.04` (x86-64) and `ubuntu-24.04-arm` (arm64). `host-checks.sh` runs fifteen cases on
  the runner with FUSE; `container-checks.sh` runs every AppImage in `debian:13`, `ubuntu:26.04`
  and `rockylinux/rockylinux:10`, without FUSE and with the image's FUSE 3 utilities, as an
  unprivileged account; `summarise.sh` writes the table of every case.
