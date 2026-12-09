# Research of UI and UX practice

> **Doc type:** Living reference — current. Last reviewed: 2026-12-09.

The research that R-UI-22 asks for before the UI is built (ADR-0012 rules 1 and 2). It was done on
2026-12-08 from the primary sources each part names, and on 2026-12-09 a second reader checked
every part against those sources again; no program was installed or run, and
commercial tools were studied only through their public documentation. A statement marked
**unverified** could not be confirmed from a primary source and must be checked before a decision
rests on it. The synthesis turns the findings into the rules that version 1 of the design system
(R-UI-23) starts from.

| Part | Contents |
|---|---|
| [01 Standards and law](01-standards-and-law.md) | WCAG 2.2 read through WCAG2ICT, EN 301 549, the ISO 9241 parts, the European Accessibility Act and its German implementation, Section 508: what each asks of a desktop workbench application |
| [02 Platform guidelines](02-platform-guidelines.md) | "Design Windows apps", Apple's Human Interface Guidelines, the GNOME and KDE guidelines, the platforms' accessibility interfaces and settings, and where the platforms' conventions differ |
| [03 Heuristics and research](03-heuristics-and-research.md) | Usability heuristics, practice for drawing and CAD applications, operator interfaces of control systems, colour vision, legibility and type, motion |
| [04 Comparable tools and design systems](04-comparable-tools-and-design-systems.md) | How model railway programs, technical open-source applications and interlocking displays solve the same tasks, and how technical design systems are built |
| [05 Synthesis](05-synthesis.md) | The findings of all parts as the rules version 1 of the design system starts from, with the open questions they leave |

## Method

- **Sources.** Each part ends with a table of its sources: a reference (`S1`, `S2`, … within the
  part), the source with its publisher and link, the version or edition, and the date it was
  checked. The text cites them as `(S3)` or `(S3 §2.4.7)`.
- **Current data only.** Every source was read in its latest version on the date given
  (`AGENTS.md`, "Current data only"); a source whose latest version could not be reached is named
  as such.
- **Standards behind a paywall** (ISO, IEC) are cited from their publishers' public pages; what
  they require beyond those pages is marked **unverified**.
- **No copied text.** The sources are paraphrased; their wording, images and assets are not taken
  over. Commercial tools were read only in their public documentation (ADR-0004), and
  Trackplanner.io is not evaluated (O-65).
- **From findings to decisions.** Each part ends with its implications for the design system and
  its open questions. The synthesis collects them; an open owner decision goes into
  [`open-points.md`](../../open-points.md), a new requirement into
  [03](../../plan/03-requirements.md).
