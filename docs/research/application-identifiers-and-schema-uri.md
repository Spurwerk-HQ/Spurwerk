# Rules for application identifiers and the schema base URI

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/7; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Verbatim from the ticket:

> What do the rules of each target say about identifiers and addresses: Flathub's app-ID rules
> (reverse DNS, code-hosting namespaces such as `io.github.*`), Apple's bundle identifiers, Debian
> package naming, AppImage file names, OCI image names; GitHub Pages for a repository of a Free
> organisation (address, custom domain) and which of rulesets, merge queue and Pages a Free
> organisation gets; and what must a JSON Schema `$id` base URI satisfy to stay stable after a
> release?

Addition of 2026-12-08: the Linux desktop app also ships as an RPM package for Red Hat Enterprise
Linux 10 and Rocky Linux 10, so the rules for an RPM package name (the `Name` tag) are covered too.

## Answer

- **Every target has its own character set, and no single string fits all of them.**
  - Flathub forbids a hyphen outside the last component and wants the domain part in lower case.
  - Apple forbids the underscore.
  - Debian allows lower case only.
  - OCI repository names allow lower case only.
  - RPM accepts upper case.
- **For the organisation `Spurwerk-HQ`, the `io.github.` namespace becomes `io.github.spurwerk_hq.<Name>` on Flathub** (hyphen turned into an underscore, domain part in lower case). An organisation admin can verify the app through a GitHub login.
- **A Free organisation gets all three features for a public repository.**
  - Repository rulesets and GitHub Pages: yes.
  - Merge queue: yes, in any public repository that an organisation owns.
  - Organisation-wide rulesets: no, they need GitHub Team or Enterprise.
- **The Pages address of the main repository is `https://spurwerk-hq.github.io/Spurwerk/`.** It changes when the repository is renamed or transferred, and GitHub does not redirect it.
- **JSON Schema 2020-12 asks little of `$id`.** It must be an absolute URI without a non-empty fragment, it should be normalised, and it need not be retrievable. Stability is therefore a question of who controls the name, not of hosting.
  - A github.io base URI depends on the organisation and repository names and on GitHub. (inference)
  - A domain the project controls survives a rename or a move of hosting, but only while the project keeps renewing the domain. (inference)

| Target | Rule read at the source (2026-12-08) | What it means for Spurwerk (inference) |
|---|---|---|
| Flathub app ID | 3 to 5 components (at least 4 for code hosting), only `[A-Za-z0-9_]`, `-` only in the last component, domain part lower case with `-` turned into `_`, at most 255 characters | `io.github.spurwerk_hq.Spurwerk`; the repository URL computed from it is `https://github.com/spurwerk-hq/spurwerk` |
| Apple `CFBundleIdentifier` | `A–Z a–z 0–9 - .`, usually reverse DNS, case-insensitive, unique per app | No underscore, so it cannot be the same string as the Flathub ID under `io.github.` (e.g. `io.github.spurwerk-hq.Spurwerk`) |
| Debian package | `a-z 0-9 + - .`, at least 2 characters, starts alphanumeric (Policy 4.7.4.1 §5.6.1) | Lower case only, for example `spurwerk` and a different name for the server |
| RPM `Name` | No whitespace; `-` allowed; no `<`, `>`, `=` (rpm 4.19.1.1); the 6.x man page lists alphanumerics and `- _ . +` | Upper case is accepted by rpm; Fedora's casing guideline was not reached |
| AppImage file | No mandatory pattern; do not put "linux" in the name; appimagetool's default is `<Name>-<VERSION>-<arch>.AppImage` | The architecture labels are `x86_64` and `aarch64`; a version in the name renames AppImage's own `.home`/`.config` folder with every release |
| OCI repository name | Lower-case path components joined by `/`, separators `.`, `_`, `__`, `-` (Distribution Spec v1.1.1) | `ghcr.io/spurwerk-hq/<image>`; upper case as in `Spurwerk-HQ` is not allowed |
| GitHub Pages | Project site at `<owner>.github.io/<repository>`; public repository on Free; HTTPS; custom domains with domain verification | Rename or transfer breaks the github.io URL; a custom domain does not |
| JSON Schema `$id` | Absolute URI, no non-empty fragment, should be normalised, identifier and not a locator | Fix the exact strings at release; the format guard of ADR-0016 rule 3 keeps them unchanged |

## Findings

### 1. Flathub and Flatpak application IDs

Rules in Flathub's requirements page
([page](https://docs.flathub.org/docs/for-app-authors/requirements); source file last changed
2026-10-04 in `flathub-infra/documentation`, read 2026-12-08):

- **Format:** reverse DNS, `{tld}.{vendor}.{product}`. The ID must match the `id` tag in the MetaInfo file exactly.
- **Size:** at most 255 characters and at least 3 components; an application has at most 5.
- **Characters:** each component may contain only `[A-Z][a-z][0-9]_`, and a dash is allowed only in the last component.
- **Domain part:** must be lower case, with every dash turned into an underscore. A component that starts with a digit gets a leading underscore.
- **No generic last part:** the ID must not end in a generic term such as `.desktop`, `.app` or `.linux`.
- **How Flathub finds the domain:**
  - It reverses the components and "demangles" them: a leading underscore is dropped, other underscores become dashes.
  - It matches the result against the Public Suffix List. Without a match, the domain is every component except the last.
- **Code-hosting prefixes:**
  - Apps hosted on github.com, gitlab.com, codeberg.org and framagit.org must use `io.github.`, `io.gitlab.`, `page.codeberg.` and `io.frama.`, and need at least 4 components.
  - `com.github.`, `com.gitlab.`, `org.codeberg.` and `org.framagit.` are reserved for the platforms' own projects.
- **Repository URL:**
  - The repository URL is built from the domain plus the last component taken as it is.
  - The page's own example maps an underscore in the owner part to a dash in the URL.
  - The URL must be reachable; an exception needs a manual check.
  - The user or repository part cannot contain a dot.
- **Control over the domain:**
  - The domain must belong to the project, and its URL must be reachable over HTTPS.
  - Verification may place a token at `https://{domain}/.well-known/org.flathub.VerifiedApps.txt`.
- **Renaming:**
  - Renaming the ID means resubmitting the app.
  - Renames are accepted only "on a conservative basis".
  - Flathub refuses a rename that keeps the domain part, and a rename right after acceptance.

Linter ([page](https://docs.flathub.org/docs/for-app-authors/linter); source last changed
2026-11-04):

- **Errors that are never excepted:**
  - more than 255 characters, fewer than 3 components, a disallowed character, too many components;
  - a code-hosting ID with fewer than 4 components;
  - a code-hosting ID whose first component is not `io` (GitHub, GitLab) or `page` (Codeberg).
- **Reachability:** `appid-url-not-reachable` is excepted only after a manual check, for example when bot protection blocks the check.
- **AppStream checks:**
  - Flathub raises `cid-rdns-contains-hyphen` to an error, and treats everything except the last component as the domain.
  - It lowers `cid-domain-not-lowercase` so that it does not fail the build.

The linter's code (`flatpak_builder_lint/domainutils.py` in
[flathub-infra/flatpak-builder-lint](https://github.com/flathub-infra/flatpak-builder-lint), last
changed 2026-11-13, read 2026-12-08):

- **Code-hosting prefixes it knows:** `io.github.`, `io.frama.`, `io.gitlab.`, `page.codeberg.`, `io.sourceforge.`, `net.sourceforge.`, `org.gnome.gitlab.`, `org.freedesktop.gitlab.` and `site.srht.`.
- **GitHub URL:** it builds `github.com/<owner>/<repo>` and lowercases it; the owner is demangled.
- **Domain:** it reverses and demangles all components, lowercases them, and takes the private suffix from the Public Suffix List when the name falls under a private entry.
- **Public Suffix List:** `github.io` is an entry ([list](https://publicsuffix.org/list/public_suffix_list.dat), version `2026-12-07_19-49-44_UTC`). For `io.github.spurwerk_hq.Spurwerk` the domain is therefore `spurwerk-hq.github.io`. (inference from the code)
- **Case on GitHub:** `https://github.com/spurwerk-hq/spurwerk` and `https://github.com/Spurwerk-HQ/Spurwerk` both answered HTTP 200 on 2026-12-08.

Verification ([page](https://docs.flathub.org/docs/for-app-authors/verification); source last
changed 2026-07-31):

- **Website:** a token at the well-known URI of the ID's domain. HTTPS is mandatory; redirects are followed.
- **DNS:** a TXT record at `_flathub.{domain}`.
- **Code-hosting login:**
  - `io.github.` IDs can be verified by logging in with GitHub.
  - For a repository owned by an organisation, the account must be an admin of the organisation.
  - No new apps with `com.github.` or `com.gitlab.` are accepted.

Flatpak's own conventions ([page](https://docs.flatpak.org/en/latest/conventions.html), "latest"
build, read 2026-12-08):

- **D-Bus names:** app IDs follow the D-Bus bus-name rules, and a dash is not allowed except in the last component.
- **Case:** "The domain portion of the ID must be in lowercase". Lower case is only recommended for the application part.
- **Code hosting:** use `io.github` or `io.gitlab`, not `com.github` or `com.gitlab`, because projects do not control those domains.
- **Collisions:** `io.github.foo` and `io.github.foo-bar` can be treated as similar, so the page recommends a form like `io.github.foo.foo`.

AppStream ([Metadata chapter](https://www.freedesktop.org/software/appstream/docs/chap-Metadata.html),
"Applies to AppStream 1.2", read 2026-12-08):

- The component ID is reverse DNS and unique across distributions.
- Allowed characters are alphanumeric ASCII, dot, hyphen and underscore.
- Lower case is strongly encouraged, and hyphens are strongly discouraged.
- For compatibility it recommends underscores instead of hyphens in all but the last segment.

Mapping for this organisation (inference):

- **The ID:** `Spurwerk-HQ` becomes the component `spurwerk_hq`: the dash turns into an underscore and the domain part is lower case.
- **Repository URL:** with the repository `Spurwerk` as the last component, the URL computed from `io.github.spurwerk_hq.Spurwerk` is `https://github.com/spurwerk-hq/spurwerk`, which resolves.
- **Upper case:** the form `io.github.Spurwerk_HQ.Spurwerk` would likely pass the linter, because the linter lowercases the URL and does not fail on `cid-domain-not-lowercase`. It still breaks the written rule of Flathub and Flatpak.

### 2. Apple bundle identifier

[`CFBundleIdentifier`](https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundleidentifier)
(read 2026-12-08 through the page's JSON data; the page carries no date):

- **Scope:** a bundle ID identifies a single app throughout the system.
- **Characters:** only alphanumerics (A–Z, a–z, 0–9), hyphens and periods.
- **Form and case:** usually reverse DNS; bundle IDs are case-insensitive.
- **Use by the system:** the system uses it to apply preferences, Launch Services uses it to find an app for a file, and it validates the app's signature.
- **App Store:** after a build is uploaded to App Store Connect, neither the bundle ID nor its explicit App ID can be changed. This matters only if the app is ever distributed through the App Store. (inference)
- **Register an App ID** ([help page](https://developer.apple.com/help/account/identifiers/register-an-app-id/)): the explicit App ID should match the bundle ID in Xcode. The page gives no format rules.

Data folder: Apple's File System Programming Guide
([page](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html),
in the Documentation Archive, "Updated: 2018-04-09") puts an app's files in subfolders named after
its bundle identifier, both in Application Support and in Caches. This matches 04 §8.1.

Consequence (inference):

- Apple forbids the underscore that Flathub needs for `spurwerk_hq`.
- Under `io.github.`, the macOS identifier would be `io.github.spurwerk-hq.<Name>`, and the Flatpak ID would differ from it.
- A domain without a hyphen would give one string that fits both targets.

### 3. Debian package names

[Debian Policy](https://www.debian.org/doc/debian-policy/) version 4.7.4.1, released 2026-03-31.
It is the newest version, in unstable
([sources.debian.org](https://sources.debian.org/api/src/debian-policy/), read 2026-12-08).

- **§5.6.1 `Source`:** package names (source and binary) consist only of lower-case letters `a-z`, digits, `+`, `-` and `.`. They are at least two characters long and start with an alphanumeric character ([chapter 5](https://www.debian.org/doc/debian-policy/ch-controlfields.html)).
- **§5.6.7 `Package`:** binary package names follow the same syntax.
- **Consequence (inference):** the desktop package and the server package need two different lower-case names, for example `spurwerk` and `spurwerk-server`. The server's systemd unit carries the server package's name (Policy §9.3.1, already in ADR-0014).

### 4. RPM package name (`Name` tag)

- **rpm 4.19.1.1**, the version of Rocky Linux 10 named in ADR-0014. Its spec manual (`docs/manual/spec.md` at tag `rpm-4.19.1.1-release`, [repository](https://github.com/rpm-software-management/rpm)) says:
  - names must not include whitespace and may include a hyphen;
  - names should not include `<`, `>` or `=`, because rpm may reserve them later.
- **What rpmbuild 4.19.1.1 enforces** (`build/parsePreamble.c` and `build/rpmbuild_internal.h` at that tag):
  - the first character is alphanumeric, `_` or `%`; the others are alphanumeric or one of `. - _ + % { }`;
  - `%`, `{` and `}` give a warning about a possibly unexpanded macro;
  - `..` is an error.
  - Letters of both cases pass the alphanumeric check. (inference from the code)
- **rpm 6.1.90:** its `rpm-spec(5)` man page ([page](https://rpm-software-management.github.io/rpm/man/rpm-spec.5), the development series) says the permitted characters are alphanumerics and `-`, `_`, `.`, `+`.
- **Releases:** the latest stable rpm release is 6.1.0 (2026-08-20; [releases](https://github.com/rpm-software-management/rpm/releases)).
- **Not reached:** Fedora's naming guidelines (casing and closeness to the upstream name) were not readable today. See "Not reached or uncertain".
- **Consequence (inference):** a lower-case name like `spurwerk` satisfies rpm 4.19 and 6.x, and also the Debian rule. One name could then serve both system packages of the desktop app.

### 5. AppImage file names

- **Distribution guide** ([source](https://github.com/AppImage/docs.appimage.org/blob/master/source/packaging-guide/distribution.rst), last changed 2023-12-20):
  - do not put "linux" into the file name, because `.AppImage` already says it;
  - do not put an AppImage into another archive.
  - No other naming rule is stated.
- **Portable mode** ([source](https://github.com/AppImage/docs.appimage.org/blob/master/source/user-guide/portable-mode.rst), last changed 2019-11-18): a folder named after the AppImage file plus `.home` or `.config` becomes `$HOME` or `$XDG_CONFIG_HOME`.
- **Desktop integration** ([source](https://github.com/AppImage/docs.appimage.org/blob/master/source/reference/desktop-integration.rst)): the desktop-file keys `X-AppImage-Name` and `X-AppImage-Arch` relate AppImages of the same application across versions.
- **appimagetool** (`src/appimagetool.c` on `main`, last changed 2026-11-01; [repository](https://github.com/AppImage/appimagetool); latest release 1.9.1 of 2025-11-18 plus a continuous build of 2026-11-06):
  - Without a destination argument it names the output `<name>-<VERSION>-<arch>.AppImage`, or `<name>-<arch>.AppImage` when `VERSION` is unset.
  - `<name>` is the desktop file's `Name=` with spaces turned into underscores, unless `APPIMAGETOOL_APP_NAME` overrides it.
  - The architecture labels are `x86_64`, `aarch64`, `armhf` and `i686`.
  - An explicit destination argument sets any name.
- **Consequence (inference):**
  - With a version in the file name, AppImage's own `.home`/`.config` folder changes with every release.
  - ADR-0015 rule 4 uses a marker and a data folder of the app's own next to the file, which must therefore not be named after the full file name.
  - A file name without the version keeps the AppImage's own folders but makes downloads of different versions look alike.

### 6. OCI image names and ghcr.io

- **OCI Distribution Specification v1.1.1** (2025-01-29, the latest release; [spec.md](https://github.com/opencontainers/distribution-spec/blob/v1.1.1/spec.md); the grammar on `main` is unchanged):
  - **Repository name:** `<name>` must match a grammar of lower-case alphanumeric components, joined by `.`, `_`, `__` or one or more `-`, with path components separated by `/`.
  - **Length:** many clients limit registry host, `/` and name together to 255 characters.
  - **Tags:** at most 128 characters, from `[a-zA-Z0-9_]` followed by `[a-zA-Z0-9._-]`.
- **GitHub Container Registry** ([working with the Container registry](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry), read 2026-12-08):
  - **Address:** images are addressed as `ghcr.io/NAMESPACE/IMAGE_NAME`, where `NAMESPACE` is the personal account or organisation. Deeper paths also appear in its examples.
  - **Linking to a repository:** an image pushed from the command line is not linked to a repository. The label `org.opencontainers.image.source` or publishing from a workflow with `GITHUB_TOKEN` links it.
  - **Visibility:** a new package starts private.
  - **Scope:** packages in this registry belong to the account, and a repository transfer does not move them ([permissions](https://docs.github.com/en/packages/learn-github-packages/about-permissions-for-github-packages)).
  - **Cost:** public packages are free ([introduction](https://docs.github.com/en/packages/learn-github-packages/introduction-to-github-packages)).
  - **Organisation rename:** packages move to the new namespace. The old name of a public image with more than 5,000 downloads is retired for good ([renaming an organisation](https://docs.github.com/en/organizations/managing-organization-settings/renaming-an-organization)).
- **Consequence (inference):** the OCI grammar forbids upper case, so the namespace must be written `ghcr.io/spurwerk-hq/...`. GitHub's own example `ghcr.io/${{ github.repository }}` would produce `Spurwerk-HQ/Spurwerk`, which breaks the grammar.

### 7. GitHub Pages for a repository of an organisation

- **Address** ([What is GitHub Pages?](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages)):
  - A project site lives at `http(s)://<owner>.github.io/<repositoryname>`, with one site per repository.
  - An organisation site needs a repository named `<owner>.github.io`.
  - Visitors' IP addresses are logged.
- **Free plan:** under GitHub Free for organisations the repository must be public ([creating a site](https://docs.github.com/en/pages/getting-started-with-github-pages/creating-a-github-pages-site)).
- **HTTPS** ([securing with HTTPS](https://docs.github.com/en/pages/getting-started-with-github-pages/securing-your-github-pages-site-with-https)):
  - github.io sites created after 2016-06-15 are served over HTTPS automatically.
  - Correctly set-up custom domains also support HTTPS and HTTPS enforcement, with a certificate from Let's Encrypt.
  - The whole domain name must be shorter than 64 characters.
- **Custom domains** ([about custom domains](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages); [managing](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site)):
  - **Kinds:** a `www` subdomain, a custom subdomain or an apex domain.
  - **DNS:** a subdomain points by `CNAME` to `<organization>.github.io`; an apex domain uses `A`, `ALIAS` or `ANAME` records.
  - **Wildcards:** GitHub strongly advises against wildcard DNS records.
  - **Default for project sites:** a custom domain set on the user or organisation site becomes the default for all project sites of that account, unless a repository sets its own custom domain.
- **Domain verification** ([verifying](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/verifying-your-custom-domain-for-github-pages)):
  - Organisation owners verify a domain with a DNS TXT record.
  - After that, only that organisation's repositories can publish to the domain and its immediate subdomains.
  - GitHub recommends verifying before adding the domain, against takeover.
  - The TXT record must stay in place.
  - A separate organisation domain verification shows a "Verified" badge ([organisation domains](https://docs.github.com/en/organizations/managing-organization-settings/verifying-or-approving-a-domain-for-your-organization)).
- **Rename and transfer:**
  - When a repository is renamed, everything is redirected except project-site URLs. GitHub recommends a custom domain before renaming a repository with a Pages site ([renaming](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository)).
  - A transfer redirects Git and web links, but not the Pages site ([transferring](https://docs.github.com/en/repositories/creating-and-managing-repositories/transferring-a-repository)).
- **Organisation rename** ([renaming](https://docs.github.com/en/organizations/managing-organization-settings/renaming-an-organization)):
  - The old name becomes free for anyone to claim, and a new owner can override the redirects.
  - The page does not mention Pages.
- **State today:** the repository `Spurwerk-HQ/Spurwerk` is public and has no Pages site yet (`has_pages: false`, REST API, 2026-12-08).

### 8. GitHub features of a Free organisation for public repositories

Availability notes of the feature pages. These are the `product` notes that GitHub's docs render
from `data/reusables/gated-features/*.md` in [github/docs](https://github.com/github/docs), read
2026-12-08:

- **Rulesets** (`repo-rules.md`, last changed 2026-06-09; shown on [About rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)):
  - available in public repositories with GitHub Free and GitHub Free for organizations;
  - also in private repositories with Pro, Team and Enterprise Cloud;
  - push rulesets only for private and internal repositories on Team.
- **Organisation-wide rulesets:** for customers on Team or Enterprise plans ([creating rulesets for an organisation](https://docs.github.com/en/organizations/managing-organization-settings/creating-rulesets-for-repositories-in-your-organization)).
- **Merge queue** (`merge-queue.md`, last changed 2025-01-29; shown on [Managing a merge queue](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue)):
  - available in any public repository owned by an organisation, and in private ones on Enterprise Cloud;
  - it is set up through branch protection or rulesets.
- **GitHub Pages** (`pages.md`, last changed 2025-08-01): available in public repositories with GitHub Free and GitHub Free for organizations.
- **Plans page:** [GitHub's plans](https://docs.github.com/en/get-started/learning-about-github/githubs-plans) still promises Free organisations a full feature set for public repositories and lists Pages only among Team's private-repository tools. That matches what ADR-0016 recorded.
- **SHA-256:** the section on SHA-256 repositories ([About repositories](https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories)) lists no limits for Pages, rulesets or the merge queue.

### 9. JSON Schema 2020-12: rules for `$id`

[JSON Schema Core 2020-12](https://json-schema.org/draft/2020-12/json-schema-core)
(draft-bhutton-json-schema-01, 2022-06-16). The
[specification page](https://json-schema.org/specification) calls 2020-12 the current version
(read 2026-12-08).

- **§8.2.1, the value:**
  - `$id` is a string and a valid URI reference, and should be normalised.
  - It must resolve to an absolute URI without a fragment (or with an empty one).
  - It must not contain a non-empty fragment, and should not contain an empty one.
  - The absolute-URI form is the canonical URI.
- **§8.2.1, base URI:**
  - The `$id` serves as the base URI for relative references inside the resource (RFC 3986 §5.1.1).
  - A relative `$id` in a subschema resolves against its parent (§5.1.2).
- **§8.2.1.1, root schema:** it should contain `$id` with an absolute URI that has a scheme and no fragment.
- **Retrievability:**
  - §8.2.1 says the URI is "an identifier and not necessarily a network locator", and a schema need not be downloadable from its canonical URI.
  - §8.2.3 says implementations should not assume a network operation.
  - §9.1.2 says that referring to a URI does not mean anything is downloaded.
- **§9.1.1, without `$id`:** the base URI is the URI where the document was found, or an implementation-specific default, which then counts as the canonical URI.
- **Appendix A:** uses a `urn:uuid:` identifier as an example `$id`, so non-HTTP schemes are possible.
- **Appendix B.1:** bundling needs every schema resource to have an absolute URI as `$id`.
- **§13:** servers must stop parties from changing existing schemas by uploading a schema with an existing or very similar `$id`.
- **RFC 3986** ([RFC 3986](https://www.rfc-editor.org/rfc/rfc3986.html), January 2005, updated by RFC 7320 and RFC 8820):
  - §1.1 does not require a URI to keep identifying the same resource over time.
  - §1.2.2 says access is neither guaranteed nor implied.
  - §6.2.2.1: scheme and host are case-insensitive and should be lowercased; other components are case-sensitive.

### 10. What keeps a base URI stable after a release (inference)

Everything in this subsection is inference from findings 7 and 9.

- **What stability means:**
  - The spec requires no hosting. Stability means the exact string of each released `$id` never changes, and nobody else can publish different content under it.
  - ADR-0016 rule 3's format guard covers the first part inside the repository.
- **Normalised form:**
  - Write the host in lower case, for example `https://spurwerk-hq.github.io/Spurwerk/...`.
  - Treat the path as case-sensitive, because it becomes part of the identifier.
- **A github.io base URI:**
  - **Owner name:** it carries the organisation name in the host. After an organisation rename the old name is free to claim, and someone else could then serve content under the old host.
  - **Repository name:** it carries the repository name in the path. Renaming or transferring the repository breaks the URL without a redirect.
  - **Organisation site:** a later custom domain on the organisation site (ADR-0016 rule 5 foresees one) becomes the default for the main repository's site. GitHub's docs read do not say what the github.io address does then.
  - **GitHub:** it depends on GitHub keeping github.io and Pages.
- **A domain the project controls:**
  - Hosting can move (Pages with a custom domain, or elsewhere) without changing any `$id`. Rename and transfer do not touch it.
  - GitHub's domain verification blocks other accounts from publishing on it through Pages.
  - It stays stable only while the project renews the registration and keeps the DNS records. A lapsed domain could be registered by others; no registrar policy was read.
- **One domain for both open points:**
  - The same domain could also serve O-44: as the Flathub and Apple reverse-DNS prefix, with Flathub verification by a well-known file or DNS TXT record.
  - A hyphen-free domain gives one string that fits Flathub and Apple.
- **A `urn:` or `tag:` URI:**
  - It needs neither a domain nor GitHub.
  - It cannot be opened in a browser, so readers would need the specification site to find a schema.
- **Run-time network access:**
  - The app should never fetch schemas at run time; implementations should not assume network access (§8.2.3).
  - Fetching would add a destination to the data-flow inventory, and GitHub logs Pages visitors' IP addresses.

## Differences from the plan

- **`docs/adr/0016-one-main-repository-and-satellites.md`, Context "Checked at the sources on 2026-12-08", Flathub bullet:**
  - **What the ADR says:** it gives the example `io.github.Spurwerk_HQ.Spurwerk`.
  - **What the sources say:** Flathub's requirements and Flatpak's conventions require the domain part in lower case, which gives `io.github.spurwerk_hq.Spurwerk`.
  - **Repository URL:** the linter computes `https://github.com/spurwerk-hq/spurwerk`, which resolves.
  - **Why the example may still pass:** the linter only warns about upper case in the domain part, so the form in the ADR may pass the automated checks. It still breaks the written rule.
- **The same Context, GitHub repositories bullet:**
  - **What the ADR says:** no page read lists rulesets, the merge queue or Pages for Free organisations one by one.
  - **What the sources say:** the feature pages do list them. Repository rulesets and Pages are available in public repositories of Free organisations, and the merge queue in any public repository an organisation owns. Organisation-wide rulesets need Team or Enterprise.
  - **Status:** the ADR's statement is incomplete rather than wrong; a dated correction note would fit.
- **ADR-0016 rules 4 and 5, with O-61 in `docs/open-points.md`:** not recorded in the plan.
  - **Interaction:** a custom domain set on a future organisation site (`Spurwerk-HQ.github.io`, rule 5) becomes the default address of the main repository's Pages site.
  - **Why it matters:** this bears on a github.io base URI.
- **ADR-0014 rule 3 and ADR-0015 rule 4, the AppImage portable folder:** no contradiction, but missing context for O-44.
  - AppImage's own portable folders are named after the full AppImage file name.
  - appimagetool puts the version into that name when `VERSION` is set.
  - The AppImage file name chosen for O-44 and the name of the app's own data folder next to it should not depend on each other. (inference)
- **O-44 in `docs/open-points.md`:** no contradiction. It lists the macOS bundle identifier and the Flatpak app ID separately, and the sources confirm that under `io.github.` they cannot be the same string, because Apple forbids `_` and Flathub forbids `-` there. (inference)

## Not reached or uncertain

- **Fedora Packaging Guidelines, Naming:** `docs.fedoraproject.org` answered with an Anubis bot check. Not circumvented. Fedora's rules on casing and closeness to the upstream name are therefore not covered.
- **Red Hat Enterprise Linux 10, "Packaging and distributing software":** `docs.redhat.com` answered HTTP 403. A search snippet said the `Name` directive must match the spec file name, but the page itself was not read, so this is not used as a fact.
- **github.io after a custom domain:** GitHub's docs read do not say whether `<owner>.github.io/<repository>` redirects once a custom domain is set on the repository or on the organisation site.
- **Case of the Pages path:** not documented in the pages read. The `/Spurwerk` segment is treated as case-sensitive by RFC 3986 rules.
- **Organisation rename and Pages:** GitHub's renaming page does not mention Pages, so whether `<old-owner>.github.io` redirects is unknown.
- **ghcr.io and upper case:** GitHub's Container registry pages do not state that names must be lower case. That conclusion rests on the OCI grammar only.
- **SHA-256 repositories:** whether Pages, rulesets and the merge queue have limits there (public preview) is not stated in the pages read.
- **Domain registration:** renewal, expiry and re-registration rules of any registry were not read. The statements about lapsed domains are inference.
- **Missing dates:**
  - Apple's pages show no date; the archived File System Programming Guide is dated 2018-04-09.
  - Flathub's pages show no date; the commit dates of their source files are given instead.
  - The rpm 6.1.90 man page belongs to the development series.
- **AppImage documentation:** the sections read are old (2019 and 2023). The current appimagetool code was read instead for the naming behaviour.

## Sources

All read on 2026-12-08.

- https://docs.flathub.org/docs/for-app-authors/requirements — app-ID rules, code-hosting prefixes, URL mapping, domain control, renaming (source `docs/02-for-app-authors/02-requirements.md`, last commit 2026-10-04).
- https://docs.flathub.org/docs/for-app-authors/linter — app-ID linter errors and exception criteria, AppStream severity changes (source last commit 2026-11-04).
- https://docs.flathub.org/docs/for-app-authors/verification — website, DNS and GitHub-login verification; organisation admin rule (source last commit 2026-07-31).
- https://github.com/flathub-infra/flatpak-builder-lint (`flatpak_builder_lint/domainutils.py`, last commit 2026-11-13) — code-hosting prefixes, URL and domain derivation, lowercasing.
- https://publicsuffix.org/list/public_suffix_list.dat — `github.io` entry, version 2026-12-07_19-49-44_UTC.
- https://docs.flatpak.org/en/latest/conventions.html — Flatpak app-ID conventions, lower-case domain part, collision warning.
- https://www.freedesktop.org/software/appstream/docs/chap-Metadata.html — AppStream 1.2 component ID rules.
- https://github.com/Spurwerk-HQ/Spurwerk and https://github.com/spurwerk-hq/spurwerk — both HTTP 200; REST API `has_pages: false`.
- https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundleidentifier — bundle ID characters, case-insensitivity, uniqueness, App Store immutability.
- https://developer.apple.com/help/account/identifiers/register-an-app-id/ — explicit App ID matches the Xcode bundle ID.
- https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html — Application Support and Caches subfolders named after the bundle ID (archived, 2018-04-09).
- https://www.debian.org/doc/debian-policy/ and https://www.debian.org/doc/debian-policy/ch-controlfields.html — Policy 4.7.4.1 (2026-03-31), §5.6.1 and §5.6.7.
- https://sources.debian.org/api/src/debian-policy/ — 4.7.4.1 is the newest version (sid).
- https://github.com/rpm-software-management/rpm (tag `rpm-4.19.1.1-release`: `docs/manual/spec.md`, `build/parsePreamble.c`, `build/rpmbuild_internal.h`; releases list) — `Name` rules and enforcement; latest release 6.1.0.
- https://rpm-software-management.github.io/rpm/man/rpm-spec.5 — `Name` characters in RPM 6.1.90.
- https://github.com/AppImage/docs.appimage.org (`distribution.rst`, `portable-mode.rst`, `desktop-integration.rst`) — file-name advice, portable folders, desktop keys.
- https://github.com/AppImage/appimagetool (`src/appimagetool.c`, releases) — default output name and architecture labels.
- https://github.com/opencontainers/distribution-spec/blob/v1.1.1/spec.md — repository name and tag grammar, 255-character note.
- https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry — ghcr.io addressing, repository linking, default visibility.
- https://docs.github.com/en/packages/learn-github-packages/about-permissions-for-github-packages — account-scoped packages and repository transfers.
- https://docs.github.com/en/packages/learn-github-packages/introduction-to-github-packages — public packages are free.
- https://docs.github.com/en/actions/tutorials/publish-packages/publish-docker-images — `ghcr.io/${{ github.repository }}` example.
- https://docs.github.com/en/organizations/managing-organization-settings/renaming-an-organization — effects of an organisation rename.
- https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages — site types, addresses, visitor IP logging.
- https://docs.github.com/en/pages/getting-started-with-github-pages/creating-a-github-pages-site — public repository required on Free plans.
- https://docs.github.com/en/pages/getting-started-with-github-pages/securing-your-github-pages-site-with-https — HTTPS, Let's Encrypt, 64-character limit.
- https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages — custom domain kinds, organisation-site default for project sites.
- https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site — DNS records, wildcard warning.
- https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/verifying-your-custom-domain-for-github-pages — domain verification for organisations.
- https://docs.github.com/en/organizations/managing-organization-settings/verifying-or-approving-a-domain-for-your-organization — organisation "Verified" badge.
- https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository — project-site URLs not redirected.
- https://docs.github.com/en/repositories/creating-and-managing-repositories/transferring-a-repository — Pages not redirected on transfer.
- https://github.com/github/docs (`data/reusables/gated-features/repo-rules.md`, `merge-queue.md`, `pages.md`) — plan availability of rulesets, merge queue and Pages.
- https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets — rulesets, limits per repository.
- https://docs.github.com/en/organizations/managing-organization-settings/creating-rulesets-for-repositories-in-your-organization — organisation rulesets on Team and Enterprise.
- https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue — merge queue set-up.
- https://docs.github.com/en/get-started/learning-about-github/githubs-plans — Free for organisations description.
- https://docs.github.com/en/repositories/creating-and-managing-repositories/about-repositories — SHA-256 repository notes.
- https://json-schema.org/draft/2020-12/json-schema-core — `$id`, base URI, canonical URI, retrievability, appendices, security.
- https://json-schema.org/specification — 2020-12 is the current version.
- https://www.rfc-editor.org/rfc/rfc3986.html and https://www.rfc-editor.org/rfc/rfc3986.json — URI identification, persistence, case normalisation; update status.
- Not reached: https://docs.fedoraproject.org/en-US/packaging-guidelines/Naming/ (bot check); https://docs.redhat.com/en/documentation/red_hat_enterprise_linux/10/html/packaging_and_distributing_software/packaging-software (HTTP 403).
