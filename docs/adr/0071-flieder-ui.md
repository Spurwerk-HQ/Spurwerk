# ADR-0071 — Use Flieder UI with the Spurwerk design system

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-28.

- **Status:** Accepted on 2026-12-28 by @greluc for implementation in Flieder UI and the existing profiles. Superseded for rule 1 on the default accent by ADR-0072.
- **Date:** 2026-12-28
- **Deciders:** @greluc
- **Related:** R-UI-4, R-UI-5, R-UI-10, R-UI-14 to R-UI-19, R-UI-23 to R-UI-27 · R-L10N-1,
  R-L10N-5, R-L10N-6 · O-35 · O-78 · O-102 · ADR-0001 · ADR-0006 · ADR-0010 · ADR-0011 ·
  ADR-0012 · ADR-0016 · [04 §7.8](../plan/04-architecture.md)

## Context

Several desktop applications need the same keyboard handling, accessible feedback and
colour roles. A fix to one application's copy leaves the others behind. The Flieder UI
[widget decision](https://github.com/greluc/flieder/blob/main/docs/adr/0001-library.md)
(checked 2026-12-28) puts the window, renderer, commands, fonts and localised content in the
host. Spurwerk also has safety controls, independently themed views and user packs with their
own rules.

## Decision

1. We will use [Flieder UI](https://github.com/greluc/flieder) for
   all UI components and interaction code. The common modes are Dark, Light, High contrast dark
   and High contrast light. Spurwerk keeps its deep violet accent, Dimmed, System contrast
   and user themes. Following the platform is a preference that resolves to a mode or to
   the platform's own colours.
2. We will consume the shared code behind `theme`, `l10n` and `ui-kit` as described in the
   [integration rules](../design/shared-components.md). This repository retains the complete
   Spurwerk design system under ADR-0016 rule 1. Its tokens and interaction rules govern
   every view. Safety decisions, the emergency-stop path and operation stay in Spurwerk.
3. We will check the Flieder UI API first. Implement, test and document new or changed
   widgets, variants, UX patterns, themes, Fluent and accessibility helpers in Flieder UI
   before integration. This includes custom controls with a single consumer. Extend the
   public API there when needed. Spurwerk composes the result with its data, messages
   and system adapters. Never bypass the API with copies or local overrides.
4. We will adopt compatible, reviewed releases through crates.io under the existing
   [supply-chain rules](../../AGENTS.md). This decision approves the target only.
   It selects no package version, authorises no publication and grants no exception to
   dependency, licence, privacy or hardware review.

## Consequences

The application can benefit from a single fix to a common component. Every upgrade still
costs a check of the mapping, the local gallery and each viewport's accessibility tree.
Until a compatible release passes review, existing components stay unchanged. Spurwerk can
prepare its specification, data and acceptance cases while the new behaviour waits.

## Alternatives considered

- **Maintain separate copies of generic controls.** Keyboard and accessibility fixes would
  have to be implemented and verified independently in each application.
- **Move the entire design system into the shared repository.** This conflicts with
  ADR-0016 and would tie unrelated applications to railway symbols and safety requirements.
