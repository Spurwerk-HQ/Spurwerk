# ADR-0038 — Media types and the platforms' file-type identifiers of the Project file and packages

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc
- **Date:** 2026-12-20
- **Deciders:** @greluc
- **Related:** O-44 · O-70 · O-74 · O-77 · O-91 · R-NF-13 · R-NF-14 · R-NF-15 · ADR-0005 ·
  ADR-0014 · ADR-0015 · ADR-0017 · ADR-0019 · ADR-0023 · ADR-0024 · ADR-0035 · ADR-0036 ·
  [04](../plan/04-architecture.md) §6, §8, §8.1 · [05](../plan/05-roadmap.md) M0b, M8b ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/media-type-and-file-type-identifiers/docs/research/media-type-and-file-type-identifiers.md)

## Context

ADR-0005 rule 8 leaves the media type of the Project file `.spwk` and its file-type identifiers on
each platform to O-91, before the first installer registers the file type. ADR-0024 rule 3 had
`.spwkpkg` registered with no IANA media type and its platform names chosen in M8b. Every
installer registers both file types (R-NF-13, ADR-0015 rule 2), and a released identifier stays
(ADR-0017 rule 6).

Checked at the sources on 2026-12-20
([findings](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/media-type-and-file-type-identifiers/docs/research/media-type-and-file-type-identifiers.md),
the load-bearing facts read twice):

- **What each platform keys on.**
  - Linux names a file type by its shared-mime-info type, which is a media type.
  - macOS keys on a uniform type identifier (UTI), and Windows on the extension and a ProgID.
  - On macOS and Windows the media type is only an optional tag.
- **Media types.**
  - RFC 6838 (BCP 13) places the public products of non-commercial producers in the vendor tree
    (`vnd.`), registered through expert review. A type built on ZIP there should carry `+zip`
    (§4.2.8, RFC 6839 §3.6).
  - Unregistered `x.` names are strongly discouraged (§3.4), and RFC 6648 advises against new `x-`
    names.
  - RFC 8126 expects an expert's answer within a week to a few weeks. No fee was found.
  - IANA lists no `spurwerk` type and 36 `+zip` types in the vendor tree.
  - Debian Policy §9.7.3 and Microsoft both point to registering with IANA.
- **Linux.**
  - Matching the extension decides first. Magic is a fallback, and it must beat
    `application/zip`'s priority 60.
  - ODF, EPUB and OpenRaster put a stored `mimetype` entry first, with the type at byte 38,
    matched at priority 70. OOXML has no magic.
  - A stored first entry `manifest.json` without an extra field (ADR-0005 rules 1 and 5) starts its
    JSON at byte 43. Magic can therefore match the format ID only if the specification pins where it
    sits, because JSON member order and whitespace are free.
  - A package's manifest may lie anywhere and be compressed (ADR-0024 rule 1), so only its
    extension tells it apart.
  - The Flatpak removes every magic rule, lowers every glob to weight 5 when it exports the MIME
    file, and exports only icons named after the app ID.
- **macOS.**
  - A type must conform to `public.data` for the system to bind files to it, and to
    `public.content` to be shared by AirDrop.
  - What `public.zip-archive` changes in Finder, Archive Utility and Quick Look is not
    documented.
- **Windows.**
  - A ProgID has at most 39 characters, letters, digits and periods, and does not start with a
    digit; Microsoft's form is `[Application].[Component].[Version]`.
  - WiX 7 writes `ProgId`, `Extension` and `Verb` that are not advertised as registry rows under
    `HKEY_CLASSES_ROOT`, which a per-user MSI puts in `HKCU\Software\Classes`.
  - ICE38 gives every per-user component a registry value of its own as key path, and a component
    installs into one folder only.
  - Microsoft advises leaving the extension's default value at uninstall, in case another app has
    taken it over, and calling `SHChangeNotify(SHCNE_ASSOCCHANGED)` after an association changes.
    Whether Windows Installer sends that itself was not verified.

Three statements of the plan did not fit these facts:

- ADR-0035 rule 2, ADR-0015 rule 2 and R-NF-13 had the MSI write "one value" under
  `HKCU\Software\Spurwerk` as the key path of its components.
- R-NF-15 leaves nothing behind at uninstall.
- No document said what sends `SHChangeNotify`, while the MSI holds no custom-action DLL of WiX's
  (ADR-0035 rule 2) and Spurwerk's crates forbid `unsafe`.

One gap appeared while deciding. A pre-release is an MSI product of its own and may be installed
next to a release (ADR-0035 rule 2), so the two must not overwrite or remove each other's
association.

Decided by @greluc on 2026-12-20.

## Decision

1. **Media types.** We will give the Project file `.spwk` the media type
   **`application/vnd.spurwerk.project+zip`** and the package `.spwkpkg` the media type
   **`application/vnd.spurwerk.package+zip`**, both registered with IANA in the vendor tree in one
   submission.
   - In M0b an agent drafts both templates: the Project's from its specification in `docs/spec/`,
     the package's from the envelope of ADR-0024 rule 1 until the package specification exists
     (ADR-0024 rule 11). @greluc submits them and chooses the contact and the change controller.
   - The first installer that registers a type waits for IANA's answer. If the expert asks for
     another name, a new ADR records it before any release carries a name.
   - The media type is the shared-mime-info type on Linux, the extension's `Content Type` on
     Windows and the `public.mime-type` tag on macOS.
2. **Content sniffing.**
   - The Project specification makes the format ID the first member of `manifest.json`, with no
     whitespace before it. Because `manifest.json` is the stored first entry without an extra field
     (ADR-0005 rules 1 and 5), that member starts at byte 43. The specification fixes the member's
     name and the format ID's string in M0b.
   - The Project's shared-mime-info magic, at priority 70, matches `PK\003\004` at 0,
     `manifest.json` at 30 and the bytes of that first member at 43.
   - Readers do not depend on the member order. A file whose manifest starts otherwise is still
     read, but Linux sees it as a plain ZIP when it has lost its extension.
   - Packages have no magic: their extension alone tells them apart.
3. **Linux.**
   - One shared-mime-info file `org.spurwerk.spurwerk.xml`, named after the app ID (ADR-0017
     rule 2), declares both types with their globs `*.spwk` and `*.spwkpkg`, each
     `sub-class-of application/zip`, and the Project's magic of rule 2.
   - The desktop DEB and RPM packages install it into `/usr/share/mime/packages/`, whose triggers
     update the database, and the Flatpak exports it. The AppImage registers nothing (ADR-0015
     rule 4).
   - The desktop file `org.spurwerk.spurwerk.desktop` lists both types in `MimeType=`, and the
     AppStream metadata in `<provides><mediatype>`.
4. **macOS.**
   - The app bundle exports `org.spurwerk.project` and `org.spurwerk.package` in
     `UTExportedTypeDeclarations`, each with its extension and media type as tags. The names belong
     to the formats, not to the app, so other programs can import them.
   - `org.spurwerk.project` conforms to `public.data` and `public.composite-content`, and
     `org.spurwerk.package` to `public.data` and `public.content`. Neither conforms to
     `public.zip-archive`.
   - `CFBundleDocumentTypes` makes Spurwerk the `Owner` of both, as `Editor` of Projects and
     `Viewer` of packages. Both files are flat, so `LSTypeIsPackage` does not apply.
   - What Finder, Quick Look and AirDrop do with them is checked once a Mac is available (O-74).
5. **Windows.**
   - **ProgIDs** `Spurwerk.Project.1` and `Spurwerk.Package.1`, written through WiX's `ProgId`,
     `Extension` and `Verb`, not advertised, under `HKCU\Software\Classes`:
     - the ProgID key with its friendly name, `DefaultIcon` and `shell\open\command`;
     - the extension key with the ProgID as its default value and under `OpenWithProgids`, the
       media type as `Content Type`, and for `.spwk` the `PerceivedType` `Document`;
     - no `MIME\Database` key.
   - **Key paths.** The MSI writes one key `HKCU\Software\Spurwerk` with one value per component,
     each the key path of its component (ICE38, ICE43), and nothing else there. This supersedes
     "one value … as the key path of its components" in ADR-0035 rule 2.
   - **Uninstall.** The MSI removes everything it wrote except the default values of the extension
     keys `.spwk` and `.spwkpkg`, which stay as Microsoft advises. Windows ignores a default value
     that names a removed ProgID.
     - M0b builds the MSI so that exactly these values stay. The leftover check accepts them and
       nothing else of the MSI's.
     - What Explorer records on its own when the user picks an app counts as written by the
       operating system (R-NF-14), and the leftover check names it if it appears.
   - **Pre-releases.** The product `org.spurwerk.spurwerk.prerelease` (ADR-0035 rule 2) registers
     `SpurwerkPrerelease.Project.1` and `SpurwerkPrerelease.Package.1` under the extension keys'
     `OpenWithProgids` only, and its uninstall removes them.
     - It never writes an extension's default value; only a release does. A pre-release thus never
       takes over a release's association or leaves its own behind.
     - Before 1.0.0, when only pre-releases exist, no default value is written. M0b checks what
       Windows then does on a double-click.
   - **Refreshing the shell.** M0b checks on Windows whether Windows Installer refreshes the shell
     after the MSI writes or removes the associations.
     - If it does not, the shared `PATH` helper (ADR-0035 rule 2, ADR-0036) gets a second mode: a
       custom action after install and uninstall that calls `SHChangeNotify(SHCNE_ASSOCCHANGED)`.
     - Its `unsafe` call stays in that crate, reviewed like the first. Spurwerk's own crates stay
       free of `unsafe`, and p4kx need not use the mode.
6. **Icons.** Each file type gets an icon from the design system, with the app icon (O-77). On
   Linux the icons carry names that begin with the app ID `org.spurwerk.spurwerk`, and the MIME
   file names them as `generic-icon`, so that the Flatpak exports them; M0b checks this.
7. **When the types are registered.**
   - Every installer registers `.spwk` from its first release in M0b, once IANA has answered.
   - It registers `.spwkpkg` from M8b, when the app installs packages (ADR-0024 rule 3, 05 M8b).
   - This supersedes the last sentence of ADR-0024 rule 3: `.spwkpkg` is registered with IANA,
     and its platform names are the ones above.
   - Every identifier of this ADR stays once a release carries it (ADR-0017 rule 6).

## Consequences

- IANA reserves both names before any release carries them. The contact and the change
  controller become public, and the first installer waits up to a few weeks for the expert.
- Linux recognises a Project without its extension only in the DEB and RPM packages; in the
  Flatpak, and for every package, the extension decides.
- The Project's writer must keep the format ID first, and the specification says so. A writer of
  others that does not still writes a valid file.
- The MSI writes several values under `HKCU\Software\Spurwerk`, one per component. Its uninstall
  removes them, but leaves the extensions' default values, which the user guide names.
- A release and a pre-release installed side by side never break each other's association: the
  release opens a file on a double-click, the pre-release is offered under "Open with".
- The `PATH` helper in @greluc's repository may gain a second mode with one more `unsafe` call,
  outside Spurwerk.
- The macOS behaviour stays unverified until a Mac is available.
- ADR-0024 called an IANA registration for packages "little gain on the desktop". The same holds
  for `.spwk`, and one submission covers both.

## Alternatives considered

- **The same `vnd.` names, never registered** — no process, but RFC 6838 says nothing about
  unregistered `vnd.` names, and Debian and Microsoft advise registering.
- **The personal tree (`prs.`)** — the same review, but a person as change controller. RFC 6838
  places non-commercial public products in the vendor tree as well.
- **An `x-` name** — common in shared-mime-info, but RFC 6648 advises against new `x-` names, and a
  later registered name means an alias.
- **A stored `mimetype` entry first, as ODF and EPUB** — proven, but it supersedes ADR-0005 rules
  1 and 4 and writes the media type into every file for good.
- **The extension only, as OOXML** — nothing to pin, but a Project without its extension is a
  plain ZIP everywhere.
- **Conformance to `public.zip-archive` as well** — true of the container, but its effects in
  Finder, Archive Utility and Quick Look are undocumented and untested.
- **UTIs under the app ID** (`org.spurwerk.spurwerk.project`) — ties the formats to one program.
- **ProgIDs in reverse-DNS form** (`org.spurwerk.project`) — one string per type on two platforms,
  but no version part and unlike Windows convention.
- **One component with one value** — keeps the old wording, but a component cannot span folders,
  and the bundled user guide (ADR-0019) has many.
- **Removing the extensions' default values at uninstall** — nothing would remain (R-NF-15 as it
  read), but another app's default for the extension would be removed too. @greluc followed
  Microsoft.
- **Not sending `SHChangeNotify`** — Explorer may show the association only after a restart.
- **Sending it from the app at first start** — needs `unsafe` in Spurwerk's crates, and nothing
  would send it at uninstall.
- **Pre-releases registered like releases** — the product installed last wins, and uninstalling a
  pre-release leaves a default value that names its removed ProgID.
- **No file types for pre-releases** — testers would open every file from inside the app.
- **`.spwkpkg` left to M8b** — ADR-0024 rule 3 as written. The facts were fresh, and the names
  belong to the same scheme.
