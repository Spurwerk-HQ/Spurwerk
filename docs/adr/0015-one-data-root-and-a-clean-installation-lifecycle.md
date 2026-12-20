# ADR-0015 — One data root; install, update and uninstall without leftovers; portable version, autosave, backup and restore

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc, with its rules aligned on acceptance with
  ADR-0014, ADR-0017, ADR-0026 and ADR-0038, and with rules added for removing a pre-release,
  deleting a folder that another process uses, backup targets, a portable data folder that cannot
  be written and data roots chosen by override; the accepted leftovers of rules 2, 6 and 9 widened
  by [ADR-0043](0043-the-windows-msi-with-msi-path-guard-after-p4kx.md) to the `PATH` helper's
  journal and a `PATH` entry the user had before the install
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-NF-6 · R-NF-7 · R-NF-8 · R-NF-13 to R-NF-18 · R-NF-22 · R-NF-23 · R-SEC-2 ·
  R-SEC-3 · R-L10N-5 · R-COL-13 · O-9 · O-11 · O-12 · O-25 · O-40 · O-43 · O-44 · O-49 · O-58 ·
  O-70 · O-91 · ADR-0005 · ADR-0006 · ADR-0008 · ADR-0010 · ADR-0014 · ADR-0017 · ADR-0023 ·
  ADR-0026 · ADR-0035 · ADR-0038 · [04](../plan/04-architecture.md) §2, §6, §8.1, §9.3, §12

## Context

On 2026-12-07 @greluc asked for five things:

- A portable version next to the installers on all three desktop platforms.
- Everything the app writes (user data, settings and the like) kept in one central place, not
  spread over the computer.
- Nothing left behind after uninstalling.
- All usual operations working: installation, uninstallation and an update over an existing
  installation.
- An update that takes over the settings, the data and the saved Projects.

On 2026-12-08 @greluc added two things. Next to undo and redo, the app needs an autosave that the
user configures and switches on and off. It also needs backups of all data and settings that can
be restored. Later that day he decided that the Linux desktop app ships as a Flatpak, an AppImage
and a DEB package (ADR-0014 rule 3, O-58). With the minimum versions he added an RPM package for
Red Hat Enterprise Linux 10 and Rocky Linux 10 (O-40). On 2026-12-19, after the AppImage spike, he
limited the Linux portable version to drives whose file system keeps the execute permission, and
decided that the folder the AppImage's extract-and-run fallback leaves behind is documented until
its runtime is fixed (O-25). Later that day, deciding O-25 (ADR-0035), he chose a per-user MSI with
a registry value as its key path and an entry in the user's `PATH`, and a portable ZIP, for
Windows, and a DMG for macOS, and dropped the macOS portable version. On 2026-12-20, deciding O-91
(ADR-0038), he chose one such value per component, as ICE38 requires, and that the default values
of the extension keys stay at uninstall, as Microsoft advises. Later that day, accepting this
record, he decided five more things: removing a pre-release deletes only its own folder; a folder
is deleted only under its lock; a backup target inside the data root is refused; a portable
version that cannot write its data folder says so and exits; and the app remembers the data roots
chosen by override and offers them at removal, but takes as an override only a folder that is
missing, empty or a data root already.

Checked at the sources on 2026-12-07:

- **Windows.**
  - The known folders `FOLDERID_LocalAppData` (`%LOCALAPPDATA%`) and `FOLDERID_RoamingAppData`
    (`%APPDATA%`) are per user. Their paths can differ through folder redirection, so they are
    resolved through `SHGetKnownFolderPath`.
  - Windows Installer installs per user without a UAC prompt with `ALLUSERS=2` and
    `MSIINSTALLPERUSER=1` (Windows Installer 5.0 or later), into `%LocalAppData%\Programs`.
  - A major upgrade needs a new ProductCode with a stable UpgradeCode, and it cannot cross the
    installation context.
  - MSIX packages must be signed with a code-signing certificate that chains to a root the device
    trusts. A virtualised packaged app's redirected writes to AppData are removed on uninstall.
  - SmartScreen warns about a downloaded file that has no reputation.
  - WiX Toolset 7.0.1 (2026-10-26) is under MS-RL, with binaries under the OSMF EULA (FireGiant
    documents a fee only from US$10,000 annual revenue), and builds for `arm64`.
  - Inno Setup 7.1.1 (2026-10-28) supports x64 and Arm64 and per-user installs
    (`PrivilegesRequired=lowest`). Its own licence asks commercial users to buy a licence.
    Corrected 2026-12-08: the licence allows any use, commercial use included; the request to buy
    a commercial licence is on Inno Setup's website, not in the licence (O-25).
- **macOS.**
  - Apple's File System Programming Guide (archived, last updated 2018) puts app data in
    `~/Library/Application Support/<bundle ID>` and caches in `~/Library/Caches/<bundle ID>`. Files
    in `~/Library/Preferences` are written only through `NSUserDefaults`.
  - Apple's help uninstalls an app by moving it to the Trash; it does not say what happens to its
    files in `~/Library`.
  - Gatekeeper "opens apps from randomized, read-only locations" when necessary (Apple Platform
    Security).
  - An app that is not notarised opens after "Open Anyway" in System Settings > Privacy & Security.
  - The latest release is macOS 27.2.1.
- **Linux.**
  - The XDG Base Directory Specification 0.8 (2021-05-08) splits user files into
    `$XDG_CONFIG_HOME` (`~/.config`), `$XDG_DATA_HOME` (`~/.local/share`), `$XDG_STATE_HOME`
    (`~/.local/state`) and `$XDG_CACHE_HOME` (`~/.cache`).
  - Flatpak sets these variables to folders below `~/.var/app/<app-id>`, and
    `flatpak uninstall --delete-data` removes that folder.
  - AppImage needs FUSE. The static type-2 runtime no longer needs `libfuse2`, and
    `--appimage-extract-and-run` is the fallback. AppImage's portable mode points `$HOME` or
    `$XDG_CONFIG_HOME` at a `.home` or `.config` folder next to the AppImage. Corrected
    2026-12-19: the user must ask for that fallback, which leaves the extracted files in the
    temporary folder (the AppImage spike, ADR-0014).
  - Debian Policy 4.7.4.1 keeps configuration files on remove and deletes them on purge (§10.7.3),
    and log files are removed on purge (§10.8).

Read again at the sources on 2026-12-20, on acceptance:

- The latest macOS release is 27.3 (2026-12-14); 27.2.1 came out on 2026-11-09.
- Microsoft states the removal of redirected AppData writes on uninstall for virtualised packaged
  apps only, and from Windows 10 version 1903 only newly created files are redirected.
- The XDG Base Directory Specification is still 0.8, now served at
  `specifications.freedesktop.org/basedir/latest/`.
- Flatpak's command reference (Flatpak 1.18.6) says `--delete-data` also removes the app's data
  in the permission store.
- The document portal's interface (version 5) lets a sandboxed app delete a document-store entry
  only with the `delete` permission. xdg-desktop-portal's file chooser grants `read`, `write` for a
  file to save or a writable choice, and `grant-permissions`, never `delete` (branch `main` at
  commit `383383e`, 2026-12-18). The app therefore cannot remove the entries its choices leave,
  which stay after `flatpak uninstall --delete-data` (O-49).
- Unchanged: the known folders and `SHGetKnownFolderPath`, the per-user MSI properties, the rules
  of a major upgrade, WiX Toolset 7.0.1 as its latest release, Inno Setup 7.1.1 as its latest
  stable release, Apple's statement on randomised read-only locations, the AppImage runtime's
  `continuous` release with no dated release after 20251108 and
  [AppImage/type2-runtime#166](https://github.com/AppImage/type2-runtime/issues/166) still open,
  and Debian Policy 4.7.4.1.

The plan already has schema versions with forward-only migrations for persisted formats (04 §6),
Projects that open in every later version (R-NF-6), autosave (R-NF-7), and no automatic update
(`AGENTS.md`, "Supply chain").

## Decision

1. **One data root.**
   - Everything the app writes for a user lives under one data root per user and installation. It
     holds settings, secrets, Collection, Catalogue, packages, extensions and their data, autosave
     versions, session recordings, safety copies, logs and caches, and the folders of pre-releases
     (rule 5).
   - The `platform` port resolves the data root at start, from the table in 04 §8.1 (O-43, confirmed
     on 2026-12-09): `%LOCALAPPDATA%` on Windows, Application Support on macOS, `$XDG_DATA_HOME` on
     Linux for the AppImage, the desktop DEB package and the RPM package, the Flatpak folder, the
     portable data folder, and after 1.0 `/var/lib/spurwerk-server` or a volume for the server
     variant (ADR-0014 rule 4, ADR-0017).
   - The headless build `spurwerk-headless` uses the data root of its package and the same
     override (ADR-0014 rule 1).
   - It deliberately departs from two conventions. On macOS, caches stay in the data root and
     nothing is written to Preferences; the cache folder is excluded from backups. On Linux,
     settings, state and caches stay below `$XDG_DATA_HOME/spurwerk` instead of the four XDG
     folders.
   - The command-line option `--data-root <path>` and the environment variable `SPWK_DATA_ROOT`
     select another data root. The option takes precedence over the variable, the variable over the
     portable marker (rule 4), and the marker over the default.
   - An override names a folder that is missing, empty or a data root already, recognised by the
     version file of its layout (04 §8.1). For any other folder the app says so and exits without
     writing, so that removing a data root never deletes other files (decided by @greluc on
     2026-12-20). In the Flatpak an override outside the app's folder needs the user's
     `flatpak override --filesystem=<path>`; without it the app says that it cannot write there
     and exits.
   - A start with an override adds the override's path to a list in the default data root of its
     installation (for a pre-release its own folder, for the portable version its data folder),
     but only if that data root exists already; it is never created for this. A start that reads
     the list drops the entries whose folder is gone. Backups leave the list out, because its paths
     hold only on this computer (decided by @greluc on 2026-12-20).
2. **Nothing elsewhere.**
   - The app writes no registry values, nothing into its installation directory (except the
     portable data folder) and nothing into system folders.
   - The desktop installer registers only the file types `.spwk` and `.spwkpkg` (ADR-0024), with
     the identifiers of ADR-0038, the launcher entry and the uninstall entry. The Windows MSI also
     writes one value per component under `HKCU\Software\Spurwerk`, which Windows Installer needs
     as the key path of each per-user component, and adds its folder to the user's `PATH`; its
     uninstall removes both (ADR-0035 rule 2, ADR-0038 rule 5).
   - The desktop DEB package and the RPM package install the program and `spurwerk-headless`
     machine-wide, register the same file types through their shared-mime-info file and the
     launcher entry, and install the udev rule for Spurwerk Link devices (ADR-0014 rule 3,
     ADR-0026 rule 16, ADR-0038); their uninstall entry is the package manager's.
   - After 1.0, the server variant's DEB package also installs its systemd unit and an
     unprivileged system user and keeps its data root in `/var/lib/spurwerk-server` (ADR-0014
     rules 4 and 5); a purge removes them.
   - The server variant writes its own logs into its data root (R-NF-22). The systemd journal
     holds only what systemd records about the service itself.
   - Project files and exports are documents saved where the user chooses, by default in the
     user's documents folder.
   - What the operating system or a graphics driver writes on its own is switched off where the app
     can, such as unused window restoration on macOS, and is listed in the user guide.
3. **Installers.**
   - Each desktop platform gets an installer: on Linux the Flatpak, the desktop DEB package and
     the RPM package (O-58), on Windows an MSI built with WiX Toolset 7, on macOS a DMG
     (ADR-0035).
   - An installer installs per user without administrator rights, and machine-wide only where the
     format offers it; the Windows MSI installs per user only. The DEB and RPM packages are the
     exception: their formats install machine-wide with administrator rights.
   - MSIX is out while O-11 rules out code signing, because Windows installs only signed MSIX
     packages.
   - The installer tools and their licences are in ADR-0035; another tool needs @greluc's
     approval (O-12).
4. **Portable version.**
   - Windows and Linux get a portable version: on Windows a folder unpacked from a ZIP archive; on
     Linux the AppImage with a data folder next to it (O-58). macOS gets none (ADR-0035 rule 3).
   - An empty marker file `spurwerk.portable` in the program folder makes the app use the folder
     `spurwerk-data` beside it as its data root. The app ignores the marker's content and creates
     the data folder at its first start; the portable archive contains the marker. For the
     AppImage, whose program folder is read-only, the marker and the data folder lie next to the
     AppImage file. Their names carry no version, so a newer AppImage placed beside them finds the
     same data (ADR-0017).
   - The app inside the AppImage finds that folder through `APPIMAGE`, which the runtime sets to
     the real path of the AppImage file. It trusts the variable only when its own executable lies
     inside `APPDIR`, so a program that merely inherits both keeps its own program folder.
     Verified in M0 on 2026-12-19 on x86-64 and arm64 (O-25).
   - On Linux the portable version runs from a drive whose file system keeps the execute
     permission, such as exFAT, NTFS or ext4, not from FAT32 (R-NF-13, O-25).
   - A portable version that cannot create or write its data folder, for example one unpacked into
     a folder the user cannot write or an AppImage on a read-only medium, names the folder and
     exits without writing anywhere. It never falls back to the data root of an installation
     (decided by @greluc on 2026-12-20). A data folder that is neither empty nor a data root is
     treated the same way (rule 1).
   - The portable version registers nothing.
   - macOS has no portable version: Gatekeeper may start the app from a randomised read-only
     location, where the folder next to it is not found, and the app cannot detect that (decided by
     @greluc on 2026-12-19, O-25).
5. **Update over an existing installation.**
   - The installer installs over the old version in the same scope and never touches the data root.
   - On its first start the new version first copies the affected parts into a safety copy in the
     data root. It then migrates each part of the data root (settings, Collection, Catalogue,
     package registry, folder layout) forward, with tests from every released version.
   - The safety copy is kept until the next update has succeeded.
   - A failed migration leaves the data unchanged and is reported.
   - An older version opens newer data read-only or offers its own safety copy.
   - Projects stay where they are and open as R-NF-6 states.
   - Updates are started by the user; there is no automatic update.
   - These migrations start with 1.0.0. Before it, every pre-release keeps the data root in a
     folder of its own named by its version, never reads or changes the folder of another
     pre-release, and release 1.0.0 takes over none of them (O-70). The folder is
     `pre-releases/<version>/` below the data root. At start the app offers to delete the
     folders of other pre-releases, with a backup first and no answer preselected, and never
     deletes them unasked (O-43) or while another program uses one (rule 10).
6. **Uninstall without leftovers.**
   - The uninstaller removes the program and its entries. On Windows the default values of the
     extension keys `.spwk` and `.spwkpkg` stay, as Microsoft advises, and the leftover check of
     rule 9 accepts them and nothing else of the MSI's (ADR-0038 rule 5).
   - It then asks whether to delete the data root, with "delete" preselected, and offers a backup
     first (O-43). On Windows the MSI runs the installed program's removal command for this,
     before it removes the program files (ADR-0035 rule 2).
   - An unattended uninstall deletes the data root as well, unless a documented option keeps
     it, so an administrator's script can keep a user's Collection.
   - An uninstall that is part of an update, such as the removal of the old version during an
     upgrade, never touches the data root (rule 5).
   - A pre-release removes only its own folder `pre-releases/<version>/`, and the folder above it
     only if that is then empty, so removing it never touches the data of a release or of another
     pre-release installed beside it. A release's removal deletes the whole data root, the folders
     of pre-releases included, and names them first (decided by @greluc on 2026-12-20).
   - The removal also offers the data roots chosen by override that its list holds (rule 1), each
     with its path and size, none preselected, with a backup offered first, and deletes only a
     folder that is still a data root. An unattended uninstall leaves them and names them in its
     log, because an override may be shared with another computer (decided by @greluc on
     2026-12-20). The removal command started with an override removes that data root, like
     every other command (rule 1).
   - On macOS, for the Linux packages and for the portable version, which have no uninstaller of
     ours, the app offers "remove all Spurwerk data from this computer" as a command. The user
     guide names the remaining step: `flatpak uninstall --delete-data` for the Flatpak, deleting
     the file for the AppImage, and removing the package for the desktop DEB package and the RPM
     package. The package manager leaves every user's data root in place, so each user runs the
     command first.
   - After 1.0, the server variant follows its package manager: purge for the DEB package,
     removing the volume for the container.
7. **Backup and restore.**
   - The user backs up all data and settings, or chosen parts, and if they choose, Project files
     (the recent Projects or chosen folders), into one ZIP archive. The archive has a manifest
     with schema version, app version, contents and a checksum per entry.
   - Backups are saved where the user chooses, so they survive an uninstall. Only the safety copies
     taken before an update or a restore live in the data root.
   - A backup target inside the data root, a pre-release's folder included, is refused with the
     reason: it would vanish with the data root and be swept into the next backup. The portable
     version may save beside its data folder, not in it (decided by @greluc on 2026-12-20).
   - Automatic backups are optional (R-NF-18). The user switches them on and off and sets when they
     run, the target folder, the contents and how many are kept. They stay off until a target
     folder is chosen, and every failure is reported.
   - A restore works on any platform, installed or portable, through the same migrations, in full
     or for chosen parts. It first shows what the backup holds, checks every checksum, and saves
     the current state, so the restore itself can be undone. A damaged backup changes nothing.
     Restored Projects go to a folder the user chooses and never overwrite a file without asking.
   - The restore treats the archive as untrusted input, with limits and a fuzz target (R-SEC-2),
     and never uses a path from it as a file path.
   - Secrets such as pairing tokens are left out. The backup keeps the configured hardware hosts and
     Project paths it needs, unlike an export (R-SEC-3), and the user is told that it holds
     personal data.
8. **Autosave.**
   - Autosave is on by default; the user switches it off and on and sets its interval and how many
     earlier versions it keeps per Project (R-NF-7). It starts with 10 minutes and 5 versions
     (O-43).
   - It writes snapshots of open Projects and of the Collection with unsaved changes into the data
     root, never into the user's file or over the saved Collection (ADR-0023). After a crash it
     offers the newest snapshot.
   - Switching it off is allowed and explained: a crash then loses every change since the last
     save.
9. **Checks.**
   - CI installs, updates over every released version with a filled data root, and uninstalls on
     each platform, architecture and package format.
   - CI backs up a filled data root with Projects and restores it on every platform, including
     a backup from every released version and a damaged backup that must change nothing.
   - A leftover check then lists every file, folder and registry entry outside the data root and
     the installation, and fails on any that is not on the list of accepted items for that
     platform and format: those that rule 6 and this rule name, and those that the user guide
     lists as written by the operating system, a graphics driver or a portal (rule 2, R-NF-15).
     In the Flatpak these include the document portal's entries, which the app cannot remove
     (O-49).
   - The checks also remove a pre-release installed beside a release, which leaves the release's
     data unchanged, and run the removal while another process holds the data root's lock, which
     deletes nothing of it (rules 6 and 10).
   - The portable version is checked to write nothing outside its folder. The one known
     exception is the AppImage's extract-and-run fallback: its runtime leaves the extracted files
     in the temporary folder
     ([AppImage/type2-runtime#166](https://github.com/AppImage/type2-runtime/issues/166)). The
     check lists that folder as this runtime defect until a runtime with the fix is pinned
     (ADR-0014 rule 3), and the user guide names it (O-25).
10. **One running instance per data root** (R-NF-23).
    - A running app holds a lock of the operating system on a file in its data root. The system
      releases the lock when the process ends, so a crash leaves no lock behind.
    - A second start with the same data root tells the user that Spurwerk is already running
      with it and exits without changing anything. A start with another data root, such as an
      override or the portable version, runs.
    - Added 2026-12-10 with @greluc's approval (O-9): without it, two instances that rewrite the
      same store would lose the changes of one of them.
    - The headless build takes the same lock, so the desktop program and `spurwerk-headless` run
      on one data root one at a time (ADR-0014 rule 1).
    - Every deletion of a data root (by the removal command and the uninstall, or by the offer to
      delete the folders of other pre-releases) first takes the lock of each data root it deletes,
      every pre-release's folder and override included. If another process holds a lock, that
      folder is left untouched and named with the reason;
      an unattended uninstall reports it in its log and its exit status (decided by @greluc on
      2026-12-20).

## Consequences

- **Removal, backup, moving to a new computer and support are simple.** All three come down to one
  folder.
- **Some users look in the wrong place.** Those who expect `~/.config` on Linux or
  `~/Library/Caches` on macOS will not find the data there. macOS does not clear the app's caches
  on its own, so the app limits and clears them itself.
- **The uninstaller asks one more question.** Removing the portable version, the macOS app and
  the Linux packages needs a command in the app; for the desktop DEB and RPM packages each user
  runs it.
- **Some traces remain outside the app's control.** The user guide names what the system and
  graphics drivers write on their own, such as shader caches and recent-file lists, the document
  portal's entries of the Flatpak, and the folder that the AppImage's extract-and-run fallback
  leaves behind.
- **An override can be only an empty folder or a data root.** A removal therefore never deletes
  other files. The default data root keeps a short list of the overrides used on this computer,
  which never enters a backup; overrides that only tests use and that no longer exist drop out of
  it. In the Flatpak an override outside the app's folder needs `flatpak override`.
- **Removals stop at a running program.** A pre-release, a release or an override in use is left
  untouched and named, so a second run of the removal may be needed.
- **A portable version on a read-only medium does not start.** It says why instead of writing
  elsewhere.
- **MSIX is out while O-11 stands,** and WiX Toolset 7 binds the project to the OSMF EULA, which
  @greluc accepted (ADR-0035).
- **macOS has no portable version.** A user moves data between computers with backup and restore.
- **The lifecycle checks add CI work** on every platform and package format.
- **Every persisted part of the data root needs migrations and tests** from every released version.

## Alternatives considered

- **Follow each platform's split conventions** (the four XDG folders, Caches and Preferences on
  macOS, Roaming and Local AppData on Windows) — rejected. It spreads the data over several places,
  against @greluc's request, and the uninstaller would have to know them all.
- **Roaming AppData on Windows** — rejected as the default. The Collection with its photos can
  grow large, and the data root must not be split between Roaming and Local.
- **Settings in the Windows registry** — rejected: a second place, and no portable version.
- **Always delete the data root on uninstall** — rejected. The Collection is the user's personal
  data, and deleting it cannot be undone.
- **Always keep the data root on uninstall** — rejected: it leaves remains, against @greluc's goal.
- **MSIX for its automatic clean-up** — rejected while O-11 rules out code signing.
- **A macOS portable version with its data folder next to the app** — dropped by @greluc on
  2026-12-19: Gatekeeper's translocation hides the folder, and the app cannot tell (ADR-0035).
- **Automatic updates** — ruled out by `AGENTS.md` (no automatic download of code).
- **A pre-release's removal deleting the whole data root** — rejected: it would delete the data of
  a release installed beside it.
- **A release's removal leaving the folders of pre-releases** — not chosen by @greluc: a
  pre-release that disappeared without its own removal would leave its folder.
- **Deleting a folder in use after a warning** — not chosen by @greluc: the running program would
  lose its data in the middle of a run.
- **Backup targets inside the data root, with a warning** — not chosen by @greluc: they vanish
  with the data root and are swept into the next backup.
- **A portable version that falls back to the data root of an installation** — not chosen by
  @greluc: it would write outside its folder.
- **Leaving data roots chosen by override to the user** — not chosen by @greluc: an uninstall
  would leave data behind that it cannot name.
- **Recording every override, creating the default data root for it** — not chosen by @greluc:
  tests and CI, which use overrides, would fill the real default data root.
- **Any folder as an override, removed file by file** — not chosen by @greluc: the data root and
  other files could mix.
- **Overrides preselected for deletion and deleted by an unattended uninstall** — not chosen by
  @greluc: an override may be shared with another computer, where the lock does not protect it
  while that computer's Spurwerk is not running.
