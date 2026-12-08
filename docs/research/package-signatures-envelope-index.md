# Package format: signatures, envelope and index (O-29)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/23; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

What are the current options for a package's file extension, signature scheme and key handling (for example minisign or Ed25519 signatures, Sigstore, TUF-style metadata) and for the format of a package index, and how do comparable open-source projects distribute data packages?

## Answer

- **Pure-Rust, offline verification is available today for three schemes:**
  - minisign: `minisign-verify` 0.3.0 (MIT, no dependencies) and `minisign` 0.10.0 (MIT). The format is documented. It has an 8-byte key ID and a signed "trusted comment", but no rotation, revocation or expiry.
  - plain Ed25519: `ed25519-dalek` 3.0.0 (BSD-3-Clause). The signature file format would be our own and would need a specification.
  - SSH signatures (SSHSIG): `ssh-key` 0.7.0 (Apache-2.0 OR MIT), stable since 2026-12-05. OpenSSH's allowed-signers file adds namespaces and validity windows, and `ssh-keygen` accepts a revocation list.
- **OpenPGP and Sigstore bring native code or network needs.**
  - Sequoia 2.6.0 (LGPL-2.0-or-later) uses the C library Nettle by default. The bindings are `LGPL-3.0-only OR GPL-2.0-only OR GPL-3.0-only`, and the pure-Rust backend is gated as experimental.
  - The Sigstore Rust crates use `aws-lc-rs` by default. They verify a bundle against a local trusted root, but that root changes without notice and is refreshed over TUF from Sigstore's CDN, which 04 §9.3 does not list. `sigstore` 0.15.1 calls itself "experimental"; the newer `sigstore-verify` is 0.18.0.
  - Inference: only Ed25519-based schemes fit "pure Rust, no new destination" without an exception.
- **TUF** is at specification 1.0.37 (2026-10-08). Its Rust clients:
  - `tough` 0.24.0 (MIT OR Apache-2.0) requires `aws-lc-rs` and supports no delegations.
  - `tuf` (rust-tuf) has been in beta since 2022 and is "not suitable for production" by its README.
  - `sigstore-tuf` 0.18.0 (Apache-2.0) is a general TUF client with delegations, rollback and expiry checks.
  - A minimal signed index without TUF loses threshold signatures, the separation of an offline root key from online keys, chained key rotation and delegation. It keeps rollback and freeze protection only if the index carries a version and an expiry that the app enforces, as Debian's `Date` and `Valid-Until` do (inference).
- **Envelope:**
  - APPNOTE 6.3.10 (2022-11-01) is still the current ZIP edition. Its own central-directory signature belongs to PKWARE's licensed strong-encryption technology, so a signature must be a separate file inside or next to the ZIP (inference).
  - EPUB 3.3 (W3C Recommendation, 2026-01-13) shows the conventions:
    - a stored `mimetype` entry first;
    - signatures in `META-INF/`;
    - no ZIP encryption;
    - ZIP64 only when needed.
- **Media type and file extension:**
  - A vendor type `application/vnd.<producer>.<product>+zip` is registered with IANA through Expert Review. The specification does not have to be public, and the `+zip` suffix exists (RFC 6839). No IANA `application/` type contains "spwk" or "spurwerk".
  - No registry exists for file extensions. A web search found no use of `.spwk` or `.spwkpkg`; `.spkg` is SageMath's and `.spk` is Synology's (search results only).
- **Index:**
  - Static JSON indexes with per-package SHA-256 and size are the norm: KiCad (JSON Schema draft-07, a chain of hashes from `repository.json`) and Blender (`index.json` `"version": "v1"` with a `blocklist`).
  - None of the comparable projects signs packages or the index on the client side. Inkscape's reviewers sign with GPG on the website, but the manager only trusts a `verified` flag from the server.
  - Hosting fits a satellite repository: GitHub Pages for the index (1 GB per site), release assets for packages (under 2 GiB each, 1,000 per release, no limit on total size or bandwidth).
- **The comparable projects mostly use plain `.zip`:**
  - KiCad, Blender, QGIS and Inkscape use `.zip`;
  - JOSM uses `.jar`;
  - Krita uses `.bundle` with an unregistered `x-` type;
  - OpenTTD uses a custom protocol and an index of YAML files in Git.
  - Moderation ranges from none stated (OpenTTD, JOSM presets) to review before listing (KiCad, Blender, QGIS with blocking security scans, Inkscape).

## Findings

### 1. minisign

- **Format** (the minisign documentation site, linked from docs.rs `minisign-verify`; it lives on its author's personal GitHub Pages, so the URL is omitted; read 2026-12-08):
  - **Signatures:**
    - `.minisig` for Ed25519, with the algorithm ID `Ed` (legacy, signs the data) or `ED` (signs BLAKE2b-512 of the data).
    - "New implementations must use the hashed signature format."
    - A global signature covers the signature and the "trusted comment", which "cannot be modified without the secret key". The page suggests it for file names, versions and downgrade prevention.
  - **Keys:**
    - An 8-byte key ID appears in the public key, the secret key and every signature.
    - Secret keys are encrypted with scrypt by default.
  - **Version 2.0.0** of the tool adds SLH-DSA (`.minisig2`, ID `SL`).
  - Nothing on key rotation, revocation or expiry.
- **Crates** (crates.io API, 2026-12-08):
  - `minisign` 0.10.0 (2026-09-25, MIT): "pure Rust". Its dependencies are `ct-codecs`, `getrandom`, `rpassword` and `scrypt`, and no Ed25519 crate, so the curve code is its own (inference).
  - `minisign-verify` 0.3.0 (2026-09-25, MIT): "no external dependencies" (dependency list empty). It has streaming verification for prehashed signatures and an `allow_legacy` flag. Its `PublicKey` "contains an Ed25519 key", with no SLH-DSA (docs.rs).
  - `rsign2` 0.6.7 (MIT): a minisign-compatible CLI in Rust.
- **Key handling** (inference):
  - A key is a bare Ed25519 key with an ID, not an identity.
  - Showing a "publisher" (07 §4.3, 08 §10.2) needs a mapping from key ID to name, from the index or from the user's trust list.
  - Rotation and revocation must be designed by us, for example an index that lists the keys it trusts, with the new list signed by the old key.

### 2. signify

- OpenBSD's `signify(1)` (man page, OpenBSD-current, dated 2026-07-16) uses a two-line format: a comment line and a base64 line.
- It has a mode (`-C`) that verifies a signed SHA-256 checksum list and then each file, and embedded signatures in gzip headers (`-z`).
- Keys are named per release (`/etc/signify/openbsd-81-base.pub`). The page says nothing on rotation or revocation.
- The signed-checksum-list mode is the pattern of a signed index of hashes (inference).

### 3. Plain Ed25519

- **`ed25519-dalek`** 3.0.0 (2026-07-06, BSD-3-Clause, MSRV 1.85):
  - "pure Rust"; it depends on `curve25519-dalek` 5.1.0 (BSD-3-Clause, 2026-11-29), `sha2`, `subtle` and `ed25519`.
  - The README warns that `verify()` permits weak keys, while `verify_strict` checks them; `verify_batch` skips the weak-key check.
  - The curve's SIMD backends use `unsafe` intrinsics, selected at run time. There is no C or assembler on the page read.
- **`ed25519-compact`** 2.6.1 (2026-11-07, MIT) is a smaller pure-Rust alternative.
- A plain-Ed25519 design needs its own signature file format and its specification in `docs/spec/` (R-IO-14, ADR-0016 rule 2), where minisign and SSHSIG are published formats (inference).

### 4. OpenPGP

- **`sequoia-openpgp`** 2.6.0 (2026-12-08, LGPL-2.0-or-later, MSRV 1.85; `Cargo.toml` has a `build.rs`):
  - `default = ["compression", "crypto-nettle"]`. `crypto-nettle` uses `nettle` 7.5.0 and `nettle-sys` 3.0.0, both `LGPL-3.0-only OR GPL-2.0-only OR GPL-3.0-only` (crates.io).
  - Other backends are OpenSSL, Botan and Windows CNG.
  - `crypto-rust` needs `allow-experimental-crypto` and `allow-variable-time-crypto`. The README says the RustCrypto crates "are not recommended for general use".
- **`pgp` (rPGP)** 0.22.0 (2026-12-07, MIT OR Apache-2.0) is another Rust OpenPGP implementation. Its native code and maturity were not checked.
- **Key handling** (inference):
  - OpenPGP brings expiry, revocation certificates and subkeys, the richest key model.
  - With Sequoia's default it is native code with an `-only` licence choice in the tree, which ADR-0004's GPL-3.0-or-later goal and the native-code register (04 §11) would both have to accept.

### 5. SSH signatures (SSHSIG)

- **Format** (`PROTOCOL.sshsig`, OpenSSH portable, read 2026-12-08):
  - magic `SSHSIG`, version 1;
  - the public key, a namespace that must not be empty, a reserved field;
  - hash `sha256` or `sha512` over the message;
  - armoured as `-----BEGIN SSH SIGNATURE-----`.
- **Key handling** (`ssh-keygen(1)`, OpenBSD-current, dated 2026-12-05):
  - `-Y verify` checks against an allowed-signers file (principals, `namespaces=`, `valid-after=`, `valid-before=`, `cert-authority`).
  - It takes a revocation file (`-r`, a KRL or a list of keys).
- **`ssh-key`** 0.7.0 (2026-12-05, Apache-2.0 OR MIT, MSRV 1.87):
  - "pure Rust", with `SshSig` and `PublicKey::verify`.
  - Ed25519 comes through the `ed25519` feature, which uses `ed25519-dalek` 3.
  - 0.7.0 followed thirteen release candidates.
- Whether the crate parses allowed-signers files or KRLs was not checked.

### 6. Sigstore for Rust

- **`sigstore`** 0.15.1 (2026-11-22, Apache-2.0):
  - It describes itself as "An experimental crate to interact with sigstore", whose API "can change at any time".
  - Default features pull `openssl` (`native-tls`) and `tough`.
  - `verify` enables `fulcio` and `rekor`, which pull `reqwest`, `openidconnect` and `webbrowser`.
  - `rustls-tls` uses `aws-lc-rs` (docs.rs features).
  - `Verifier::verify` takes an `offline: bool`. `SigstoreTrustRoot::from_trusted_root_json_unchecked` builds a root from local bytes "without any validation".
- **The newer `sigstore-rust` workspace** (Sigstore organisation, Apache-2.0):
  - `sigstore-verify` 0.18.0 (2026-12-03; first release 2025-11-27; MSRV 1.86) verifies with `TrustedRoot::from_json` and an embedded production root.
  - It offers `PublicKeyVerificationPolicy` for key-based bundles and has no HTTP client among its normal dependencies.
  - Default features are `aws-lc-rs` and `rustls`. `sigstore-crypto` has `aws-lc-rs` as its only feature, and the README names no pure-Rust provider but allows a custom `CryptoProvider`.
- **Trusted root and logs** (earlier findings, issue #12): the trusted root changes without notice, and keyless signing writes the signer's identity into the public Rekor log.
- **Effect** (inference):
  - Offline verification in the app works only with a trusted root shipped with each release.
  - A fresher root needs the TUF CDN, a destination 04 §9.3 does not list.
  - Per-author keyless signing would put authors' identities into a public log.
  - Cosign is already in O-12's tool set for releases (O-46), so signing an index in CI adds no new tool. Verifying in the app adds the crates and an `aws-lc-rs` row in 04 §11.

### 7. The schemes side by side

| Scheme | Rust crate (2026-12-08) | Licence | Pure Rust | Rotation / revocation / expiry | Identity shown | Published format |
|---|---|---|---|---|---|---|
| minisign (Ed25519) | `minisign-verify` 0.3.0, `minisign` 0.10.0 | MIT | Yes | None in the format | Key ID, trusted comment | Yes (minisign site) |
| signify | not searched | – | – | None on the man page | Comment line | Man page |
| Plain Ed25519 | `ed25519-dalek` 3.0.0 | BSD-3-Clause | Yes | Ours to design | Ours to design | Ours to write |
| SSHSIG | `ssh-key` 0.7.0 | Apache-2.0 OR MIT | Yes | Allowed-signers validity, KRL (OpenSSH) | Key, principal from allowed signers | Yes (`PROTOCOL.sshsig`) |
| OpenPGP | `sequoia-openpgp` 2.6.0; `pgp` 0.22.0 | LGPL-2.0-or-later; MIT OR Apache-2.0 | Sequoia: Nettle (C) by default | Expiry, revocation, subkeys | Self-asserted User ID | Yes (OpenPGP) |
| Sigstore | `sigstore-verify` 0.18.0; `sigstore` 0.15.1 | Apache-2.0 | `aws-lc-rs` by default | Short-lived certificates; root over TUF | OIDC identity (public log) | Yes (bundle v0.3) |

### 8. TUF and what a design without it loses

- **The specification** is at version 1.0.37, last modified 2026-10-08 (theupdateframework.github.io).
  - Attacks named in §1.5.2:
    - rollback ("older than what they already knew");
    - indefinite freeze (stale metadata replayed);
    - mix-and-match (metadata "never published together");
    - fast-forward, arbitrary installation, endless data, extraneous dependencies, malicious mirrors, key compromise, wrong software.
  - Roles: root (offline keys), targets, snapshot (prevents mix-and-match) and timestamp (online key, freshness).
  - Root rotation: each new `N.root.json` is signed by a threshold of the old keys and of the new keys, and clients walk the chain.
- **`tough`** 0.24.0 (2026-07-10, MIT OR Apache-2.0, awslabs):
  - It follows TUF 1.0.0 without delegated roles or TAP 3 and TAP 4.
  - It has `FilesystemTransport` and `ExpirationEnforcement::Safe`.
  - Its normal dependencies include `aws-lc-rs` (not optional), `rustls`, `tokio` and `tempfile`.
- **`tuf`** (rust-tuf): stable 0.2.0; newest 0.3.0-beta14 (2025-10-20). Its README says it "may not suitable for production use".
- **`sigstore-tuf`** 0.18.0:
  - It implements delegations, root chaining, anti-rollback, expiry and length or hash pinning.
  - It has an offline `StoreRepository`, and its HTTP client is an optional `reqwest`.
  - It aims to work with repositories beyond Sigstore's. Its crypto comes from `sigstore-crypto`.
- **Debian's minimal alternative** (Debian wiki "DebianRepository/Format", modified 2026-01-18):
  - `InRelease` is OpenPGP-clearsigned and lists SHA-256 for every index file.
  - Clients "should ignore a Release file with an earlier date", and `Valid-Until` sets an expiry.
- **What a single signed index with a version counter, an expiry and per-package hashes keeps and loses** (inference):
  - It keeps rollback and freeze protection, as long as the app stores the last version seen and enforces the expiry.
  - Mix-and-match does not arise while all metadata is one signed file.
  - It loses threshold signatures, an offline root separated from an online signing key, a verified key-rotation chain, delegation to per-author keys, and protection against fast-forward after a key compromise.
  - The expiry needs the wall-clock time on the user's machine and a re-signing job, even when nothing changes.

### 9. The ZIP envelope

- **APPNOTE.TXT 6.3.10** is marked FINAL and dated 2022-11-01. It is still the current edition, matching 04 §6.1.
  - It requires UTF-8 names when bit 11 is set, forward slashes, and no drive letter or leading slash (§4.4.17.1).
  - It defines a central-directory digital-signature record (`0x05054b50`; "if signed, MUST use a single signature", §4.1.6) but not its data format. Central-directory encryption is PKWARE's licensed technology (§1.4.3).
  - Reproducing the document needs PKWARE's written permission (§1.4.2), so `docs/spec/` should cite APPNOTE, not copy it (inference).
- **EPUB 3.3** (W3C Recommendation 2026-01-13, OCF §4.3):
  - `mimetype` is the first entry, not compressed and without an extra field;
  - names are UTF-8;
  - entries are stored or Deflate;
  - ZIP encryption is forbidden;
  - ZIP64 is used only when needed;
  - signatures go in `META-INF/signatures.xml`.
- **Inference:** a signature inside the package signs a list of entry hashes (like signify `-C`, JAR or EPUB), while a detached signature or the index's hash covers the ZIP bytes as a whole.

### 10. Media type and file extension

- **RFC 6838:**
  - Vendor tree `vnd.`; anyone may register, but the registration "properly belongs to the vendor". It goes "directly to the IANA" under Expert Review.
  - Vendor specifications "may or may not be publicly available".
  - Names SHOULD be at most 64 characters. A suffix must match the syntax actually used.
  - The `x.` tree "cannot be registered" and is "strongly discouraged"; `x-` names are no longer part of it.
  - The template asks for file extensions and magic numbers.
- **RFC 6839 §3.6** (2013-01) registers `+zip` for types that follow `application/zip`.
- **IANA's `application` registry** (CSV, read 2026-12-08) has no entry containing "spwk", "spurwerk", "rail" or "train". Example `+zip` types are `application/epub+zip`, `application/vnd.portableweb+zip` and `application/vnd.pebblestream.psosf+zip`.
- **Conventions of comparable formats** (Finding 12):
  - KiCad, Blender, QGIS and Inkscape use plain `.zip`; JOSM uses `.jar`.
  - Krita uses `.bundle` with the unregistered `application/x-krita-resourcebundle`.
  - SageMath uses `.spkg`, a renamed tar (search result).
  - Inference: a plain `.zip` gets no file association but opens in every archiver; an own extension needs a media type for association on Linux (shared-mime-info 0.21) and on the other platforms.

### 11. Index format and hosting

- **JSON Schema:** 2020-12 is "the current version" (json-schema.org/specification, read 2026-12-08). KiCad's PCM schemas use draft-07.
- **Index sizes** (characters of the fetched text, approximate):
  - Blender `api/v1/extensions/`: about 0.81 million;
  - JOSM `plugin`: about 1.48 million;
  - QGIS `plugins.xml?qgis=3.44`: about 10.3 million.
- **KiCad's update model:**
  - `repository.json` (2026-12-04) carries the URL, SHA-256 and `update_timestamp` of `packages-v1.json` and of `resources.zip`.
  - Each package version carries `download_sha256`, `download_size` and `install_size`.
  - One small root file thus pins everything else by hash (inference).
- **Hosting:**
  - GitHub release assets: "Each file … must be under 2 GiB", up to 1,000 per release, "no limit on the total size of a release, nor bandwidth" (GitHub Docs, read 2026-12-08).
  - Pages: 1 GB per site and a 100 GB soft monthly bandwidth limit (ADR-0016 Context).
  - A satellite `Spurwerk-<topic>` could hold the index source, build and sign it in CI, publish it on its Pages site and attach packages to releases (inference).
  - The index hosts see the requester's IP address and user agent. D2's "HTTP request without user data" holds only if the client sends no identifying headers (inference).

### 12. How comparable projects distribute packages

| Project (read 2026-12-08) | Envelope | Manifest | Index | Hash or signature | Moderation | Licence metadata |
|---|---|---|---|---|---|---|
| KiCad PCM (dev-docs, KiCad 10 era; schema v1) | ZIP with a fixed folder layout | `metadata.json` (identifier, type, licence, versions) | `repository.json` → `packages.json` + `resources.zip`, JSON Schema draft-07; v1 and v2 | SHA-256 per package and per index file; no signature field in the schema | Merge requests to a GitLab metadata repository; "reserves the right to review … and reject" | v1: Debian-style licence strings; official repository requires open source |
| Blender extensions (manual source, `bl_pkg` source) | ZIP | `blender_manifest.toml` (`schema_version` 1.0.0, id, version, type, SPDX `license`, `permissions`, `platforms`) | Static `index.json` from `server-generate`; `version` "v1", `data`, `blocklist` | `archive_hash` "sha256:…" and `archive_size`, checked on download; no signing | "Held for review" until the moderation team approves | Add-ons GPL-3.0-or-later; assets CC0; themes GPL-compatible |
| QGIS (docs 3.44; plugins.qgis.org) | ZIP with one top folder | `metadata.txt` (INI; name, versions, author, repository) plus `LICENSE` | `plugins.xml` per QGIS version | None in the index | Approval by staff or volunteers; trusted users can fast-track; Bandit and detect-secrets block a version; no binaries; 25 MB | "Compatible with the GPLv2 or later" |
| JOSM plugins and presets (JOSM wiki) | JAR; presets as XML or ZIP | JAR manifest `Plugin-*` | Text list regenerated about every 10 minutes from SVN and links on the wiki | None | Not stated for links on the wiki | "GPL is the only possible license" (plugins); no licence field for presets |
| Inkscape (release notes 1.1, extension-manager source) | ZIP uploaded to the website gallery | INX files | inkscape.org gallery JSON | Reviewers sign uploads with GPG; the manager reads a `verified` flag and has no local hash or signature check | Review by trusted community members | `license` string shown |
| Krita (manual 5.3.0, `libs/resources` source) | `.bundle` ZIP, `application/x-krita-resourcebundle` | `META-INF/manifest.xml` (MD5 per resource), `meta.xml` (author, licence, website) | None; the manual lists external links | MD5 stored, not compared on load; no signature | None for bundles; plugins "not … safe" | `meta.xml` licence field |
| OpenTTD BaNaNaS (bananas-api docs, ToS) | Content files; custom TCP protocol in-game | Upload metadata | Git repository of YAML: `authors.yaml`, `global.yaml`, `versions/<UTC>.yaml` (version, licence, `md5sum-partial`, filesize, availability) | MD5 as identity and gate for old versions, not integrity | Not stated; changes go through the website, not pull requests | Licence chosen at upload; GPL or LGPL needs a source link; OpenTTD may repackage with `license.txt` |

Common pattern (inference): a ZIP with a root manifest, a static index with SHA-256 and size per archive, served over HTTPS, with review before listing. Client-side signature checks are absent in all seven.

## Differences from the plan

| What the plan says (document, section) | What the sources say | Effect |
|---|---|---|
| 04 §10, row "Package signatures": "Chosen and verified at source in M0"; O-29, 07 §4.1 and ADR-0008 rule 1: the scheme is decided by an ADR in M8 | Plan-internal: the crate cannot be chosen before the scheme | Align the row with O-29 (M8), or move O-29 earlier (inference) |
| 07 §4.3 and 08 §10.1: "A package from an index must be signed with that index's key" | KiCad, Blender, QGIS and JOSM sign nothing; KiCad and Blender pin packages by SHA-256 in the index. Debian signs one `InRelease` that lists hashes | Signing the index once and pinning each package by hash gives the same assurance with one key operation per index build. O-29 should choose between this and per-package signatures (inference) |
| ADR-0008 rule 11 and 08 §10.2: revocations take effect when the user refreshes the index | TUF §1.5.2: indefinite-freeze and rollback attacks replay old metadata; Debian uses `Date` and `Valid-Until` | Without a version counter and an expiry that the app enforces, a replayed old index hides a revocation. The index format needs both (inference) |
| 07 §4.3 and 08 §10.2: the app shows the signer or publisher | minisign, signify and plain Ed25519 carry only a key or key ID. SSHSIG carries a key. OpenPGP has self-asserted User IDs. Sigstore has a verified OIDC identity, which goes into a public log | A publisher name needs a key-to-name list from the index or the user. With Sigstore it exposes authors' identities publicly (inference) |
| 04 §9.3 D2: the index is fetched only on the user's action; no other destination for packages | Sigstore's trusted root changes without notice and is refreshed through TUF from Sigstore's CDN (issue #12 findings; `sigstore-tuf` docs) | Sigstore verification of packages needs either a root shipped per release or a new D-row with @greluc's approval (inference) |
| 04 §11: native code only with a register row | `tough` requires `aws-lc-rs`; `sigstore-verify` uses `aws-lc-rs` by default; Sequoia uses Nettle (C) by default | TUF through `tough`, Sigstore or Sequoia each needs a native-code row. `sigstore-tuf` with a custom provider, or Ed25519 schemes, avoid it (inference) |
| ADR-0004 rule 9: dependency licences must be distributable under GPL-3.0-or-later | Nettle bindings: `LGPL-3.0-only OR GPL-2.0-only OR GPL-3.0-only` | Usable under LGPL-3.0, but an `-only` licence in the tree; check against ADR-0004's goal and `cargo-deny` (inference) |
| 04 §6.1, ZIP row: APPNOTE 6.3.10 (2022-11-01), the current edition | Confirmed; the signature record in the central directory has no defined data format, and central-directory encryption is PKWARE's licensed technology | The package signature goes outside APPNOTE's own records; the specification cites APPNOTE rather than copying it (§1.4.2) |
| 04 §6.1, JSON Schema row: "2020-12, the current version; a stable release is planned" | json-schema.org/specification names 2020-12 as current and mentions no planned release | The "planned" clause is not confirmed on the page read (uncertain) |
| 07 §4.1: the file extension is open | The `.spkg` and `.spk` extensions are taken (SageMath, Synology; search results). `.spwk` is the Project file (04 §6). No IANA type names Spurwerk | An own extension such as `.spwkpkg` needs a collision check at decision time and a `vnd.` registration if a media type is wanted (inference) |

## Not reached or uncertain

- **Blender:**
  - docs.blender.org, developer.blender.org and extensions.blender.org (about page, terms of service) answered 403.
  - Blender facts come from the manual's source files and the add-on source on projects.blender.org, and from the live index.
  - The moderation details beyond "held for review" are not verified.
- **Blender extraction limits:** the fetch tool reported no size or count limits in the visible part of `blender_ext.py`. That part was truncated, so this is not stated as a finding.
- **The minisign documentation site** is cited in words only (privacy rule). The Rust crates' GitHub repositories live under a personal account and were not read; their facts come from crates.io and docs.rs.
- **Inkscape:** the extension manager's GPG check is inferred from two source files (`remote.py`, `package.py`) and a release note. The inkscape.org server's verification was not read.
- **Krita:** no primary page states whether bundles have an index or review. The `mimetype` entry is written by `KoStore`, which was not read.
- **OpenTTD:** the in-game archive format and storage backends were not confirmed (README pages silent). The allowed licence list was not read.
- **`ssh-key`:** whether it parses allowed-signers files or KRLs was not checked.
- **`pgp` (rPGP):** native code and maturity were not checked.
- **`sigstore-crypto`:** whether it builds without `aws-lc-rs` was not checked.
- **`.spwk`, `.spwkpkg`, `.spkg`, `.spk`:** the uses come from search-engine results, not from SageMath's or Synology's own pages.
- **Freedesktop shared-mime-info 0.21** (2018-10-02): only the introduction was read, not the rules for naming unregistered types.
- **OpenBSD signify:** whether OpenBSD ships the next release's keys in the current release is not on the page read.
- **Rust signify crates** were not searched.
- **Index sizes** are the character counts the fetch tool reported for the converted text, not byte counts.

## Sources

- https://crates.io/api/v1/crates/minisign and `/0.10.0/dependencies` — 0.10.0, 2026-09-25, MIT, dependencies.
- https://crates.io/api/v1/crates/minisign-verify and `/0.3.0/dependencies` — 0.3.0, 2026-09-25, MIT, no dependencies.
- https://docs.rs/minisign-verify/0.3.0/minisign_verify/ and `struct.PublicKey.html` — API, `allow_legacy`, Ed25519 only.
- https://docs.rs/minisign/0.10.0/minisign/ and `https://docs.rs/crate/minisign/0.10.0/source/Cargo.toml.orig` — API, edition 2018, no features table.
- https://crates.io/api/v1/crates/rsign2 — 0.6.7, MIT. https://crates.io/api/v1/crates/ed25519-compact — 2.6.1, MIT.
- The minisign documentation site (its author's GitHub Pages, linked from docs.rs) — formats, trusted comment, version 2.0.0, SLH-DSA; undated.
- https://man.openbsd.org/signify — OpenBSD-current, 2026-07-16. https://man.openbsd.org/ssh-keygen — OpenBSD-current, 2026-12-05.
- https://raw.githubusercontent.com/openssh/openssh-portable/master/PROTOCOL.sshsig — SSHSIG format; undated.
- https://crates.io/api/v1/crates/ed25519-dalek and `/3.0.0/dependencies`; https://docs.rs/crate/ed25519-dalek/3.0.0 — 3.0.0, BSD-3-Clause, verification notes.
- https://crates.io/api/v1/crates/curve25519-dalek; https://docs.rs/crate/curve25519-dalek/latest — 5.1.0, BSD-3-Clause, backends.
- https://crates.io/api/v1/crates/sequoia-openpgp; https://docs.rs/crate/sequoia-openpgp/2.6.0, `/features`, `/source/Cargo.toml.orig` — 2.6.0, LGPL-2.0-or-later, backends.
- https://crates.io/api/v1/crates/nettle and https://crates.io/api/v1/crates/nettle-sys — 7.5.0 and 3.0.0, licence expression.
- https://crates.io/api/v1/crates/pgp — 0.22.0, MIT OR Apache-2.0.
- https://crates.io/api/v1/crates/ssh-key; https://docs.rs/ssh-key/0.7.0/ssh_key/struct.SshSig.html; https://docs.rs/crate/ssh-key/0.7.0/features — 0.7.0, features.
- https://crates.io/api/v1/crates/sigstore and `/0.15.1/dependencies`; https://docs.rs/sigstore/0.15.1/sigstore/, `/features`, `trust/`, `trust/sigstore/struct.SigstoreTrustRoot.html`, `bundle/verify/struct.Verifier.html` — 0.15.1, experimental, features, offline flag.
- https://crates.io/api/v1/crates?q=sigstore — the `sigstore-rust` crates at 0.18.0 (2026-12-03).
- https://crates.io/api/v1/crates/sigstore-verify and `/0.18.0/dependencies`; https://docs.rs/sigstore-verify/0.18.0/sigstore_verify/; https://docs.rs/crate/sigstore-verify/0.18.0/features — API, defaults.
- https://crates.io/api/v1/crates/sigstore-crypto/0.18.0/dependencies; https://docs.rs/crate/sigstore-crypto/0.18.0/features — `aws-lc-rs` default.
- https://crates.io/api/v1/crates/sigstore-tuf/0.18.0/dependencies; https://docs.rs/sigstore-tuf/0.18.0/sigstore_tuf/ — TUF client features.
- https://github.com/sigstore/sigstore-rust — README: crypto providers, MSRV 1.86, Apache-2.0.
- Findings of issue #12, `research/signing-sbom-reproducible-builds:docs/research/signing-sbom-reproducible-builds.md` — Cosign, Rekor, trusted root.
- https://theupdateframework.github.io/specification/latest/ — TUF 1.0.37, 2026-10-08.
- https://crates.io/api/v1/crates/tough and `/0.24.0/dependencies`; https://docs.rs/tough/0.24.0/tough/ — 0.24.0, dependencies, spec coverage.
- https://crates.io/api/v1/crates/tuf; https://github.com/theupdateframework/rust-tuf — 0.3.0-beta14, beta warning.
- https://wiki.debian.org/DebianRepository/Format — `InRelease`, `Date`, `Valid-Until`, SHA-256; modified 2026-01-18.
- https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT — 6.3.10, 2022-11-01.
- https://www.w3.org/TR/epub-33/ — EPUB 3.3 OCF; W3C Recommendation 2026-01-13.
- https://www.rfc-editor.org/rfc/rfc6838.html (2013-01) and https://www.rfc-editor.org/rfc/rfc6839.html (2013-01) — vendor tree, `x.` tree, `+zip`.
- https://www.iana.org/assignments/media-types/application.csv — collision check; read 2026-12-08.
- https://specifications.freedesktop.org/shared-mime-info/latest/ — version 0.21, 2018-10-02.
- Web searches for `.spkg` and `.spwk`/`.spwkpkg` (2026-12-08) — secondary listings only.
- https://json-schema.org/specification — 2020-12 current.
- https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases — asset limits.
- https://dev-docs.kicad.org/en/addons/ — PCM; undated, KiCad 10 era. https://gitlab.com/kicad/code/kicad/-/raw/master/kicad/pcm/schemas/pcm.v1.schema.json (via go.kicad.org/pcm/schemas/v1) — schema. https://repository.kicad.org/repository.json — 2026-12-04.
- https://projects.blender.org/blender/blender-manual/raw/branch/main/manual/advanced/extensions/getting_started.rst, `creating_repository/static_repository.rst`, `licenses.rst` — manifest, static repository, licences.
- https://projects.blender.org/blender/blender/raw/branch/main/scripts/addons_core/bl_pkg/cli/blender_ext.py — index `version` "v1", SHA-256 check, no signing (described, not copied).
- https://extensions.blender.org/api/v1/extensions/ — live index fields and size.
- https://docs.qgis.org/latest/en/docs/pyqgis_developer_cookbook/plugins/releasing.html and `plugins.html` — QGIS 3.44. https://plugins.qgis.org/, `/docs/approval`, `/docs/publish`, `/docs/security-scanning`; https://plugins.qgis.org/plugins/plugins.xml?qgis=3.44.
- https://josm.openstreetmap.de/wiki/DevelopersGuide/DevelopingPlugins, https://josm.openstreetmap.de/plugin, https://josm.openstreetmap.de/wiki/Presets.
- https://wiki.inkscape.org/wiki/Translations:Release_notes/1.1/149/en; https://wiki.inkscape.org/wiki/Extension_repository (2023-02-03); https://gitlab.com/inkscape/extras/extension-manager; GitLab API files `inkman/remote.py`, `inkman/package.py` (project 8310717).
- https://docs.krita.org/en/reference_manual/resource_management.html and https://docs.krita.org/en/resources_page.html — Krita manual 5.3.0. https://invent.kde.org/graphics/krita/-/raw/master/libs/resources/KoResourceBundle.h, `.cpp`, `KoResourceBundleManifest.h`.
- https://github.com/OpenTTD/bananas-api, https://raw.githubusercontent.com/OpenTTD/bananas-api/main/docs/introduction.md, `database.md`, `md5sum.md`; https://github.com/OpenTTD/BaNaNaS; https://raw.githubusercontent.com/OpenTTD/bananas-server/main/README.md; https://bananas.openttd.org/manager/tos.
