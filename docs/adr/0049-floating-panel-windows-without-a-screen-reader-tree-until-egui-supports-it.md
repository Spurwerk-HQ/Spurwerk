# ADR-0049 — Floating panel windows without a screen-reader tree until egui supports it

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-23 by @greluc, decided on 2026-12-21; on acceptance the reasoning
  on conformance was corrected and rule 5 says what the conformance statement claims
- **Date:** 2026-12-21
- **Deciders:** @greluc
- **Related:** R-UI-2, R-UI-24, R-UI-27, R-UI-30 · O-36, O-37, O-73, O-92 · ADR-0001 · ADR-0012 ·
  ADR-0033 · ADR-0040 · design system [08](../design/system/08-component-format.md) §2,
  [12](../design/system/12-components-containers.md) §1,
  [15](../design/system/15-control-panel-and-throttle.md) · [05](../plan/05-roadmap.md) M9

## Context

Floating panel windows are native eframe viewports of the app's own (ADR-0033 rule 2); throttle
windows and a camera panel's "Own window" are floating panel windows too. Every window can go full
screen on a monitor the user chooses (R-UI-30, ADR-0040 rule 4). The UI conforms to WCAG 2.2 level
AA as WCAG2ICT interprets it (R-UI-24, O-36), and accessibility is verified by tree tests and
screen-reader checks (R-UI-27).

The [camera-panel prototype](https://github.com/Spurwerk-HQ/Spurwerk/issues/189) found that a
floating window exposes only its title bar to a screen reader. Read at the source on 2026-12-21:

- eframe 0.38.1, the newest release (2026-12-15), calls `init_accesskit` in
  `WgpuWinitApp::init_run_state` for the root window only; `Viewport::initialize_window` never
  calls it, in the wgpu and the glow integration alike, and egui's main branch is unchanged.
  Reported upstream as [emilk/egui#9342](https://github.com/emilk/egui/issues/9342), open,
  without a reply.
- egui itself builds an AccessKit tree per viewport in each viewport's pass, and `egui-winit`'s
  `State` holds one adapter per viewport; without an adapter its updates are dropped. AccessKit's
  winit adapter 0.34.3 takes one window per adapter and must be created before the window is first
  shown.
- [emilk/egui#8810](https://github.com/emilk/egui/pull/8810), "Give child viewports an AccessKit
  adapter in eframe", fixes this in two files: a child window is created hidden, gets its adapter
  and is shown after its first painted frame. It is open since 2026-11-01 without a review; its
  author tested Windows with Narrator only. Two earlier pull requests for the same fix were closed
  by their authors without a review.
- Tested on 2026-12-22 in the spike of rule 1, with the pull request's commit on egui 0.38.1: every
  floating window has a complete tree, read by NVDA, Narrator and Orca (Wayland, XWayland, Xorg),
  and the main window's tree is unchanged; details in O-92.
- The supply-chain rules allow neither git dependencies nor vendoring (O-12), so Spurwerk cannot
  ship a patched eframe; an integration of its own on `egui-winit` and `egui-wgpu` could, at the
  cost of replacing eframe's native runner.

Every panel can also be docked in the main window, whose tree is complete. Corrected 2026-12-23:
this record rested on WCAG's conformance requirement 1, which accepts a conforming alternate
version. That requirement does not carry a desktop app: WCAG 2.2 §5.3 defines conformance only for
web pages, and WCAG2ICT (Group Note of 2025-12-11) does not use the term and takes the whole
program as the unit of evaluation. R-UI-27 claims conformance only when every applicable criterion
is met.

## Decision

We will:

1. **Help the upstream fix land and take it with the egui release that carries it:** a spike
   ([Screen-reader test of emilk/egui#8810 on floating panel windows](https://github.com/Spurwerk-HQ/Spurwerk/issues/204))
   tests emilk/egui#8810 with NVDA, Narrator and Orca, also under XWayland, and posts its results
   upstream, each post with @greluc's yes. We write no integration of our own instead of eframe's.
2. **Offer floating panel windows meanwhile,** with docking as the accessible way: every panel,
   throttle and camera panel works docked in the main window, and "Move to…" and closing the
   window dock it back. A row of the register of egui deviations (design system 08 §2) records the
   gap, and the user guide and the accessibility conformance statement name it.
3. **Tell screen-reader users until they dismiss it:** while the main window's AccessKit adapter
   is active, each "Float", "Own window" or release of a header outside its window shows a notice in the
   notice band, announced politely, that the new window cannot be read by a screen reader yet and
   that docking brings the panel back, until the user dismisses it with "Don't show again", which
   is kept with the settings.
4. **Test every window's tree:** the accessibility-tree tests (R-UI-27) check the tree of each
   viewport from egui's output, independent of eframe; once the fix is taken, a test asserts that
   every open window has an adapter, the screen-reader checks of O-37 and O-73 include a floating
   window, and the AccessKit and docking spikes run again on one.
5. **Not hold release 1.0 for it:** what egui supports is checked at every egui update and before
   1.0 (05 M9); if no release carries the fix by then, 1.0 ships with the deviation of rule 2. Its
   conformance statement then claims no conformance: it reports the criteria and clauses that need
   the tree, among them WCAG 1.3.1, 4.1.2 and 4.1.3 and EN 301 549 11.5.2.5 to 11.5.2.17, as partly
   met and names docking as the accessible way.

## Consequences

- A screen-reader user works with docked panels until the fix arrives; a panel floated by mistake
  is docked again by keyboard from its window ("Move to…") or by closing the window. Shift+Escape
  works in every window regardless of its tree (design system 16 §2).
- The project spends a spike and upstream reports on someone else's pull request, and depends on
  egui's maintainers to merge it; nothing in Spurwerk's code depends on the fix's shape.
- The settings gain one flag for the dismissed notice, under their schema version and migration
  (R-NF-16).
- Until the fix is taken, no release can claim WCAG 2.2 level AA, even if every other criterion is
  met; the conformance statement names floating windows as the gap.
- When the fix is taken, the deviation row, the notice and its setting go, with a migration that
  drops the flag.

## Alternatives considered

- **Only waiting for upstream** — the fix has had no review in seven weeks, and its author did not
  test Linux; without our results it may not land before 1.0.
- **An integration of our own if upstream has not shipped by a date, or now** — `ui` would replace
  eframe's native runner with its own event loop on `egui-winit` and `egui-wgpu`, creating each
  window hidden with its adapter; it removes the dependency on upstream but adds a runner that
  follows every egui release; rejected by @greluc on 2026-12-21.
- **A conformance claim resting on the docked panel** — EN 301 549 §14.3 counts a requirement as met
  in one mode that offers the same information and functions, but WCAG2ICT's comments accept a gap
  where another part of the program offers the same information in conforming form, which a floated
  panel lacks until it is docked; the claim would rest on a reading of our own; rejected by
  @greluc on 2026-12-23.
- **Release 1.0 waits for the fix** — 1.0 would depend on when egui's maintainers merge a pull
  request that has had no review; rejected by @greluc on 2026-12-21 and again on 2026-12-23.
- **Hiding "Float" while a screen reader is active** — it would take a function away from those
  users; and an active adapter shows only that some assistive client asked for the tree, not
  which, so it could hide the function from users without a screen reader.
- **Offering floating windows without a notice** — a screen-reader user would land in a silent
  window without knowing why.
- **A notice once per start, or on every float without a way to dismiss it** — @greluc chose a
  notice until dismissed.
