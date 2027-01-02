# Changelog fragments

A user-visible change adds one file here instead of editing `CHANGELOG.md`, so parallel pull
requests do not conflict. From M0, `cargo xtask check` checks every fragment against the rules
below, and `cargo xtask changelog <version>` folds the fragments into the section of a release.

- Name: `<issue>.md`, or `<issue>-<suffix>.md` (lowercase letters, digits and hyphens) for several
  fragments of one issue, e.g. `42.md` and `42-fixed.md`. A change without an issue, and every
  change until the issue tracker exists (O-2), uses a short slug that starts with a letter, e.g.
  `flex-track-snapping.md`. This `README.md` is not a fragment.
- First line: `### <Section>` with the section `Added`, `Changed`, `Deprecated`, `Removed`,
  `Fixed` or `Security`. One section per file.
- Then one or more list items: `- ` at the start of the line, continuation lines indented by two
  spaces, no blank lines between items, no headings. One to three sentences per item: what changed
  and why it matters to the user, plus the requirement ID.
- Only what the program does. A decision or a requirement gets its fragment with the change that builds
  it, because the fragments become the release notes.

```markdown
### Added

- Track plan: flex track snaps to the nearest open endpoint and keeps a minimum radius
  (R-TRK-5).
```

## At a release

`cargo xtask changelog <version>` takes the version without the tag's `v`, such as
`1.0.0-alpha.1` (O-70), and, in the release commit:

- adds the section `## [<version>] - <YYYY-MM-DD>` directly below `## [Unreleased]`, dated with the
  day it runs (UTC);
- puts the items under `### Added`, `### Changed`, `### Deprecated`, `### Removed`, `### Fixed` and
  `### Security`, in this order, and leaves out empty sections;
- sorts the items of a section by the issue number in the file name, then by suffix; fragments named
  with a slug follow in alphabetical order;
- appends a link to the issue to every item of an issue fragment, e.g.
  `([#42](https://github.com/Spurwerk-HQ/Spurwerk/issues/42))`;
- updates the link references at the end of `CHANGELOG.md` (O-70): the new version compares with
  the previous tag, `[1.0.0-alpha.2]: https://github.com/Spurwerk-HQ/Spurwerk/compare/v1.0.0-alpha.1...v1.0.0-alpha.2`;
  the first version links to its release, `…/releases/tag/v1.0.0-alpha.1`; and `[Unreleased]`
  compares the new tag with `HEAD`;
- deletes the folded fragments.

It changes nothing while a fragment breaks the rules above.
