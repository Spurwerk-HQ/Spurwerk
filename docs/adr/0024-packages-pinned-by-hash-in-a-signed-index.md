# ADR-0024 — Packages as `.spwkpkg` files, pinned by hash in an index signed with minisign

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-21.

- **Status:** Accepted on 2026-12-10 by @greluc; the last sentence of rule 3 (no IANA
  registration, platform names chosen in M8b) superseded by
  [ADR-0038](0038-media-types-and-file-type-identifiers-of-projects-and-packages.md); the signature
  format of rule 5 (minisign's hashed Ed25519 format) superseded by
  [ADR-0045](0045-index-signatures-with-slh-dsa.md)
- **Date:** 2026-12-10
- **Deciders:** @greluc
- **Related:** O-12, O-23, O-29, O-30, O-46 · R-EXT-5 · R-EXT-19 · R-LIB-8 · R-NF-13 · R-NF-15 ·
  R-SEC-2 · R-DOC-7 · ADR-0005 · ADR-0008 · ADR-0013 · ADR-0014 · ADR-0015 · ADR-0016 · ADR-0017 ·
  ADR-0020 · [04](../plan/04-architecture.md) §2, §6, §9.3, §10 ·
  [07](../plan/07-modularity-and-extensibility.md) §4 · [08](../plan/08-extension-system.md) §10 ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/package-signatures-envelope-index/docs/research/package-signatures-envelope-index.md)

## Context

Everything distributed outside a release is a package: language packs, theme packs, track libraries
and the other data package kinds of 07 §4.2, and extensions (ADR-0008). A package is installed only
on the user's action, from a file the user chose or from an index the user added (R-LIB-8, 04 §9.3
D2). The project runs one index, a satellite repository that carries data packages and extensions
(ADR-0016 rule 5, O-30). The plan had every package signed with its index's key (07 §4.3, 08
§10.1) and left the manifest format, the file extension, the signature scheme, the key handling and
the index format to an ADR in M8b (O-29). O-23 asked that the manifest can name the origin, the
holders and the dated changes of third-party data, and that a user can still install a modified
copy of a data package.

The research of 2026-12-08 found the following; the crate versions were checked again on crates.io
on 2026-12-10 and are unchanged:

- Pure-Rust offline verification exists for minisign (`minisign-verify` 0.3.0, MIT, no
  dependencies; `minisign` 0.10.0, MIT, signs), plain Ed25519 (`ed25519-dalek` 3.0.0, whose
  signature file format would be ours to specify) and SSH signatures (`ssh-key` 0.7.0). None of
  these formats has key rotation or revocation.
- OpenPGP through Sequoia uses the C library Nettle by default. The Sigstore crates use `aws-lc-rs`
  by default and refresh their trusted root from a destination that 04 §9.3 does not list. The TUF
  client `tough` requires `aws-lc-rs` and supports no delegations.
- KiCad, Blender, QGIS, JOSM, Inkscape, Krita and OpenTTD verify no signature in the app. KiCad
  and Blender pin each package by SHA-256 and size in a static JSON index, and Debian signs one
  file that lists the hashes of the others.
- A signed index resists the replay of an older index (rollback) only with a version the client
  remembers, and the endless replay of the newest one (freeze) only with an expiry (TUF 1.0.37
  §1.5.2, Debian's `Valid-Until`).
- The signature record of APPNOTE 6.3.10 has no usable data format, so a signature is a separate
  file. `.spkg` (SageMath) and `.spk` (Synology) are taken, and a web search found no use of
  `.spwkpkg`; a media type in the vendor tree is registered with IANA through expert review.
  Corrected 2026-12-20: PKWARE serves APPNOTE 6.3.11, marked preliminary, whose change log names
  no change to the signature record. The format register names 6.3.11 since that day, and rule 1
  follows the register (ADR-0013 rule 1, ADR-0005 rule 5). The media type and platform names of
  `.spwkpkg` are part of O-91.

@greluc decided O-29 on 2026-12-10, ahead of M8b.

## Decision

We will sign the index, not the packages, and pin every package in it by its hash:

1. **Envelope.** A package is one ZIP file (APPNOTE 6.3.10, 04 §6.1) with the extension
   `.spwkpkg`: a `manifest.json` at its root and the content of its kinds (07 §4.2). Entries are
   stored or compressed with Deflate; names are UTF-8 with forward slashes, never absolute and
   never leading out of the package; no entry is encrypted. The reader applies the archive limits
   and path rules of the Project file (ADR-0005, R-SEC-2) and has a fuzz target.
2. **Manifest.** `manifest.json` is JSON in the I-JSON profile (04 §6) with a schema version and a
   published schema (ADR-0016 rules 2 to 4, ADR-0017 rule 5). It holds the fields of 07 §4.1, and
   for third-party data what ADR-0020 rule 2 asks: the origin, the copyright holders, every change
   with its date, and where the source is offered; the notices in the files travel unchanged. The
   app and the development kit write it, and the JSON reader of the Project file reads it.
3. **File type.** Every installer, the desktop DEB and RPM packages included, registers `.spwkpkg`
   next to `.spwk` (R-NF-13, ADR-0014 rule 3, ADR-0015 rules 2 and 3); the portable version
   registers nothing. Opening such a file starts the app's install dialog; nothing is installed
   without the user's confirmation. No media type is registered with IANA; where a platform needs
   a media-type name for the association, it is chosen under that platform's rules, read at the
   source in M8b.
4. **Index.** An index is one JSON file in the I-JSON profile with a published schema, and beside
   it a minisign signature of that file. It holds its schema version; its own version, an integer
   that grows with every build; the public keys it is signed with, the current key and, when a
   change is planned, the next one; for every package version its ID, version, kinds, licence,
   publisher, download URL, SHA-256 and size; and the revoked versions, each with its reason
   (R-EXT-19).
5. **Signature and hash.** Only the index is signed, in minisign's hashed signature format;
   legacy signatures are refused. The app verifies with `minisign-verify`, and the index build
   signs with the `minisign` crate in a Rust build step, so no tool joins the set of O-12; both
   crates are verified at the source again in M8b (04 §10). A package carries no signature: the
   app checks the size and SHA-256 of a download against its entry in a verified index and refuses
   it on any difference.
6. **Version against rollback.** For each index the app stores the highest version it has accepted
   (the package registry, 04 §2) and refuses an index with a lower version. An index has no expiry:
   it stays valid until a newer version replaces it.
7. **Files the user chooses.** A `.spwkpkg` file counts as verified when its size and SHA-256 match
   a package version in a verified index the user added; the app then shows the publisher and the
   index. Any other file is unsigned: a data package installs after a warning, an extension only
   in developer mode or with the user's confirmation at each install (08 §10.2). A user can
   therefore install a modified copy of a data package (O-23).
8. **Keys of the project's index**, handled like the release key (O-46):
   - @greluc creates the minisign key pair offline, protects the secret key with a password, and
     backs up the key and the password offline.
   - The secret key and its password are two secrets of a protected GitHub environment of the
     index repository, which runs only for the index build and needs his approval for each run.
     He creates the repository (ADR-0016 rule 5), the environment and the secrets.
   - Every release of the app carries the index's address and public key.
   - A planned change: an index signed with the current key names the next key; once the app has
     accepted that index, it also accepts an index signed with the next key, which from then on is
     the current key.
   - After a loss or a suspected compromise, a new release of the app carries the new key and no
     longer accepts the old one.
9. **Indexes of others.** The user adds an index with its address and its public key, as its
   operator publishes them; an index cannot be added without a key. A planned change of key works
   as in rule 8, and any other change needs the user to enter the new key. When the index is
   added, the app says that the project does not review it (ADR-0020 rule 2, 08 §10.2).
10. **Address of the project's index.** The index lies under the domain `spurwerk.org` (ADR-0017
    rule 1), so it outlives a rename of the organisation or the repository; its packages are
    release assets of the index repository, pinned by the index's hashes. The host name or path,
    and how GitHub Pages serves the index, are fixed when the index is built in M8b; once a release
    carries the address, it does not change (as ADR-0017 rule 6 holds for its addresses).
11. **Specification.** The package format, the manifest schema and the index schema with its
    signature are specified in `docs/spec/` before the index is built (ADR-0016 rule 2, R-IO-14);
    the specification cites APPNOTE and minisign's published format instead of copying them.

## Consequences

- One signature per build of an index instead of one per package; authors of packages sign
  nothing and need no key.
- A file passed on outside an index counts as unsigned unless the user has added an index that
  lists its hash.
- An older index is refused, but without an expiry someone who controls the network or the host
  of an index can keep serving the newest index the app has seen and so hide later revocations.
  @greluc accepted this risk; an expiry would need a new ADR and a new version of the index
  schema.
- Until the user installs a release with a new key, whoever holds a compromised key can sign an
  index the app accepts, one that names a next key of their choice included.
- There are no threshold signatures, no offline root key apart from the signing key and no
  delegation to the keys of authors, as TUF would give.
- minisign and `minisign-verify` add no native code and no network destination (04 §9.3, §11).
- A modified copy of a data package installs as unsigned; a modified extension needs developer
  mode or a confirmation each time, and the sandbox and its limits apply to every extension.
- The installers register a second file type, which the uninstaller removes (R-NF-15) and the
  leftover checks cover.
- The package registry also holds the indexes the user added, with their keys and the highest
  version accepted from each, and is covered by backups.
- The package manifest needs no TOML; `toml` still reads the settings and the manifests of
  language and theme packs.

## Alternatives considered

- **A signature on every package**, as 07 §4.3 planned — a file passed on keeps its proof, but
  every build signs every package; @greluc chose one signature per index, as KiCad, Blender and
  Debian use hashes under one root.
- **Both the index and every package signed** — the most work, for little more assurance while the
  same key signs both.
- **SSH signatures (`ssh-key`)** — OpenSSH's allowed-signers file brings validity windows and
  revocation lists, but whether the crate reads them was not checked.
- **Plain Ed25519 (`ed25519-dalek`)** — a signature file format of our own to specify and maintain.
- **OpenPGP (Sequoia)** — expiry, revocation and subkeys, but native code and `-only` licences in
  its default build.
- **Sigstore, or TUF through `tough`** — `aws-lc-rs` as native code, and Sigstore's trusted root
  needs a network destination of its own.
- **A version and an expiry of 30 or 90 days** — also resists freeze, but needs a signed build at
  least once per period even without changes, and an expired index blocks installs; @greluc chose
  the version alone.
- **The key of another's index taken at its first fetch** — easier, but a tampered first fetch goes
  unnoticed.
- **`.spwkpkg` with a media type registered with IANA** — an expert review and a registration for
  little gain on the desktop; **plain `.zip`** — opens in any archiver but has no association with
  the app.
- **`package.toml`** — easier to write by hand and with comments, but a second parser with limits
  and a fuzz target, while the app and the development kit write the manifest anyway.
- **The index at the GitHub Pages address of its repository** — it changes when the organisation
  or the repository is renamed.
- **Signing only offline on @greluc's computer** — no secret on GitHub, but manual work for every
  build of the index.
