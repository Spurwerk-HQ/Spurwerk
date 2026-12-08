# Changelog fragments

A user-visible change adds one file here instead of editing `CHANGELOG.md`, so parallel pull
requests do not conflict. From M0 an `xtask` command checks the fragments and folds them into the
section of a release.

- Name: `<issue>.md`, or `<issue>-<suffix>.md` (lowercase letters, digits and hyphens) for several
  fragments of one issue, e.g. `42.md` and `42-fixed.md`. A change without an issue, and every
  change until the issue tracker exists (O-2), uses a short slug that starts with a letter, e.g.
  `flex-track-snapping.md`. This `README.md` is not a fragment.
- First line: `### <Section>` with the section `Added`, `Changed`, `Deprecated`, `Removed`,
  `Fixed` or `Security`. One section per file.
- Then one or more list items: `- ` at the start of the line, continuation lines indented by two
  spaces, no blank lines between items, no headings. One to three sentences per item: what changed
  and why it matters to the user, plus the requirement ID.

```markdown
### Added

- Track plan: flex track snaps to the nearest open endpoint and keeps a minimum radius
  (R-TRK-5).
```
