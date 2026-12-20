# Media type and platform file-type identifiers of `.spwk` and `.spwkpkg` (O-91)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/151; kept on a research branch, never merged. Last reviewed: 2026-12-20.

## Question

From the ticket: which names do the Project file `.spwk` and the package `.spwkpkg` need on each
platform, and what do the rules at their sources allow? In detail:

1. **Media type:** the vendor tree of RFC 6838 with the `+zip` suffix of RFC 6839, registration with
   IANA (form, reviewer, duration, cost, unregistered `vnd.` names), the personal tree `prs.`, an
   `x-` name after RFC 6648, any existing `spurwerk` entry, examples of registered `+zip` vendor
   types.
2. **Linux:** shared-mime-info (globs, weights, `sub-class-of`, magic, `generic-icon`, how a
   ZIP-based type wins over `application/zip`); how ODF, EPUB, OOXML, OpenRaster and Krita are
   told apart; whether a first entry `manifest.json` can carry the magic or whether the container
   needs a marker entry such as `mimetype`.
3. **macOS:** an exported uniform type identifier under `org.spurwerk.`, its naming rules, its
   conformance and what each choice does; `CFBundleDocumentTypes` with `LSHandlerRank`; flat file
   or package.
4. **Windows:** ProgID naming, per-user registration, `Content Type` and `PerceivedType`, how WiX
   Toolset 7 authors the association in a per-user MSI, and any conflict with ADR-0035 rule 2 and
   R-NF-13.
5. **Linux packages:** where the MIME XML and the desktop file's `MimeType=` go in the Flatpak,
   the AppImage, the DEB and the RPM package, and AppStream's `<provides><mediatype>`.

Repository context read on 2026-12-20: ADR-0005 (accepted, branch `claude/adr-0005`) rules 1, 4,
5 and 8; ADR-0024 rules 1 and 3; ADR-0035 rule 2; ADR-0014 rule 3; ADR-0015 rules 2 to 4;
ADR-0017; ADR-0037; R-NF-13 and R-NF-15; O-91.

## Answer

- **What each platform needs.** Only Linux makes a media-type string mandatory: the
  shared-mime-info type name *is* a media type, and the desktop file and AppStream refer to it.
  macOS identifies files by a uniform type identifier (UTI) that it maps from the extension; a MIME
  type is an optional tag. Windows identifies files by the extension and a ProgID; a media type is
  an optional `Content Type` value. So O-91 needs: one media-type string per file type, one UTI per
  file type, one ProgID per file type, and a decision on content sniffing.
- **Media type.** RFC 6838 offers the vendor tree (`vnd.`, expert review, for publicly available
  products, where non-commercial producers "can quite appropriately" register), the personal tree
  (`prs.`, expert review, meant for experimental or non-commercial products) and the unregistered
  `x.` tree, whose use it "strongly" discourages; `x-` names belong to no tree, and RFC 6648 says new
  names should not use an `X-` prefix. A registered type that uses ZIP SHOULD carry `+zip`
  (RFC 6838 §4.2.8). RFC 6838 does not say whether a `vnd.` name may be used without registering
  it. IANA's registry has no `spurwerk` entry and dozens of `vnd.…+zip` types. Debian Policy §9.7.3
  and Microsoft both point to registering with IANA; Debian also allows a shared-mime-info file for
  a format that one application writes and reads. No primary source read states a fee; RFC 8126
  expects an expert to answer within a week for a simple request and a few weeks for a complex one.
  Registering publishes a contact and a change controller (which can be an organisation).
- **Content sniffing on Linux.** ODF, EPUB, OpenRaster and Krita put a stored `mimetype` entry
  first, so the type string sits at byte 38; shared-mime-info matches it with priority 70 (Krita
  60) against `application/zip`'s 60. OOXML has no magic at all and relies on its glob. A first
  entry `manifest.json` puts its name at byte 30 and its data at byte 43 when its local header has
  no extra field, which ADR-0005 rule 5 already ensures for a small manifest (inference). A magic
  rule can then match the format ID inside the manifest, but only if the specification pins where
  that ID sits, because JSON member order and whitespace are free. A rule on `manifest.json` alone
  would also match the Collection and other formats. `.spwkpkg` cannot be sniffed under ADR-0024
  rule 1 (manifest anywhere, Deflate allowed). The Flatpak strips every magic rule and sets every
  glob to weight 5 when it exports the MIME file, so magic helps only the DEB and RPM packages.
- **macOS.** An exported UTI such as `org.spurwerk.project`; it must conform to `public.data` to be
  bound to files, and to `public.content` to be shared by AirDrop. Adding `public.zip-archive`
  declares it a ZIP; what Finder, Archive Utility, Quick Look and Spotlight then do is not
  documented (unverified). `LSTypeIsPackage` does not apply: the file is flat.
- **Windows.** A ProgID of letters, digits and periods, at most 39 characters, for example
  `Spurwerk.Project.1`. WiX 7 writes non-advertised `ProgId`, `Extension`, `Verb` and `MIME` as
  registry rows under `HKEY_CLASSES_ROOT`, which a per-user installation puts under
  `HKCU\Software\Classes`. ICE38 needs a key path under `HKCU` for every component installed in the
  user profile, and each component's key path must be its own registry row, which strains the
  wording "one value … as the key path of its components".
- **Linux packages.** The DEB and RPM packages install `/usr/share/mime/packages/<name>.xml` and the
  desktop file; Debian's and CentOS Stream 10's triggers run `update-mime-database` and
  `update-desktop-database`, so no maintainer script is needed (inference). The Flatpak exports a
  MIME file named after its app ID. The AppImage registers nothing. AppStream 1.2 lists the types as
  `<provides><mediatype>`.
- **Decision space.** The choices are independent: the media-type form (registered `vnd.`,
  unregistered `vnd.`, `prs.`, `x-`), the sniffing mechanism (manifest-based magic, a `mimetype`
  marker, or glob only), the UTI conformance and the ProgID form. See "Options for Spurwerk".

## Findings

### 1. Media type

**Trees (RFC 6838, BCP 13, January 2013, updated by RFC 9694).**

- **Vendor tree (§3.2):** for media types of publicly available products; industry consortia and
  non-commercial entities that are not standards bodies "can quite appropriately" register here.
  Anyone who needs to interchange files of a product may register; the name is
  `vnd.` followed by a well-known producer name or an IANA-approved producer name plus a product
  designation (`vnd.bigcompany.funnypictures`). The registration "properly belongs" to the
  producer. Submissions go directly to IANA for Expert Review; posting to the review list first is
  encouraged, not required. §3.2 does not say whether a `vnd.` name may be used without being
  registered.
- **Personal tree (§3.3):** `prs.`, for types created experimentally or for products that are not
  distributed commercially; the change controller is the registrant or whoever they transfer it to.
  Same Expert Review.
- **Unregistered tree (§3.4):** `x.` names cannot be registered and need the agreement of the
  parties exchanging them; their use is "strongly discouraged". Names beginning `x-` are no longer
  members of this tree (citing RFC 6648).
- **Names (§4.2):** case-insensitive; first character a letter or digit, then letters, digits and
  `! # $ & - ^ _ . +`; at most 127 characters, SHOULD be at most 64. Text after the last `+` is a
  structured-syntax suffix.
- **Suffix (§4.2.8):** a type that uses a named structured syntax SHOULD use its registered
  `+suffix`; a type MUST NOT carry a suffix for a syntax it does not use; unregistered suffixes
  SHOULD NOT be used.
- **Security (§4.6):** vendor and personal entries may state that the security issues "have not
  been assessed", but no entry may claim there are none; known risks MUST be named, and the entry
  SHOULD say whether compression is used.
- **Publication (§4.10, §4.4):** RFC publication is not required for vendor or personal types; the
  specification may or may not be public. Magic numbers, file extensions and Macintosh type codes
  are optional additional information (§4.12).
- **Changes (§5.5):** a type is never deleted, only marked obsolete; its owner can transfer it by
  notifying IANA.
- **RFC 9694** (BCP 13, March 2025) changes only the rules for new top-level types; the trees and
  suffixes are untouched.
- **draft-ietf-mediaman-6838bis-10** (9 September 2026, in WG Last Call, would obsolete RFC 6838
  and RFC 9694) keeps the vendor, personal and `x.` trees as they are, makes community review a MUST
  for the standards tree only, allows a single `+` per name, and lists "+zip" among appropriate
  uses of suffixes. It is a draft and may change.

**The `+zip` suffix (RFC 6839 §3.6, January 2013).** It may be used with any type whose
representation follows `application/zip`; it references APPNOTE; fragment identifiers follow those
of `application/zip`, of which none are defined; each `+zip` type may add security
considerations. IANA's Structured Syntax Suffixes registry (last updated 2026-06-25, Expert Review)
lists `+zip` since 2012-11-27, together with 23 other suffixes, `+zstd` and `+json` among them.

**`x-` names (RFC 6648, BCP 178, June 2012).** Creators of new parameters SHOULD NOT prefix them
with `X-` or similar; the BCP changes no registration procedure in force (§6). RFC 6838 §3.4
applies it to media types as above. shared-mime-info itself still uses unregistered `x-` names, for
example `application/x-krita` and `application/x-modrinth-modpack+zip` (section 2).

**Registration with IANA.**

- **Form** (`iana.org/form/media-types`, read 2026-12-20): name and e-mail of the applicant; type;
  tree (vendor, standards or personal) and subtype; required and optional parameters; encoding
  (7-bit, 8-bit, binary or framed); security considerations ("saying there are none" is
  unacceptable); interoperability; published specification; applications; fragment identifiers;
  restrictions; provisional (vendor and personal: No); deprecated aliases; magic numbers; file
  extensions; Macintosh type codes; OIDs; intended usage (COMMON, LIMITED USE, OBSOLETE); contact
  person; author and change controller. The form says nothing about duration or cost.
- **Reviewers:** the registry header names Expert Review for the vendor and personal trees, with the
  experts Alexey Melnikov, Darrel Miller and Murray Kucherawy (registry last updated 2026-12-17).
- **Duration:** RFC 8126 §5.3 expects a designated expert to respond "normally within a week for
  simple requests to a few weeks for more complex ones". Actual durations were not found
  (unverified).
- **Cost:** none of the sources read mentions a fee (unverified either way).
- **What becomes public:** each registry entry links a contact; the registry's contact table lists
  names with an e-mail or web address. Organisations appear as contacts and change controllers, for
  example the W3C and the Apache Arrow PMC. The template of `application/vnd.eln+zip` (registered
  2023-02-08) shows a vendor `+zip` registration: binary encoding, ZIP's security concerns, magic
  number `50 4B 03 04`, extension `.eln`, a person as contact and a consortium as change controller.

**The registry on 2026-12-20.** `application.csv` was read in full: no subtype contains
`spurwerk`, `spurw` or `spwk`. Registered `+zip` types include `vnd.comicbook+zip`,
`vnd.familysearch.gedcom+zip`, `vnd.fiduswriter+zip`, `vnd.gov.sk.e-form+zip`,
`vnd.imagemeter.folder+zip`, `vnd.keyman.kmp+zip`, `vnd.logipipe.circuit+zip`,
`vnd.maxar.archive.3tz+zip`, `vnd.eln+zip` and `vnd.portableweb+zip` in the vendor tree,
`prs.hpub+zip` and `prs.ktb+zip` in the personal tree, and `epub+zip`, `lpf+zip` and
`vec-package+zip` in the standards tree.

**Other sources that point to IANA.**

- Debian Policy 4.7.4.1 §9.7.3: extensions and magic patterns of new types "should be registered" to
  IANA, from where they reach shared-mime-info, `media-types` and `file`; for files "produced and
  read by a single application" a package may instead install a shared-mime-info XML file in
  `/usr/share/mime/packages`.
- Microsoft Learn, "How to Choose a File Type Extension" (2025-03-11): check IANA's registry for the
  extension, and define a MIME type for a new public file type and register it with IANA.
- The shared-mime-info specification names no naming rule; it mentions a "temporary vendor
  mime-type" replaced by "an official IANA mime-type" only as a use of aliases (§2.11).

### 2. Linux: shared-mime-info

**Specification** (Shared MIME-info Database 0.21, 2018-10-02, `ar01s02.html`):

- **Package file (§2.1):** each application installs one XML file, named after the application,
  into a `packages` folder of a MIME directory, and MUST run `update-mime-database` after
  installing, changing or removing it.
- **Globs (§2.2, §2.12):** `<glob pattern>` with an optional `weight`, default 50, at most 100.
  Globs are matched case-insensitively unless `case-sensitive` is true.
- **Magic (§2.2):** `<magic priority>`, default 50, at most 100, low for generic and high for
  specific types. `<match>` has `type` (`string`, `byte`, `big16` …), `offset` (a number, or a range
  `start:end`, inclusive), `value` and an optional `mask`. Nested matches must all hold (AND);
  siblings are alternatives (OR).
- **Subclassing (§2.11):** `<sub-class-of type>`; the spec's own example is that JAR files are also
  `application/zip` files.
- **Icons (§2.2):** the icon of a type is derived from its name by turning `/` into `-`; the `icon`
  element is honoured only in the user override database. `<generic-icon name>` names a category
  icon (Icon Naming Specification) used when no specific icon exists; without it, the top-level
  type plus `-x-generic` is used.
- **Checking order (§2.12):** an explicit type (HTTP header, extended attribute) first; then globs,
  keeping only the highest weight and, among equal weights, the longest pattern; if they agree, that
  type wins. If globs fail or conflict, magic sniffing runs; if a glob type equals or is a subclass
  of the magic result, the glob type wins; otherwise the highest-weight glob wins.
- **Security (§2.16):** a type is a guess; an application MUST NOT trust a file because of its type.

**How a ZIP-based type wins over `application/zip`** (from §2.12 and the database below):

- With its extension, the file matches only the type's own glob (`*.spwk`), so the glob decides
  and no magic runs.
- Without an extension, or with conflicting globs, magic decides: `application/zip` matches
  `PK\003\004` at offset 0 with priority 60, so a specific rule needs a higher priority (ODF, EPUB
  and OpenRaster use 70). The spec does not say how equal priorities are resolved (Krita uses 60).
- When globs conflict and magic runs, `sub-class-of application/zip` lets a file named `*.spwk`
  whose content sniffs only as ZIP keep the specific type (§2.12 step 4). The MIME applications specification (1.0.1) builds the list of
  applications "from the most specific to the least specific" type, so archive managers would be
  offered after Spurwerk (inference).

**Comparable formats in shared-mime-info 2.4** (`data/freedesktop.org.xml.in` of the 2.4 release,
read in Debian's source package 2.4-5, because the upstream repository was not reachable):

| Type | Glob | `sub-class-of` | `generic-icon` | Magic |
|---|---|---|---|---|
| `application/zip` | `*.zip`, `*.zipx` | – | `package-x-generic` | priority 60: `PK\003\004` at 0 |
| `application/vnd.oasis.opendocument.text` (and the other ODF types) | `*.odt` | `application/zip` | `x-office-document` | priority 70: `PK\003\004` at 0, and `mimetype` at 30, and the type string at 38 |
| `application/epub+zip` | `*.epub` | `application/zip` | `x-office-document` | priority 70: as ODF, type string at 38 or at 43 |
| `image/openraster` | `*.ora` | `application/zip` | – | priority 70: as ODF, type string at 38 |
| `application/x-krita` | `*.kra`, `*.krz` | – | `x-office-document` | priority 60: a gzip branch (`KOffice` at 10), or `PK\003\004` at 0, `mimetype` at 30, type string at 38, 42 or 63 |
| `application/vnd.openxmlformats-officedocument.wordprocessingml.document` (and the other OOXML types) | `*.docx` | `application/zip` | `x-office-document` | none |
| `application/x-modrinth-modpack+zip` | `*.mrpack` | `application/zip` | `package-x-generic` | none |

- A comment in the Krita entry says the offset of its type string depends on the ZIP library and
  on 32- or 64-bit ZIP, which is why it lists three offsets. No comment explains EPUB's second
  offset 43 (unverified).
- **Why 38:** ODF 1.4 Part 2 §3.3 (OASIS Standard, 2025-10-06; ODF 1.3 §3.3 says the same) requires
  the `mimetype` file to be the first entry, uncompressed and without an extra field in its header,
  and gives the offsets: `PK` at 0, the name at 30, the type at 38. EPUB 3.3 §4.3.3 (W3C
  Recommendation, 2026-01-13) has the same rules: first entry, US-ASCII `application/epub+zip`, no
  padding or BOM, not compressed, not encrypted, no extra field. §4.3.2 allows only stored and
  Deflate entries, and ZIP64 only where the content needs it.

**The ZIP local file header** (APPNOTE.TXT 6.3.11, §4.3.7): signature (4 bytes), version (2), flags
(2), method (2), time (2), date (2), CRC-32 (4), compressed size (4), uncompressed size (4), name
length (2), extra-field length (2), then the name. The first entry's name therefore starts at byte
30, and its data at 30 plus the name length plus the extra-field length. The ZIP64 extended
information field appears in a local header only where a size needs it, and then holds both sizes
(§4.5.3, §4.3.9.2).

**Can `manifest.json` carry the magic?**

- Under ADR-0005 rules 1 and 5 the first entry is the stored `manifest.json` (13 bytes of name), and
  only the ZIP64 field may appear as an extra field, where a size needs it. A manifest is far below
  4 GiB, so its local header has no extra field and its JSON starts at byte 43 (inference from
  APPNOTE and ADR-0005).
- A rule `PK\003\004` at 0, and `manifest.json` at 30, identifies only "a ZIP whose first entry is
  `manifest.json`". The Collection reuses the container (ADR-0023 rule 1), and other formats may use
  the same name, so the rule must also match the format ID inside the manifest.
- JSON object members are unordered and whitespace around structural characters is free
  (RFC 8259 §1, §2, §4). A fixed offset such as `{"format":"<id>"` at 43 therefore needs the
  specification to fix the first member and its spelling. A range offset (for example
  `43:<43 + n>`) only needs the ID to appear within the first *n* bytes, which the specification
  would also have to promise (inference).
- The format ID need not equal the media type, so the media type could change without changing
  files (inference).
- `.spwkpkg` (ADR-0024 rule 1) has `manifest.json` "at its root", not necessarily first, and
  allows Deflate; no fixed-offset magic is possible unless the package profile also puts a stored
  manifest (or a marker) first (inference).

**A `mimetype` marker** in the ODF and EPUB style would put the media type at byte 38 and match the
pattern that shared-mime-info already uses for ODF, EPUB and OpenRaster. Under ADR-0005 it would
replace `manifest.json` as the first entry (rule 1), and the reader would have to accept or name
the entry (rule 4). Every file would carry the media-type string, so the type would have to be
final before the first file is written (inference).

### 3. macOS: uniform type identifiers

**Declaring the type** (Apple, "Defining file and data types for your app"; read as the page's
documentation data):

- An app that is "the canonical source" of a type exports it in `UTExportedTypeDeclarations`;
  imported declarations are for types others define. An exported declaration takes precedence over
  an imported one.
- Identifiers are unique, in reverse-DNS form, and use only `A–Z a–z 0–9 - .`; the prefixes
  `public`, `dyn` and `com.apple` are reserved. The archived "Uniform Type Identifier Concepts"
  (2015-10-21) adds that only Apple can declare `public.` identifiers and that an underscore, colon
  or space makes an identifier invalid without an error at the API.
- Only `UTTypeIdentifier` is required; `UTTypeConformsTo`, `UTTypeDescription`,
  `UTTypeReferenceURL`, `UTTypeTagSpecification` and the icon keys are optional.
- `UTTypeTagSpecification` is a dictionary of tag classes: `public.filename-extension` (without the
  leading period) and `public.mime-type`.

**Conformance:**

- A document type should conform to `public.data` or `com.apple.package` so that the Finder or the
  Files app can represent it; otherwise "the system can't tell" whether an item on disk has the
  type (current article; also the archived "Declaring
  New Uniform Type Identifiers", 2015-10-21). `UTType.content` adds that file types must conform to
  `public.data` or `com.apple.package` "for the system to bind documents to them".
- A document type should conform to `public.content`, directly or through a subtype, so that users
  can share it by AirDrop; "Conform your type to the most specific subtype applicable".
- `public.composite-content` is "content format supporting mixed embedded content" and conforms to
  `public.content`.
- `public.zip-archive` (`UTType.zip`, macOS 11 and later) conforms to `public.data` and
  `public.archive`. The archived list of system-declared identifiers (2009-11-17) names the ZIP
  type `com.pkware.zip-archive`, conforming to `public.data` and `public.archive`, with the tags
  `.zip` and `application/zip`. Whether current macOS still declares `com.pkware.zip-archive` was
  not verified.
- `public.archive` is a base type "for an archive of files and directories".
- Conformance is inherited ("all instances of type A are also instances of type B"), and an app
  that opens a parent type treats subtypes as openable, as text editors do with HTML (Concepts).
  Functional conformance helps Spotlight, which associates named attributes with functional types.

**What each choice does in the system:**

| Conformance of `org.spurwerk.project` | What the sources say | Unverified |
|---|---|---|
| `public.data` | Required for the system to bind files to the type | – |
| `+ public.content` or `public.composite-content` | AirDrop sharing; the type is user content | Effect on Finder's "Kind" and on Spotlight without an importer |
| `+ public.zip-archive` | The type is a ZIP archive; apps that open ZIP archives may treat it as openable (inference from Concepts) | Whether Archive Utility appears in "Open With" or opens it on double-click when Spurwerk is not installed; whether Quick Look shows the archive's contents |
| `+ public.archive` only | A functional archive without the ZIP physical type | Same as above |

- **Quick Look** finds a generator by the document's content-type UTI, first in the bundle of the
  associated application, then in `~/Library/QuickLook`, `/Library/QuickLook` and
  `/System/Library/QuickLook` (archived Quick Look Programming Guide, 2013-12-16). Whether it falls
  back to the generator of a parent type is not documented there (unverified).
- **Spotlight** binds importers to UTIs, one importer per UTI, and no importer can override an
  Apple type (archived "Extracting Metadata from Files", 2013-08-08). A fallback to the importer of a
  parent type is not documented (unverified).

**Document types (`CFBundleDocumentTypes`):**

- Each entry carries `CFBundleTypeName`, `CFBundleTypeRole` (`Editor`, `Viewer`, `Shell`,
  `QLGenerator`, `None`; default `None`), `LSHandlerRank` (`Owner`, `Default`, `Alternate`, `None`),
  `LSItemContentTypes` (the UTIs) and `LSTypeIsPackage`.
- The current pages list the values without meanings. The archived Information Property List Key
  Reference (2018-06-04) gives them:
  - `Owner`: the app is the primary creator of the type;
  - `Default`: an opener, also used when no rank is given;
  - `Alternate`: a secondary viewer;
  - `None`: never chosen to open the type, but it accepts drops.
  - The precedence is `Owner`, `Default`, `Alternate`.
- `LSItemContentTypes` takes precedence over the deprecated `CFBundleTypeExtensions` and
  `CFBundleTypeMIMETypes`.
- `LSTypeIsPackage` says whether the document is a bundle directory shown as a file; it is ignored
  when `LSItemContentTypes` is present. Both Spurwerk files are flat ZIP files, so the UTI conforms
  to `public.data`, not `com.apple.package` (inference).

### 4. Windows: ProgID and the MSI

**ProgID** (Microsoft Learn, "Programmatic Identifiers", 2025-03-11; "ProgID Key", 2025-04-15):

- Format `[Vendor or Application].[Component].[Version]`, periods, no spaces; the version is
  optional but "strongly recommended". `CurVer` and version-independent ProgIDs are for
  side-by-side versions only and should otherwise be avoided.
- The COM rules for ProgIDs: at most 39 characters, no punctuation except periods (no hyphen or
  underscore), not starting with a digit.
- A ProgID key holds a friendly name as its default value and in `FriendlyTypeName` (an indirect
  string `@file,-id`), `DefaultIcon`, `shell\open\command`, and optionally `EditFlags`, `InfoTip`,
  `AppUserModelID`.
- An application defines one ProgID per file type it handles ("How to Register a File Type for a
  New Application", 2025-03-11).

**The extension key** ("File Types", 2025-04-15):

- `HKEY_CLASSES_ROOT\.ext` holds the ProgID as its default value, `Content Type` (the MIME type),
  `PerceivedType`, and `OpenWithProgids` (alternative ProgIDs; whoever takes over the default
  should add an entry there).
- `HKEY_CLASSES_ROOT` merges `HKCU\Software\Classes` and `HKLM\Software\Classes`; a registration
  visible to the current user only goes under `HKCU\Software\Classes`.
- After creating or changing an association, call `SHChangeNotify` with `SHCNE_ASSOCCHANGED`, or the
  shell may not notice it until a restart.
- At uninstall the ProgID is removed, but the extension's default value should be left in place,
  because another application may have taken it over; Windows ignores a default that names an
  unregistered ProgID.
- **PerceivedType** ("Perceived Types", 2025-03-11): `Folder`, `Text`, `Image`, `Audio`, `Video`,
  `Compressed`, `Document`, `System`, `Application`, `Gamemedia`, `Contacts`. A type should get one
  "whenever there is one that is appropriate"; it drives, for example, the folder view.
- **Default Programs** (2025-04-15, not applicable to Windows 10 as written) is meant for shared
  public types; applications with their own file types do not typically use it.

**Windows Installer:**

- Registry table (2026-11-12): root `0` (`HKEY_CLASSES_ROOT`) is written to `HKCU\Software\Classes`
  in a per-user installation and to `HKLM\Software\Classes` in a per-machine one; root `-1` follows
  the installation type.
- ICE38 (2025-03-11): a component installed under the user profile must have a registry key path
  under `HKCU`, and the key-path registry entry must belong to that same component.
- The Extension and MIME tables serve advertisement (`RegisterExtensionInfo`,
  `RegisterMIMEInfo`); a non-advertised association uses Registry rows instead (see WiX below).

**WiX Toolset 7** (schema pages at docs.firegiant.com, which cover WiX 4 to 7; compiler source at
tag `v7.0.1`, 2026-10-26):

- `ProgId` (parent `Component` or `Class`), `Extension` (parent `ProgId` or `Component`; `Id`
  without the period, `ContentType`, `Advertise` default `no`), `Verb` (parent `Extension`;
  `Command`, `Argument`, and `TargetFile` or `TargetProperty` when not advertised) and `MIME`
  (parent `Extension`; `ContentType`, `Default`, `Class`).
- Not advertised, the compiler turns them into Registry rows with root `ClassesRoot`:
  - the ProgID's default value and `DefaultIcon`;
  - `.<ext>` with the ProgID as default value and, if a content type is given, its `Content Type`;
  - `<ProgID>\shell\<verb>` and `\command`;
  - for `MIME`, `MIME\Database\Content Type\<type>` with `Extension`.
- `PerceivedType` and `OpenWithProgids` have no attribute and would be `RegistryValue` elements
  (inference from the schema).
- In the per-user MSI of ADR-0035 these rows land in `HKCU\Software\Classes` (inference from the
  Registry table rule).
- Whether ICE38 accepts a `HKEY_CLASSES_ROOT` row as a key path in a per-user package was not
  verified; its documented fixes use roots `-1` or `1`.
- Whether Windows Installer calls `SHChangeNotify` itself after writing these rows was not
  verified; ADR-0035 rule 2 forbids WiX's custom-action DLLs, so the PATH helper, another EXE
  custom action or the app would have to send it if Windows Installer does not.

**Conflict with the plan's wording:**

- ADR-0035 rule 2, ADR-0015 rule 2 and R-NF-13 say the MSI writes "one value under
  `HKCU\Software\Spurwerk` as the key path of its components".
- Under ICE38 each component's key path is a registry entry of its own. One value can therefore be
  the key path of one component only.
- The file associations either sit in the component that already owns that value, or each further
  component needs a value of its own (inference).
- The association itself writes keys under `HKCU\Software\Classes`, which R-NF-13 covers as "file
  types". The optional `MIME\Database` key and `OpenWithProgids` are further entries that the
  requirement does not name.
- Microsoft advises leaving `.ext`'s default value at uninstall, while R-NF-15 requires that no
  registry entry remain; Windows Installer removes the values its Registry rows wrote (Registry
  table, `RemoveRegistryValues`).

### 5. Linux packages

**Flatpak** (docs.flatpak.org "Conventions", `latest`; source at commit `7f83d9ed98` of 2026-12-03,
latest release 1.18.6 of 2026-11-24):

- `flatpak build-finish` exports `share/applications`, `share/mime/packages`, `share/icons`,
  `share/metainfo` and a few others.
- A MIME file goes to `${FLATPAK_DEST}/share/mime/packages/$NAME.xml`, where `$NAME` is the app ID
  or a subname (`$FLATPAK_ID.foo`, `$FLATPAK_ID-foo`); `$FLATPAK_ID-mime.xml` is common.
- The docs warn that Flatpak "may rewrite" MIME files. The source (`rewrite_mime_xml` in
  `common/flatpak-dir.c`) removes every `<magic>` element and sets every glob to weight 5 on export,
  so that apps cannot override system types.
- The desktop file is exported when named `$FLATPAK_ID.desktop`, and its `Exec=` is rewritten to
  `flatpak run`. Icons are exported only when their name is the app ID or a subname of it.
- Flatpak's triggers run `update-mime-database` and `update-desktop-database` on the exports
  directory.
- For Spurwerk this means:
  - files are recognised by glob only, at weight 5 (inference);
  - an icon named after the media type (for example `application-vnd.spurwerk.project+zip`) is not
    exported, but a `generic-icon` whose name starts with `org.spurwerk.spurwerk` is, because the
    rewrite keeps `generic-icon` (inference).

**AppImage:** the AppImage is the portable version and registers nothing (ADR-0015 rule 4, R-NF-13).
No source was needed.

**DEB** (Debian Policy 4.7.4.1 §9.7; Debian 13 sources):

- The desktop entry in `/usr/share/applications` lists the types in `MimeType=` (§9.7.1). A package
  with a desktop entry installs no mailcap entry for the same program (§9.7.2).
- The shared-mime-info XML goes to `/usr/share/mime/packages` (§9.7.3).
- `shared-mime-info` 2.4-5 declares `interest-noawait /usr/share/mime/packages`, and its `postinst`
  runs `update-mime-database /usr/share/mime` when triggered.
- `desktop-file-utils` 0.28-1 declares `interest-noawait /usr/share/applications` and runs
  `update-desktop-database`.
- The DEB therefore needs no maintainer script for either (inference).

**RPM** (Enterprise Linux 10):

- Fedora's Packaging Guidelines on scriptlets were not reached (bot check, see below).
- CentOS Stream 10's `shared-mime-info.spec` (version 2.3, branch `c10s`) has `%transfiletriggerin`
  and `%transfiletriggerpostun` on `%{_datadir}/mime` that run `update-mime-database -n`.
- Its `desktop-file-utils.spec` (0.26) does the same on `%{_datadir}/applications` with
  `update-desktop-database`.
- A package that installs into those folders thus needs no scriptlet (inference). Rocky Linux 10's
  own spec files were not read.

**Desktop entry and AppStream:**

- `MimeType=` lists the types an application can open with its `Exec` command, without any priority
  (Desktop Entry Specification 1.5, 2020-04-27).
- AppStream 1.2 lists them as `<provides><mediatype>…</mediatype></provides>`. The older
  `<mimetypes>` tag is deprecated, and generators may take the types from the desktop file named as
  launchable.
- Fedora's rules as summarised in ADR-0037 ask for the metainfo in `%{_metainfodir}`, named like the
  desktop entry.

## Options for Spurwerk

None of these is decided here. Names are examples.

**Media-type form** (applies to the shared-mime-info type, the Windows `Content Type`, the macOS
`public.mime-type` tag and AppStream):

| Option | Example for `.spwk` / `.spwkpkg` | Consequences |
|---|---|---|
| A. Registered vendor tree | `application/vnd.spurwerk.project+zip` / `application/vnd.spurwerk.package+zip` | Follows RFC 6838 §4.2.8, Debian Policy §9.7.3 and Microsoft's advice; IANA reserves the names. Needs a template with security considerations and expert review (a week to a few weeks expected); publishes a contact and a change controller, which can be the organisation. For `.spwkpkg` it contradicts ADR-0024 rule 3, which needs a new ADR; registering only `.spwk` is possible. The expert may ask for another name, so a name shipped before approval might have to change (inference). |
| B. Unregistered vendor tree | the same strings, not registered | No process; the name fits a later registration. RFC 6838 does not address it; it gives unregistered use to the `x.` tree, whose use it strongly discourages, and nothing stops another registrant taking `vnd.spurwerk` (inference). |
| C. Personal tree | `application/prs.spurwerk-project+zip` | Fits "not distributed commercially"; same expert review as A; the change controller is a person unless transferred. RFC 6838 §3.2 places non-commercial producers of public products in the vendor tree as well, so being non-commercial does not by itself call for `prs.`. |
| D. `x-` name | `application/x-spurwerk-project` (with or without `+zip`) | Common in shared-mime-info (Krita, Modrinth). RFC 6648 says new names SHOULD NOT use it, and it belongs to no tree; a later IANA registration under a `vnd.` name means an alias on Linux. |

**Content sniffing on Linux:**

| Option | Consequences |
|---|---|
| M1. Magic on `manifest.json` and the format ID | No change to the container. The specification must pin that `manifest.json` is first, stored and without an extra field (already true under ADR-0005), and where the format ID sits in its first bytes. The media type can change without touching files. Works for the DEB and RPM packages only; the Flatpak removes it. |
| M2. A `mimetype` marker as first entry | The proven ODF and EPUB pattern at byte 38, readable by any tool that knows it. Changes ADR-0005 rules 1 and 4, adds an entry to every file, and fixes the media-type string in every file. Same Flatpak limit. |
| M3. Glob only | Like OOXML in shared-mime-info: no change to the format. A Project without its extension is seen as `application/zip`, as it is anyway in the Flatpak. For `.spwkpkg` this is the only option under ADR-0024 rule 1. |

**macOS conformance:**

| Option | Consequences |
|---|---|
| U1. `public.data` and `public.composite-content` (or `public.content`) | A document type that can be bound to files and shared by AirDrop; nothing declares it a ZIP. |
| U2. U1 plus `public.zip-archive` | Says truthfully that the file is a ZIP; apps that open ZIP archives may consider it openable; what Archive Utility, Quick Look and Spotlight do is unverified and needs a test on a Mac. |

For `.spwkpkg` the same choice applies, with `public.archive` or `public.zip-archive` as the
functional type. UTI strings could be `org.spurwerk.project` and `org.spurwerk.package`, or nested
under the bundle identifier (`org.spurwerk.spurwerk.project`); Apple asks only for uniqueness under
a domain one controls.

**Windows ProgID:** `Spurwerk.Project.1` and `Spurwerk.Package.1` follow Microsoft's format with
the recommended version. `org.spurwerk.project` follows the reverse-DNS style of the other platforms
and also meets the COM rules (periods only, under 39 characters). Either is written non-advertised
through WiX's `ProgId`, `Extension` and `Verb`, with the `Content Type` from the chosen media type.
`PerceivedType` (for example `Document`) is optional.

**Linux file names:** one MIME file `org.spurwerk.spurwerk.xml` (named after the application, as
both shared-mime-info and Flatpak accept), the desktop file `org.spurwerk.spurwerk.desktop` with
both types in `MimeType=`, and both types in `<provides>` of
`org.spurwerk.spurwerk.metainfo.xml` (inference from the sources above and ADR-0017).

## Differences from the plan

- **ADR-0035 rule 2, ADR-0015 rule 2, R-NF-13:** "one value … as the key path of its components"
  holds only if the MSI has one component, or if the other components share the component that owns
  that value. ICE38 makes every component's key path a registry entry of its own. R-NF-13 also does
  not name the optional `MIME\Database` key or `OpenWithProgids`.
- **R-NF-15 against Microsoft's guidance:** Microsoft advises leaving the extension's default value
  at uninstall; R-NF-15 requires that nothing remain. The MSI's own removal of its Registry rows
  meets R-NF-15.
- **Refreshing the shell:** Microsoft requires `SHChangeNotify(SHCNE_ASSOCCHANGED)` after an
  association changes. No document says who sends it in the MSI, which has no custom-action DLL
  (ADR-0035 rule 2).
- **ADR-0005 rule 1** says the manifest lets a file be identified "without a decompressor". That
  holds for a reader that opens the ZIP; for shared-mime-info magic it holds only once the
  specification pins where the format ID sits (option M1).
- **ADR-0024 rule 1** puts `manifest.json` at the package's root without making it first or
  stored, so `.spwkpkg` can only be recognised by its extension. Its rule 1 also still names
  APPNOTE 6.3.10, while the format register on `claude/adr-0005` names 6.3.11.
- **ADR-0014 rule 3 (Flatpak):** the Flatpak removes magic and lowers globs to weight 5 on export,
  and exports only icons named after the app ID; the plan does not mention either.
- **Fedora's guidelines:** ADR-0037 rule 6 has @greluc pass the bot check so that an agent can read
  the guidelines; their MIME and scriptlet sections were not read here.

## Not reached or uncertain

- **shared-mime-info upstream** (`gitlab.freedesktop.org/xdg/shared-mime-info`, its `HACKING.md`
  and releases): Anubis refused automated access. The database was read in Debian's copy of the 2.4
  release; whether a newer upstream release exists or changed these entries is unverified.
- **`sources.debian.org` direct download** answered a scripted request with a bot check; the
  WebFetch tool's reads went through. Nothing was bypassed.
- **Fedora Packaging Guidelines** (`docs.fedoraproject.org/en-US/packaging-guidelines/Scriptlets/`):
  bot check, not reached. RHEL 10 and Rocky Linux 10 spec files were not read; CentOS Stream 10's
  were.
- **IANA:** any fee, and real review durations, are unverified. Whether using an unregistered
  `vnd.` name is acceptable is not stated by RFC 6838. draft-ietf-mediaman-6838bis may still change.
- **macOS:** what Finder, Archive Utility, Quick Look and Spotlight do with each conformance is not
  documented and needs a test. Whether `com.pkware.zip-archive` still exists on current macOS is not
  known. The meanings of the `LSHandlerRank` values come from the archived reference of 2018.
- **Windows:** whether ICE38 accepts a `HKEY_CLASSES_ROOT` key path in a per-user package; whether
  Windows Installer sends `SHChangeNotify`; whether one registry value may be written by several
  components; and how Windows 10 and 11 present a newly registered association to the user.
- **shared-mime-info:** the reason for EPUB's second offset 43, and how equal magic priorities are
  resolved.
- **Flatpak icons:** that the name rule also applies to icons in `mimetypes/` folders is an
  inference from the documented rule.

## Checked again

A second, separate reading on 2026-12-20 confirmed these facts at their sources:

- RFC 6838 §3.2, §3.3, §3.4 and §4.2.8, and RFC 6838's update by RFC 9694.
- The draft 6838bis-10, dated 9 September 2026, in WG Last Call.
- IANA's `application.csv`, with no `spurwerk` or `spwk` entry and 36 vendor-tree `+zip` types.
- The shared-mime-info 2.4 entries for ZIP, ODT, EPUB, OpenRaster, Krita and DOCX, verbatim.
- Flatpak's `rewrite_mime_xml` at the commit named, and its "Conventions" page.
- Microsoft's ICE38, Registry table, File Types and ProgID Key pages.
- Apple's article on file and data types.
- The dates and §3.3 / §4.3.3 rules of ODF 1.4 Part 2 and EPUB 3.3.
- Debian Policy 4.7.4.1 §9.7.3.

## Sources

All read on 2026-12-20.

1. RFC 6838, *Media Type Specifications and Registration Procedures*, BCP 13, January 2013 —
   https://www.rfc-editor.org/rfc/rfc6838.html; status page (updated by RFC 9694):
   https://www.rfc-editor.org/info/rfc6838
2. RFC 9694, *Guidelines for the Definition of New Top-Level Media Types*, BCP 13, March 2025 —
   https://www.rfc-editor.org/rfc/rfc9694.html
3. draft-ietf-mediaman-6838bis-10, 9 September 2026, WG Last Call —
   https://www.ietf.org/archive/id/draft-ietf-mediaman-6838bis-10.html;
   https://datatracker.ietf.org/doc/draft-ietf-mediaman-6838bis/
4. RFC 6839, *Additional Media Type Structured Syntax Suffixes*, January 2013 —
   https://www.rfc-editor.org/rfc/rfc6839.html
5. RFC 6648, *Deprecating the "X-" Prefix*, BCP 178, June 2012 —
   https://www.rfc-editor.org/rfc/rfc6648.html
6. RFC 8126, *Guidelines for Writing an IANA Considerations Section in RFCs*, BCP 26, June 2017 —
   https://www.rfc-editor.org/rfc/rfc8126.html
7. RFC 8259, *The JavaScript Object Notation (JSON) Data Interchange Format* —
   https://www.rfc-editor.org/rfc/rfc8259.html
8. IANA, Media Types registry, last updated 2026-12-17 —
   https://www.iana.org/assignments/media-types/media-types.xhtml; application list:
   https://www.iana.org/assignments/media-types/application.csv
9. IANA, Structured Syntax Suffixes registry, last updated 2026-06-25 —
   https://www.iana.org/assignments/media-type-structured-suffix/media-type-structured-suffix.xhtml
10. IANA, Application for a Media Type — https://www.iana.org/form/media-types
11. IANA, template of `application/vnd.eln+zip`, 2023-02-08 —
    https://www.iana.org/assignments/media-types/application/vnd.eln+zip
12. Shared MIME-info Database specification 0.21, 2018-10-02 —
    https://specifications.freedesktop.org/shared-mime-info/latest/ and
    https://specifications.freedesktop.org/shared-mime-info/latest/ar01s02.html
13. shared-mime-info 2.4, `data/freedesktop.org.xml.in`, in Debian's source package 2.4-5
    (Debian 13 and later) —
    https://sources.debian.org/data/main/s/shared-mime-info/2.4-5/data/freedesktop.org.xml.in
14. Debian `shared-mime-info` 2.4-5, `debian/triggers` and `debian/postinst` —
    https://sources.debian.org/src/shared-mime-info/2.4-5/debian/
15. Debian `desktop-file-utils` 0.28-1, `debian/triggers` and `debian/desktop-file-utils.postinst` —
    https://sources.debian.org/src/desktop-file-utils/0.28-1/debian/
16. Debian Policy Manual 4.7.4.1, §9.7 "Multimedia handlers" —
    https://www.debian.org/doc/debian-policy/ch-opersys.html
17. OASIS, ODF 1.4 Part 2: Packages, OASIS Standard, 2025-10-06, §3.3 —
    https://docs.oasis-open.org/office/OpenDocument/v1.4/OpenDocument-v1.4-part2-packages.html;
    ODF 1.3 Part 2, OASIS Standard, 2021-04-27, §3.3 —
    https://docs.oasis-open.org/office/OpenDocument/v1.3/os/part2-packages/OpenDocument-v1.3-os-part2-packages.html
18. W3C, EPUB 3.3, Recommendation 2026-01-13, §4.3 — https://www.w3.org/TR/epub-33/
19. PKWARE, APPNOTE.TXT 6.3.11 (preliminary, revised 2026-11-06), §4.3.7, §4.3.9.2, §4.5.3 —
    https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT
20. Apple, "Defining file and data types for your app" —
    https://developer.apple.com/documentation/uniformtypeidentifiers/defining-file-and-data-types-for-your-app
    (read through the page's documentation data)
21. Apple, `UTType.zip`, `UTType.content`, `UTType.compositeContent`, `UTType.archive` and
    "System-declared uniform type identifiers" —
    https://developer.apple.com/documentation/uniformtypeidentifiers/uttype-swift.struct/zip and the
    sibling pages `content`, `compositecontent`, `archive`;
    https://developer.apple.com/documentation/uniformtypeidentifiers/system-declared-uniform-type-identifiers
22. Apple, `UTTagClass.mimeType` and `UTTagClass.filenameExtension` —
    https://developer.apple.com/documentation/uniformtypeidentifiers/uttagclass/mimetype and
    `/filenameextension`
23. Apple, `UTExportedTypeDeclarations` and `UTTypeTagSpecification` —
    https://developer.apple.com/documentation/bundleresources/information-property-list/utexportedtypedeclarations
24. Apple, `CFBundleDocumentTypes`, `LSHandlerRank`, `CFBundleTypeRole`, `LSTypeIsPackage` —
    https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundledocumenttypes
    and its child pages
25. Apple (archive), "System-Declared Uniform Type Identifiers", updated 2009-11-17 —
    https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/UTIRef/Articles/System-DeclaredUniformTypeIdentifiers.html
26. Apple (archive), "Uniform Type Identifier Concepts", updated 2015-10-21 —
    https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/understanding_utis/understand_utis_conc/understand_utis_conc.html
27. Apple (archive), "Declaring New Uniform Type Identifiers", updated 2015-10-21 —
    https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/understanding_utis/understand_utis_declare/understand_utis_declare.html
28. Apple (archive), Information Property List Key Reference, "Core Foundation Keys", updated
    2018-06-04 —
    https://developer.apple.com/library/archive/documentation/General/Reference/InfoPlistKeyReference/Articles/CoreFoundationKeys.html
29. Apple (archive), Quick Look Programming Guide, "Quick Look Architecture", updated 2013-12-16 —
    https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/Quicklook_Programming_Guide/Articles/QLArchitecture.html
30. Apple (archive), Spotlight Importer Programming Guide, "Extracting Metadata from Files",
    updated 2013-08-08 —
    https://developer.apple.com/library/archive/documentation/Carbon/Conceptual/MDImporters/Concepts/Importers.html
31. Microsoft Learn, "Programmatic Identifiers", 2025-03-11 —
    https://learn.microsoft.com/en-us/windows/win32/shell/fa-progids
32. Microsoft Learn, "ProgID Key", 2025-04-15 —
    https://learn.microsoft.com/en-us/windows/win32/com/-progid--key
33. Microsoft Learn, "File Types", 2025-04-15 —
    https://learn.microsoft.com/en-us/windows/win32/shell/fa-file-types
34. Microsoft Learn, "Perceived Types", 2025-03-11 —
    https://learn.microsoft.com/en-us/windows/win32/shell/fa-perceivedtypes
35. Microsoft Learn, "How to Choose a File Type Extension", 2025-03-11 —
    https://learn.microsoft.com/en-us/windows/win32/shell/how-to-choose-a-file-type-extension
36. Microsoft Learn, "How to Register a File Type for a New Application", 2025-03-11 —
    https://learn.microsoft.com/en-us/windows/win32/shell/how-to-register-a-file-type-for-a-new-application
37. Microsoft Learn, "Default Programs", 2025-04-15 —
    https://learn.microsoft.com/en-us/windows/win32/shell/default-programs
38. Microsoft Learn, Windows Installer "Registry Table", 2026-11-12 —
    https://learn.microsoft.com/en-us/windows/win32/msi/registry-table
39. Microsoft Learn, "ICE38", 2025-03-11 — https://learn.microsoft.com/en-us/windows/win32/msi/ice38
40. Microsoft Learn, "Extension Table" and "MIME Table", 2025-03-11 —
    https://learn.microsoft.com/en-us/windows/win32/msi/extension-table and
    https://learn.microsoft.com/en-us/windows/win32/msi/mime-table
41. FireGiant, WiX schema: `ProgId`, `Extension`, `Verb`, `MIME` elements; "What's new" (WiX 4 to 7,
    7.0.1) — https://docs.firegiant.com/wix/schema/wxs/progid/ (and `/extension/`, `/verb/`,
    `/mime/`), https://docs.firegiant.com/wix/whatsnew/
42. WiX Toolset source at tag `v7.0.1` (2026-10-26): `src/wix/WixToolset.Core/Compiler.cs`
    (`ParseExtensionElement`, MIME) and `Compiler_Package.cs` (`ParseProgIdElement`,
    `ParseVerbElement`) — https://github.com/wixtoolset/wix/tree/v7.0.1/src/wix/WixToolset.Core
43. Flatpak documentation, "Conventions" (`latest`) —
    https://docs.flatpak.org/en/latest/conventions.html
44. Flatpak source at commit `7f83d9ed987b3bc00aeff005cca4ff7df09f635a` (2026-12-03):
    `common/flatpak-dir.c` (`rewrite_mime_xml`), `app/flatpak-builtins-build-finish.c`
    (`collect_exports`), `triggers/mime-database.trigger`, `triggers/desktop-database.trigger`;
    release 1.18.6 (2026-11-24) — https://github.com/flatpak/flatpak
45. Desktop Entry Specification 1.5, 2020-04-27, "Recognized desktop entry keys" and the section
    on MIME types — https://specifications.freedesktop.org/desktop-entry/latest/recognized-keys.html,
    https://specifications.freedesktop.org/desktop-entry/latest/mime-types.html
46. Association between MIME types and applications 1.0.1, 2014-09-07 —
    https://specifications.freedesktop.org/mime-apps/latest/associations.html and `default.html`
47. AppStream 1.2 specification, "Metadata", `<provides>` and `<mimetypes>` —
    https://www.freedesktop.org/software/appstream/docs/chap-Metadata.html
48. CentOS Stream 10 `shared-mime-info.spec` (2.3) and `desktop-file-utils.spec` (0.26), branch
    `c10s` — https://gitlab.com/redhat/centos-stream/rpms/shared-mime-info/-/raw/c10s/shared-mime-info.spec,
    https://gitlab.com/redhat/centos-stream/rpms/desktop-file-utils/-/raw/c10s/desktop-file-utils.spec
49. Not reached: Fedora Packaging Guidelines, "Scriptlets" —
    https://docs.fedoraproject.org/en-US/packaging-guidelines/Scriptlets/ (bot check);
    shared-mime-info upstream — https://gitlab.freedesktop.org/xdg/shared-mime-info (Anubis)
