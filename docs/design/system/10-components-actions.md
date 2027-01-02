# Components: actions

> **Doc type:** Living spec — version 1b. Last reviewed: 2027-01-02.

Buttons, toggle buttons, toolbars, menus and context menus, each in the table of
[08](08-component-format.md) §1. **Standard tests** for every component here: an
accessibility-tree test of role, name, states and actions; a gallery entry for every variant and
state in every bundled theme; the smallest-window test ([05](05-layout-and-density.md) §7).
Roles are those of AccessKit 0.25.2; what each adapter passes on is checked in the M0 spike
(O-37). Sources: the [synthesis](../research/05-synthesis.md) §2.8 and parts 02 §7 and §8 and 03
§3.3 and §3.4 of the research.

The **egui** rows specify the [Flieder target](../shared-components.md).
The **M0 implementation** rows describe the controls in the application
at `6ddc060a` where the adapter differs.

## 1. Button

| Field | Content |
|---|---|
| Purpose | Starts a command where it sits. Not for going somewhere (a link), nor for a state (toggle button, check box) |
| Anatomy | Container, optional leading icon, label |
| Variants | Standard; primary, at most one per context ([01](01-principles.md) §6); destructive ([13](13-patterns.md) §7); icon-only, in toolbars, with its name in the tooltip |
| Sizes | Height `size.control`; padding `space.3` at each side; icon `size.icon`; icon-only `size.control` square |
| States | Rest, hover, pressed, focused, disabled; busy shows the busy mark in place of the icon and keeps the label |
| Component tokens | `component.button.fill-rest` → `surface.raised`; `component.button.fill-hover` → `surface.hover`; `component.button.fill-pressed` → `surface.pressed`; `component.button.border-rest` → `border.control`; `component.button.label-rest` → `text.primary`; `component.button.label-disabled` → `text.disabled`; `component.button.border-disabled` → `border.hairline`; `component.button.primary-fill-rest` → `accent.fill`; `component.button.primary-label-rest` → `accent.on-fill`; `component.button.primary-border-rest` → `accent.edge`; `component.button.primary-border-hover` → `accent.on-fill`; `component.button.destructive-label-rest` → `status.error-text`; `component.button.destructive-border-rest` → `status.error`. System contrast: Button face and Button text ([03](03-colour-and-themes.md) §3) |
| Keyboard | Space or Enter activates; in a dialog the default button answers Enter ([13](13-patterns.md) §3) |
| Pointer and touch | Acts on release inside the button; leaving it before release cancels (WCAG 2.2 SC 2.5.2). The emergency stop is the one exception ([16](16-safety-controls.md) §3) |
| Accessibility | Role `Button`, or `DefaultButton` for a dialog's default; name from the label, or from the tooltip text for icon-only; its shortcut as the keyboard-shortcut property; action `Click` |
| Announcements | None of its own; the command's result is announced where [13](13-patterns.md) §10 puts it |
| Platform profile | Place in a dialog's button row |
| Text | A verb or verb phrase ([07](07-writing-style.md)); never wraps or truncates, the button grows, and a row of buttons wraps at the smallest width |
| Motion | None |
| egui | Flieder UI button variants for standard, icon-only, primary and destructive actions, with per-button borders where required (M0, O-34) |
| M0 implementation | A widget of our own in `ui-kit` with standard, primary and destructive as variants, because egui's style sets neither a border per button nor the two-colour focus ring (O-34) |
| Tests | Standard |
| Sources | Part 02 §7 (default button, dialog order); part 03 §3.4; [01](01-principles.md) §6 |

## 2. Toggle button

| Field | Content |
|---|---|
| Purpose | Switches one thing on or off where its effect is immediate: a canvas tool, a view option, a locomotive function. Not for settings that need saving (check box) |
| Anatomy | Container, icon or label, or both |
| Variants | Standard; icon-only in toolbars; function button in a throttle ([15](15-control-panel-and-throttle.md) §6) |
| Sizes | As the button; `size.touch-target` in throttles with touch |
| States | Off as a standard button; on: fill `accent.fill`, content `accent.on-fill`, border `accent.edge`; hover, pressed, focused and disabled on top of either |
| Component tokens | `component.toggle.fill-on` → `accent.fill`; `component.toggle.label-on` → `accent.on-fill`; `component.toggle.border-on` → `accent.edge`; off states as `component.button.*` |
| Keyboard | Space toggles; Enter toggles; a momentary function acts while the key is held |
| Pointer and touch | Toggles on release; a momentary function acts while pressed |
| Accessibility | Role `Button` with the toggled state; name constant, the state in the toggled property |
| Announcements | Polite when toggled by a shortcut while focus is elsewhere |
| Platform profile | None |
| Text | As the button; the name does not change with the state |
| Motion | None |
| egui | A Flieder UI toggle button |
| Tests | Standard |
| Sources | [03](03-colour-and-themes.md) §5 (the accent marks the active tool); part 03 §3.2 |

## 3. Toolbar

| Field | Content |
|---|---|
| Purpose | Holds the frequent commands and tools of a window or panel. Every one of them is also in the menu bar |
| Anatomy | Row, groups of icon-only buttons and toggle buttons separated by hairlines, overflow button, and in operational windows the safety controls at the trailing end ([16](16-safety-controls.md) §2) |
| Variants | Window toolbar; panel toolbar in a panel's header |
| Sizes | Height `size.control` plus `space.1` above and below; in a window with the safety controls `size.safety-min` plus `space.1` |
| States | Its buttons' states; an overflowing group moves into the overflow menu, never the safety controls |
| Component tokens | `component.toolbar.fill` → `surface.panel`; `component.toolbar.separator` → `border.hairline` |
| Keyboard | One Tab stop; arrow keys move between its buttons; F6 reaches it as a region |
| Pointer and touch | As its buttons; the tooltip shows after `delay.tooltip` |
| Accessibility | Role `Toolbar` named after its window or panel |
| Announcements | None |
| Platform profile | None |
| Text | Icon-only buttons with name and shortcut in the tooltip (decided by @greluc on 2026-12-09) |
| Motion | None |
| egui | A Flieder UI toolbar composed in `ui-kit` |
| Tests | Standard, plus overflow at the smallest width |
| Sources | Part 02 §7; [05](05-layout-and-density.md) §5 |

## 4. Menu bar and menus

| Field | Content |
|---|---|
| Purpose | Every command of the app, findable in one place (part 02 §8 item 2) |
| Anatomy | Menu bar with menu titles; menus with items, separators, check and radio items, submenu items; each item has a label, an optional shortcut and an optional access key |
| Variants | In-window menu bar on Windows and Linux; the global menu bar on macOS |
| Layout | Wrap in-window menu titles. When wrapping leaves too little room to expose one complete control in the workspace, use a single horizontally scrolling row that follows keyboard focus. Keep target sizes, spacing and the independent safety strip. Use Flieder UI `Bar::responsive_menu_bar` ([O-107](../../open-points.md)). |
| Sizes | Items `size.control` high; icons `size.icon-small`, only where the register gives one |
| States | Item rest, hover, focused, disabled (kept visible), checked |
| Component tokens | `component.menu.fill` → `surface.raised`; `component.menu.border` → `border.control`; `component.menu.item-fill-hover` → `surface.hover`; `component.menu.shortcut` → `text.secondary`; with `stroke.contrast-border` in the high-contrast and System contrast themes |
| Keyboard | On Windows and Linux, F10 or left Alt alone focuses the bar. Arrows move between titles and through items, including unavailable commands. Enter on an unavailable command keeps the menu open and runs nothing. When a reason is available, show it in a tooltip on hover or keyboard focus and keep it as the accessible description. If the tooltip does not fit, F1 or the help button opens an independently scrollable explanation. Escape or Close returns to the same entry. Keep the menu open. An access key jumps to its item. Escape closes one level and restores the previous focus on leaving the menu. |
| Tab order | The in-window bar has one Tab stop in both directions. Keep the focus return point for keyboard, access-key and pointer entry. The native macOS menu follows ADR-0056. |
| Alt handling | Ignore right Alt, AltGr, repeats and modified Alt. Cancel a pending left Alt on any other key, pointer button, text input, wheel input or loss of focus. Releasing Alt afterwards must leave the bar alone. |
| Pointer and touch | Opening the menu bar or a context menu by mouse or touch selects no command. Enter cannot activate a command until the user selects an item. Clicking or tapping an available item activates it on release. |
| Accessibility | Roles `MenuBar`, `Menu`, `MenuItem`, `MenuItemCheckBox`, `MenuItemRadio`; the shortcut as keyboard-shortcut property. Standard AccessKit activation toggles the title and updates its expanded state. On macOS AppKit exposes the native menu bar itself |
| Announcements | None |
| Platform profile | Place of the menu bar, access keys, the label and shortcut of Settings and Quit ([13](13-patterns.md) §2). On macOS sizes, tokens and motion are AppKit's, a radio item shows a check mark, a shortcut shown in the menu acts through the menu alone, no item carries a key of the emergency stop, and the App menu has no Services for now (ADR-0056). The App menu holds Settings, Hide, Hide Others, Show All and Quit. While a dialog is open, only Quit and the user guide can be chosen, and no item has a shortcut, so the dialog gets every key |
| Text | Labels with the ellipsis rule of [07](07-writing-style.md); shortcuts right-aligned in the platform's notation |
| Motion | `motion.fast` to open; none under reduced motion |
| egui | A Flieder UI menu composed in `ui-kit` on Windows and Linux; on macOS the native menu bar through `muda` in `platform-native`, from the same description (ADR-0056, chosen by @greluc on 2026-12-23); egui 0.38.0 exposes its menu bar as a `Menu` and each entry as a `Button` ([emilk/egui#9084](https://github.com/emilk/egui/issues/9084)), so the Flieder UI menu must set the roles above on those nodes (O-37) |
| Tests | Standard, every command of the key map in a menu, focus tracking in both directions at 400 × 300 dip and return to wrapping after resize |
| M0 implementation | On Windows and Linux `ui-kit` uses the egui popup layer for arrow keys, F10, Alt and menu roles. Submenus and access keys follow with the first menu that needs them. On macOS the same commands feed the native menu bar. Tests check every key map command. |
| Sources | Part 02 §7 and §8 items 1 and 2 |

## 5. Context menu

| Field | Content |
|---|---|
| Purpose | The actions for the object under the pointer or in focus. Never the only way to an action |
| Anatomy | As a menu, without a menu bar |
| Variants | One; its items depend on the object and the active tool |
| Sizes | Keep the menu target height and use a 4 dip gap between entries only ([ADR-0079](../../adr/0079-flieder-context-menu.md)). |
| States | As a menu |
| Component tokens | The `component.menu.*` tokens |
| Keyboard | Shift+F10 or the Menu key opens it at the focused element; otherwise as a menu |
| Pointer and touch | Secondary click or long press opens it at the pointer |
| Accessibility | Role `Menu`; opened by the action `ShowContextMenu` |
| Announcements | None |
| Platform profile | None |
| Text | No shortcuts are shown in it, as the platforms advise (part 02 §7) |
| Motion | As a menu |
| egui | Use Flieder UI `Bar::context_menu_for` with the original owner, input source and stable command keys. Expose the entire visible menu rectangle and keep the target when reading an explanation. |
| Tests | Standard, plus a test that every item exists in the menu bar or the inspector |
| Sources | Part 02 §7 and §8 item 14 |
