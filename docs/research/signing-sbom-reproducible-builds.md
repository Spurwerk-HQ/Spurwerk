# Release signing, SBOM and reproducible-build tooling (O-46, O-51)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/12; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

What are the current versions and behaviour of Sigstore Cosign (keyless and key-based signing, the transparency log, offline verification) and `cargo-cyclonedx` (the CycloneDX edition it writes), and how is a Rust release build made reproducible bit for bit on each target platform (path remapping, timestamps, linkers, Windows and macOS specifics) and checked by an independent second build?

## Answer

- **Cosign** is at v3.1.6 (2026-11-25, Apache-2.0); v2.6.6 (2026-12-03) still gets fixes.
  - The Sigstore bundle (v0.3) is the default output. Signing writes it with `--bundle`.
  - Keyless signing uses a Fulcio certificate bound to the GitHub Actions OIDC token. The job needs `id-token: write`.
  - Key-based signing uses a password-protected key file or a KMS.
  - Both kinds upload to Rekor by default.
- **Rekor:** the public-good instance's default signing log is still Rekor v1 (`rekor.sigstore.dev`). Rekor v2 is GA and trusted for verification, but signers opt in through a signing config.
- **Offline verification of a blob** needs the bundle, a `trusted_root.json` and the expected identity and issuer (or the public key). The `--offline` flag is deprecated.
- **`cargo-cyclonedx`** is at 0.5.10 (2026-11-06, Apache-2.0).
  - It writes CycloneDX 1.3 unless told otherwise. `--spec-version` accepts 1.3 to 1.7.
  - The latest CycloneDX is 1.7 (patch 1.7.2, 2026-09-17), which ECMA-424 2nd edition matches.
  - With `SOURCE_DATE_EPOCH` set (0.5.9 and later), the timestamp is fixed and the random serial number is omitted.
- **Rust reproducibility** works on the current toolchain only with care.
  - `--remap-path-prefix` is stable; `--remap-path-scope` has been stable since 1.95.
  - Cargo's `trim-paths` is stable only from Cargo 1.101, planned for 2026-12-24. In 1.100 it is nightly-only.
  - Cargo 1.100 still hashes the absolute paths of path dependencies into `-Cmetadata`. Two builds in different directories can therefore differ (inference: build at the same absolute path until 1.101).
  - Upstream does not test binary reproducibility across directories on Windows and macOS.
  - The linkers need settings of their own: `/Brepro` on MSVC; PDB and dSYM files keep absolute paths.
- **Packaging and comparison:** dpkg-deb, rpmbuild (opt-in macros), flatpak-builder, mksquashfs (and so appimagetool) and BuildKit all honour `SOURCE_DATE_EPOCH`.
  - Two builds are compared with diffoscope 341 (2026-12-04, GPL-3.0-or-later).
  - The independent second build runs on separate infrastructure and compares SHA-256 sums (inference, following practice such as Bitcoin Core's `guix.sigs`).

| Tool | Current release (date) | Licence | Point that matters for Spurwerk |
|---|---|---|---|
| Cosign | v3.1.6 (2026-11-25); v2.6.6 (2026-12-03) | Apache-2.0 | Bundle by default; `--offline`, `--tlog-upload` deprecated |
| sigstore/cosign-installer | v4.1.4 (2026-11-24) | – | Action that installs Cosign in CI |
| Fulcio | v1.10.2 (2026-11-22) | Apache-2.0 | GitHub Actions SAN is `https://github.com/{job_workflow_ref}` |
| Rekor v1 | v1.6.5 (2026-11-22) | Apache-2.0 | Default public-good signing log; 99.5 % SLO |
| Rekor v2 (`rekor-tiles`) | v2.4.9 (2026-12-04) | Apache-2.0 | GA; shard `log2025-1`; opt-in for signing |
| Sigstore bundle | v0.3 (protobuf-specs v0.5.2, 2026-08-21) | Apache-2.0 | `application/vnd.dev.sigstore.bundle.v0.3+json` |
| `cargo-cyclonedx` | 0.5.10 (2026-11-06) | Apache-2.0 | Default 1.3; 1.3 to 1.7 selectable; MSRV 1.86 |
| CycloneDX | 1.7 (2025-10-21), patch 1.7.2 (2026-09-17) | Apache-2.0 | ECMA-424 2nd edition (December 2025) |
| Rust | 1.100.1 (2026-11-27) | – | `trim-paths` stable from Cargo 1.101 |
| diffoscope | 341 (2026-12-04) | GPL-3+ | Compares two build outputs recursively |
| reprotest | 0.7.33 (2026-09-21) | GPL-3+ | Builds twice with varied environment |
| rebuilderd | v0.29.0 (2026-11-03) | GPL-3.0 | Independent rebuilder for distribution packages |

## Findings

All sources were read on 2026-12-08; the version or date of each source is given with it.

### 1. Sigstore Cosign

#### 1.1 Release, licence and support

- Latest release v3.1.6, published 2026-11-25. It fixes four security advisories and updates sigstore-go to v1.4.1 ([release](https://github.com/sigstore/cosign/releases/tag/v3.1.6), GitHub API).
- v2.6.6 was published on 2026-12-03 ([releases](https://github.com/sigstore/cosign/releases)). The README says the project supports the latest release and the last v2 release ([README at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/README.md)).
- Licence: Apache-2.0 ([repository](https://github.com/sigstore/cosign), GitHub API).
- Major-version history:
  - v3.0.0 was never published; v3.0.1 (2025-10-08) is the same release. v3 turned on by default the bundle format, the trusted-root and signing-config files, and OCI 1.1 referrers for container signatures ([v3.0.1 notes](https://github.com/sigstore/cosign/releases/tag/v3.0.1)).
  - v3.1.0 was skipped; v3.1.1 (2026-06-09) deprecated the older verification-material flags and switched signing to sigstore-go. It also lets signing use Rekor v2 ([v3.1.1 notes](https://github.com/sigstore/cosign/releases/tag/v3.1.1)).
  - v3.1.2 (2026-07-17) announced a coming v4 that removes the deprecated items ([v3.1.2 notes](https://github.com/sigstore/cosign/releases/tag/v3.1.2)).
- Support policy:
  - Full support goes only to the latest release.
  - Security fixes are backported to major versions released in the past year.
  - GA features get six months' deprecation notice.
  - The Sigstore infrastructure supports old Cosign versions for one year after release ([VERSIONING.md at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/VERSIONING.md)).

#### 1.2 Keyless signing of blobs (Fulcio, GitHub Actions OIDC)

- `cosign sign-blob` without `--key` obtains a short-lived certificate from Fulcio for an OIDC identity. Ambient providers include `github-actions` (`--oidc-provider`) ([cosign_sign-blob.md at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_sign-blob.md); [Fulcio security model](https://github.com/sigstore/fulcio/blob/main/docs/security-model.md)).
- `--bundle` writes everything needed for verification into one file. Since v3 a bundle output (or a registry upload) is required ([v3.0.1 notes](https://github.com/sigstore/cosign/releases/tag/v3.0.1); [v3.1.1 notes](https://github.com/sigstore/cosign/releases/tag/v3.1.1)).
- The default algorithm is ECDSA P-256 with SHA-256 (`--signing-algorithm`) ([cosign_sign-blob.md](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_sign-blob.md)).
- What a GitHub Actions identity looks like:
  - Fulcio puts `job_workflow_ref` into the certificate as the SAN URI `https://github.com/{job_workflow_ref}`. A tag-triggered example is `https://github.com/acme/widgets/.github/workflows/release.yml@refs/tags/v1.0.0`.
  - The issuer is `https://token.actions.githubusercontent.com`.
  - Fulcio also records the repository, commit, trigger, runner environment and run URL in extensions.
  - Source: [Fulcio docs/oidc.md](https://github.com/sigstore/fulcio/blob/main/docs/oidc.md); Fulcio v1.10.2, 2026-11-22.
- The job must grant `id-token: write`. That permission only lets the job fetch the OIDC token and gives no write access to repository resources ([GitHub OIDC reference](https://docs.github.com/en/actions/reference/security/oidc)).
- Verification flags:
  - `cosign verify-blob` takes `--certificate-identity` (or `-regexp`) and `--certificate-oidc-issuer` (or `-regexp`).
  - Optional GitHub claim checks are `--certificate-github-workflow-repository`, `-ref`, `-sha`, `-trigger` and `-name`.
  - Source: [cosign_verify-blob.md at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_verify-blob.md).

#### 1.3 Key-based signing

- `cosign generate-key-pair` writes `cosign.key` and `cosign.pub` and prompts for a password; the `COSIGN_PASSWORD` environment variable supplies it.
- Keys can also be created in KMS backends: AWS, Azure, Google Cloud, HashiCorp Vault and Kubernetes.
- `github://OWNER/PROJECT` creates the key pair in GitHub, for use from Actions secrets ([cosign_generate-key-pair.md at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_generate-key-pair.md)). (Inference: that target writes repository secrets, an external write.)
- `cosign sign-blob --key <file|kms-uri>` signs with that key ([cosign_sign-blob.md](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_sign-blob.md)).
- A key-based signature is uploaded to the transparency log by default.
  - The `cosign sign` reference shows `--key` signing that uploads to the log, and `--tlog-upload=false` to skip it ([cosign_sign.md at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_sign.md)).
  - In v3.1.6 `--tlog-upload` is deprecated in favour of a `--signing-config` file without log services ([options/signblob.go at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/cmd/cosign/cli/options/signblob.go)).
  - A signature without a log entry is verified with `--insecure-ignore-tlog`. The tool notes such artefacts cannot be publicly verified ([cosign_verify-blob.md](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_verify-blob.md)).

#### 1.4 The Sigstore bundle format

- Defined in [protobuf-specs `sigstore_bundle.proto`](https://github.com/sigstore/protobuf-specs/blob/main/protos/sigstore_bundle.proto) (latest tag v0.5.2, commit date 2026-08-21; Apache-2.0).
- The current media type is `application/vnd.dev.sigstore.bundle.v0.3+json`. Clients must also accept 0.1 to 0.3 under the older media-type spelling.
- A bundle holds:
  - the verification material: a certificate or a public-key hint, transparency-log entries and RFC 3161 timestamps;
  - the content: a message signature or a DSSE envelope.
- From v0.2 on, a log entry carries an inclusion proof. v0.1 bundles could carry only an inclusion promise, and verifiers should not accept them in some settings (same file).
- Cosign's documentation calls the bundle the preferred way to supply verification material, holding signature, certificate and log proof ([cosign_verify-blob.md](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_verify-blob.md)). Docs.sigstore.dev says the same and adds that verifiers need only the bundle file ([Signing blobs](https://docs.sigstore.dev/cosign/signing/signing_with_blobs/); page undated).

#### 1.5 The transparency log: Rekor v1 and Rekor v2

- **Rekor v1:**
  - Latest release v1.6.5 (2026-11-22, Apache-2.0) ([releases](https://github.com/sigstore/rekor/releases)).
  - GA since 1.0.0, with 24/7 on-call and a 99.5 % availability SLO for its API endpoints. Uptime is shown at status.sigstore.dev.
  - The public instance limits attestation uploads to 100 KB ([Rekor README](https://github.com/sigstore/rekor/blob/main/README.md)).
- **Rekor v2:**
  - Implementation `rekor-tiles`, latest v2.4.9 (2026-12-04, Apache-2.0) ([releases](https://github.com/sigstore/rekor-tiles/releases)).
  - The public-good instance has a 99.5 % availability SLO. Its URL changes about every six months when the log is sharded, so clients must take it from the TUF-distributed signing config ([rekor-tiles README](https://github.com/sigstore/rekor-tiles/blob/main/README.md)).
  - GA was announced on 2025-10-10. Shards have their own URLs (`logYEAR-rev.rekor.sigstore.dev`).
  - Verifiers get the v2 key through TUF automatically; signers do not move automatically.
  - Rekor v1 keeps running, and its freeze will be announced a year ahead.
  - Supported from Cosign v3.0.1 or v2.6.0 ([Rekor v2 GA post](https://blog.sigstore.dev/rekor-v2-ga/), 2025-10-10).
- **Current status:**
  - On 2026-06-28 Sigstore said the public-good instance stays on Rekor v1 as the default signing log "for the foreseeable future". The reason is the client breakage that Rekor v2 and the coming post-quantum changes would each cause.
  - Ecosystems may opt into v2 using the signing config from the root-signing repository through a TUF client ([Rekor evolution post](https://blog.sigstore.dev/rekor-evolution/), 2026-06-28).
- **What the live TUF repository serves** (targets v14; timestamp valid until 2026-12-14; read from `tuf-repo-cdn.sigstore.dev`):
  - The default `signing_config.v0.2.json` lists only `https://rekor.sigstore.dev` (API v1), the TSA `https://timestamp.sigstore.dev/api/v1/timestamp` and Fulcio.
  - `signing_config_rekor_v2.v0.2.json` lists `https://log2025-1.rekor.sigstore.dev` (v2) first, then Rekor v1.
  - `trusted_root.json` trusts Rekor v1 (since 2021-01-12) and `log2025-1` (since 2025-09-23). No 2026 shard is listed.
  - Sources: [TUF CDN](https://tuf-repo-cdn.sigstore.dev/timestamp.json); [root-signing targets](https://github.com/sigstore/root-signing/tree/main/targets).
- Signing to Rekor v2 logs DSSE attestations as hashed entries. Sigstore presents this as the route for large signed DSSEs such as SBOMs ([v3.1.1 notes](https://github.com/sigstore/cosign/releases/tag/v3.1.1)).
- The README's troubleshooting section names two failures of old clients: missing RFC 3161 timestamp support and missing Rekor v2 support ([README at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/README.md)).

#### 1.6 Offline verification of a blob

- `--offline` is deprecated. For air-gapped use, Cosign says to supply a `--bundle` with the signature and verification material, plus a `--trusted-root` file with the service keys and certificates ([options/verify.go at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/cmd/cosign/cli/options/verify.go)).
- The documented blob forms are:
  - `verify-blob --bundle ... --trusted-root trusted_root.json <blob>`;
  - keyless, with `--certificate-identity` and `--certificate-oidc-issuer`;
  - with a public key, `--key cosign.pub`.
  - Source: [cosign_verify-blob.md](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_verify-blob.md).
- Most workflows fetch service keys from TUF periodically. Air-gapped verification against the public-good instance needs the [trusted root](https://github.com/sigstore/root-signing/blob/main/targets/trusted_root.json) file. That file changes without notification, so the user must keep the copy current. The README marks its own air-gap section as out of date ([README at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/README.md)).
- What a verifier needs offline (inference from the above):
  - the artefact;
  - its bundle;
  - a current `trusted_root.json` (Fulcio CA, Rekor log keys, CT log keys, TSA certificates);
  - the expected identity and issuer, or the public key.
- Inference: the Rekor inclusion proof in a v0.3 bundle is checked against the log key in the trusted root, with no network access.

#### 1.7 Signing OCI images

- `cosign sign <image digest>` signs by digest. The reference warns against signing by tag. `--recursive` also signs each platform image of a multi-architecture index ([cosign_sign.md](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_sign.md)).
- Since v3, signatures are stored as OCI Image 1.1 referring artefacts by default ([v3.0.1 notes](https://github.com/sigstore/cosign/releases/tag/v3.0.1)). `--registry-referrers-mode legacy|oci-1-1` selects the mode ([cosign_sign.md](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_sign.md)).
- `cosign save` and `cosign verify --local-image` verify a saved image offline ([README](https://github.com/sigstore/cosign/blob/v3.1.6/README.md)).

#### 1.8 Terms, limits and availability of the public-good instance

- At signing time Cosign shows a privacy statement ([privacy.go at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/cmd/cosign/cli/sign/privacy/privacy.go)). It says:
  - the service is hosted by "sigstore a Series of LF Projects, LLC" under the Hosted Project Tools Terms of Use;
  - personal data in a submission, such as the e-mail address of the authenticating account, becomes part of an immutable public record.
- The [LF Projects Hosted Project Tools Terms of Use](https://lfprojects.org/policies/hosted-project-tools-terms-of-use/) (version 1.0, 2023-02-21; page header 2023-03-14) say:
  - the service is provided as is, with no uptime or service-level promise;
  - it may be changed or discontinued at any time;
  - use must stay at a reasonable level, with no numeric limits given;
  - access may be suspended for risk;
  - submitted data may be stored in immutable records.
- Published availability targets are the 99.5 % SLOs of Rekor v1 and v2 (1.5). The [Public Deployment page](https://docs.sigstore.dev/cosign/system_config/public_deployment/) has an empty public-good section and describes only the staging instance, which has no SLO.
- No published requests-per-second rate limit for Fulcio or Rekor was found.

### 2. `cargo-cyclonedx` and CycloneDX

#### 2.1 Release and licence

- `cargo-cyclonedx` 0.5.10 was published on crates.io on 2026-11-06 (Apache-2.0, `rust_version` 1.86.0, not yanked). The previous releases were 0.5.9 (2026-03-19) and 0.5.8 (2026-03-12) ([crates.io API](https://crates.io/api/v1/crates/cargo-cyclonedx)).
- The GitHub release `cargo-cyclonedx-0.5.10` is dated 2026-11-10. The repository is `CycloneDX/cyclonedx-rust-cargo` (Apache-2.0; copyright OWASP Foundation) ([releases](https://github.com/CycloneDX/cyclonedx-rust-cargo/releases); [README](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/main/cargo-cyclonedx/README.md)).
- It reads both `Cargo.lock` and `cargo metadata`. It can describe one crate or one binary, honour a feature selection and leave out dev-dependencies.
- Like any Cargo invocation it may run code of the project, so it should not run on untrusted projects ([README](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/main/cargo-cyclonedx/README.md)).

#### 2.2 Which CycloneDX version it writes

- 0.5.10 added `--spec-version 1.6` and `1.7` ([0.5.10 notes](https://github.com/CycloneDX/cyclonedx-rust-cargo/releases/tag/cargo-cyclonedx-0.5.10)).
- The CLI help in that release lists 1.3, 1.4, 1.5, 1.6 and 1.7, and "Defaults to 1.3" ([cli.rs at cargo-cyclonedx-0.5.10](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/cargo-cyclonedx-0.5.10/cargo-cyclonedx/src/cli.rs)).
- The README on `main` still lists only 1.3 to 1.5, so it is out of date.
- The underlying library `cyclonedx-bom` 0.9.0 (2026-11-06) reads and writes 1.6 and 1.7 in JSON and XML ([cyclonedx-bom 0.9.0 notes](https://github.com/CycloneDX/cyclonedx-rust-cargo/releases/tag/cyclonedx-bom-0.9.0)).
- The latest CycloneDX is 1.7, released 2025-10-21 ([CycloneDX specification overview](https://cyclonedx.org/specification/overview/)).
  - Patch 1.7.1 came on 2026-06-02 and 1.7.2 on 2026-09-17. Both are schema-alignment fixes ([specification releases](https://github.com/CycloneDX/specification/releases)).
  - ECMA-424 2nd edition (December 2025) corresponds to CycloneDX 1.7; the 1st edition is from June 2024 ([ECMA-424](https://ecma-international.org/publications-and-standards/standards/ecma-424/)).
- In the 1.7 JSON schema only `bomFormat` and `specVersion` are required, so `serialNumber` is optional ([bom-1.7.schema.json at 1.7.2](https://github.com/CycloneDX/specification/blob/1.7.2/schema/bom-1.7.schema.json)).

#### 2.3 Determinism of the output

- Without `SOURCE_DATE_EPOCH`, a BOM gets a random v4 UUID serial number ([bom.rs at cyclonedx-bom-0.9.0](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/cyclonedx-bom-0.9.0/cyclonedx-bom/src/models/bom.rs)) and the current time as its timestamp ([metadata.rs](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/cyclonedx-bom-0.9.0/cyclonedx-bom/src/models/metadata.rs)).
- Since 0.5.9, setting `SOURCE_DATE_EPOCH` fixes the metadata timestamp to that value and omits the serial number ([0.5.9 notes](https://github.com/CycloneDX/cyclonedx-rust-cargo/releases/tag/cargo-cyclonedx-0.5.9); [generator.rs at 0.5.10](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/cargo-cyclonedx-0.5.10/cargo-cyclonedx/src/generator.rs)).
- Inference from the same code: an unparsable `SOURCE_DATE_EPOCH` makes the tool panic rather than return an error.
- The BOM records the tool and its version (`cargo-cyclonedx` 0.5.10) in `metadata.tools` (generator.rs). Inference: two builders must use the same tool version.
- Packages are kept in ordered maps (`BTreeMap`) in the generator. Target kinds use a `HashMap` (generator.rs). Whether their output order is stable was not checked; see "Not reached".
- The SBOM target defaults to the host target. `--target` or `CARGO_BUILD_TARGET` selects it, and `--target-in-filename` adds it to the file name ([README](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/main/cargo-cyclonedx/README.md); [0.5.9 notes](https://github.com/CycloneDX/cyclonedx-rust-cargo/releases/tag/cargo-cyclonedx-0.5.9)).
- Paths in PURLs:
  - A path package inside the workspace gets a relative path.
  - A path package outside the workspace gets a `download_url` qualifier with an absolute `file://` path ([purl.rs at 0.5.10](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/cargo-cyclonedx-0.5.10/cargo-cyclonedx/src/purl.rs)).

#### 2.4 Native code and `build.rs` in its dependency tree (crates.io data)

- The repository's `Cargo.lock` at tag `cargo-cyclonedx-0.5.10` lists 281 packages, 277 of them from crates.io. This includes dev-dependencies and every target ([Cargo.lock](https://github.com/CycloneDX/cyclonedx-rust-cargo/blob/cargo-cyclonedx-0.5.10/Cargo.lock)).
- Each of the 277 was queried in the crates.io API for `lib_links` (the `links` key) and for non-Rust code lines.
  - No crate declares a native `links` library. The only `links` value is `wasm_bindgen` in `wasm-bindgen-shared` 0.2.92.
  - There is no `cc`, `openssl`, `ring` or other C-building crate.
  - Non-Rust lines are scripts, CSS or Python in tooling folders, plus 23 lines of C in `walkdir` 2.4.0.
- It pulls the `windows_*` target crates (0.42.2 to 0.53.0).
  - crates.io describes them as an "Import lib for Windows". For `windows_x86_64_msvc` 0.53.0: 834 KB crate, 8 Rust lines.
  - These are prebuilt import libraries, the kind 04 §11 already lists for the UI stack.
- The crates.io API has no field for `build.rs`, so build scripts could not be counted from crates.io data.

### 3. Rust reproducible builds

#### 3.1 Upstream status

- The rustc test `tests/run-make/reproducible-build` checks that identical compiler invocations give identical output ([rmake.rs](https://github.com/rust-lang/rust/blob/main/tests/run-make/reproducible-build/rmake.rs), `main`).
  - It skips the cross-directory binary checks on macOS and Windows, marked FIXME.
  - It checks binaries with full debuginfo across directories only on Linux targets.
- Tracking issue [rust-lang/rust#129080](https://github.com/rust-lang/rust/issues/129080) is open (updated 2026-10-06). Open entries include:
  - [#88982](https://github.com/rust-lang/rust/issues/88982), Windows binaries not deterministic with path remapping. Its comments trace this to absolute object paths that rustc passes to the linker, which land in the EXE and PDB.
  - [#129117](https://github.com/rust-lang/rust/issues/129117), Windows rlibs with full debuginfo.
  - [#69352](https://github.com/rust-lang/rust/issues/69352), occasional non-reproducibility of rustc itself.
- reproducible-builds.org says:
  - Rust programs are often reproducible with the same toolchain and normalised build paths;
  - build with `--locked`;
  - read `SOURCE_DATE_EPOCH` instead of the clock;
  - enable `rust-embed`'s `deterministic-timestamps` feature;
  - compare two `target` directories with diffoscope.
  - Source: [reproducible-builds.org/docs/rust](https://reproducible-builds.org/docs/rust/) (undated).

#### 3.2 `--remap-path-prefix` and `--remap-path-scope`

- `--remap-path-prefix FROM=TO` rewrites path prefixes textually and on a best-effort basis. When several match, the last one wins. Both relative and absolute forms should be remapped ([rustc book, Remap source paths](https://doc.rust-lang.org/rustc/remap-source-paths.html)).
- `--remap-path-scope` takes `macro`, `diagnostics`, `debuginfo`, `coverage`, `object` or `all`; omitting it means `all` (same page). It was stabilised in Rust 1.95.0, 2026-04-16 ([RELEASES.md](https://github.com/rust-lang/rust/blob/main/RELEASES.md); [PR #147611](https://github.com/rust-lang/rust/pull/147611)).
- Limits stated by the rustc book:
  - scopes do not apply to rustc metadata in rlibs;
  - on `x86_64-pc-windows-msvc` the linker can write absolute host paths and compiler arguments into the PDB;
  - on Apple platforms the OSO entries need the linker's `-oso_prefix`;
  - paths from build scripts and other tools are not covered.
- Since 1.94.0, paths the compiler emits keep the relativeness of their input and of the remapping ([RELEASES.md](https://github.com/rust-lang/rust/blob/main/RELEASES.md), 1.94.0 compatibility notes).

#### 3.3 Cargo `trim-paths`

- In the Cargo book for 1.100, `trim-paths` is nightly-only. It needs `cargo-features = ["trim-paths"]`, `-Z trim-paths` or the `[unstable]` table ([Cargo book, unstable features](https://doc.rust-lang.org/stable/cargo/reference/unstable.html)).
- Values are `none` (the default for every profile, release included), `object` and `all`.
- It remaps:
  - the sysroot to `/rustc/<hash>`;
  - workspace members to paths relative to `.`;
  - the registry to `/cargo/registry/...`;
  - git dependencies to `/cargo/git/...`;
  - path dependencies outside the workspace to `/cargo/deps/...`;
  - the build directory to `/cargo/build-dir`.
- With debuginfo it writes an unremap file `<artifact>.trim-paths.json` holding absolute paths, which should not be distributed. On macOS the dSYM keeps absolute paths (same page).
- Stabilisation:
  - [cargo PR #17488](https://github.com/rust-lang/cargo/pull/17488), merged 2026-10-06 with milestone 1.101.0, closed the tracking issues [cargo#12137](https://github.com/rust-lang/cargo/issues/12137) and [rust#111540](https://github.com/rust-lang/rust/issues/111540).
  - The PR calls the feature best-effort. The exact remap prefixes stay unspecified. The release profile gets no default.
- The nightly Cargo changelog dates Cargo 1.101 to 2026-12-24 and lists `trim-paths` there. It has no stable `trim-paths` entry for 1.100 ([Cargo changelog, nightly](https://doc.rust-lang.org/nightly/cargo/CHANGELOG.html)).
- Real-world report: Mullvad turned on nightly `trim-paths` in July 2026 ([mullvadvpn-app PR #10829](https://github.com/mullvad/mullvadvpn-app/pull/10829), merged 2026-07-29).
  - They pinned a nightly toolchain.
  - Their Rust binaries came out bit-identical on Windows and Linux from different checkouts on one machine.
  - Their DEB package was reproducible; their RPM was not, because of file mtimes.

#### 3.4 `-Cmetadata` and absolute paths of path dependencies

- [cargo#13586](https://github.com/rust-lang/cargo/issues/13586) reported a project not reproducible after being copied to another directory. It was closed on 2026-10-24 by [cargo PR #17624](https://github.com/rust-lang/cargo/pull/17624), milestone 1.101.0.
- The PR drops the absolute paths of path dependencies from the `-Cmetadata` hash, and only when `trim-paths` is on. The nightly changelog lists it under Cargo 1.101 ([changelog](https://doc.rust-lang.org/nightly/cargo/CHANGELOG.html)).
- `RUSTFLAGS` are not hashed into `-C metadata` (since Cargo 1.39, [PR #7417](https://github.com/rust-lang/cargo/pull/7417)). Since Cargo 1.85 they go into `-C extra-filename` instead ([PR #14830](https://github.com/rust-lang/cargo/pull/14830)).
  - Cargo's current source explains why: `RUSTFLAGS` may contain absolute paths that hurt reproducibility.
  - A `--remap-path-prefix` in `RUSTFLAGS` therefore does not change symbol names ([compilation_files.rs](https://github.com/rust-lang/cargo/blob/master/src/compiler/build_runner/compilation_files.rs), `master`).
- Inference: with Cargo 1.100, a multi-crate workspace built in two different directories can produce different symbol names and so different binaries. Building at the same absolute path avoids this until `trim-paths` is available.

#### 3.5 `SOURCE_DATE_EPOCH`, codegen units and other settings

- The [SOURCE_DATE_EPOCH specification](https://reproducible-builds.org/specs/source-date-epoch/) (revision 1.1, 2017-11-27) says:
  - the value is an integer count of seconds since 1970-01-01 UTC;
  - it must not change between builds of the same source; the recommended value is the last modification, for example the last commit time;
  - tools use it instead of the current time and clamp newer timestamps to it;
  - tools must not unset it for child processes;
  - tools may exit with an error on a malformed value.
- Release profile defaults are `codegen-units = 16`, `incremental = false`, `debug = false`, `strip = "none"` and `lto = false` ([Cargo book, profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)).
- In 2024 an openSUSE maintainer reported `codegen-units = 16` as a likely cause of non-reproducible Rust packages ([rb-general, 2024-08-04](https://lists.reproducible-builds.org/pipermail/rb-general/2024-August/003491.html)). The Rust tracking issue does not list codegen units as a known bug (3.1). Inference: `codegen-units = 1` is a cautious choice but not shown to be required.
- `-C linker-features=-lld` reverts to the system linker ([Rust blog, 2025-09-01](https://blog.rust-lang.org/2025/09/01/rust-lld-on-1.90.0-stable/)).

#### 3.6 Linux linkers and build IDs

- rustc uses its bundled `rust-lld` by default on `x86_64-unknown-linux-gnu` since 1.90.0, 2025-09-18 ([RELEASES.md](https://github.com/rust-lang/rust/blob/main/RELEASES.md); [Rust blog](https://blog.rust-lang.org/2025/09/01/rust-lld-on-1.90.0-stable/)).
- No such change for `aarch64-unknown-linux-gnu` was found in RELEASES.md up to 1.100.1 (inference: there the system linker runs through `cc`).
- **GNU ld:**
  - `--build-id` styles are `md5`, `sha1` (the default when no style is given), `xx`, `0x<hex>`, `uuid` and `none`. All are deterministic except `uuid`, which is random.
  - For PE output, `--insert-timestamp` is the default; `--no-insert-timestamp` writes zero, and `SOURCE_DATE_EPOCH` sets the time.
  - Source: [GNU ld manual, Options](https://sourceware.org/binutils/docs/ld/Options.html) (current online edition; version not stated).
- **lld (ELF):** `--build-id` accepts `fast`, `md5`, `sha1`, `tree`, `uuid`, `0x<hex>` and `none`. All but `uuid` and the explicit value are computed from the output's contents ([ld.lld.1](https://github.com/llvm/llvm-project/blob/main/lld/docs/ld.lld.1), dated 2023-07-25).
- **mold** v3.0.0 (2026-10-05, MIT):
  - Its output is deterministic: the same inputs, options and mold version give bit-identical output, unaffected by thread scheduling.
  - It has no host-specific defaults.
  - `--build-id` defaults to `sha256`; `uuid` is random.
  - Source: [docs/mold.md](https://github.com/rui314/mold/blob/main/docs/mold.md).

#### 3.7 Windows: MSVC `link.exe`

- Microsoft's list of linker options does not include `/Brepro`. It does document `/PDBALTPATH` ([MSVC Linker options](https://learn.microsoft.com/en-us/cpp/build/reference/linker-options), updated 2026-11-11).
- The LLVM project blog says link.exe and lld-link write the current time into the PE header. `/Brepro` makes both write a hash of the binary instead ([Deterministic builds with clang and lld](https://blog.llvm.org/2019/11/deterministic-builds-with-clang-and-lld.html), 2019-11-07).
  - The same post says `/pdbaltpath:%_PDB%` keeps the absolute PDB path out of the binary.
  - lld-link alone has `/timestamp:` and `/pdbsourcepath:`.
- rustc's test `brepro-msvc-determinism` passes `-Clink-arg=/Brepro`. It checks that the COFF header timestamp and every debug-directory timestamp match across two builds on MSVC targets ([rmake.rs](https://github.com/rust-lang/rust/blob/main/tests/run-make/brepro-msvc-determinism/rmake.rs)).
- When it emits debuginfo, rustc passes `/PDBALTPATH:%_PDB%` by default, so only the PDB file name enters the binary ([linker.rs](https://github.com/rust-lang/rust/blob/main/compiler/rustc_codegen_ssa/src/back/linker.rs)).
- The PDB itself can still hold absolute host paths and compiler arguments ([rustc book](https://doc.rust-lang.org/rustc/remap-source-paths.html)).

#### 3.8 macOS: Apple's linker

- The open-source ld64 (tag `ld64-957.1`, 2026-04-16) ships its manual as `ld-classic.1`, dated 2020-09-10 ([man page](https://github.com/apple-oss-distributions/ld64/blob/ld64-957.1/doc/man/man1/ld-classic.1)). It says:
  - LC_UUID is a hash of the output's content by default, which matters for reproducible builds;
  - `-random_uuid` and `-no_uuid` change that;
  - `-oso_prefix <path>` removes a prefix from OSO debug-map paths, so build servers can produce identical binaries; `.` means the current directory.
- Apple's libtool and ld64 write timestamps; `ZERO_AR_DATE=1` makes their output deterministic ([LLVM blog, 2019](https://blog.llvm.org/2019/11/deterministic-builds-with-clang-and-lld.html)).
- With debuginfo, the dSYM keeps absolute paths ([Cargo book, trim-paths](https://doc.rust-lang.org/stable/cargo/reference/unstable.html)). The rustc book says OSO entries are not remapped by rustc (3.2).
- On Apple Silicon all code must be signed. The linker signs arm64 binaries ad hoc (`linker-signed`) by default (Apple Developer Forums, DTS replies: [thread 698167](https://developer.apple.com/forums/thread/698167), [thread 732767](https://developer.apple.com/forums/thread/732767)). Whether that signature is deterministic was not verified.

### 4. Packaging tools

- **dpkg-deb** (dpkg 1.23.12 in unstable, 1.22.22 in Debian 13):
  - `SOURCE_DATE_EPOCH` sets the ar container timestamp and clamps tar entry mtimes, since dpkg 1.18.8.
  - Uniform compression for both members is the default since 1.19.0.
  - Source: [dpkg-deb(1)](https://manpages.debian.org/unstable/dpkg/dpkg-deb.1.en.html).
- **rpmbuild:**
  - In rpm 4.19.1.1 (the Enterprise Linux 10 version, see 04 §8) three macros exist and default to 0: `%source_date_epoch_from_changelog`, `%use_source_date_epoch_as_buildtime` and `%clamp_mtime_to_source_date_epoch` ([macros.in at rpm-4.19.1.1](https://github.com/rpm-software-management/rpm/blob/rpm-4.19.1.1-release/macros.in)).
  - The current documentation (rpm 6.1.0, 2026-08-20) replaces the clamp macro with `%build_mtime_policy`. It adds `%_buildhost` and `%_buildtime` overrides ([rpmbuild-config(5)](https://github.com/rpm-software-management/rpm/blob/master/docs/man/rpmbuild-config.5.scd)).
- **flatpak-builder** 1.4.12 (2026-09-15, LGPL-2.1):
  - It sets `SOURCE_DATE_EPOCH` for the build to the manifest's mtime. `--override-source-date-epoch` (since 1.3.1) sets a value instead ([flatpak-builder.xml at 1.4.12](https://github.com/flatpak/flatpak-builder/blob/1.4.12/doc/flatpak-builder.xml); [NEWS](https://github.com/flatpak/flatpak-builder/blob/1.4.12/NEWS)).
  - `flatpak build-export --timestamp=DATE` fixes the commit timestamp. Without it the timestamp is the current time ([flatpak-build-export.xml](https://github.com/flatpak/flatpak/blob/main/doc/flatpak-build-export.xml); flatpak 1.18.6, 2026-11-24).
- **AppImage:**
  - appimagetool 1.9.1 (2025-11-18) plus a `continuous` build (2026-11-06). Its LICENSE is MIT unless a file says otherwise.
  - It passes `-mkfs-time 0` to mksquashfs unless `SOURCE_DATE_EPOCH` is set ([appimagetool.c](https://github.com/AppImage/appimagetool/blob/main/src/appimagetool.c)).
  - It downloads the runtime unless `--runtime-file` is given (same file).
  - mksquashfs 4.7.5 (2026-03-01) builds reproducible images by default (`-reproducible`). It uses `SOURCE_DATE_EPOCH` as the filesystem time and clamps newer file times to it ([USAGE-MKSQUASHFS 4.7.5](https://github.com/plougher/squashfs-tools/blob/master/Documentation/4.7.5/USAGE-MKSQUASHFS.md)).
- **OCI images, Docker BuildKit** v0.35.1 (2026-11-19, Apache-2.0):
  - The `SOURCE_DATE_EPOCH` build argument sets the `created` times in the image config and history. It also sets the `org.opencontainers.image.created` annotation and the timestamps of files from the `local` and `tar` exporters.
  - `rewrite-timestamp=true` (since v0.13) also applies it to files inside the image.
  - Buildx (0.10 and later) passes the host's `SOURCE_DATE_EPOCH` on.
  - Base images are pinned by digest with a source policy.
  - `compatibility-version` pins digest-affecting assembly behaviour.
  - Source: [docs/build-repro.md](https://github.com/moby/buildkit/blob/master/docs/build-repro.md).
- **Buildx attestations:** Buildx adds `mode=min` provenance attestations by default, as extra manifests in the image index. `--provenance=false` or `BUILDX_NO_DEFAULT_ATTESTATIONS` turns them off ([Docker docs, attestations](https://docs.docker.com/build/metadata/attestations/)).
- **tar and zip archives** for portable builds:
  - sort entries;
  - fix or clamp mtimes from `SOURCE_DATE_EPOCH`;
  - record owner and group as numeric 0;
  - avoid PAX time fields;
  - use zip `-X`;
  - use `gzip -n`.
  - Source: [reproducible-builds.org/docs/archives](https://reproducible-builds.org/docs/archives/).

### 5. Comparing two builds and running an independent second build

- **diffoscope:** release 341, 2026-12-04, GPL-3.0-or-later ([diffoscope.org](https://diffoscope.org/); [PyPI](https://pypi.org/project/diffoscope/) metadata `GPL-3+`, Python 3.10 or later).
  - The home page lists ELF, PE32, macOS binaries, RPM, SquashFS, ZIP and Rust object files among its formats.
  - try.diffoscope.org is an online option. Inference: uploading release artefacts there would send them to a third party.
- **reprotest** 0.7.33 (2026-09-21, GPL-3+) builds the same source twice. Between the builds it varies the environment, build path, user, file ordering, home directory, kernel, locales, exec path, time, time zone and umask ([PyPI description](https://pypi.org/project/reprotest/)).
- **rebuilderd** v0.29.0 (2026-11-03, GPL-3.0) independently verifies binary packages of distributions ([repository](https://github.com/kpcyrd/rebuilderd)).
- **Independent builders in practice:** Bitcoin Core publishes one directory per release and builder in `guix.sigs`. Each holds `SHA256SUMS` files of the binaries and a detached PGP signature, and builders add their keys by pull request ([guix.sigs README](https://github.com/bitcoin-core/guix.sigs)).
- reproducible-builds.org notes that bit-identical outputs let a weakly connected, trusted machine sign what a less trusted server built, by comparing checksums ([docs/checksums](https://reproducible-builds.org/docs/checksums/)).
- A CI shape that fits R-SEC-12 (inference from the sources above):
  1. Two jobs build the same signed tag with the pinned toolchain and `--locked`. Both use the same `SOURCE_DATE_EPOCH`, the tag's commit time.
  2. Until `trim-paths` is usable, both build at the same absolute path, or remap with `--remap-path-prefix` through `RUSTFLAGS`.
  3. The second build runs on a different machine and, for real independence, on infrastructure the first does not control.
  4. Each job publishes SHA-256 sums; a mismatch fails the release, and diffoscope explains it.
  5. Debug files (PDB, dSYM, `.trim-paths.json`) are kept out of the compared and shipped set, or handled separately.

## Differences from the plan

1. **CycloneDX edition not pinned** (04 §8 release-artefact bullet, 04 §10 "Release tools" row, 04 §12, O-46).
   - The plan names `cargo-cyclonedx` but no edition, and the tool writes CycloneDX 1.3 unless `--spec-version` is passed.
   - The current edition is 1.7 (ECMA-424 2nd edition). Writing it needs `cargo-cyclonedx` 0.5.10 or later with `--spec-version 1.7`.
2. **The minimum Rust version and `trim-paths`** (ADR-0001 Decision, 04 §10 "Toolchain" row, O-76, 05 M0a).
   - With 1.100.1, Cargo's `trim-paths` is nightly-only. It becomes stable in Cargo 1.101 (planned 2026-12-24).
   - The fix that keeps path-dependency paths out of `-Cmetadata` only works together with `trim-paths`.
   - R-SEC-12 on 1.100 therefore needs identical absolute build paths, or `--remap-path-prefix` wired into every build (inference). Raising the pinned toolchain to 1.101 is the alternative, a decision for @greluc.
3. **"Every package … listed in the SBOM"** (ADR-0014 rule 8, 04 §8 last bullet).
   - `cargo-cyclonedx` describes Cargo packages and targets.
   - Nothing in its documentation covers DEB, RPM, Flatpak, AppImage or OCI packages, or non-Cargo content: the AppImage runtime, the Flatpak runtime and OCI base layers (inference from its README and options).
   - Listing the packages needs another means, which the minimal tool set of O-12 does not yet name.
4. **"No attestations"** (O-12, 04 §12).
   - Docker Buildx attaches provenance attestations by default, so the OCI image build must turn them off to keep O-12.
   - Cosign's `attest` commands are likewise outside O-12 (inference).
5. **"No operating-system code signing"** (O-11, 04 §8).
   - On Apple Silicon the linker always adds an ad hoc signature, so the macOS binaries carry a linker signature even without Developer ID signing (Apple forum, DTS).
   - The plan and the user-guide text should say so. Whether that signature is reproducible is still to verify.
6. **Bit-identical across independent builds on every platform** (R-SEC-12; 05 M0b acceptance).
   - Upstream Rust does not test binary reproducibility across directories on Windows and macOS, and Windows issues are open. PDB and dSYM files keep absolute paths, and link.exe needs the undocumented `/Brepro`.
   - The acceptance would gain from naming the compared artefact set and listing the toolchain parts both builders must share: linker, MSVC toolset and Windows SDK, Xcode and macOS SDK, packaging tools (inference).
7. **Absolute paths in shipped files** (`AGENTS.md` privacy gate: exported files carry no absolute local paths).
   - `trim-paths` writes `<artifact>.trim-paths.json` with absolute paths when debuginfo is on, so that file must stay out of release artefacts.
   - `cargo-cyclonedx` writes an absolute `file://` URL for a path package outside the workspace.
8. **Transparency log and privacy** (04 §12 and O-46: the transparency log is verified in M0).
   - The current state:
     - the default signing log is Rekor v1;
     - Rekor v2 is GA and opt-in;
     - v2 shard URLs rotate about every six months and must come from TUF, not from the pipeline;
     - the trusted root used for offline verification changes without notice.
   - Keyless signing, and key-based signing with the log on, put the workflow identity or public key into a public, immutable log under LF Projects' terms.
   - This concerns the release pipeline, not the app's data-flow inventory (04 §9.3). It may still deserve a line in O-46 (inference).
9. **AppImage runtime pinning** (04 §11, AppImage runtime row).
   - appimagetool downloads the runtime unless `--runtime-file` is given. A reproducible AppImage needs the pinned, verified runtime file passed explicitly.
   - This is consistent with the row, but the release pipeline must do it.

## Not reached or uncertain

- **diffoscope source** on salsa.debian.org: answered with a bot check, not reached. Its full format list (OCI images, PDB, DMG, MSI) is unconfirmed; only the home page list was used.
- **Apple's current linker:** the man page of the linker Xcode uses today was not found as a primary source. Statements on LC_UUID, OSO and timestamps rest on the `ld-classic` page and the 2019 LLVM blog, and may differ for the current linker.
- **Microsoft does not document `/Brepro`.** Its effect rests on the LLVM blog (2019) and rustc's own test.
- **Sigstore public-good rate limits:** no official figures found. The public-good section of docs.sigstore.dev's Public Deployment page is empty. The Fulcio certificate lifetime was not stated in the Fulcio documents read; they say only "short-lived".
- **Linkers on aarch64 Linux:** whether `aarch64-unknown-linux-gnu` uses `rust-lld` by default was not found. Whether the runner images' `cc` passes `--build-id` was not checked.
- **`cargo-cyclonedx` output order:** not verified by running the tool twice, which this research did not allow. Its native-code check rests on crates.io's `lib_links` and line counts; `build.rs` presence is not in the API.
- **Determinism not verified:** the Apple ad hoc linker signature, multi-threaded xz in dpkg-deb, and single-file `.flatpak` bundles.
- **Codegen units:** whether `codegen-units = 16` causes non-determinism today is unverified. The only source is a 2024 mailing-list report.
- **Cargo 1.101 date:** 2026-12-24 is the planned date in the nightly changelog, not a release that has happened.
- **Enterprise Linux 10 RPM macro defaults** (redhat-rpm-config overrides) were not checked.
- **docs.sigstore.dev pages** (signing blobs, verifying) carry no date and are thinner than the Cosign repository's CLI reference. The repository was used as primary.

## Sources

- https://github.com/sigstore/cosign/releases (v3.1.6, v3.1.5, v2.6.6 and earlier dates; v3.0.1, v3.1.1 to v3.1.4 notes) — releases, changes, Rekor v2 signing, deprecations.
- https://github.com/sigstore/cosign/blob/v3.1.6/README.md — air-gap section (out of date), trusted root, troubleshooting, support of the latest and last v2 release.
- https://github.com/sigstore/cosign/blob/v3.1.6/VERSIONING.md — support and deprecation policy.
- https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_sign-blob.md, cosign_verify-blob.md, cosign_sign.md, cosign_generate-key-pair.md — CLI flags.
- https://github.com/sigstore/cosign/blob/v3.1.6/cmd/cosign/cli/options/signblob.go and options/verify.go — deprecated `--tlog-upload` and `--offline` with their replacements.
- https://github.com/sigstore/cosign/blob/v3.1.6/cmd/cosign/cli/sign/privacy/privacy.go — privacy statement and terms URLs.
- https://github.com/sigstore/cosign-installer/releases — v4.1.4.
- https://github.com/sigstore/fulcio (v1.10.2), docs/oidc.md, docs/security-model.md — GitHub Actions SAN and claims, short-lived certificates.
- https://github.com/sigstore/protobuf-specs/blob/main/protos/sigstore_bundle.proto (v0.5.2) — bundle media type v0.3 and contents.
- https://github.com/sigstore/rekor (v1.6.5, README) — v1 GA, 99.5 % SLO, 100 KB limit.
- https://github.com/sigstore/rekor-tiles (v2.4.9, README) — v2 SLO, sharding every ~6 months, TUF-distributed URL.
- https://blog.sigstore.dev/rekor-v2-ga/ (2025-10-10) — Rekor v2 GA, shard URLs, client versions.
- https://blog.sigstore.dev/rekor-evolution/ (2026-06-28) — Rekor v1 stays the default signing log.
- https://tuf-repo-cdn.sigstore.dev/ (targets v14) and https://github.com/sigstore/root-signing/tree/main/targets — live trusted root and signing configs.
- https://lfprojects.org/policies/hosted-project-tools-terms-of-use/ (v1.0, 2023-02-21) — terms of the public-good service.
- https://docs.sigstore.dev/cosign/signing/signing_with_blobs/, https://docs.sigstore.dev/cosign/verifying/verify/, https://docs.sigstore.dev/cosign/system_config/public_deployment/ — bundle guidance; staging only, empty public-good section.
- https://docs.github.com/en/actions/reference/security/oidc — `id-token: write`.
- https://crates.io/api/v1/crates/cargo-cyclonedx and per-version API calls for its 277 locked registry dependencies — versions, licence, MSRV, `lib_links`, line counts.
- https://github.com/CycloneDX/cyclonedx-rust-cargo (releases, README, cli.rs, generator.rs, purl.rs at cargo-cyclonedx-0.5.10; bom.rs and metadata.rs at cyclonedx-bom-0.9.0; Cargo.lock) — spec versions, default 1.3, `SOURCE_DATE_EPOCH` handling, paths.
- https://cyclonedx.org/specification/overview/, https://github.com/CycloneDX/specification/releases (1.7, 1.7.1, 1.7.2), bom-1.7.schema.json — latest edition and required fields.
- https://ecma-international.org/publications-and-standards/standards/ecma-424/ — ECMA-424 2nd edition matches CycloneDX 1.7.
- https://github.com/rust-lang/rust/blob/main/RELEASES.md — 1.100.1, 1.95 `--remap-path-scope`, 1.94 path handling, 1.90 `rust-lld` default.
- https://doc.rust-lang.org/rustc/remap-source-paths.html — remap rules and limits on Windows and Apple.
- https://doc.rust-lang.org/stable/cargo/reference/unstable.html — `trim-paths` on 1.100.
- https://doc.rust-lang.org/nightly/cargo/CHANGELOG.html — `trim-paths` and the `-Cmetadata` fix in Cargo 1.101.
- https://doc.rust-lang.org/cargo/reference/profiles.html — release profile defaults.
- https://github.com/rust-lang/cargo/pull/17488, /pull/17624, /pull/14830, /issues/12137, /issues/13586 — stabilisation, milestones, metadata hash.
- https://github.com/rust-lang/rust/issues/129080, /88982, /129117, /69352; tests/run-make/reproducible-build/rmake.rs, tests/run-make/brepro-msvc-determinism/rmake.rs; compiler/rustc_codegen_ssa/src/back/linker.rs — upstream reproducibility status, `/Brepro` test, `/PDBALTPATH` default.
- https://blog.rust-lang.org/2025/09/01/rust-lld-on-1.90.0-stable/ — `rust-lld` on `x86_64-unknown-linux-gnu`, opt-out.
- https://reproducible-builds.org/docs/rust/, /specs/source-date-epoch/, /docs/build-path/, /docs/archives/, /docs/checksums/ — guidance and the `SOURCE_DATE_EPOCH` specification 1.1.
- https://lists.reproducible-builds.org/pipermail/rb-general/2024-August/003491.html — codegen-units report.
- https://sourceware.org/binutils/docs/ld/Options.html — GNU ld `--build-id` and PE timestamps.
- https://github.com/llvm/llvm-project/blob/main/lld/docs/ld.lld.1 — lld `--build-id`.
- https://github.com/rui314/mold (v3.0.0, docs/mold.md) — determinism and `--build-id`.
- https://learn.microsoft.com/en-us/cpp/build/reference/linker-options (updated 2026-11-11) — no `/Brepro`; `/PDBALTPATH`.
- https://blog.llvm.org/2019/11/deterministic-builds-with-clang-and-lld.html — `/Brepro`, `/pdbaltpath`, `ZERO_AR_DATE`.
- https://github.com/apple-oss-distributions/ld64 (ld64-957.1, doc/man/man1/ld-classic.1) — LC_UUID and `-oso_prefix`.
- https://developer.apple.com/forums/thread/698167, https://developer.apple.com/forums/thread/732767 — Apple Silicon signing requirement, linker ad hoc signature.
- https://manpages.debian.org/unstable/dpkg/dpkg-deb.1.en.html — dpkg-deb `SOURCE_DATE_EPOCH`.
- https://github.com/rpm-software-management/rpm (rpm-6.1.0 release; macros.in at rpm-4.19.1.1; docs/man/rpmbuild-config.5.scd) — rpmbuild macros.
- https://github.com/flatpak/flatpak-builder (1.4.12, doc and NEWS), https://github.com/flatpak/flatpak/blob/main/doc/flatpak-build-export.xml — Flatpak timestamps.
- https://github.com/AppImage/appimagetool (1.9.1, continuous, src/appimagetool.c, LICENSE) — mkfs time and runtime download.
- https://github.com/plougher/squashfs-tools (4.7.5, Documentation/4.7.5/USAGE-MKSQUASHFS.md) — reproducible images and `SOURCE_DATE_EPOCH`.
- https://github.com/moby/buildkit (v0.35.1, docs/build-repro.md) — BuildKit reproducibility.
- https://docs.docker.com/build/metadata/attestations/ — default provenance attestations.
- https://diffoscope.org/ and https://pypi.org/pypi/diffoscope/json — diffoscope 341, licence, formats.
- https://pypi.org/pypi/reprotest/json — reprotest 0.7.33 and its variations.
- https://github.com/kpcyrd/rebuilderd — rebuilderd v0.29.0.
- https://github.com/bitcoin-core/guix.sigs — independent builders publishing signed SHA256SUMS.
- https://github.com/mullvad/mullvadvpn-app/pull/10829 — a Rust desktop app's reproducibility results with `trim-paths`.
