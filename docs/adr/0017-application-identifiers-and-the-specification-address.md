# ADR-0017 — Application identifiers and the address of the published specifications

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-09.

- **Status:** Accepted on 2026-12-09 by @greluc
- **Date:** 2026-12-09
- **Deciders:** @greluc
- **Related:** R-NF-12 · R-NF-13 · R-NF-14 · R-DOC-3 · O-25 · O-41 · O-43 · O-44 · O-61 ·
  ADR-0014 · ADR-0015 · ADR-0016 · [04](../plan/04-architecture.md) §8, §8.1, §9.3, §12

## Context

The identifiers of the app name its data folders and its packages, and the base URI of the
published JSON Schemas is part of every schema; none of them can change after a release without a
migration or a new format version. Checked at the sources on 2026-12-08
([findings](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/application-identifiers-and-schema-uri/docs/research/application-identifiers-and-schema-uri.md))
and, where a date says so, again on 2026-12-09:

- **Flathub** (requirements, source last changed 2026-10-04, read again 2026-12-09): an app ID is
  reverse DNS with 3 to 5 components of `A–Z a–z 0–9 _`, a `-` only in the last component, and the
  domain part in lower case; the project must control the domain, and its URL must be reachable
  over HTTPS. An ID under a code-hosting prefix such as `io.github.` needs at least 4 components.
  Verification (source last changed 2026-07-31, read again 2026-12-09) uses a token at
  `https://<domain>/.well-known/org.flathub.VerifiedApps.txt`, HTTPS mandatory, or a DNS TXT record
  at `_flathub.<domain>`.
- **Flatpak** (conventions, read again 2026-12-09): the domain part must be lower case, and the
  application part is recommended to be lower case too. AppStream 1.2 strongly encourages lower
  case in component IDs.
- **Apple:** `CFBundleIdentifier` allows `A–Z a–z 0–9 - .` and no `_`, and is case-insensitive;
  an app's data lives in `~/Library/Application Support/<bundle ID>`. Under `io.github.` the
  organisation `Spurwerk-HQ` would therefore be `spurwerk_hq` for Flatpak and `spurwerk-hq` for
  macOS; a domain without a hyphen gives one string for both.
- **Package names:** Debian Policy 4.7.4.1 §5.6.1 allows `a–z 0–9 + - .`, at least two characters;
  rpm 4.19.1.1 also accepts upper case. OCI Distribution Specification v1.1.1 allows lower-case
  repository names only. AppImage prescribes no file name; appimagetool's default is
  `<Name>-<VERSION>-<arch>.AppImage` with `x86_64` and `aarch64`, and AppImage's own portable
  folders are named after the full file name.
- **JSON Schema 2020-12** §8.2.1: an `$id` is an absolute URI without a non-empty fragment,
  should be normalised, and identifies a schema without having to be retrievable.
- **GitHub Pages** (read again 2026-12-09): a project site lives at
  `<owner>.github.io/<repository>`, and renaming or transferring the repository breaks that
  address without a redirect. A custom domain of the organisation site becomes the default of
  every project site that sets none of its own. An apex domain needs `A`, `AAAA`, `ALIAS` or
  `ANAME` records. Verifying a domain for the organisation with a DNS TXT record, kept in place,
  stops other accounts from publishing on it and on its immediate subdomains; GitHub advises
  against wildcard DNS records.
- **Distribution** (O-41, decided 2026-12-08): for now every package is only an artefact of a
  GitHub release; there is no Flathub and no container registry.
- **Names on 2026-12-09,** before `spurwerk.org` was registered: `spurwerk.org`, `.dev`, `.app` and
  `.io` had no DNS records and no RDAP registration; `spurwerk.com`, `.net` and `.de` were
  registered. Debian had no source package and Flathub no app named `spurwerk`.

## Decision

1. **Own domain.** The project uses the domain `spurwerk.org`, registered by @greluc on 2026-12-09;
   RDAP shows 2036-12-09 as its expiry date.
   - Its registrant data is redacted and it renews automatically; it does not lapse while a
     released version names it.
   - It is verified for the organisation `Spurwerk-HQ` on GitHub, which @greluc did on
     2026-12-09, before any Pages site used it; the TXT record stays in place. No wildcard DNS
     records.
   - The app never contacts it: the schemas ship inside the app, and the data-flow inventory of
     [04](../plan/04-architecture.md) §9.3 gains no destination.
2. **Application identifier `org.spurwerk.spurwerk`,** all in lower case. It is the macOS bundle
   identifier, the Flatpak app ID, and the AppStream component ID and desktop-file name of every
   Linux package (Flatpak, AppImage, DEB and RPM). If Flathub is added (O-41), it verifies the ID
   through the DNS TXT record `_flathub.spurwerk.org`.
3. **Package and file names.**
   - Desktop DEB and RPM package: `spurwerk`.
   - Server DEB package: `spurwerk-server`, with the systemd unit `spurwerk-server.service` and its
     data in `/var/lib/spurwerk-server` (ADR-0014 rule 5).
   - Server OCI image: `spurwerk-server`; in a container registry, if one is added (O-41),
     `ghcr.io/spurwerk-hq/spurwerk-server`, in lower case as OCI requires.
   - AppImage: `Spurwerk-<version>-<arch>.AppImage` with `x86_64` or `aarch64` as `<arch>`. The
     marker and the data folder of the portable version next to it carry no version in their names
     (ADR-0015 rule 4), so a newer AppImage placed beside them finds the same data.
4. **Data folders.** macOS keeps the data root, caches included, in
   `~/Library/Application Support/org.spurwerk.spurwerk`, and the Flatpak in
   `~/.var/app/org.spurwerk.spurwerk`. Windows (`Spurwerk`) and the other Linux packages
   (`spurwerk`) keep the folders of O-43.
5. **Specification site and schema base URI.**
   - The GitHub Pages site of the main repository is served at `https://spurwerk.org/`, set as the
     repository's own custom domain with HTTPS enforced; `www.spurwerk.org` redirects to it.
   - The `$id` of every published JSON Schema starts with `https://spurwerk.org/schemas/`, and the
     specifications are published under `https://spurwerk.org/spec/`. The versioned paths below
     them are fixed with the first schema in `docs/spec/` (ADR-0016 rule 4).
   - `https://spurwerk.org/` is also the homepage in the AppStream data and the URL that Flathub
     checks.
6. **Permanent names.** Each identifier, name and address above stays as it is once a release
   carries it. Changing one needs a new ADR, a migration of the data folders (ADR-0015) and, on
   Flathub, a new submission; a released `$id` never changes (ADR-0016 rule 3).

## Consequences

- One string identifies the app on macOS and in every Linux format, so its data folders, its
  launcher entry and its AppStream data agree.
- The identifiers and the schema addresses depend neither on the names of the organisation and
  the repository nor on GitHub: the site can move to another host without changing an `$id`. The
  update check and the release feed still name the main repository (ADR-0016).
- The domain costs a yearly fee for as long as a release names it. If it lapsed, someone else
  could register it and serve other content under the schema addresses and the homepage.
- The DNS records stay in place: GitHub's verification record, the Pages `A` and `AAAA` records
  and, with Flathub, its TXT record.
- An organisation site `Spurwerk-HQ.github.io`, if one is created, does not change the main
  repository's address, because the repository sets its own custom domain.
- GitHub logs the IP addresses of visitors to the site; this concerns readers of the website,
  not users of the app.
- The Windows installer's own identity, such as the upgrade code of an MSI, is fixed with the
  installer format (O-25).

## Alternatives considered

- **`io.github.spurwerk_hq.spurwerk` without a domain** — rejected: macOS would need a different
  string, `io.github.spurwerk-hq.spurwerk`. The identifiers and the base URI
  `https://spurwerk-hq.github.io/Spurwerk/` would hold only while the organisation and the
  repository are never renamed or transferred: GitHub does not redirect a Pages site after
  either, and an old organisation name becomes free for others. It would cost nothing and could
  not lapse.
- **The specifications at `spec.spurwerk.org`** — rejected: the apex would still have to serve a
  page over HTTPS for Flathub, so two sites would need care instead of one.
- **A `urn:` or `tag:` URI as `$id`** — rejected: it cannot be opened in a browser, so readers
  would still need the site to find a schema.
- **The application part in upper case** (`org.spurwerk.Spurwerk`) — rejected: Flatpak recommends
  lower case, and AppStream strongly encourages it.
- **An AppImage name without the version** (`Spurwerk-<arch>.AppImage`) — rejected: downloads of
  different versions would look alike, and the portable data folder does not depend on the file
  name.
- **The server image named `spurwerk`** — rejected: the image holds only the server variant, and
  its name matches the server's DEB package.
