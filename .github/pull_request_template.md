<!--
Fill in every section, and delete the checklist lines that do not apply.
Refresh the description and checklist after material changes, after each push and when checks finish.
The rules behind the checklist: https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CONTRIBUTING.md
-->

## What and why

<!-- What this pull request changes, and why. -->

## Issue

<!-- "Closes #<number>" for the issue it resolves. Anything larger than a typo starts with an issue. -->

## Requirements and decisions

<!-- The requirement (R-…), ADR and open-point (O-…) IDs it touches, or "none". -->

## Risks and remaining work

<!-- Describe outstanding risks and decisions, or state that there are none. -->

## Checks run

<!-- What you ran locally and with which result, and what you did not run. -->

## Checklist

Every pull request:

- [ ] The PR covers one topic in small, self-contained commits with their tests and documentation.
- [ ] The description and check results match the current diff.
- [ ] Its commits follow Conventional Commits and are signed off with `git commit -s` (DCO).
- [ ] My row is in `docs/cla-signatures.md` (CLA).
- [ ] Every document the change affects is updated in the same commit.
- [ ] It adds no code or data under GPL-2.0-only (JMRI) and no data files of other tools.

If it applies:

- [ ] The code stays modular and maintainable and introduces no technical debt.
- [ ] The maintainer approved any new development practices before adoption.
- [ ] A change to a requirement or an accepted ADR has the maintainer's approval.
- [ ] A new or moved requirement ID is in the coverage table of `docs/plan/05-roadmap.md`.
- [ ] A user-visible change has a fragment in `changelog.d/`.
- [ ] A new or changed UI text is in `en-GB` with its translator comment and in `de-DE`.
- [ ] For UI work I identified the Flieder UI API, the library tests and documentation, and the
  reviewed release used here. If it is pending, I listed the gap and limited this change to
  preparation. No local widget, variant or override bypasses Flieder UI.
- [ ] A UI change follows the design system in `docs/design/` and passes the accessibility-tree
  tests.
- [ ] Code from another project comes from a source in the register of cleared sources
  (`docs/plan/06-licence-analysis.md` §7), keeps its copyright notices and names its origin in
  the commit message.
- [ ] A changed format or interface changes its specification, schema version, migration and tests
  in `docs/spec/` together.
- [ ] A new network destination or data category is approved and listed in the data-flow
  inventory (`docs/plan/04-architecture.md` §9.3).
- [ ] A change to the emergency-stop path passes the fault-injection suite, and the maintainer
  reviews it.
- [ ] New tests run against the virtual layout; a hardware test is opt-in and skipped visibly
  without `SPWK_HARDWARE_TEST`.
- [ ] Commits written with an AI agent end with a `Co-Authored-By:` line naming the model.
