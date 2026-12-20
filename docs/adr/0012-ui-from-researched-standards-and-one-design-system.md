# ADR-0012 — UI built on researched standards and one design system

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-20.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-UI-3 to R-UI-5, R-UI-10, R-UI-14, R-UI-17, R-UI-21 to R-UI-28 · R-DOC-9 · O-34 ·
  O-36 · O-37 · O-66 · O-73 · O-74 · O-77 · ADR-0001 · ADR-0006 · ADR-0010 ·
  [04](../plan/04-architecture.md) §7.8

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

## Decision

We will build the UI on researched standards and on one design system, in this order:

1. **Order.** Research, then the conformance target, then the design system, then the UI. No UI
   code beyond the M0 spike is written before the research and version 1 of the design system are
   in `docs/design/` and @greluc has reviewed them.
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
   - ISO 9241-110, -112 and -171 serve as orientation, without a conformance claim.
4. **Design system** (R-UI-23): one living spec in `docs/design/` for the whole app, with
   principles, the design-token set (ADR-0010), typography, layout, palettes, iconography,
   components with their states and keyboard and screen-reader behaviour, interaction patterns,
   Control-panel and throttle patterns, the reserved safety controls, the writing style of UI texts
   (with ADR-0006), motion, and the brand: the logo and the app icon with their colours and
   wordmark (O-77, decided by @greluc on 2026-12-08). A UI change that needs something the
   design system lacks changes the design system first. `ui-kit` implements its components, and
   the gallery (R-UI-17) shows them.
5. **Accessibility in the architecture.** AccessKit is the accessibility layer (R-UI-4). Every
   `ui-kit` component exposes name, role, state and value; the plan canvas and the control panel
   expose their objects as accessibility nodes and offer the accessible alternative of R-UI-25;
   state changes that matter in operation are announced (R-UI-24); the app follows the operating
   system's accessibility settings (R-UI-26).
6. **Verification.** Automated checks of the accessibility tree in the UI tests, screen-reader
   tests of the critical workflows before every release once testers with screen readers are
   available (O-74), an accessibility conformance statement per release that names what was not
   tested (R-UI-27), and usability tests with users after 1.0 (R-UI-28). Amended 2026-12-10 with
   @greluc's approval: the usability tests were planned before 1.0; @greluc is the only tester, so
   they move after it, and nothing replaces them before it (O-66).
7. **Stack.** If O-37 shows that egui with AccessKit cannot meet the conformance target, ADR-0001
   is reconsidered before it is accepted. Checked on 2026-12-20 (O-7): the Windows and Linux
   results of O-37 leave the target within reach, and @greluc accepted ADR-0001; a later finding
   is handled by ADR-0001's condition for reconsidering it.

## Consequences

- The UI is consistent across workspaces and usable with a keyboard, a screen reader, high
  contrast and large text, and the reasons for its choices are written down.
- UI work starts later in M0: the research and the design system come first, and the spike has
  to answer accessibility questions too.
- Every new UI element costs design-system work, accessibility nodes and tests; the canvases need
  an accessible alternative, which is a feature of its own.
- The design system becomes a second source of truth next to the code, kept in step by the gallery
  and by the rule that it changes first.

## Alternatives considered

- **Build the UI first, add accessibility and polish later** — faster at first, but accessibility
  added late means rework of every view, and some canvas decisions cannot be undone cheaply.
- **Adopt an existing design system wholesale** — saves design work, but none fits a drawing and
  control application on three desktop platforms in egui, and their licences and assets would need
  checking; the research may still borrow patterns from them.
- **No design system, only coding conventions** — little overhead, but every view would solve the
  same problem differently.
