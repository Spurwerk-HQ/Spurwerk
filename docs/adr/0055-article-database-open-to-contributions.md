# ADR-0055 — The article database open to contributions: sources, review, contents licence and withdrawal

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-23 by @greluc; supersedes the delivery status in ADR-0028 rule 5,
  ADR-0039 rule 8, ADR-0052 rule 4 and ADR-0054 rule 8; completes ADR-0053 rule 6 for the history of
  `Spurwerk-Articles`
- **Date:** 2026-12-23
- **Deciders:** @greluc
- **Related:** O-22, O-23, O-27, O-56, O-63 · R-LIB-1, R-LIB-2, R-LIB-7 to R-LIB-9, R-LIB-11 ·
  ADR-0016 · ADR-0020 · ADR-0024 · ADR-0028 · ADR-0030 · ADR-0039 · ADR-0052 · ADR-0053 · ADR-0054 ·
  [`CLA.md`](../../CLA.md) §§ 1, 4, 9 · [05](../plan/05-roadmap.md) M1a, M2

## Context

ADR-0054 decided the first part of O-27, the storage format and the repository `Spurwerk-Articles`.
Its second part was planned for M2: how others contribute, which licence covers the entries, which
sources are denied, and how a withdrawal reaches the history. @greluc took it up now, because the
repository has a history from M1a on.

One maintainer reviews everything. Many who know an article well do not use Git, and a pull request
here needs a Git with SHA-256 support, the DCO and a signed CLA. Whether a contributor really had the
article at hand cannot be seen from a value.

What the sources said when read on 2026-12-23 (not legal advice):

- **ODbL 1.0** governs the database, not its individual contents, and its preamble advises using it
  together with another licence for them.
- **DbCL 1.0** (Database Contents License, Open Data Commons) gives a perpetual, irrevocable copyright
  licence to the contents (§2.1), asks for compliance with the ODbL (§2.2) and leaves out database
  rights (§2.3). Open Food Facts uses this pair, and OpenStreetMap's contributor terms name it. The
  SPDX License List has `ODbL-1.0` but no identifier for the DbCL.
- **Comparable databases:** Open Food Facts allows only what stands on the label and the packaging
  and refuses other websites, the producers' own included. OpenStreetMap forbids copying from
  proprietary sources and expects the source to be named, without a complete list of forbidden ones.
- **GitHub on removing data:** after a rewrite and a force push, old commits stay reachable in clones
  and forks, by their hash in cached views, and through pull requests, whose `refs/pull/` references
  are read-only. GitHub Support helps only with data it counts as sensitive, and may then remove the
  references of the affected pull requests. The documentation recommends rewriting only for data
  that cannot be revoked, and names intellectual property as an example. Whether it counts a
  manufacturer's article data is unverified.
- **GitHub on forks:** they stay when the original repository is deleted.
- **Tools:** `git-filter-repo`, which GitHub recommends, does not support SHA-256 repositories: its
  issue [#559](https://github.com/newren/git-filter-repo/issues/559) is open, a pull request is a
  draft, and the latest release is 2.47.0 of 2024-12-04. Whether `git filter-branch` or
  `git fast-export` with `git fast-import` does the job in such a repository is untested.

## Decision

We will open `Spurwerk-Articles` to contributions in M2, let every source in only where it is
released, and clean the history when a manufacturer asks for removal:

1. **Two ways in.**
   - A **contribution** is a pull request under the CLA and the DCO, for new articles and corrections.
     Each pull request, and each commit in it, touches one data set only.
   - A **value report** is an issue form that names the article, the value and the source. It is only a
     hint and says so, so it needs no CLA (`CLA.md` § 1): @greluc reads the value at a source himself
     and writes the commit.
2. **What is accepted:** every kind of article whose schema is published. @greluc may close a kind for
   a time when the reviews pile up.
3. **Sources.** Always allowed are the product, its packaging, the instructions that come with it and
   the contributor's own measurement. Product pages, instructions taken as a file and range overviews
   count only where the source register (rule 4) releases them.
4. **Source register.** A file in `Spurwerk-Articles` states for each company its brands, the released
   kinds of source with their web addresses, and whether its data set takes contributions. A release
   can be limited to named articles, such as those of @greluc's own layouts (ADR-0028 rule 2). It
   follows ADR-0028, ADR-0030, ADR-0039, ADR-0052 and ADR-0053, and @greluc alone changes it. It gives
   no reason and does not say how a manufacturer answered; the requests and answers stay with
   @greluc.
5. **Deny list.** A second file names known sources that are never used, each with the reason and the
   date checked, so that contributors see why. It starts with PECO's website, whose terms forbid
   building a database from it, and the libraries of other planning tools (ADR-0028 rule 4).
6. **Manufacturers not asked yet.** The first contribution for one adds it to the register with the
   sources that are always allowed, and @greluc sends the request of ADR-0028 rule 3. After a refusal
   its data set takes no contributions.
7. **Declaration.** The pull request template has the contributor confirm that the article or its
   instructions were at hand, that every other source is released, and that nothing was read
   automatically or taken from a denied source or another program. Photos and scans are not
   accepted.
8. **Review.**
   - CI checks the schema and units, duplicates, the kinds of source and addresses against the
     register, the deny list, the geometry (ADR-0054 rule 7), that a commit touches one data set, the
     DCO and the CLA.
   - @greluc checks every geometry value and every voltage and current limit, against its source where
     he can read it and otherwise for plausibility, and a sample of the other values.
   - A new value is `provisional` until ADR-0028 rule 1 confirms it.
9. **Manufacturers' files:** a data file from a manufacturer is imported with its differences shown
   and reviewed like a contribution. The file itself is not committed.
10. **Merging and releases:** only @greluc merges. A release appears when enough has changed, and at the
    latest before a release of the app that brings a changed starter set.
11. **Licence:** the database is under the ODbL 1.0 and its contents under the DbCL 1.0, from the first
    capture in M1a. A package states both as `ODbL-1.0 AND LicenseRef-DbCL-1.0`, with both texts.
12. **No delivery status.** An article does not say whether it is announced, available or discontinued.
    The reference to the article that replaces it stays, and so do its former numbers (ADR-0054
    rule 4). No entry is deleted because its article is no longer sold.
13. **Yearly check per manufacturer.** Once a year, after its novelties, @greluc compares a
    manufacturer's range with its data set: new articles, changed numbers, changed measures. The data
    set carries the date of the last check. CI lists the overdue ones; they hold up no release.
14. **Removal from the history,** only when a manufacturer asks for the removal of what was published
    (ADR-0053 rule 6); a refusal alone leaves the history as it is. In this order:
    1. a release without the data set, or with what ADR-0053 rule 6 leaves of it, and the pin of the
       main repository moved to it;
    2. open pull requests merged or closed;
    3. the history rewritten without the manufacturer's data and pushed with force;
    4. every release and tag that holds the data deleted;
    5. GitHub Support asked to remove the references of the affected pull requests and the cached views.

    What GitHub or others still hold afterwards is accepted, and @greluc tells the manufacturer what
    that is. The way is tried on a scratch SHA-256 repository in M1a, before the first capture, and
    written into the runbook.

## Consequences

- O-27 is decided. M1a needs the register, the deny list, both licence notices and the tried way of
  rule 14; M2 needs the pull request template, the form for value reports and the remaining checks.
- People without Git can point out errors, but every report costs @greluc a look at a source, and a
  report on an article he cannot check stays open until someone contributes it.
- The declaration rests on trust. The register keeps out unreleased addresses, but no check sees that
  someone copied a value from a website and called it a measurement.
- With one reviewer the database grows as fast as he reads. Naming further reviewers needs a decision
  of its own.
- The register does not explain why a manufacturer is closed, so contributors will ask. A closed data
  set lets them guess at a refusal.
- A shopping list cannot warn that an article is no longer sold, and nobody has to keep a status up to
  date. The reference to the replacing article still helps when buying again.
- After rule 14 the old commits can stay reachable on GitHub through pull requests, forks and cached
  views, although ADR-0053 rule 6 takes every download offline. The manufacturer's claim would
  concern them too; @greluc accepts what remains.
- A rewrite changes the hash of every commit after the first affected one, drops signatures and breaks
  clones, links to commits and the diffs of closed pull requests. One data set per commit keeps the
  other manufacturers' commits whole in content.
- Tools and manifests that expect one SPDX identifier meet an expression with a `LicenseRef`.

## Alternatives considered

- **Pull requests only** — legally the clearest, but most model railway builders could not even report
  a wrong value.
- **Files exported from the app, attached to an issue** — easier, but such a file is a contribution and
  needs the CLA all the same.
- **Product pages for single articles of any manufacturer** — many contributors together would make it a
  systematic taking, against what the requests promise.
- **Contributions only after a manufacturer has answered** — up to 16 weeks of waiting for each one.
- **CC0 1.0 for the contents** — has an SPDX identifier, but readers could take the whole database for
  public domain and overlook the ODbL.
- **The ODbL alone** — leaves open what applies to names and translations.
- **Checking every value by hand** — not possible for one person once vehicles and sets come in.
- **A public register with every manufacturer's answer** (recommended to @greluc) — would explain a
  closed data set; he keeps the answers to himself.
- **A delivery status checked once a year** (recommended to @greluc) — would let a shopping list warn,
  but it ages fastest of all values; he left it out.
- **Cleaning the history after every refusal** — more rewrites, each breaking all clones.
- **Replacing the repository by a cleaned one** (recommended to @greluc, also as the last resort when
  GitHub Support declines) — also removes the references of pull requests, but loses issues, pull
  requests and releases.
- **A repository per manufacturer** — removal would mean deleting one, but each needs its own CI,
  settings and releases.
