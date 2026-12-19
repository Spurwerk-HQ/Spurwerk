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
- **Desktop** (`appimage/vm/`): `host/serve.py` on the Windows host serves the scripts and the
  x86-64 AppImages from the run and stores the results; `agent.sh` in the VM's terminal runs each
  numbered job in `jobs/` and sends its output back. Job 2 runs `host-checks.sh` on the desktop
  with all three AppImages; jobs 3, 4, 5 and 7 start the AppImage from Files and record what
  happened; job 6 puts it on removable drives; jobs 8 and 9 time the removal of the mount point.

The desktop was the Debian 13 VM `spwk-test-debian13`: kernel 6.12.122, glibc 2.41, GNOME on
Wayland with Nautilus 48.3, fuse3 3.17.2 (setuid `fusermount3` and the `fusermount` link, no
libfuse2), udisks2 2.10.1 without `mount_options.conf`, dosfstools 4.2, exfatprogs 1.2.9 and
ntfs-3g 2022.10.3; `/tmp` is a tmpfs. The runners had Ubuntu 24.04.5 with glibc 2.39 and kernel
7.0.0, Rust 1.100.1, squashfs-tools 4.6.1 and Docker 28.0.4, and fuse3 3.14.0 with the same
setuid `fusermount3` and link, no libfuse2. The containers' FUSE utilities were fuse3 3.17.2
(Debian 13, glibc 2.41), 3.18.2 (Ubuntu 26.04.1, glibc 2.43) and 3.16.2 (Rocky Linux 10.3, glibc
2.39, `fusermount3` only).

### Results of 2026-12-19

Workflow run 50502700857 passed on both runners; its two tables agree row for row apart from
the architecture's name. The desktop ran the x86-64 AppImages of that run.

| Question | Result | Cases |
|---|---|---|
| Released runtimes | Pass. Both digests match the pins, and both signatures are good, made by the key `570C 77AC EA40 C0F1 B758 902C BF96 CCA5 6490 F695` ("AppImage type 2 runtime"), which no key we hold certifies. 20251108 embeds commit `dd6cebe`, `continuous` `fedfad5`; both are static-pie executables | `runtime-dated.txt`, `runtime-continuous.txt` |
| Runtime built from source | **Not identical.** The build at `fedfad5` succeeds on both architectures and embeds `fedfad5`, but differs from the `continuous` release: on x86-64 870,904 bytes against 944,632, of which 794,972 differ; on arm64 870,920 bytes against 936,456, of which 747,352 differ. Our build image was Alpine 3.21.10 with clang 19.1.4, musl 1.2.5-r12, mimalloc 2.1.7, zstd 1.6.0 and zlib 1.4 static libraries; the release does not record the packages it was built with. In every case it behaves as the release does | `runtime-source.txt` |
| Start with FUSE | Pass, every runtime, both architectures, on the runners, in all three containers with FUSE and on the desktop. `APPDIR` is `$TMPDIR/.mount_<…>`, `/tmp` when `TMPDIR` is unset, on `fuse.<file name>`, mode 0755, owned by root, read-only | 01 |
| Portable version: data folder next to the file | Pass. With `spurwerk.portable` next to the AppImage the program finds the folder through `APPIMAGE` and uses `spurwerk-data` beside it. Started through a symbolic link elsewhere, `APPIMAGE` names the real file and `ARGV0` the link, so the data folder is the one next to the real file. A renamed newer file in the same folder finds the same data (starts 1, 2, 3) | 02, 03, 04 |
| Order of ADR-0015 rule 1 | Pass. `--data-root` and `SPWK_DATA_ROOT` win over the marker | 05, 06 |
| Without FUSE: `--appimage-extract-and-run`, `APPIMAGE_EXTRACT_AND_RUN=1` | Pass, also without any `fusermount`. The program finds the marker through `APPIMAGE`; `APPDIR` is `$TMPDIR/appimage_extracted_<md5>`, `/tmp` when `TMPDIR` is unset, owned by the user and writable, mode **0755 with 20251108 and 0700 with `continuous`** and the build from source; `OWD` is not set | 07, 08, 10, containers without FUSE |
| Without `fusermount`, ordinary start | **Fail, no fallback.** Exit 127 with `Error: No suitable fusermount binary found on the $PATH` and the advice to try `--appimage-extract`; the runtime does not extract by itself. The same in every container without FUSE | 09, containers without FUSE |
| Removing the extracted files | **Fail, every runtime.** The extracted folder stays in `$TMPDIR` after the program exits. The runtime removes it with `nftw` and a descriptor limit of 0, and musl's `nftw`, linked in statically, returns at once without walking when the limit is not positive; reported upstream as AppImage/type2-runtime#166. The folder's name comes from the file's content: two copies on different drives got the same name | 07, 08, job 6, job 7 |
| Removing the mount point | Pass. The runtime's FUSE process removes `$TMPDIR/.mount_<…>` shortly after the program exits: it was still listed at once in 53 of 60 starts and in none 1 s later, which is why most mounted cases still list it | jobs 8, 9 |
| `<file>.home` and `<file>.config` | A folder `<file>.home` next to the AppImage becomes `HOME`, which moves the default data root into it; the marker wins over it. `<file>.config` becomes `XDG_CONFIG_HOME` and leaves the data root alone | 11, 12, 13 |
| Variables inherited from an AppImage | Pass. A plain program started with another AppImage's `APPIMAGE` and `APPDIR` in its environment sees that its executable is not inside `APPDIR`, stays plain and ignores the marker next to that AppImage | 14 |
| Marker in a read-only folder | The program stops with exit 3: creating `spurwerk-data` is refused | 15 |
| Start from Files | An executable AppImage starts mounted when activated (Enter on the selected file), with the folder as `OWD` and working folder, and creates `spurwerk-data` next to it. With mode 0644, as a browser saves a download, activating it does nothing visible: no start, no dialog, no data. GIO gives the type `application/vnd.appimage`, whose only handlers are GNOME Disks' image mounter and writer, the mounter the default | jobs 3, 4, 5, 7 |
| Removable drives mounted by udisks | **FAT32 fails**: udisks mounts it with `fmask=0022` and `showexec`, the AppImage is `-rw-r--r--`, `chmod +x` returns 0 and changes nothing, and every start, extract-and-run included, ends with `Permission denied` (126). exFAT (`fmask=0022`) shows the files as 0755 and NTFS (the kernel's ntfs3 driver, `uid=1000`) as 0755 too; on both the AppImage starts mounted and extracted, with the data root on the drive | job 6 |

The case numbers are `host-checks.sh`'s; on the runners and on the desktop every case gave the
same result with all three runtimes. Not tested: KDE's file manager and other desktops, an
AppImage made executable by a desktop's own prompt, removable drives formatted on Windows or
macOS, a second user on the same machine, and a system with libfuse2 only.

[`results/`](appimage/results/) holds the runners' output under `x86_64/` and `aarch64/`
(`summary.md` is the table of every case, `host/` the fifteen cases per runtime, `container/` the
containers' cases and their preparation, `runtime-*.txt` the runtimes' checks and the build from
source) and the desktop's under `vm/` (`jobs/` the output of each job, `terminal-*/` the fifteen
cases per runtime).
