# Component format and egui deviations

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-09.

The table that specifies every component of the design system, and the register of the places
where egui forces the UI to deviate from it. The components of version 1b use this table in
[10](10-components-actions.md) to [12](12-components-containers.md) and
[15](15-control-panel-and-throttle.md) and [16](16-safety-controls.md); the register stays empty
until the M0 spike. Sources: the [synthesis](../research/05-synthesis.md) §2.8 and §2.9.

## 1. The component table

Every component gets one table in the design system before `ui-kit` implements it (ADR-0012
rule 4). Components of one kind share a file, such as `components-input.md`.

| Field | Content |
|---|---|
| Purpose | What the component is for, and what it is not for |
| Anatomy | Its parts, each with a name used by the component tokens |
| Variants | Named variants, such as primary and secondary; at most one primary per context ([01](01-principles.md) §6) |
| Sizes | The size tokens it uses ([05](05-layout-and-density.md) §2) |
| States | Rest, hover, pressed, focused, selected, disabled, read-only, error, busy, as they apply; for each, the token of every part |
| Component tokens | `component.<component>.<part>-<state>` and the role each refers to ([02](02-design-tokens.md) §1) |
| Keyboard | Keys, focus order, what Escape and Enter do |
| Pointer and touch | What acts on press and what on release; drag alternatives |
| Accessibility | AccessKit role, where the name comes from, states, value, actions, relations |
| Announcements | What is announced, polite or assertive |
| Platform profile | What differs per platform, read from the profile, never from the operating system in view code |
| Text | Its Fluent messages, how a long text wraps or is cut |
| Motion | Its motion tokens, and its still form under reduced motion ([06](06-motion.md) §4) |
| egui | A styled egui widget or a widget of our own in `ui-kit`; the deviations of §2 it relies on |
| Tests | Accessibility-tree test, gallery entry, smallest-window test ([05](05-layout-and-density.md) §7) |
| Sources | The sections of the research and of this design system it rests on |

## 2. Register of egui deviations

A rule of the design system that egui cannot meet, and that a widget of our own in `ui-kit`
cannot meet with reasonable effort either, is recorded here before the UI ships with the
deviation. A deviation never touches a safety control, a declared contrast pair or a second cue
of a state.

| Component | Rule of the design system | What egui forces | How the UI handles it | Until | Approved |
|---|---|---|---|---|---|
| – | – | – | – | – | – |

No deviation is recorded yet. The M0 spike fills the first rows from what it finds about egui's
style, AccessKit and the platform settings (O-34, O-37); each row needs @greluc's approval and
names the egui release it was found in, so that it is checked again when egui is updated.
