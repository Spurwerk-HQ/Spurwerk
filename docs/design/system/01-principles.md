# Principles

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-29.

Every rule of the design system serves one of these principles; where two rules conflict, the
principle earlier in this list wins, so safety always comes first (ADR-0011). The sources are the
[synthesis](../research/05-synthesis.md) §2.1 and the sections named below.

## 1. Safety never waits

The emergency stop is in the same place in every workspace and window, is never covered, needs no
confirmation and fires on press (R-SAFE-8, R-SAFE-10, O-80). Every operating view shows by symbol
and label whether it drives real hardware or the virtual layout. A view never shows a state of the
layout before feedback confirms it (synthesis §2.10).

## 2. Every meaning twice

No state, status or finding is shown by colour alone: a line pattern, a symbol, a label or a
position carries it as well, in every theme, the high-contrast themes included (R-UI-5;
synthesis §2.1).

## 3. Keyboard and screen reader are first-class

Every function is reachable by keyboard, and every object on a canvas through the accessible
alternative. Every element exposes name, role, state and value (R-UI-3, R-UI-24, R-UI-25).

## 4. Quiet and technical

The UI looks like an instrument, not like a poster.

- Neutral surfaces separated by small lightness steps and hairlines; colour goes only to what
  carries meaning or needs attention (synthesis §2.1).
- Flat: no shadows, gradients, glow, blur or translucency, no decorative illustration, no emoji.
- Straight edges: radii of 2 dip on controls and none on panels, tables and canvases
  ([05](05-layout-and-density.md) §3).
- Numbers in a monospaced face, so that columns and changing values stand still
  ([04](04-typography.md) §4).

## 5. The accent marks interaction only

The accent distinguishes the primary action, selection, focus, active tool and links.
Keep it separate from status, findings, large surfaces and decoration
([03](03-colour-and-themes.md) §5; synthesis §2.4).

## 6. One primary action per context

A context (a dialog, a panel, a toolbar group, an empty state) has at most one control in the
primary style. Selection is not an action: a selected object uses the selection tokens, never the
primary style. The safety controls have a style of their own and do not count (synthesis §2.8).

## 7. Undo over confirmation

Edits are commands that can be undone. Only a consequential action that cannot be undone asks for
confirmation, and the dialog names the consequence in its button (synthesis §2.1; part 01 §2.3 of
the research, SC 3.3.4).

## 8. Size for the input device

Use 36 dip targets for precise input and 48 dip for touch, mixed or unknown devices.
Offer Compact only on request with precise input. Use 32 dip for standard actions,
toggles and searches, 28 dip for other targets
([05](05-layout-and-density.md) §2).

## 9. One app with platform-shaped edges

One design on every platform. Keys, labels, the menu bar and the order of dialog buttons come from
a platform profile that `ui-kit` reads, so view code never branches on the operating system
(synthesis §2.1).
