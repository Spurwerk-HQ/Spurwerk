# rustls crypto providers and the platform verifier's network access (O-14, O-54)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/169; kept on a research branch, never merged. Last reviewed: 2026-12-20.

## Question

(a) Which `rustls` crypto providers are maintained and released as stable today? For each: latest stable
version and date, licence, native code (C, C++ or assembler, what `build.rs` does, prebuilt objects or
bindings, tools needed at build time), whether it builds for the targets of 03 §4.17 (Windows, macOS and
Linux on x86-64 and arm64, inside the Flatpak and for the AppImage built on glibc 2.39), FIPS options and
maintenance signals. Which provider does the latest `rustls` enable by default, and which provider do the
HTTP client crates `reqwest`, `ureq` and `hyper-rustls` use by default?

(b) Does `rustls-platform-verifier`, or the operating system's verifier behind it, open network connections
of its own on Windows, macOS and Linux (revocation data, intermediate certificates, roots)? Can the app
switch that off, and what is lost if it does?

Context: O-14 (provider, native-code register 04 §11), O-54 (the verifier's network access, data-flow
inventory 04 §9.3), 04 §10 (TLS and HTTP client rows), R-SEC-1, R-SEC-4, ADR-0025, ADR-0031.

## Answer (short)

**(a) Providers.** `rustls` 0.23.49 (2026-12-11) is the latest stable release. It enables `aws-lc-rs` by
default; `ring` is an optional feature whose provider is deprecated since 0.23.48 because *ring* has no
post-quantum key exchange. The 0.24 line, so far only `-dev` pre-releases, moves both providers into
separate crates and requires the app to name its provider.

| Provider | Stable | Native code | Post-quantum (X25519MLKEM768) | FIPS |
|---|---|---|---|---|
| `aws-lc-rs` 1.20.0 + `aws-lc-sys` 0.48.0 | 2026-12-12 | AWS-LC in C and assembler, compiled by the build script with a C compiler; prebuilt NASM objects for Windows x86-64 | Yes, preferred by default | `fips` feature (`aws-lc-fips-sys`, needs CMake and Go) |
| `ring` 0.17.14 | 2025-03-11 | C and assembler compiled by the build script; precompiled objects for Windows x86 and x86-64 | No | No |
| `rustls-graviola` 0.4.6 + `graviola` 0.4.6 | 2026-12-04 | No C, no build script; assembler as inline `asm!` in Rust; x86-64 and aarch64 only, with required CPU features | Yes | None stated |
| `rustls-symcrypt` 0.3.0 | 2026-12-13 | Links the SymCrypt C library dynamically; it must be installed at build and run time; no macOS | Yes | Not stated |
| `rustls-openssl` 0.4.2 | 2026-10-02 | Links OpenSSL (system, or built from source with the `vendored` feature) | Feature `prefer-post-quantum`, default | `fips` feature |
| `rustls-pure` 0.15.6 | 2026-11-30 | None (pure Rust, RustCrypto) | Yes | None stated; no outside audit; no RSA verification |

`rustls-mbedcrypto-provider` 0.1.2 (Mbed TLS, MPL-2.0) and `boring-rustls-provider` 5.0.1 (BoringSSL) are
stable too but build their C libraries with CMake and bindgen. `rustls-rustcrypto` and `rustls-scytale`
have only pre-releases; `rustls-wolfcrypt-provider` is not on crates.io.

HTTP clients: `reqwest` 0.13.5 defaults to `rustls` with `aws-lc-rs` **and `rustls-platform-verifier`**;
`ureq` 3.6.0 defaults to `rustls` with `aws-lc-rs` and the bundled `webpki-roots`; `hyper-rustls` 0.27.11
defaults to `aws-lc-rs` and `rustls-native-certs`. All three let features or builder methods change both.

**(b) Verifier.** `rustls-platform-verifier` 0.7.1 (2026-09-24) is still the latest release.

- **Windows:** yes. It calls `CertGetCertificateChain` with end-certificate revocation checking and none of
  the flags that stop network retrieval. Microsoft documents that this configuration fetches CRLs, OCSP
  responses, missing intermediates (AIA) and third-party roots from the network.
- **macOS:** yes. It evaluates with the SSL policy only. Apple documents that this allows fetching missing
  intermediates, and that evaluation may need the network for revocation checking. Apple does not document
  its default revocation policy.
- **Linux:** no. The crate verifies with `rustls-webpki` against the CA files that `rustls-native-certs`
  loads once. It does no revocation checking and no fetching.
- **Switching off:** the crate has no feature, option or API for this. Turning it off means another
  verifier: our own OS verifier with the blocking flags, or `rustls-webpki` with the OS store's roots or
  with `webpki-roots`. Each loses something: revocation checks beyond a stapled OCSP response, chains whose
  server omits an intermediate, roots Windows has not cached yet, or the OS's trust decisions.

## Findings

All facts were checked on 2026-12-20 at the sources listed under "Sources", for the versions named.

### 1. rustls itself

| Fact | Version | Source |
|---|---|---|
| Latest stable 0.23.49, released 2026-12-11; newest pre-release 0.24.0-dev.4 (2026-12-18) | 0.23.49 | crates.io API; GitHub release `v/0.23.49` |
| Licence `Apache-2.0 OR ISC OR MIT`; MSRV 1.71 | 0.23.49 | `rustls/Cargo.toml` at tag `v/0.23.49` |
| Default features: `aws_lc_rs`, `logging`, `prefer-post-quantum`, `std`, `tls12`. The `aws_lc_rs` feature also turns on `aws-lc-rs/prebuilt-nasm`. `ring` and `fips` are optional; `fips` selects `aws-lc-rs` in FIPS mode | 0.23.49 | `rustls/Cargo.toml` |
| `rustls`'s own `build.rs` only sets a `cfg` for the nightly `read_buf` feature | 0.23.49 | `rustls/build.rs` |
| The process-wide default provider is chosen from the crate features when exactly one of `aws-lc-rs` and `ring` is enabled; with both or with `custom-provider` the app must call `CryptoProvider::install_default()`, or the implicit builders panic. The default is stored in a `OnceLock` inside `rustls` | 0.23.49 | `rustls/src/crypto/mod.rs` |
| 0.23.48 (2026-12-03): `rustls::crypto::ring::default_provider()` deprecated because *ring* lacks post-quantum algorithms; `X25519MLKEM768` is always the first preference of the `aws-lc-rs` provider; P-384 is now preferred among the classical groups | 0.23.48 | Release notes `v/0.23.48`; `src/crypto/ring/mod.rs` at `v/0.23.49` |
| 0.23.49: the builders that use the process default (`ClientConfig::builder()` and others) are deprecated in favour of `builder_with_provider()`; a client sends key shares for `X25519MLKEM768` and `SECP384R1` | 0.23.49 | Release notes `v/0.23.49` |
| 0.24 (pre-release): providers move to the crates `rustls-aws-lc-rs` and `rustls-ring`, and every `ClientConfig` needs an explicit provider. The README recommends `rustls-aws-lc-rs`; it calls `rustls-ring` easier to build but without post-quantum algorithms. On crates.io both crates have only pre-releases or a `0.0.1` placeholder | 0.24.0-dev.4 | `README.md` at tag `v/0.24.0-dev.4`; crates.io API |
| Third-party providers are listed in the README (0.23.49) and in `PROVIDERS.md` on `main` (last changed 2026-10-23). The rustls maintainers state they have not evaluated these projects | `main` | `PROVIDERS.md` |

### 2. Providers in detail

**`aws-lc-rs` 1.20.0 with `aws-lc-sys` 0.48.0** (both released 2026-12-12)

- **Licence**, read in the files at tag `v1.20.0`:
  - `aws-lc-rs/LICENSE`: `ISC AND (Apache-2.0 OR ISC)`.
  - `aws-lc-sys/LICENSE`: new AWS-LC code is `Apache-2.0 OR ISC`. Code from BoringSSL is ISC or Apache-2.0, code from OpenSSL is Apache-2.0, mlkem-native and mldsa-native are `Apache-2.0 OR ISC OR MIT`, Fiat Cryptography is MIT, and the jitter entropy source is BSD-3-Clause.
  - The `license` field of `aws-lc-sys` combines these: `ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)`.
- **Native code:**
  - `aws-lc-sys` bundles the C and assembler sources of AWS-LC (commit `aadfbaa4…`) and compiles them in its build script (`builder/main.rs`) with the `cc` crate. A CMake builder can be chosen through `AWS_LC_SYS_CMAKE_BUILDER`, and `AWS_LC_SYS_SYSTEM_DIR` links a system AWS-LC instead.
  - Universal pre-generated bindings ship with the crate, so bindgen is never needed for non-FIPS builds.
  - The crate package includes prebuilt NASM object files (`/builder/**/*.obj`) for Windows x86-64. They are used only when no NASM is installed, FIPS is off and the `prebuilt-nasm` feature or `AWS_LC_SYS_PREBUILT_NASM=1` is set. `rustls`'s default feature sets `prebuilt-nasm`. The project's CI checks that the objects match a fresh NASM build.
  - No step of the documented build downloads anything.
- **Build tools** (requirements pages at `v1.20.0`):
  - Non-FIPS builds need a C/C++ compiler only, never CMake, Go or bindgen.
  - Windows x86-64 also needs NASM, or uses the prebuilt objects.
  - Windows arm64 needs `clang-cl` from the Visual Studio Build Tools.
  - macOS needs the Xcode Command Line Tools.
- **Targets:** the platform support page lists build and tests for `x86_64` and `aarch64` on `unknown-linux-gnu`, `apple-darwin` and `pc-windows-msvc`.
- **FIPS:**
  - The `fips` feature switches to `aws-lc-fips-sys` 0.14.6 (2026-12-17), which binds AWS-LC-FIPS 4.x. Its `license` field adds `OpenSSL`.
  - It always needs CMake and Go; on Windows also NASM, Ninja and bindgen, because no FIPS bindings are pre-generated there.
  - On Windows and macOS it builds shared libraries that must ship next to the executable.
- **Maintenance:**
  - Roughly monthly releases, from 1.18.0 on 2026-08-07 to 1.20.0.
  - RustSec lists five advisories for `aws-lc-sys` in 2026 (RUSTSEC-2026-0044 to -0048, March), patched in 0.38.0 and 0.39.0.
  - rustls's default provider since 0.23.

**`ring` 0.17.14** (2025-03-11)

- **Licence**, read in the files of the published commit `2723abbc…`:
  - Cargo `license` field: `Apache-2.0 AND ISC`.
  - `LICENSE`: new code is ISC; code taken from BoringSSL is Apache-2.0, or ISC where taken under that licence; a `once_cell` polyfill is Apache-2.0 or MIT.
- **Native code:** the build script (`build.rs`, with `cc` 1.2.8) compiles C and assembler. The crates.io package contains the Perl-generated assembler (`pregenerated/`), so no Perl is needed. For Windows x86 and x86-64 it contains precompiled object files, so no assembler is needed (`BUILDING.md`).
- **Build tools:** a C toolchain. On Windows that is the Visual Studio 2022 Build Tools with "Desktop development with C++"; Windows arm64 also needs the ARM64 build tools and clang.
- **Targets:** Windows x86-64 and arm64, macOS and Linux are documented in `BUILDING.md`.
- **FIPS:** none.
- **Post-quantum:** no; this is why rustls 0.23.48 deprecated its provider.
- **Maintenance:**
  - No release since 2025-03-11. The repository has no tags.
  - `main` is active (commits up to 2026-12-15) and carries the unreleased version 0.17.16000.
  - RUSTSEC-2025-0007 (unmaintained, 2025-02-20) was withdrawn on 2025-02-22. Its last update says the situation is back to normal after the rustls team got access.
  - RUSTSEC-2025-0010 says the project patches only the latest release.

**`rustls-graviola` 0.4.6 with `graviola` 0.4.6** (2026-12-04)

- **Licence:** `Apache-2.0 OR ISC OR MIT-0`. That is the Cargo field; the README states it for new code and for the s2n-bignum code it includes, and every file carries an SPDX line.
- **Native code:**
  - No C and no build script; the crate contains only `Cargo.toml`, `README.md`, `src` and `tests`.
  - The formally verified assembler from s2n-bignum is embedded as Rust inline assembly (`core::arch::asm!`).
  - The README says it builds with rustc alone, without a C compiler or assembler.
  - MSRV: `graviola` 1.89, `rustls-graviola` 1.85.
- **Targets:**
  - x86-64 and aarch64 only, with required CPU features. On x86-64 the library checks at its entry points for `aes`, `pclmulqdq`, `bmi1`, `adx`, `avx` and `avx2`, and an `assert!` panics on a CPU without them. `COMPATIBILITY.md` marks Intel Haswell (no ADX) as unsupported and Broadwell and later as supported.
  - On aarch64 it needs `aes`, `sha2`, `pmull` and `neon`.
  - CI builds and tests on Linux x86-64, macOS (`macos-latest`), Windows (`windows-latest`) and aarch64 Linux via cross; Windows arm64 is not in CI.
- **Protocol coverage:** TLS 1.3 and TLS 1.2 ECDHE suites; key exchange `X25519MLKEM768` first.
- **FIPS:** none stated.
- **Maintenance:** the README calls the project very new and asks for caution. Releases 0.4.1 to 0.4.6 came between 2026-06-24 and 2026-12-04. The 0.24 README of rustls names it first among third-party providers.

**`rustls-symcrypt` 0.3.0** (2026-12-13)

- **Crates:** `symcrypt` 0.6.0 and `symcrypt-sys` 0.5.0, from Microsoft.
- **Licence:** `Apache-2.0 OR ISC OR MIT` for the provider and `MIT OR Apache-2.0` for the bindings (crates.io fields). The licence of the SymCrypt C library was not read.
- **Native code:** it links dynamically against SymCrypt 103.13.0 or a later 103.x, which must be present at build and run time.
  - Windows: `symcrypt.dll` and `symcrypt.lib`, downloaded from SymCrypt's releases and found through `SYMCRYPT_LIB_PATH`.
  - Linux: a package from Microsoft's package repository; preinstalled on Azure Linux 3.
  - `symcrypt-sys` uses bindgen.
  - The first crypto operation panics if the loaded library is too old.
- **Targets:** Windows user mode on AMD64 and ARM64, Ubuntu and Azure Linux 3; no macOS. QUIC is not supported.
- **Post-quantum:** `SECP384R1MLKEM1024`, `X25519MLKEM768` and others, enabled by default.
- **FIPS:** not stated in the README.

**`rustls-openssl` 0.4.2** (2026-10-02)

- **Licence:** MIT.
- **Native code:** it links OpenSSL through `openssl` 0.10 and `openssl-sys` 0.9.
  - By default it uses a system OpenSSL: `pkg-config` on Unix, Homebrew on macOS, vcpkg on Windows.
  - The `vendored` feature compiles OpenSSL from source, which needs a C compiler, Perl and make (`openssl` crate docs, 0.10.83).
- **Features:** `tls12` and `prefer-post-quantum` by default; `fips` optional.
- **Maintenance:** one repository (`tofay/rustls-openssl`) with releases in 2025 and 2026.

**Others:**

- `rustls-mbedcrypto-provider` 0.1.2 (2026-10-23): MPL-2.0. It uses `mbedtls` 0.13.5, whose `mbedtls-sys` builds Mbed TLS with CMake, bindgen and `cc` and is `Apache-2.0 OR GPL-2.0-or-later`.
- `boring-rustls-provider` 5.0.1 (2026-06-18): MIT; called work in progress by rustls. It uses `boring-sys`, which builds BoringSSL with CMake and bindgen.
- `rustls-pure` 0.15.6 (2026-11-30): MIT.
  - Pure Rust on RustCrypto, with `forbid(unsafe_code)` in the provider. It offers TLS 1.3 only, with `X25519MLKEM768` first.
  - It does not verify RSA signatures and refuses any chain that contains one. Its README says this makes it unsuitable for clients of arbitrary public servers, and that it has had no outside audit.
  - Its repository was created on 2026-11-18.
- Only pre-releases: `rustls-rustcrypto` (0.1.0-pre.0, 2026-11-09, called experimental) and `rustls-scytale` (0.11.0-dev.3.1).
- `rustls-wolfcrypt-provider`: crates.io answers 404.
- `rustls-ccm` 0.2.1 adds AES-CCM suites and is not a complete provider.

### 3. Building for the targets of 03 §4.17

- **Flatpak:** the `flatpak-builder` reference says the build sandbox has no network access.
  - None of `aws-lc-sys` (non-FIPS), `ring` (crates.io package) or `graviola` downloads anything during the build, by their own documentation.
  - `aws-lc-sys` and `ring` need a C compiler inside the SDK; `graviola` needs only rustc.
  - `rustls-symcrypt` needs SymCrypt inside the sandbox, and `rustls-openssl` needs OpenSSL there or a vendored build.
  - No build was run.
- **AppImage on glibc 2.39:** none of the requirement pages read names a glibc minimum. C code compiled on a glibc 2.39 build host links against that glibc (inference, not tested).
- **Windows:** `aws-lc-rs` and `ring` need the MSVC Build Tools; arm64 needs clang (`ring`) or `clang-cl` (`aws-lc-rs`).
- **macOS on Apple Silicon:** both need the Xcode Command Line Tools.

### 4. HTTP client crates

| Crate | Default TLS | Provider | Verifier and roots | Changeable |
|---|---|---|---|---|
| `reqwest` 0.13.5 (2026-09-08) | `default-tls` = `rustls` | `aws-lc-rs` | `rustls-platform-verifier` | Feature `rustls-no-provider` keeps the platform verifier but leaves the provider to the app. `native-tls` features switch to the OS TLS library. `ClientBuilder::tls_certs_only()` uses only the given roots and switches the built-in roots off. `tls_backend_preconfigured()` takes a complete rustls configuration. The default features also include `system-proxy` |
| `ureq` 3.6.0 (2026-12-05) | `rustls` | `aws-lc-rs` | `webpki-roots` (bundled Mozilla roots) | Feature `platform-verifier`; `rustls-no-provider` (marked unstable) leaves the provider to the app; `native-tls` |
| `hyper-rustls` 0.27.11 (2026-12-15) | rustls | `aws-lc-rs` | `rustls-native-certs` (feature `native-tokio`) | Features `ring`, `fips`, `webpki-tokio`, optional `rustls-platform-verifier` |

Sources: each crate's `Cargo.toml` at its release tag, and `reqwest`'s `src/async_impl/client.rs` at `v0.13.5`.

### 5. rustls-platform-verifier 0.7.1

**The crate.**

- 0.7.1 was released on 2026-09-24. Licence `MIT OR Apache-2.0`, MSRV 1.85; it requires `rustls` ^0.23.27, so it does not take 0.24.
- It has no build script. Its features are `ffi-testing`, `dbg`, `cert-logging` and `docsrs`; none changes network behaviour.
- The public API is `Verifier::new(provider)`, `Verifier::new_with_extra_roots(roots, provider)` and the extension traits `BuilderVerifierExt` and `ConfigVerifierExt`. None has a setting for revocation or network access.
- `main` is 23 commits ahead and unreleased. Windows now uses generated bindings with `windows-link` 0.101 instead of `windows-sys`, and the chain flags are unchanged.

**Dependencies per platform.**

- **Windows:** `windows-sys` `>=0.52.0, <0.62.0` with `Win32_Foundation` and `Win32_Security_Cryptography`. Its newest matching release, 0.61.2, links through `windows-link` 0.2.1, which declares imports with `raw-dylib`. The older 0.59 and 0.60 in the range use `windows-targets`, the crates with prebuilt import libraries.
- **macOS:** `security-framework` 3.7.0, `security-framework-sys` 2.17.0 (no build script) and `core-foundation`: bindings to the system frameworks.
- **Linux:** `rustls-native-certs` 0.8 and `rustls-webpki` 0.103, both Rust.

**Windows.** Source: `src/verification/windows.rs` at `v/0.7.1`.

- **Chain engine:** the default engine (`hChainEngine` = `NULL`, which is `HCCE_CURRENT_USER`). With extra roots, a second engine with an exclusive root store and no flags is tried when the first chain ends in a partial chain or an untrusted root.
- **`CertGetCertificateChain` flags:** `CERT_CHAIN_REVOCATION_CHECK_END_CERT | CERT_CHAIN_REVOCATION_ACCUMULATIVE_TIMEOUT | CERT_CHAIN_CACHE_END_CERT`, with `dwUrlRetrievalTimeout` = 10,000 ms.
- **Stapled OCSP:** a stapled response is attached to the end certificate as `CERT_OCSP_RESPONSE_PROP_ID`.
- **Policy check:** `CertVerifyCertificateChainPolicy(CERT_CHAIN_POLICY_SSL)` with `CERT_CHAIN_POLICY_IGNORE_ALL_REV_UNKNOWN_FLAGS`, so revocation that cannot be determined does not fail the connection.
- **Flags not set in production:** `CERT_CHAIN_REVOCATION_CHECK_CACHE_ONLY`, `CERT_CHAIN_CACHE_ONLY_URL_RETRIEVAL`, `CERT_CHAIN_DISABLE_AIA` and `CERT_CHAIN_DISABLE_AUTH_ROOT_AUTO_UPDATE`. `CERT_CHAIN_CACHE_ONLY_URL_RETRIEVAL` appears only in the engine for tests (`cfg(test)`, `ffi-testing`, `dbg`).

What Microsoft documents (CertGetCertificateChain, updated 2024-08-14):

- **Network by default:** with `CERT_CHAIN_REVOCATION_CHECK_END_CERT` set and none of the flags above, network retrieval of CRLs, OCSP responses, AIA issuers, Windows CTL cabs and third-party roots is the default. The page recommends exactly the crate's set of flags and timeout for TLS server certificates.
- **Stapling:** with a valid stapled OCSP response no retrieval is needed for the end certificate.
- **The blocking flags:**
  - `CERT_CHAIN_REVOCATION_CHECK_CACHE_ONLY` limits revocation checking to cached URLs.
  - `CERT_CHAIN_CACHE_ONLY_URL_RETRIEVAL` limits chain building to cached URLs (CTL cabs, third-party roots, AIA issuers). It does not apply to revocation.
  - `CERT_CHAIN_DISABLE_AIA` turns off AIA retrieval.
  - `CERT_CHAIN_DISABLE_AUTH_ROOT_AUTO_UPDATE` stops the automatic update of third-party roots from Windows Update.
- **Where roots come from:** most roots are in a crypt32.dll resource; the others, and the CTL cabs, come from Microsoft's CDN. The CTL cabs are normally prefetched by the cryptsvc service.
- **Timeouts:** without the accumulative flag each revocation URL may take 15 s by default. With the flag and the 10 s retrieval timeout, all revocation retrievals together take at most 10 s.

Machine-wide settings ("Configure trusted roots and disallowed certificates", updated 2025-05-15):

- Windows downloads the trusted and the disallowed CTLs from `ctldl.windowsupdate.com`, daily.
- The policy values `DisableRootAutoUpdate` and `EnableDisallowedCertAutoUpdate` under `HKLM\SOFTWARE\Policies\Microsoft\SystemCertificates\AuthRoot` turn these updates off. They are administrator settings for the whole machine, not an app setting.

The destinations of the retrievals the verifier triggers are the URLs written in the server's certificates (CRL distribution points, OCSP responder, CA issuer) and Microsoft's CDN. Neither the app nor the user chooses them.

**macOS.** Source: `src/verification/apple.rs` at `v/0.7.1`.

- **Calls:** `SecPolicy::create_ssl(server, hostname)` as the only policy, `SecTrust::create_with_certificates`, `set_trust_verify_date`, `set_trust_ocsp_response` for a stapled response, `set_anchor_certificates` with `set_trust_anchor_certificates_only(false)` for extra roots, and `evaluate_with_error`.
- **Not used:** no revocation policy object and no `set_network_fetch_allowed`. A comment notes that even the test mode does not stop online revocation fetching or root downloads.

What Apple documents:

- `SecTrustSetNetworkFetchAllowed` (macOS 10.9+): network fetch of missing intermediates is on by default when the evaluation includes the SSL policy.
- `SecTrustEvaluateWithError` (macOS 10.14+): the search for missing certificates may go over the network. Apple warns against calling it on the main run loop, because evaluation may need the network to fetch intermediates or to check revocation.
- `SecPolicyCreateRevocation` with `kSecRevocationNetworkAccessDisabled`: only locally cached replies are consulted.
- `SecTrustSetOCSPResponse`: a stapled response can make contacting the OCSP server unnecessary.

The default revocation policy is not documented:

- Apple DTS wrote in May 2017 that its details are deliberately undocumented and may change (forum thread 24298).
- In December 2025 (thread 808875) Apple DTS wrote that Apple clients learn about revocation through a separate path that is not documented in detail, do not use CRLs directly, and skip the OCSP check for Let's Encrypt certificates, which no longer support OCSP.
- These are forum statements, not reference documentation.

`security-framework` 3.7.0 offers both controls as safe functions: `SecTrust::set_network_fetch_allowed` and `SecPolicy::create_revocation` with `RevocationPolicy::NETWORK_ACCESS_DISABLED`. `rustls-platform-verifier` calls neither.

**Linux, the Flatpak and the AppImage.** Source: `src/verification/others.rs` at `v/0.7.1` and the README.

- The verifier is `rustls`'s `WebPkiServerVerifier`.
- Its roots come from `rustls_native_certs::load_native_certs()`, which reads `SSL_CERT_FILE`, `SSL_CERT_DIR` and the paths that `openssl-probe` finds (0.8.5). They are loaded once.
- The README states no revocation support on Linux: the fallback verifier is given no CRLs.
- Nothing is fetched from the network.

**Switching the network access off: options and losses.**

1. **In `rustls-platform-verifier` 0.7.1:** not possible. It has no feature, option or API for it. A change upstream or a fork would be needed.
2. **An OS verifier of our own with the blocking flags:**
   - Windows: the four flags above.
   - macOS: `set_network_fetch_allowed(false)` and a revocation policy with network access disabled.
   - On Windows this means FFI calls that are `unsafe` (as in the crate's own code), so `unsafe` in one of our crates or in a dependency we write. On macOS the `security-framework` functions are safe.
   - Lost: revocation information beyond the cache and a stapled response. Windows already ignores unknown revocation, so a missing answer would not fail the connection. Servers that omit an intermediate would fail. On Windows, a server whose third-party root is not yet cached would fail as an untrusted root.
3. **`rustls-webpki` with the roots of the OS store** (`rustls-native-certs`: the `schannel` crate on Windows, `security-framework` on macOS, files on Linux):
   - No network on any platform.
   - Lost: the OS's distrust and constraint decisions; the platform verifier's README states that with `rustls-native-certs` all roots are treated equally. Also lost: revocation, AIA, and Windows' automatic root update.
4. **`rustls-webpki` with `webpki-roots` 1.0.12** (CDLA-Permissive-2.0, Mozilla's roots compiled in):
   - No network and no OS store.
   - Updates need an app release, and the user's own roots are not seen, such as an enterprise CA or the private CA of a JMRI reverse proxy (R-SEC-4 then needs a pinned certificate).
5. **On Windows, administrators can switch off the root and CTL updates machine-wide.** This does not cover revocation or AIA, and the app does not control it.

## Differences from the plan

1. **04 §10, TLS row.**
   - The versions are still current: `rustls` 0.23.49 is the newest 0.23.x and `rustls-platform-verifier` 0.7.1 the newest release.
   - Since 0.23.48 the *ring* provider is deprecated and the `aws-lc-rs` provider prefers `X25519MLKEM768`. Since 0.23.49 the implicit-provider builders are deprecated.
   - The coming 0.24 splits the providers into separate crates, and `rustls-platform-verifier` 0.7.1 accepts only `rustls` 0.23.
   - The note "Crypto provider is a native-code exception" holds for `aws-lc-rs`, `ring`, `rustls-symcrypt`, `rustls-openssl`, `rustls-mbedcrypto-provider` and `boring-rustls-provider`. It does not hold for `rustls-pure`, which has no native code. `rustls-graviola` has inline assembler only, no C and no build script.
2. **04 §11, candidates line ("`aws-lc-rs` or `ring`, C and assembler").** The line omits two kinds of prebuilt objects that a build links:
   - `ring` ships precompiled objects for Windows x86 and x86-64.
   - `aws-lc-sys` ships prebuilt NASM objects for Windows x86-64, and rustls's default feature turns them on; they are used when the build machine has no NASM.
   The `fips` route of `aws-lc-rs` adds CMake and Go at build time, and on Windows and macOS shared libraries in the release. Other stable providers exist, as listed in §2 above.
3. **04 §11, row "System bindings … `rustls-platform-verifier`" ("to verify in M0").**
   - Windows: through `windows-sys` 0.61.2 and `windows-link` 0.2.1 it imports with `raw-dylib` and carries no prebuilt import libraries. An older `windows-sys` in the allowed range (0.59, 0.60) would bring `windows-targets` with prebuilt import libraries.
   - macOS: bindings only. Linux: no native code.
   - None of these compiles C.
4. **04 §10, HTTP client row ("Opens no connection beyond the request").**
   - With `rustls-platform-verifier`, which is `reqwest`'s default, the OS verifier on Windows and macOS can open connections beyond the request: CRL and OCSP for the end certificate, missing intermediates, and roots on Windows.
   - `ureq`'s default (`webpki-roots`) and `hyper-rustls`'s default (`rustls-native-certs`) do not use the OS verifier.
5. **O-54 and the correction note of 2026-12-17 in 04 §9.3.**
   - The verifier does fetch on Windows and macOS, and not on Linux.
   - "A configuration that prevents it" does not exist in the crate. Preventing the fetches takes a different verifier (§5, options 2 to 4) or a change upstream.
   - The servers contacted are chosen by the certificates (CA URLs) and, on Windows, Microsoft's CDN; neither the user nor the app chooses them.
6. **04 §9.1 and R-SEC-4 ("verified with the operating system's trust store").** On Linux, `rustls-platform-verifier` verifies with `rustls-webpki` against CA files loaded once, without revocation. Inside the Flatpak these are the files visible in the sandbox.
7. **The Depot transport proposal** (`docs/spec/depot/0.1.0-draft.1/README.md`, item 2, for review under O-87).
   - It requires `X25519MLKEM768`, which *ring* cannot provide. `aws-lc-rs`, `graviola`, `rustls-symcrypt` and `rustls-pure` offer it.
   - Item 1 keeps "certificate lookups" outside the Depot flow, and the OS verifier's fetches on Windows and macOS are such lookups.
8. **AGENTS.md and the rule of no global mutable state.** `rustls` keeps its process-default provider in a `OnceLock`. `builder_with_provider()` and `BuilderVerifierExt` avoid relying on it, and 0.23.49 deprecates the implicit path. This is a fact about the dependency, not a conflict found in the plan.

## Not checked

- **No build was run:**
  - no provider was built in the Freedesktop SDK 26.08 with the Rust extension, on a glibc 2.39 host for the AppImage, or for Windows arm64;
  - in particular `graviola` on `aarch64-pc-windows-msvc`, which its CI does not cover;
  - whether the Freedesktop SDK 26.08 contains the C compiler that `aws-lc-sys` and `ring` need.
- **Which CA bundle `rustls-native-certs` finds inside the Flatpak**, the runtime's or the host's, and whether Flatpak passes the host's trust settings to file readers.
- **Windows:**
  - whether the URL retrievals run in the app's process or in a system service;
  - whether they use the system proxy;
  - how often they happen in practice for the destinations D2, D3 and D7.
- **macOS:**
  - which process performs the fetches;
  - which certificates the default policy checks for revocation, which Apple leaves undocumented;
  - whether Apple's separate revocation path makes any request for the app.
  - macOS 27 documentation was not read; the Apple pages carry no version date.
- **Licences read from crates.io metadata only, not from the files:**
  - `rustls-symcrypt`, `symcrypt`, the SymCrypt C library, `rustls-openssl`, `rustls-mbedcrypto-provider`, `boring-rustls-provider` and `rustls-pure`;
  - for `rustls-pure` also GitHub's licence detection.
- **Provider details:**
  - FIPS status of SymCrypt;
  - the OpenSSL version that `rustls-openssl`'s post-quantum groups need;
  - the build of Mbed TLS and BoringSSL on Windows and macOS;
  - the role of `rustls-post-quantum` 0.2.4 next to the built-in post-quantum groups.
- **Libraries and advisories:**
  - `core-foundation-sys`'s build script;
  - the five RustSec advisories for `rustls` in 2026, and any `ring` advisory after 2025, in detail;
  - the release date of `rustls` 0.24 and of a `rustls-platform-verifier` release with `windows-link`.
- **`reqwest`'s `system-proxy` feature:** whether it reads only local proxy settings or can trigger proxy auto-discovery over the network.

## Sources

All checked 2026-12-20.

| Title | Publisher | Version / date named | URL |
|---|---|---|---|
| crates.io API: versions, dates, licences, MSRV and dependencies of the crates named above | crates.io | as named in the text | https://crates.io/api/v1/crates/ |
| rustls `README.md`, `rustls/Cargo.toml`, `rustls/build.rs`, `src/crypto/mod.rs`, `src/crypto/ring/mod.rs`, workspace `Cargo.toml` | rustls | tag `v/0.23.49` | https://github.com/rustls/rustls/tree/v/0.23.49 |
| rustls releases 0.23.47, 0.23.48, 0.23.49 | rustls | 2026-12-02, 2026-12-03, 2026-12-11 | https://github.com/rustls/rustls/releases |
| rustls `README.md` (0.24 provider split) | rustls | tag `v/0.24.0-dev.4` | https://github.com/rustls/rustls/blob/v/0.24.0-dev.4/README.md |
| `PROVIDERS.md` | rustls | `main`, last changed 2026-10-23 | https://github.com/rustls/rustls/blob/main/PROVIDERS.md |
| aws-lc-rs book: requirements (README, Windows, Apple, Linux), platform support; `aws-lc-rs/README.md`, `aws-lc-rs/LICENSE`, `aws-lc-sys/Cargo.toml`, `aws-lc-sys/LICENSE`, `builder/main.rs`, `builder/system_library.rs` | AWS | tag `v1.20.0` | https://github.com/aws/aws-lc-rs/tree/v1.20.0 |
| ring `BUILDING.md`, `LICENSE`, `Cargo.toml`, `build.rs` | Brian Smith | commit `2723abbc…` (0.17.14, from `.cargo_vcs_info.json` on docs.rs); `main` for activity | https://github.com/briansmith/ring/tree/2723abbca9e83347d82b056d5b239c6604f786df |
| RUSTSEC-2025-0007, -0009, -0010 (ring); RUSTSEC-2026-0044 to -0048 (aws-lc-sys) | RustSec | as dated | https://github.com/rustsec/advisory-db/tree/main/crates |
| graviola `README.md`, `COMPATIBILITY.md`, `graviola/Cargo.toml`, `src/low/entry.rs`, `src/low/x86_64/cpu.rs`, `.github/workflows/build.yml`; rustls-graviola `Cargo.toml`, `README.md`, `src/kx.rs`, `src/suites.rs` | Joe Birr-Pixton | tag `v/0.4.6` | https://github.com/ctz/graviola/tree/v/0.4.6 |
| rustls-symcrypt `README.md`; rust-symcrypt `README.md` | Microsoft | `main` (0.3.0; 0.6.0) | https://github.com/microsoft/rustls-symcrypt ; https://github.com/microsoft/rust-symcrypt |
| rustls-openssl `README.md`, `Cargo.toml` | tofay | `main` (0.4.2) | https://github.com/tofay/rustls-openssl |
| `openssl` crate documentation (building) | rust-openssl | tag `openssl-v0.10.83` | https://github.com/rust-openssl/rust-openssl/blob/openssl-v0.10.83/openssl/src/lib.rs |
| rustls-mbedcrypto-provider `Cargo.toml`; mbedtls-sys `Cargo.toml` | Fortanix | `main` | https://github.com/fortanix/rustls-mbedtls-provider ; https://github.com/fortanix/rust-mbedtls |
| boring `README.md`, `boring-sys/Cargo.toml`; boring-rustls-provider repository | Cloudflare; Jan Rüth | `master`; `main` | https://github.com/cloudflare/boring ; https://github.com/janrueth/boring-rustls-provider |
| rustls-pure `README.md` | Gilfeather | `main` (0.15.6) | https://github.com/Gilfeather/rustls-pure |
| reqwest `Cargo.toml`, `src/async_impl/client.rs` | Sean McArthur | tag `v0.13.5` | https://github.com/seanmonstar/reqwest/tree/v0.13.5 |
| ureq `Cargo.toml` | Martin Algesten | tag `3.6.0` | https://github.com/algesten/ureq/blob/3.6.0/Cargo.toml |
| hyper-rustls `Cargo.toml` | rustls | tag `v/0.27.11` | https://github.com/rustls/hyper-rustls/blob/v/0.27.11/Cargo.toml |
| rustls-platform-verifier `README.md`, `Cargo.toml`, `src/lib.rs`, `src/verification/windows.rs`, `apple.rs`, `others.rs`; comparison with `main` | rustls | tag `v/0.7.1`; `main` at 2026-12-17 | https://github.com/rustls/rustls-platform-verifier/tree/v/0.7.1 |
| rustls-native-certs `Cargo.toml`, `src/lib.rs`, `src/unix.rs` | rustls | tag `v/0.8.5` | https://github.com/rustls/rustls-native-certs/tree/v/0.8.5 |
| security-framework `src/trust.rs`, `src/policy.rs`; security-framework-sys `Cargo.toml` | Kornel Lesiński | tag `v3.7.0` | https://github.com/kornelski/rust-security-framework/tree/v3.7.0 |
| windows-link `src/lib.rs`, `Cargo.toml` | Microsoft | tag `71` (0.2.1) | https://github.com/microsoft/windows-rs/tree/71/crates/libs/link |
| CertGetCertificateChain function | Microsoft | updated 2024-08-14 | https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/nf-wincrypt-certgetcertificatechain |
| Configure trusted roots and disallowed certificates in Windows | Microsoft | updated 2025-05-15 | https://learn.microsoft.com/en-us/windows-server/identity/ad-cs/configure-trusted-roots-disallowed-certificates |
| SecTrustSetNetworkFetchAllowed, SecTrustEvaluateWithError, SecPolicyCreateRevocation, SecPolicyCreateSSL, kSecRevocationNetworkAccessDisabled, SecTrustSetOCSPResponse | Apple | no date; availability macOS 10.0 to 10.14 as stated | https://developer.apple.com/documentation/security |
| Developer Forums thread 24298 "Evaluation of certificates revocation (CRL/OCSP)" (Apple DTS reply) | Apple | May 2017 | https://developer.apple.com/forums/thread/24298 |
| Developer Forums thread 808875 "Certificate revocation check with SecPolicyCreateRevocation/SecTrustEvaluateWithError does not work" (Apple DTS reply) | Apple | December 2025 | https://developer.apple.com/forums/thread/808875 |
| Flatpak Builder command reference | Flatpak | `latest` | https://docs.flatpak.org/en/latest/flatpak-builder-command-reference.html |
| Depot interface draft, destination and access | Spurwerk | 0.1.0-draft.1 | `docs/spec/depot/0.1.0-draft.1/README.md` |
