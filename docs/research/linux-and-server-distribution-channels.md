# Distribution channels of the Linux and server packages

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/18; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

What does each channel require and offer: Flathub (submission and review rules, app IDs, permissions, builds from source), a Flatpak repository of our own, an APT repository of our own, release artefacts only, a container registry such as GHCR; and how can a container image be signed within the tool set of O-12?

## Answer

- **Flathub** takes graphical desktop apps only ("Console softwares will not be accepted"), so it fits
  the desktop Flatpak and not the server.
  - **Builds:** Flathub builds from source on its own x86-64 and arm64 builders, with no network
    during the build, then signs and serves that build. Users get Flathub's binary, not our signed
    release artefact (inference).
  - **Review:** a submission is a pull request reviewed by volunteers, with no fixed time limit.
    Moderators approve permissions separately.
  - **Requirements:** the linter runs on every build, with AppStream warnings fatal. Flathub also
    requires a MetaInfo file with an OARS rating, the latest runtime at submission and a meaningful
    development history.
- **Flathub's Generative AI policy:**
  - Manifests must not contain AI-generated or AI-assisted content.
  - Agents must not open or automate the submission pull request.
  - AI-generated code must be disclosed and may lead to rejection.
  - Inference: @greluc would write the manifest and run the submission himself.
- **A Flatpak repository of our own** is a static, GPG-signed OSTree repository served over HTTP.
  GitHub Pages works (1 GB per site), and `.flatpakrepo` and `.flatpakref` files carry the public key.
  - flat-manager (Rust, Apache-2.0 OR MIT, 0.5.3) is Flathub's server and needs PostgreSQL.
  - A single-file bundle can point to a repository for updates (`--repo-url`) but holds no runtime.
- **An APT repository of our own:**
  - **Client setup:** a deb822 `.sources` file, `Signed-By` naming a binary keyring in
    `/usr/share/keyrings` or `/etc/apt/keyrings`, no `apt-key`, and a pin of 100 or 1.
  - **Signing:** the `InRelease` file is signed with OpenPGP. Debian 13's APT verifies with Sequoia and
    cuts off RSA-2048 on 2030-02-01, and Debian unstable cuts off NIST P-256 on 2027-03-15.
  - **Tools:** reprepro (C, GPL-2) or aptly 1.6.3 (Go, MIT), in CI only.
- **A DNF and RPM repository** needs createrepo_c 1.2.6 (C, GPL-2.0), `rpmsign`, a signed `repomd.xml`
  and a `.repo` file that sets `gpgcheck` and `repo_gpgcheck`, which default to off upstream.
- **OpenPGP keys:** every repository of our own needs an OpenPGP signer and a long-lived key, which O-12
  and O-46 do not name. Flathub, and GHCR with keyless Cosign, need no key of ours (inference).
- **Release artefacts only:** GitHub allows up to 1,000 assets per release, each under 2 GiB, with no
  limit on total size or bandwidth. Users lose updates through the package manager; the opt-in update
  check (D3) only informs them.
- **GHCR:**
  - public images are free, and storage and bandwidth are "currently free" with a month's notice of
    change;
  - 10 GB per layer and a 10-minute upload timeout; OCI and multi-architecture images;
  - new packages start private; no retention rule found.
- **Docker Hub** limits anonymous pulls to 100 per 6 hours per IP. Its sponsored open-source programme
  lifts the limit for non-commercial projects with "no pathway to commercialization", renewed yearly.
- **Container signing:** Cosign keyless signing (v3.1.6, Apache-2.0) with the GitHub Actions OIDC token
  is already in the tool set (R-SEC-6, O-46).
  - **What is logged:** the workflow identity goes into a Fulcio certificate and the public Rekor log.
    The signature is an OCI 1.1 referrer.
  - **How users verify:** `cosign verify` with `--certificate-identity` and
    `--certificate-oidc-issuer https://token.actions.githubusercontent.com`.
  - **Podman's policy file** documents only e-mail identities for Fulcio.
  - **Notation** (v1.3.2, Apache-2.0) needs X.509 certificates and adds a tool, so it is outside O-12.

## Findings

### 1. Flathub: scope and submission

- **Scope** ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements); source last
  changed 2026-10-04):
  - Flathub aims at a curated collection of sandboxed graphical desktop applications.
  - "Console softwares will not be accepted"; tray-only apps, desktop extensions and host system
    utilities are rejected.
  - Inference: the server variant cannot go there, as ADR-0014 rule 4 already says.
- **Submission** ([submission](https://docs.flathub.org/docs/for-app-authors/submission); source last
  changed 2026-10-26):
  - **Pull request:** open it against the `new-pr` branch of `flathub/flathub`, explain the
    permissions in it, and start a test build with the comment `bot, build`.
  - **Review:** reviewers are volunteers, with "no definite time limit". A submission can be rejected at
    any stage or recalled after the merge.
  - **After acceptance:** the app moves to a new repository in the Flathub organisation. Its
    maintainers accept write access within a week and need 2FA.
- **Who may submit** ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements)):
  - Third parties may submit if the licence allows it, but not when upstream already ships a Flatpak
    elsewhere.
  - "Applications that have only existed for a very short period of time will generally not be
    accepted"; tagged releases and real-world use are expected.
  - Only stable releases go to the stable repository; nightlies and snapshots are not allowed.
- **App ID and verification** are covered by the earlier
  [findings on application identifiers](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/application-identifiers-and-schema-uri/docs/research/application-identifiers-and-schema-uri.md):
  the ID is `io.github.spurwerk_hq.<Name>`, verified through a GitHub login by an admin of the
  organisation. The [verification page](https://docs.flathub.org/docs/for-app-authors/verification)
  confirms the admin rule. Collaborator access comes with acceptance, so verification follows it
  (inference).

### 2. Flathub: building from source

- **Source builds only** ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements)):
  - "All source available submissions must be built entirely from source code", runtime dependencies
    included.
  - "There is no network access during the build process", and binary files must not be in the
    submission. `extra-data` is only for sources that may not be redistributed.
- **Rust** ([flatpak-builder-tools/cargo](https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo)):
  - `flatpak-cargo-generator` (Python 3.9+, `tomlkit`, `aiohttp`) turns `Cargo.lock` into
    `cargo-sources.json`, and the build runs with `cargo --offline`.
  - The repository declares no licence in GitHub's metadata.
  - Inference: that list lives in Flathub's repository, not ours, so it is not vendoring under O-12. It
    must be regenerated with every dependency change.
- **Whose binary:** Flathub's builders compile the app and publish it under Flathub's repository
  signature. Inference: that build cannot carry our Cosign signature or be the SBOM-listed release
  artefact of ADR-0014 rule 8.

### 3. Flathub: permissions, devices and the network

- **Policy** ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements);
  [maintenance](https://docs.flathub.org/docs/for-app-authors/maintenance)):
  - **Minimum:** "Static permissions must be kept to an absolute minimum." A suitable, widely supported
    portal must be used where one exists.
  - **Review:** each pull request's permissions are assessed as `flathub/permissions`. Moderators decide
    through Flathub; a GitHub review does not approve them.
  - **Held builds:** a build with unapproved permissions or changed critical AppStream fields is held
    for moderation.
- **Linter** ([linter](https://docs.flathub.org/docs/for-app-authors/linter); source last changed
  2026-11-04):
  - **Never granted:** arbitrary D-Bus access and build-time network access; `--device=input` or
    `--device=usb` without `--require-version` of at least 1.16.0.
  - **Warning only:** `--device=all` next to another `--device=` value.
  - **No check:** `--share=network`.
  - **Exceptions:** requested through `exceptions.json` in `flatpak-builder-lint`; "do not use LLMs" for
    those requests.
- **Flatpak devices** ([sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html), "latest"):
  - **`usb`:** "Raw USB devices as exposed in `/dev/bus/usb`" (since 1.15.11), with a USB portal for
    single devices.
  - **`input`:** `/dev/input` (since 1.15.6).
  - **`all`:** "All devices, including all of the above except `shm`".
  - **Serial ports:** not mentioned.
  - **Network:** network access "also grants access to all host services listening on abstract Unix
    sockets".
- **Inference:** a command station or adapter seen as `/dev/ttyACM*` or `/dev/ttyUSB*` is not covered
  by `--device=usb`, so `--device=all` remains the route (04 §8). Whether moderators accept it is not
  predictable from the pages.

### 4. Flathub: runtimes, licence and metadata

- **Runtimes:**
  - **Rule:** they "must be hosted on Flathub and must be the latest version at that time of
    submission", and end-of-life runtimes are refused
    ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements)).
  - **Linter:** the runtime check is an error only once the runtime is end-of-life by three releases
    ([linter](https://docs.flathub.org/docs/for-app-authors/linter)).
  - **Freedesktop cadence:** a new major version comes "on August of every year", with 2 years of
    support ([runtimes](https://docs.flathub.org/docs/for-app-authors/runtimes)).
- **Licence and language:**
  - content must allow legal redistribution, and the MetaInfo licence must match the source;
  - licence files go to `$FLATPAK_DEST/share/licenses/$FLATPAK_ID`;
  - a complete English UI localisation is required
    ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements)).
- **MetaInfo**
  ([guidelines](https://github.com/flathub-infra/documentation/blob/main/docs/02-for-app-authors/03-metainfo-guidelines/index.md)):
  - **File:** `/app/share/metainfo/<id>.metainfo.xml`.
  - **Required:** `name`, `summary`, `developer` with a reverse-DNS `id`, `description`, `releases`,
    an SPDX `project_license` and a `metadata_license` (FSFAP or CC0-1.0 if upstream gives none).
  - **Desktop apps:** a `launchable`, icons and screenshots as direct image links.
  - **Further:** light and dark branding colours and a `homepage` URL.
  - **OARS:** `<content_rating type="oars-1.1" />` is required: "Applications must be properly tagged by
    OARS data based on their content."
- **Validation:** AppStream warnings and errors are fatal. `content-rating-missing` and
  `releases-info-missing` are raised to errors ([linter](https://docs.flathub.org/docs/for-app-authors/linter)).

### 5. Flathub: Generative AI policy

Quoted from the [requirements page](https://docs.flathub.org/docs/for-app-authors/requirements)
(source last changed 2026-10-04):

- **Disclosure:** "Submitters must disclose any AI-generated code, documentation, packaging, or other
  material" in the app or its packaging, naming the parts and their extent.
- **Manifests:** "Flathub manifests must not contain AI-generated or AI-assisted content"; disclosure
  does not exempt them.
- **Review:** reviewers may reject "based on the extent or role of generated material", and disclosure
  "does not create a presumption of acceptance".
- **Pull requests:** "AI tools or agents must not open or automate Flathub submission pull requests",
  nor write their messages, descriptions or replies. Repeated violations may bring a permanent ban.
- **Updates:** the maintenance page describes LLM diagnosis of failed builds (opt-out with
  `disable-llm-diagnosis`). It does not say whether the policy covers update pull requests
  ([maintenance](https://docs.flathub.org/docs/for-app-authors/maintenance)).
- **Inference:** Spurwerk's documents and code are largely agent-written, and agents co-author commits.
  A Flathub submission would need a disclosure of that extent, a manifest written by a person, and
  @greluc handling the pull request himself. Reviewers may still decline.

### 6. Flathub: updates, architectures and what it offers

- **Updates** ([maintenance](https://docs.flathub.org/docs/for-app-authors/maintenance)):
  - Every update is a pull request to the app's Flathub repository. It gets a test build, and the merge
    publishes the official build, usually within 1 to 2 hours. Protected branches accept merges only.
  - **Checker:** `x-checker-data` looks for new upstream versions every two hours and opens pull
    requests.
  - **Beta and end of life:** a `beta` branch feeds the beta repository, and `end-of-life` or
    `end-of-life-rebase` retires or renames an app.
- **Architectures:** `x86_64` and `aarch64` are built by default, limited by `only-arches` or
  `skip-arches` in `flathub.json`. Dropping one leaves its users on the last version.
- **What Flathub offers:**
  - visibility through its website and social channels, and one channel across distributions, some of
    which enable it by default ([why Flathub](https://docs.flathub.org/docs/for-app-authors/why-flathub));
  - public download statistics and featuring for apps that pass the quality checks (maintenance page);
  - hosting, builds on both architectures and signing. No price or size limit is stated.
- **Inference:** the user's Flatpak client, not the app, talks to Flathub, so 04 §9.3 is unchanged.

### 7. A Flatpak repository of our own, and bundles

- **Hosting** ([hosting a repository](https://docs.flatpak.org/en/latest/hosting-a-repository.html), "latest"):
  - **Format:** archive-z2, one file per app file, served by any web server; keep-alive is advised.
  - **Static deltas:** `--generate-static-deltas` trades space for faster downloads.
  - **Static hosting:** "A Flatpak repository can be easily hosted through Gitlab or Github pages",
    within their quotas.
- **Signing** (same page; [command reference](https://docs.flatpak.org/en/latest/flatpak-command-reference.html), Flatpak 1.18.6):
  - `--gpg-sign=KEYID` on `flatpak build-update-repo`, `flatpak-builder` or `flatpak build-sign`.
  - The base64 key goes into the `GPGKey` field of `.flatpakrepo` (Title, Url, Homepage, Comment,
    Description, Icon) and of `.flatpakref` (adds Name, Branch, RuntimeRepo, IsRuntime,
    SuggestRemoteName).
- **Bundles** ([single-file bundles](https://docs.flatpak.org/en/latest/single-file-bundles.html);
  command reference):
  - `flatpak build-bundle` writes one file. `--repo-url` makes the install add a remote for updates,
    `--runtime-repo` names a `.flatpakrepo` for the runtime, and `--gpg-keys` adds a key.
  - Bundles "don't include dependencies or AppStream data". Inference: the runtime comes from a remote,
    in practice Flathub.
- **flat-manager** ([repository](https://github.com/flatpak/flat-manager)):
  - it "serves and maintains a Flatpak repository" and is what Flathub uses;
  - Rust, Apache-2.0 OR MIT, 0.5.3 of 2026-06-05;
  - it needs PostgreSQL and OSTree, takes uploads with tokens, and signs with one or more GPG keys.
  - Inference: it needs a server of our own; a static site does not.
- **Versions:** Flatpak 1.18.6 (2026-11-24) is the latest stable (1.19.4 is development), and
  flatpak-builder 1.4.12 (2026-09-15); both are LGPL-2.1 C programs (GitHub API).

### 8. GitHub Pages and release limits

- **GitHub Pages** ([limits](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits)):
  - a site is at most 1 GB, with a soft bandwidth limit of 100 GB per month, and deployments time out
    after 10 minutes;
  - it is not a "free web-hosting service to run your online business";
  - the Pages artefact is a gzip tar under 10 GB ("we recommend under 1 GB") without links
    ([upload-pages-artifact](https://github.com/actions/upload-pages-artifact)).
- **Git file sizes:** Git warns above 50 MiB and blocks files above 100 MiB
  ([large files](https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github)).
- **Releases:** each file is under 2 GiB, up to 1,000 assets per release, and "There is no limit on the
  total size of a release, nor bandwidth usage"
  ([about releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases)).
- **Inference:**
  - Up to twelve packages per release (four desktop and two server formats, each on two
    architectures) can fill 1 GB on Pages within a few releases, so old versions need pruning.
  - The main repository's Pages site already serves the specifications (ADR-0016 rule 4), so a
    package site may need a satellite repository.

### 9. An APT repository of our own

- **Debian's third-party rules**
  ([DebianRepository/UseThirdParty](https://wiki.debian.org/DebianRepository/UseThirdParty), last
  modified 2025-11-02):
  - **Keyring:** a binary keyring in `/usr/share/keyrings` (package-managed) or `/etc/apt/keyrings`
    (administrator-managed). It "MUST NOT be placed in /etc/apt/trusted.gpg.d or loaded by apt-key add".
  - **`Signed-By`:** it "MUST point to a file, and not a fingerprint".
  - **Updates and pinning:** a keyring package ships key updates. A preferences file pins by a
    user-controlled label at priority 100 or 1.
  - **HTTPS:** the key is served over HTTPS; the repository itself may use HTTP.
- **sources.list(5)** ([APT 3.0.4, trixie](https://manpages.debian.org/trixie/apt/sources.list.5.en.html)):
  - the one-line format is deprecated, removable "not before 2029";
  - the suggested file is `/etc/apt/sources.list.d/<vendor>.sources`.
  - Debian 13's release notes recommend deb822 and `apt modernize-sources`
    ([upgrading §4.3, §4.7](https://www.debian.org/releases/trixie/release-notes/upgrading.en.html)).
- **APT's NEWS** ([debian/NEWS](https://salsa.debian.org/apt-team/apt/-/raw/main/debian/NEWS)):
  - apt 2.9.15 (2024-11-28) stopped verifying through `apt-key`, and 2.9.19 (2024-12-23) switched to
    Sequoia;
  - 2.9.24 deprecated entries without `Signed-By`;
  - 3.3.9 (2026-12-04, unstable) sets a NIST P-256 "cut-off on Mar 15, 2027" and says "Further 256-bit
    curves may follow suit".
- **APT's Sequoia policy** in trixie
  ([default-sequoia.config at 3.0.4](https://sources.debian.org/src/apt/3.0.4/debian/default-sequoia.config/)):
  - **Already cut off:** DSA (2024-02-01); SHA-1 second-preimage resistance, SHA-224 and v3 signatures
    (2026-02-01).
  - **Coming:** Brainpool (2028-02-01) and RSA-2048 (2030-02-01).
  - **Sid:** 3.3.9 adds NIST P-256 (2027-03-15).
  - **Ubuntu:** Launchpad lists apt 3.2.x for "The Resolute Raccoon" (inference: Ubuntu 26.04); its
    policy file was not read.
- **Format** ([DebianRepository/Format](https://wiki.debian.org/DebianRepository/Format), last modified
  2026-01-18):
  - "Servers shall provide the InRelease file"; `Release` with `Release.gpg` is optional;
  - `Filename` is a path relative to the repository base;
  - flat repositories without `dists/` are allowed.
- **Tools:**
  - **reprepro:** 5.4.6+really5.3.2 in trixie and sid, C, GPL-2 by its Debian copyright file
    ([tracker](https://tracker.debian.org/pkg/reprepro)).
  - **aptly:** 1.6.3 (2026-06-25), Go, MIT. It signs `Release` and `InRelease` with GPG
    ([repository](https://github.com/aptly-dev/aptly); [publish](https://www.aptly.info/doc/aptly/publish/snapshot/)).
  - **Signers:** GnuPG 2.5.24 (2026-09-23; [download page](https://gnupg.org/download/index.html), no
    licence stated) or Sequoia `sq` 1.5.1 (LGPL-2.0-or-later, Rust; [crates.io](https://crates.io/crates/sequoia-sq)).
- **Inference:** an Ed25519 key, or RSA of at least 3072 bits, avoids the known cut-offs. Whether
  "further 256-bit curves" will include Ed25519 is open.

### 10. A DNF and RPM repository of our own

- **createrepo_c** builds the metadata: tag 1.2.6 (commit of 2026-10-22), C, GPL-2.0
  ([repository](https://github.com/rpm-software-management/createrepo_c); GitHub API).
- **The `.repo` file** ([dnf.conf reference](https://dnf.readthedocs.io/en/latest/conf_ref.html)):
  - an INI file in `/etc/yum.repos.d` with `baseurl` and `gpgkey`;
  - `gpgcheck` (packages) and `repo_gpgcheck` (metadata) default to False upstream.
  - Inference: our `.repo` file must set both.
- **Package signing** ([rpmsign(8)](https://man7.org/linux/man-pages/man8/rpmsign.8.html), upstream Git
  of 2025-01-31): `rpmsign --addsign` adds an OpenPGP signature. `%_openpgp_sign` selects `gpg`
  (default) or `sq`, and `%_openpgp_sign_id` names the key.
- **Not reached:** whether rpm 4.19.1.1 of Enterprise Linux 10 supports `sq`, and Red Hat's
  `repomd.xml.asc` procedure (HTTP 403).

### 11. Release artefacts only

- **What users lose (inference):**
  - `apt`, `dnf` and `flatpak update` see no new versions; an installed `.deb` or `.rpm` stays as it is.
  - The update check (R-SEC-11, D3) only says that a newer version exists and where.
  - A bundle built with `--repo-url` updates only if that repository exists.
- **AppImage** ([updates](https://docs.appimage.org/packaging-guide/optional/updates.html)):
  - update information (`zsync|<URL>`) is embedded at build time, and `appimagetool -u` writes a
    `.zsync` file;
  - AppImageUpdate, `appimageupdatetool` or `libappimageupdate` fetch only the changed parts;
  - signature validation is not implemented.
  - Inference: an in-app updater would be a new destination against R-SEC-11; an external tool the user
    runs would not.

### 12. Container registries

- **GHCR** ([Container registry](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry);
  [billing](https://docs.github.com/en/billing/concepts/product-billing/github-packages)):
  - **Formats:** Docker Image Manifest V2 Schema 2 and OCI, multi-architecture images included.
  - **Limits:** "10 GB size limit for each layer" and a "10 minute timeout limit for uploads".
  - **Access:** public images can be pulled anonymously.
  - **Labels:** `org.opencontainers.image.source`, `.description` and `.licenses`.
  - **Visibility:** "the default visibility is private".
  - **Cost:** "GitHub Packages usage is free for public packages". "Container image storage and
    bandwidth for the Container registry is currently free", with at least one month's notice.
  - **Retention:** not stated.
- **Docker Hub:**
  - **Pull limits:** 100 pulls per 6 hours per IPv4 address or IPv6 /64 without a login, 200 with a
    Personal account ([usage](https://docs.docker.com/docker-hub/usage/)).
  - **Organisations:** creating one asks for a plan
    ([organisations](https://docs.docker.com/admin/organization/orgs/)).
  - **Sponsored programme**
    ([DSOS](https://docs.docker.com/docker-hub/repos/manage/trusted-content/dsos-program/)):
    - eligibility: an OSI licence, non-commercial, active development, "no pathway to
      commercialization";
    - benefits: unlimited pulls, a badge, analytics and Docker Scout, valid for one year.

### 13. Signing the container image within O-12

- **Versions:** Cosign v3.1.6 (2026-11-25) is the latest release, and v2.6.6 (2026-12-03) the
  maintained v2. Fulcio, Rekor and the privacy statement are in the earlier
  [signing findings](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/signing-sbom-reproducible-builds/docs/research/signing-sbom-reproducible-builds.md)
  §1.
- **Keyless signing**
  ([signing containers](https://docs.sigstore.dev/cosign/signing/signing_with_containers/);
  [registry support](https://docs.sigstore.dev/cosign/system_config/registry_support/)):
  - The job needs `id-token: write` and signs by digest (`--recursive` for each platform image).
  - The signature is stored as an OCI 1.1 referrer.
  - The entry goes to the public Rekor v1 log, with workflow, repository and commit.
  - Cosign is "tested and works against" GitHub Container Registry.
- **User verification**
  ([cosign_verify.md at v3.1.6](https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_verify.md)):
  - `--certificate-identity` (or `-regexp`) and `--certificate-oidc-issuer`, whose example is
    `https://token.actions.githubusercontent.com`;
  - optionally `--certificate-github-workflow-repository`, `-ref`, `-sha`, `-trigger` and `-name`;
  - `--trusted-root`, and `--local-image` for an image saved with `cosign save`.
- **Podman and CRI-O**
  ([containers-policy.json(5)](https://github.com/containers/container-libs/blob/main/image/docs/containers-policy.json.5.md)):
  - `sigstoreSigned` with `fulcio` makes `oidcIssuer` and `subjectEmail` mandatory and needs a Rekor
    key;
  - no URI identity and no OCI 1.1 referrers are mentioned.
  - Inference: the keyless GitHub Actions identity may not be expressible there.
- **Within O-12 (inference):**
  - Cosign is already the release signer (R-SEC-6, O-46), so the image adds no tool, key or secret.
  - Buildx's default provenance and `cosign attest` stay off.
  - GitHub's artifact attestations use Sigstore's public-good instance for public repositories, but are
    attestations, which O-12 excludes
    ([artifact attestations](https://docs.github.com/en/actions/concepts/security/artifact-attestations)).
- **Notation:**
  - v1.3.2 (2025-04-27) is the latest release; v2.0.0-alpha.1 is a pre-release. Go, Apache-2.0
    ([repository](https://github.com/notaryproject/notation)).
  - It signs with a key and an X.509 certificate ("A self-signed certificate should be used for testing
    or development purposes only").
  - Verifiers need a trust store and a trust policy. No keyless mode or transparency log is described
    ([quickstart](https://notaryproject.dev/docs/quickstart-guides/quickstart-sign-image-artifact/)).
- **Docker Content Trust** "is being retired"; Notary v1 "will shut down on December 8, 2026"
  ([content trust](https://docs.docker.com/engine/security/trust/)).

### 14. Tools, versions, licences and native code

| Tool | Version (date) | Licence | Language | Runs where | Native code in our build |
|---|---|---|---|---|---|
| Flatpak / flatpak-builder | 1.18.6 (2026-11-24) / 1.4.12 (2026-09-15) | LGPL-2.1 | C | CI, Flathub | No; the Freedesktop runtime is third-party native code inside the Flatpak (inference) |
| flatpak-builder-lint | main (pushed 2026-12-06) | MIT | Python | CI, Flathub | No |
| flatpak-cargo-generator | master (pushed 2026-10-25) | not declared in GitHub metadata | Python | CI or by hand | No |
| flat-manager | 0.5.3 (2026-06-05) | Apache-2.0 OR MIT | Rust | a server of its own | No |
| reprepro | 5.4.6+really5.3.2 (trixie) | GPL-2 | C | CI | No |
| aptly | 1.6.3 (2026-06-25) | MIT | Go | CI | No |
| createrepo_c | 1.2.6 (2026-10-22) | GPL-2.0 | C | CI | No |
| rpmsign | that of the build container | not read | C | CI | No |
| GnuPG / Sequoia `sq` | 2.5.24 (2026-09-23) / 1.5.1 | not stated / LGPL-2.0-or-later | C / Rust | CI | No |
| Cosign | v3.1.6 (2026-11-25) | Apache-2.0 | Go | CI; users verify | No |
| Notation | v1.3.2 (2025-04-27) | Apache-2.0 | Go | CI; users verify | No |

None of these links into the app or is copied into the repository, so their licences do not reach our
code (inference).

## Differences from the plan

| What the plan says (document, section) | What the source says | Effect |
|---|---|---|
| Every package is a signed release artefact listed in the SBOM ([ADR-0014](../adr/0014-native-programs-and-server-packages.md) rule 8; [04](../plan/04-architecture.md) §8; R-SEC-6) | Flathub builds from source on its own builders and publishes under its own repository signature | A Flathub Flatpak is not our signed artefact. Rule 8 needs a sentence for channel-built packages, or Flathub is ruled out (inference) |
| Tool set: `cargo-deny`, pinned Actions, Cosign signatures, an SBOM (O-12; O-46; `AGENTS.md` "Supply chain") | APT needs an OpenPGP-signed `InRelease`, DNF signed packages and `repomd.xml`, a Flatpak repository GPG signatures | Every repository of our own adds an OpenPGP signer and a long-lived key, a GitHub secret that O-46 says needs @greluc's yes. O-12 names neither (inference) |
| "package signatures are O-29" ([open-points](../open-points.md) O-46) | O-29 covers Spurwerk's own package format (07 §4.1, ADR-0008) | OpenPGP repository signing has no owner in the register; it belongs to O-41 (inference) |
| Freedesktop 26.08, moved before end of life ([ADR-0014](../adr/0014-native-programs-and-server-packages.md) rule 3; [03](../plan/03-requirements.md) §4.17) | Flathub wants the latest runtime at submission; a new Freedesktop major comes every August | A submission after August 2027 needs 27.08, stricter than the plan (inference) |
| Agents write the repository and co-author commits (`AGENTS.md`, "Git and pull requests") | Flathub manifests must not contain AI-generated or AI-assisted content; agents must not open or automate submissions; AI-generated code must be disclosed | Flathub needs a manifest written by a person and @greluc running the submission. No document mentions it, and it may decide the channel (inference) |
| Until O-41 is decided, a "single-file Flatpak bundle" is a release artefact ([open-points](../open-points.md) O-41) | Bundles do not include their runtime; `--runtime-repo` points to a repository for it | The user's Flatpak fetches the runtime from a remote, in practice Flathub. 04 §9.3 is unchanged, but the user guide should say so (inference) |
| No document names AppStream MetaInfo or OARS (search of `docs/`, 2026-12-08) | Flathub requires MetaInfo passing validation with warnings fatal, OARS 1.1, releases, screenshots, a developer ID and branding colours | A new shipped file whose texts are user-visible. 04 §8 should name it (inference) |
| The OCI image is tested with Docker and Podman ([ADR-0014](../adr/0014-native-programs-and-server-packages.md) rule 6) | Podman's Fulcio policy documents only `oidcIssuer` plus `subjectEmail` | Podman users may not be able to enforce the keyless signature by policy; the user guide shows `cosign verify` (inference) |
| Specifications are published on the main repository's Pages site (ADR-0016 rule 4; O-61) | One site per repository, at most 1 GB, 100 GB per month soft bandwidth | A package repository on the same site shares the 1 GB. A satellite repository needs @greluc and ADR-0016 (inference) |

No contradiction found:

- **`--device=all`:** 04 §8 and ADR-0014 rule 3 use it for serial devices, and Flatpak documents no
  serial permission.
- **Flathub scope:** ADR-0014's statement that Flathub accepts no console software matches the source.

## Not reached or uncertain

- **Red Hat documentation** answered HTTP 403, so RHEL 10's `dnf.conf` defaults, RPM signing with Sequoia
  and the `repomd.xml.asc` procedure were not read there:
  - https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/10/html/managing_software_with_the_dnf_tool/managing-custom-software-repositories
  - https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/10/html/packaging_and_distributing_software/signing-rpm-packages
- **RPM and APT signing:**
  - whether rpm 4.19.1.1 supports `%_openpgp_sign sq`; the rpmsign page read is from upstream Git;
  - Ubuntu 26.04's APT Sequoia policy, and the codename mapping, which is an inference;
  - whether APT's "Further 256-bit curves" will include Ed25519.
- **Registries:**
  - whether GHCR implements the OCI 1.1 referrers API or Cosign falls back to tags there;
  - GHCR retention rules;
  - whether Docker Hub offers a free organisation plan.
- **Flatpak and Flathub:**
  - The Freedesktop SDK release wiki did not render, so the 26.08 status rests on ADR-0014.
  - Whether moderators accept `--device=all` for serial devices is unknown.
  - Whether the Generative AI policy covers update pull requests is unknown.
  - Flathub publishes no size or build-time limits.
- **Licences not read:** flatpak-builder-tools and GnuPG.
- **Dates:** Flathub's pages are undated; the commit dates of their source files are given instead.

## Sources

- https://docs.flathub.org/docs/for-app-authors/requirements — scope, source builds, permissions, runtimes, licence, AI policy; source changed 2026-10-04.
- https://docs.flathub.org/docs/for-app-authors/submission — submission and review; source changed 2026-10-26.
- https://docs.flathub.org/docs/for-app-authors/maintenance — updates, moderation, architectures, statistics, LLM diagnosis; undated.
- https://docs.flathub.org/docs/for-app-authors/linter — linter rules and exceptions; source changed 2026-11-04.
- https://docs.flathub.org/docs/for-app-authors/runtimes — runtimes and Freedesktop cadence; undated.
- https://docs.flathub.org/docs/for-app-authors/verification — organisation-admin rule; undated.
- https://docs.flathub.org/docs/for-app-authors/why-flathub — what Flathub offers; undated.
- https://github.com/flathub-infra/documentation/blob/main/docs/02-for-app-authors/03-metainfo-guidelines/index.md — MetaInfo and OARS; read 2026-12-08.
- https://github.com/flathub-infra/flatpak-builder-lint — MIT; pushed 2026-12-06.
- https://docs.flatpak.org/en/latest/sandbox-permissions.html — devices, USB portal, network; "latest".
- https://docs.flatpak.org/en/latest/hosting-a-repository.html — hosting, GPG, `.flatpakrepo`, `.flatpakref`; "latest".
- https://docs.flatpak.org/en/latest/single-file-bundles.html — bundles; "latest".
- https://docs.flatpak.org/en/latest/flatpak-command-reference.html — bundle and repository options; Flatpak 1.18.6.
- https://github.com/flatpak/flatpak/releases — 1.18.6 stable, 1.19.4 development; 2026-11-24.
- https://github.com/flatpak/flatpak-builder — 1.4.12, LGPL-2.1; 2026-09-15.
- https://github.com/flatpak/flat-manager — purpose, needs, licence; 0.5.3, 2026-06-05.
- https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo — offline Rust builds; pushed 2026-10-25.
- https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits — Pages limits; read 2026-12-08.
- https://github.com/actions/upload-pages-artifact — Pages artefact rules; read 2026-12-08.
- https://docs.github.com/en/repositories/working-with-files/managing-large-files/about-large-files-on-github — Git file sizes; read 2026-12-08.
- https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases — release limits; read 2026-12-08.
- https://wiki.debian.org/DebianRepository/UseThirdParty — third-party rules; modified 2025-11-02.
- https://wiki.debian.org/DebianRepository/Format — repository format; modified 2026-01-18.
- https://manpages.debian.org/trixie/apt/sources.list.5.en.html — deb822, `Signed-By`; APT 3.0.4.
- https://www.debian.org/releases/trixie/release-notes/upgrading.en.html — deb822 in Debian 13; read 2026-12-08.
- https://salsa.debian.org/apt-team/apt/-/raw/main/debian/NEWS — apt-key, Sequoia, P-256 cut-off; latest entry 2026-12-04.
- https://sources.debian.org/src/apt/3.0.4/debian/default-sequoia.config/ and https://sources.debian.org/src/apt/3.3.9/debian/default-sequoia.config/ — APT cut-offs in trixie and sid.
- https://launchpad.net/ubuntu/+source/apt — apt per Ubuntu series; read 2026-12-08.
- https://tracker.debian.org/pkg/reprepro and https://sources.debian.org/src/reprepro/5.4.6+really5.3.2-3/debian/copyright/ — reprepro version, GPL-2.
- https://github.com/aptly-dev/aptly and https://www.aptly.info/doc/aptly/publish/snapshot/ — aptly 1.6.3, MIT, signing.
- https://gnupg.org/download/index.html — GnuPG 2.5.24, 2026-09-23.
- https://crates.io/crates/sequoia-sq — `sq` 1.5.1, LGPL-2.0-or-later.
- https://github.com/rpm-software-management/createrepo_c — 1.2.6, GPL-2.0.
- https://dnf.readthedocs.io/en/latest/conf_ref.html — `.repo` options; undated.
- https://man7.org/linux/man-pages/man8/rpmsign.8.html — rpmsign; upstream Git of 2025-01-31.
- https://docs.appimage.org/packaging-guide/optional/updates.html — AppImage updates; undated.
- https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry — GHCR; read 2026-12-08.
- https://docs.github.com/en/billing/concepts/product-billing/github-packages — GHCR billing; read 2026-12-08.
- https://docs.docker.com/docker-hub/usage/ — Docker Hub limits; undated.
- https://docs.docker.com/docker-hub/repos/manage/trusted-content/dsos-program/ — sponsored open-source programme; undated.
- https://docs.docker.com/admin/organization/orgs/ — Docker organisations; undated.
- https://docs.docker.com/engine/security/trust/ — Docker Content Trust retirement; read 2026-12-08.
- https://github.com/sigstore/cosign/releases — v3.1.6 (2026-11-25), v2.6.6 (2026-12-03).
- https://github.com/sigstore/cosign/blob/v3.1.6/doc/cosign_verify.md — verification flags.
- https://docs.sigstore.dev/cosign/signing/signing_with_containers/ — container signing; undated.
- https://docs.sigstore.dev/cosign/system_config/registry_support/ — tested registries; undated.
- https://github.com/containers/container-libs/blob/main/image/docs/containers-policy.json.5.md — Podman policy; read 2026-12-08.
- https://docs.github.com/en/actions/concepts/security/artifact-attestations — GitHub attestations; read 2026-12-08.
- https://github.com/notaryproject/notation — v1.3.2 (2025-04-27), Apache-2.0.
- https://notaryproject.dev/docs/quickstart-guides/quickstart-sign-image-artifact/ — Notation keys and trust policy; undated.
- Earlier findings: `research/application-identifiers-and-schema-uri` and `research/signing-sbom-reproducible-builds`.
