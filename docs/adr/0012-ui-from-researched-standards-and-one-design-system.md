# ADR-0012 — UI built on researched standards and one design system

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc, with its rules aligned on acceptance with O-34,
  O-37, O-83, ADR-0001 and the design system, and the review of rule 1, newer editions of the
  standards, text scaling below 1.0, the screen-reader check before 1.0 and the form of the
  conformance statement decided
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-UI-3 to R-UI-5, R-UI-10, R-UI-14, R-UI-16, R-UI-17, R-UI-21 to R-UI-28 ·
  R-DOC-9 · O-34 · O-36 · O-37 · O-66 · O-73 · O-74 · O-77 · O-78 · O-83 · ADR-0001 ·
  ADR-0006 · ADR-0010 · ADR-0013 · ADR-0019 · ADR-0022 · [04](../plan/04-architecture.md) §7.8 ·
  [design system 04](../design/system/04-typography.md) §5, §6 ·
  [design system 08](../design/system/08-component-format.md) §2

## Context

@greluc asked on 2026-12-07 that the UI follow UI and UX best practices and the common standards
for UI and UX design, that it be prepared for people with disabilities, for example for use with a
screen reader, that these practices and standards be researched before the UI is implemented, and
that a design system for the whole app be developed before the UI is built and decisions about it
are made.

The plan already asks for keyboard operation (R-UI-3), screen-reader support through AccessKit
and scaling (R-UI-4), states that never rely on colour alone (R-UI-5) and themes with contrast
checks (ADR-0010). It has no research behind these choices and no design system. egui is an
immediate-mode toolkit: consistency between views does not come from the toolkit and must come
from shared components and rules. The plan canvas and the control panel are drawn by the app
itself, so assistive technology sees nothing of them unless the app exposes it.

Sources checked on 2026-12-07: WCAG 2.2 sets the success criteria and levels (w3.org); the W3C's
WCAG2ICT, an informative Group Note, explains how WCAG 2 applies to non-web software; EN 301 549 is
the European standard of accessibility requirements for ICT and has a clause 11 on software.
Whether egui with AccessKit reaches the screen readers of all three platforms is to be verified
(O-37).

Checked again on 2026-12-08 (O-36): WCAG 2.2 is the Recommendation of 2024-12-12 and WCAG2ICT the
Group Note of 2025-12-11. EN 301 549 is current in V4.1.1 (2026-09), aligned with WCAG 2.2, and
its clause 11 is "Non-web software". In the reading of the research, no accessibility law binds
the app while it is free and has no shop, paid service or e-book function. Corrected 2026-12-08:
this context named clause 11 "Software"; in V4.1.1 it is "Non-web software".

Decided by @greluc on 2026-12-08 (O-36): the conformance target of rule 3, and no legal counsel;
the reading above is checked again if a private maintainer no longer publishes the app free of
charge, or if it gets a shop, a paid service or an e-book function.

Found from 2026-12-09 to 2026-12-20 in the M0a spikes and while reading for acceptance: eframe
0.38.0 passes on only the light or dark preference, and only on Windows, so the app reads the
other accessibility settings itself (O-34, O-83). NVDA and Narrator on Windows and Orca on Linux
read every canvas node and both announcements; egui's own widgets leave gaps in roles, names,
values and ids that `ui-kit` fills, a canvas object's selected state goes into its description,
and on Linux a drop-down list's choice and value texts wait for AccessKit (O-37). GNOME's
text-scaling factor goes down to 0.5, which R-UI-26 did not cover (O-83). The plan named no form
for the conformance statement of R-UI-27, no screen-reader check before 1.0 while no testers are
available (O-73), and no rule for a newer edition of a standard of the target.

## Decision

We will build the UI on researched standards and on one design system, in this order:

1. **Order.** Research, then the conformance target, then the design system, then the UI. No UI
   code beyond the M0a spikes is written before the research and version 1 of the design system
   are in `docs/design/` and @greluc has reviewed them. Met on 2026-12-09: the research was written
   on 2026-12-08 and checked by a second reader on 2026-12-09, version 1 of the design system (1a
   to 1c) was written on 2026-12-09, and @greluc reviewed both in deciding their open questions and
   merging them, which he confirmed on 2026-12-20. Later changes to the design system are reviewed
   in their pull requests.
2. **Research** (R-UI-22) in `docs/design/`, with sources in their latest version and the date
   checked (`AGENTS.md`, "Current data only"). It examines at least: WCAG 2.2 and WCAG2ICT,
   EN 301 549, the ISO 9241 parts on interaction principles and software accessibility, the
   European Accessibility Act and the German law implementing it (whether they apply to this app),
   Section 508, the human-interface and accessibility guidelines of Windows, macOS, GNOME and KDE,
   usability heuristics and research, and how comparable tools solve the same tasks.
3. **Conformance target** (O-36, decided by @greluc on 2026-12-08; R-UI-21, R-UI-24):
   - the app conforms to WCAG 2.2 level AA as WCAG2ICT interprets it, and to EN 301 549 V4.1.1
     in clauses 5, 10, 11 and 12 as far as their preconditions apply; web pages of Spurwerk
     conform to WCAG 2.2 level AA as web content and to clause 9; no AAA success criterion is
     part of the target;
   - the UI follows the published design guidelines of each platform: "Design Windows apps",
     Apple's Human Interface Guidelines and, on Linux, the GNOME Human Interface Guidelines;
     the design system fills what they leave open for a workbench application and states why;
   - ISO 9241-110, -112 and -171 serve as orientation, without a conformance claim;
   - **newer editions** (decided by @greluc on 2026-12-20): before each minor release
     (`X.Y.0`), the release checklist checks the standards and guidelines of this rule at their
     sources for a newer edition. A newer edition becomes an open point, and @greluc decides
     whether the target moves to it; the target never moves without that decision.
4. **Design system** (R-UI-23): one living spec in `docs/design/` for the whole app, with
   principles, the design-token set (ADR-0010), typography, layout, palettes, iconography,
   components with their states and keyboard and screen-reader behaviour, interaction patterns,
   Control-panel and throttle patterns, the reserved safety controls, the writing style of UI texts
   (with ADR-0006), motion, the print style, and the brand: the logo and the app icon with their
   colours and wordmark (O-77, decided by @greluc on 2026-12-08). A UI change that needs something
   the design system lacks changes the design system first. A rule that egui cannot meet is
   recorded in the design system's register of deviations (design system 08 §2), never left
   silent. `ui-kit` implements its components, and the gallery (R-UI-17) shows them.
5. **Accessibility in the architecture.** AccessKit is the accessibility layer (R-UI-4). Every
   `ui-kit` component exposes name, role, state and value; where egui's own widgets leave a gap,
   `ui-kit` fills it on their nodes and the register of rule 4 records it (O-37). The plan canvas
   and the control panel expose their objects as accessibility nodes and offer the accessible
   alternative of R-UI-25; state changes that matter in operation are announced (R-UI-24). The app
   follows the operating system's accessibility settings (R-UI-26); as eframe passes on only the
   light or dark preference (O-34), `platform-native` reads the others from the platform and
   reports their changes (O-83). Text follows the platform's text scaling between the text floor
   of the design system (design system 04 §5) and the platform's maximum: a factor below 1.0, as
   GNOME offers, makes text smaller, but never smaller than the floor (decided by @greluc on
   2026-12-20).
6. **Verification.**
   - **Automated:** the accessibility-tree tests in the UI tests (R-UI-27), the contrast check of
     every theme (R-UI-16) and the colour-vision simulation of the design system.
   - **Screen readers:** the critical workflows (plan, wire, drive, emergency stop) are tested
     with the screen readers of each platform before every release once testers with screen
     readers are available (O-74). Until then, @greluc checks them once before 1.0, on the release
     candidate that becomes 1.0, by a checklist in the runbook: with NVDA and Narrator on Windows
     and with Orca in the Linux virtual machine under GNOME on Wayland. A finding does not hold
     1.0 up; it becomes an issue and appears in the conformance statement (O-73, decided by
     @greluc on 2026-12-20).
   - **Conformance statement** (R-UI-27, decided by @greluc on 2026-12-20), published with every
     release from 1.0: a report per criterion, in a structure of our own, for the app, the
     documents it writes and the pages of the user guide. It lists every WCAG 2.2 success
     criterion of levels A and AA, as WCAG2ICT interprets it for the app and its documents, and
     every clause of EN 301 549 V4.1.1 that the target names and whose preconditions apply. Each
     row states whether the criterion is met, partly met, not met, not applicable or not checked,
     how it was checked, a remark where needed, and the version in which it was last checked; a
     summary comes first, with the platforms, screen readers, workflows and document kinds that
     were not checked (O-74, ADR-0013 rule 7). It claims conformance, in the wording of O-36, only
     when every applicable criterion is met; otherwise it states that the target is not met yet
     and names the gaps. It is a page of the user guide of its version and is linked from the
     release notes.
   - **Usability tests** with users after 1.0 (R-UI-28). Amended 2026-12-10 with @greluc's
     approval: the usability tests were planned before 1.0; @greluc is the only tester, so they
     move after it, and nothing replaces them before it (O-66).
7. **Stack.** A finding that egui with AccessKit cannot meet the conformance target is handled by
   ADR-0001's condition for reconsidering it. Until ADR-0001 was accepted, this rule held it up;
   checked on 2026-12-20 (O-7), the Windows and Linux results of O-37 leave the target within
   reach.

## Consequences

- The UI is consistent across workspaces and usable with a keyboard, a screen reader, high
  contrast and large text, and the reasons for its choices are written down.
- UI work starts later in M0: the research and the design system come first, and the spikes had
  to answer accessibility questions too.
- Every new UI element costs design-system work, accessibility nodes and tests; the canvases need
  an accessible alternative, which is a feature of its own.
- The design system becomes a second source of truth next to the code, kept in step by the gallery
  and by the rule that it changes first.
- Until testers join, a release after 1.0 rests on the automated checks and on the one check
  before 1.0; its conformance statement says so. The statement can say that the target is not met,
  and a known gap stays visible instead of being argued away.
- Each minor release costs a look at the standards' editions, and a newer edition costs a decision
  by @greluc; the target never drifts by itself.

## Alternatives considered

- **Build the UI first, add accessibility and polish later** — faster at first, but accessibility
  added late means rework of every view, and some canvas decisions cannot be undone cheaply.
- **Adopt an existing design system wholesale** — saves design work, but none fits a drawing and
  control application on three desktop platforms in egui, and their licences and assets would need
  checking; the research may still borrow patterns from them.
- **No design system, only coding conventions** — little overhead, but every view would solve the
  same problem differently.
- **A short accessibility statement without criteria** — less work per release, but it hides which
  criteria were never checked.
- **ITI's VPAT template for the statement** — familiar to buyers, but its licence and trademark
  terms would have to be checked first; a structure of our own needs neither.
- **A claim of partial conformance** — reads better, but WCAG 2.2 grants a level only when it is
  met in full (§5.2.1) and allows a statement of partial conformance only for third-party content
  and for languages without accessibility support (§5.4, §5.5; checked 2026-12-20).
- **A screen-reader check by @greluc before every minor release, or one that blocks 1.0** — more
  certainty, but more work for the only maintainer; chosen: one check before 1.0 that records its
  findings.
- **Treating a text factor below 1.0 as 1.0** — simpler, but it ignores a user's own setting;
  the text floor already keeps text legible.
- **Following a newer edition automatically** — no decision needed, but a new edition can add
  criteria that change the work of a release.
