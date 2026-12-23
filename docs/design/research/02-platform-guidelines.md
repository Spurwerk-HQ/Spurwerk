# Platform guidelines

> **Doc type:** Living reference — current. Last reviewed: 2026-12-23.

Part 02 of the research for R-UI-22 (ADR-0012 rule 2): Microsoft's "Design Windows apps" with
Fluent 2, Apple's Human Interface Guidelines for macOS, the GNOME Human Interface Guidelines and,
where they differ, KDE's; how each platform reports its accessibility settings to an app; and what
AccessKit passes on to the platform accessibility interfaces. The conformance target names the
first three guidelines (O-36). The core is the table in §7: for one egui application on three
platforms, which conventions stay the same everywhere and which adapt per platform.

## 1. Scope and method

- Every source was read at its publisher (§10) on 2026-12-08 and checked again on 2026-12-09, by
  the method of the [research README](README.md). Microsoft's pages show an update date and
  Apple's a change log, whose latest entry is given; GNOME's and KDE's pages show no date.
- Apple's pages are rendered by script and were read from the page data that developer.apple.com
  serves for them. GNOME's settings schemas were read on GNOME's GitHub mirror, because
  gitlab.gnome.org refused the automated request.
- Sections 2 to 5 note what each guideline says beyond the conventions; shortcuts, dialogs,
  capitalisation, menus, tooltips and the other conventions are compared in §7 with their sources.
- What the sources read did not settle is marked **unverified**. WCAG 2.2 and EN 301 549 belong to
  part 01; where a platform rule meets a WCAG criterion, part 01 reads it.

## 2. Microsoft: "Design Windows apps" and Fluent 2

"Design Windows apps" applies the Fluent design language to Windows apps (S1, S2); the Fluent 2
site adds design kits, component documentation for several platforms and accessibility guidance
(S19).

- **Layout.** Sizes are in effective pixels (epx). The menu bar silhouette, meant for editing
  apps, pairs a menu bar with a command bar and 12 epx margins. The title bar is 32 px high (48 with
  a search box); its empty space drags the window, right-click opens the system menu and
  double-click maximises or restores; it follows contrast themes and text scaling, and custom
  caption buttons must match the system's (S1).
- **Typography.** Segoe UI Variable in Regular and Semibold: Semibold instead of bold for emphasis,
  and no italic, which hinders readers with dyslexia. The ramp in epx (size/line height): caption
  12/16, body 14/20, body large 18/24, subtitle 20/28, title 28/36, title large 40/52, display
  68/92. Minimum sizes are 12 px Regular and 14 px Semibold; lines hold 50–60 characters; all UI
  text is in sentence case (S2).
- **Colour.** Light and dark modes, following the user's Windows choice by default; the accent
  colour is the user's; red and green are never the only difference between elements, since about
  8 % of men and 0.5 % of women have red-green colour blindness; ambient light affects legibility
  (S2).
- **Icons.** Segoe Fluent Icons: monoline with a 1 epx stroke on a square em, so 16 epx text gives
  a 16×16 epx icon; a base glyph with modifiers, layers for states (S2).
- **Motion.** Durations of 83, 167, 250 and 333 ms on set easing curves; platform animations are
  preferred to custom ones (S2). The page does not mention the setting that switches animations
  off; §6.1 names it.
- **Keyboard.** Arrow keys move inside a composite control, which takes one tab stop; initial
  focus never lands on a destructive command; Esc cancels transient UI only; F6 and Shift+F6 cycle
  panes, which the app builds itself and names for screen readers (S3). Accelerators use Ctrl or
  function keys, appear in menus and tooltips, are announced through UI Automation and are
  localised; access keys are Alt plus a letter or digit, shown as key tips (S3, S4). The Windows 7
  guide, still published but not updated since, keeps the Windows logo and Application keys,
  Ctrl+Alt combinations (AltGr) and Alt+letter out of app shortcuts and asks apps with many
  shortcuts to let users change them (S18).
- **Focus visual.** A 2 px outer and a 1 px inner border, 1 px outside the control (S5), shown for
  keyboard and gamepad focus only (S3).
- **Targets.** Touch targets are 7.5 mm square, about 40×40 epx; a target whose accidental
  activation has severe consequences gets more padding and sits away from the edge (S12).
- **Contrast themes** use a constrained palette, typically 7:1 or more. Windows ships Aquatic,
  Desert, Dusk and Night sky, and users can edit their colours. An app detects the mode, draws
  only with the system colour pairs (window and window text, hot light for links, grey text for
  disabled UI, highlight and highlight text, button face and button text), hard-codes no colour,
  gives transient surfaces 2 px borders and is tested in all four themes (S6).
- **Text scaling** runs from 100 to 225 %. DirectWrite text does not scale by itself: the app reads
  the factor, wraps and reflows, prefers clipping with a tooltip and leaves icon glyphs unscaled
  (S7).
- **Accessibility** rests on UI Automation, with the accessible name first; information uses more
  than one cue; content drawn with DirectX is invisible to assistive technology until the app
  exposes it (S8). Fluent 2 asks for 4.5:1 for text and 3:1 for large text and non-text elements,
  keeps focus when a dialog closes and wants text readable at 200 % zoom (S19).
- **UI Automation** has a provider and a client side: a tree of elements with control types and
  properties, control patterns that state what an element can do (Invoke, Toggle, Value, Selection
  and others), events, and a bridge for MSAA clients (S15).
- **Writing.** Warm, helpful and crisp; the main point first; active voice; the user is "you", the
  app "we", never "I"; contractions are fine; full stops only after sentences; a dialog's title and
  buttons read as question and answer (S9). The style guide uses sentence-style capitalisation for
  titles, headings and labels (S17).
- **Settings** apply at once without a confirm button; the theme choice is Light, Dark or "Use
  system setting" (S13). **Notifications** stay few and valuable; focus sessions hold them back;
  stale ones are removed (S14).
- **Menus.** A context menu opens on right-click or press-and-hold; a menu bar suits apps that need
  more grouping of commands (S11). Windows' own shortcut list opens a context menu with Shift+F10
  (S53). The Windows 7 guide adds: File, Edit, View, Tools, Help; at most 25 items per
  level and three levels; unavailable items disabled in the menu bar but removed from context
  menus, except standard ones such as Cut, Copy and Paste; at most 15 items in a context menu; no
  command only in a context menu (S18).

## 3. Apple Human Interface Guidelines: macOS

- **Layout.** No controls or critical information at a window's bottom edge; the page gives no
  macOS grid or margin values (S20).
- **Typography.** SF Pro; text 13 pt by default and 10 pt at least; styles include large title
  26/32, title 1 22/26, headline (bold) and body 13/16, callout 12/15 and caption 10/13 pt; macOS
  has no Dynamic Type; light and thin weights are avoided (S21).
- **Colour.** System colours by purpose (label, separator, selected content, keyboard focus
  indicator); the user's accent colour replaces the app's unless the user chose Multicolor, except
  on a sidebar icon with a fixed, meaningful colour; system colours have increased-contrast
  variants and custom colours need them too; colour is never the only carrier (S22).
- **Materials.** Liquid Glass is reserved for the layer of controls and navigation above the
  content; standard materials and vibrancy serve the content; both change under Reduce
  Transparency and Increase Contrast (S23).
- **Motion** is brief and purposeful, never the only carrier, kept out of frequent interactions,
  cancellable and never a wait (S23). Under Reduce Motion an app cuts automatic and repeated
  animation, tightens springs, tracks gestures directly, drops depth movement, replaces movement
  with fades and avoids blurs (S27).
- **Menu bar.** App, File, Edit, Format, View, the app's own menus, Window, Help. The App menu
  holds About, "Settings…", Services, Hide and Quit; View toggles toolbar, sidebar and full screen;
  the Window menu is always there. Every command of the app is in the menu bar; unavailable items
  are disabled, not hidden; Undo and Redo name the action (S24, S26).
- **Menus.** Title-style labels without articles; icons on every item of a group or on none; one
  level of submenus with about five items (S24).
- **Toolbars.** Leading: navigation and sidebar toggle; centre: customisable items that overflow
  into a menu; trailing: inspector toggles, search and the primary action. Every toolbar item is
  also a menu command; window titles stay under 15 characters and do not repeat the app name (S25).
- **Sidebars** are not hidden by default, toggle from the View menu, nest at most two levels, show
  their icons in the user's accent colour and hold nothing critical at the bottom (S25).
- **Split views and panels.** Dividers resize, are 1 pt thin and respect minimum sizes; a hidden
  pane can be restored in more than one way. An inspector follows the selection; panels have noun
  titles in title style and hide while the app is inactive (S25).
- **Settings** open from "Settings…" in the App menu with ⌘-comma, in a window of panes that
  reopens at the last pane; toolbars carry no settings button; document settings go in the File
  menu (S24, S31).
- **Undo** has no needless limit and groups related changes (S26). **Notifications** are not for
  errors, carry a title-style title and at most four actions, and show nothing sensitive (S31).
- **Keyboard.** Command is the main modifier and Control is avoided; modifiers are listed Control,
  Option, Shift, Command; standard shortcuts are not repurposed; Option-⌘-8, -equals and -hyphen
  drive the system's screen zoom. A focus ring marks text fields, a highlight marks list items,
  and focus never moves without the user (S26).
- **Accessibility.** Controls are 28×28 pt by default and at least 20×20 pt, with about 12 pt of
  padding around bezelled and 24 pt around unbezelled elements; text can be enlarged to at least
  200 %, on macOS without Dynamic Type (S21); contrast follows WCAG AA, with APCA mentioned;
  Increase Contrast gets its own scheme; shapes or icons carry information as well as colour; Full
  Keyboard Access works and system shortcuts stay untouched (S27). For VoiceOver: a label on every
  element, decorative images hidden, charts described, related elements grouped, unique titles and
  headings, changes announced (S27).
- **NSAccessibility.** AppKit's NSAccessibilityProtocol is the method-based interface (role,
  label, value, help, children, frame, press and other actions), with notifications posted to
  report changes; the older key-based NSAccessibility protocol is legacy (S32).
- **Writing.** One capitalisation style per element type; verbs on buttons; no "we"; errors next to
  their cause, without "oops" (S29). Buttons use title style and take an ellipsis when they open
  another window; a primary button answers Return and is never destructive (S28).

## 4. GNOME Human Interface Guidelines

The GNOME HIG targets GTK 4 and libadwaita. It asks apps to design for people, keep things simple,
reduce effort and be considerate, which favours undo over confirmation (S33).

- **Header bar:** main actions at the start, title or view switcher in the centre, menus at the
  end; few flat controls, empty space for dragging, a tooltip on every control of a main window's
  header bar (S34, S39).
- **Primary menu** ("Main Menu") at the end of the header bar, ending with Preferences, Keyboard
  Shortcuts, Help and About, without Quit. Items are verbs for commands and adjectives for
  settings, each with an access key; 3 to 12 items, submenus of 3 to 6 that do not nest (S34). The
  HIG has no menu bar pattern and no context menu page.
- **Windows and panes.** Ctrl+W closes a window; an app that restores its content on restart also
  restores the window size; dialogs are modal to their parent and never appear unprompted (S34,
  S39). Utility panes sit on the right when they support the main view, toggle with F9 and overlay
  it in narrow windows (S34).
- **Feedback.** Toasts are brief in-window messages near the bottom, for example offering undo;
  system notifications are for events that matter while the user is in another app, with at most
  three actions, and nothing is only in them (S39). A view has at most one suggested or destructive
  button (S34).
- **Keyboard.** Every action works from the keyboard; shortcuts are Ctrl plus a letter, Shift+Ctrl
  for the reverse; Alt and Super are not used; Ctrl+Tab moves focus where Tab has another use;
  Return activates and Space toggles; F10 opens the primary menu; Esc closes transient containers
  (S35).
- **Pointer and touch.** Designs allow for imprecise pointing: no double-click, chords or hover-only
  actions; the middle button is not recommended. In scrolling views the wheel scrolls and
  Ctrl+wheel zooms; in panning views dragging pans and the wheel zooms; pinch zooms; Esc cancels a
  drag or a drawing operation; three- and four-finger gestures are the system's (S36). Desktop apps
  fit a 1024×600 display (S36).
- **Accessibility and style.** Short, descriptive accessible names; tests with high contrast, large
  text, keyboard only, a screen reader and an on-screen keyboard; no contrast ratios are given
  (S37). Adwaita light and dark, following the system, with a light, dark and follow-system choice;
  minimal custom styling; no colour-only signals; no flashing (S37).
- **AT-SPI.** GTK 4 describes widgets with WAI-ARIA roles, states, properties and relations and
  serves them over AT-SPI on D-Bus (S40); libadwaita's style manager reports the dark style, high
  contrast and the accent colour (S41).
- **Writing and type.** US English source; a neutral tone that avoids "you"; no sentences built from
  controls (S38). Adwaita Sans; named text styles instead of hard-coded sizes; real Unicode
  characters such as the ellipsis (S38).

## 5. KDE Human Interface Guidelines: differences from GNOME

- **Menu bar.** Up to about 15 global actions fit a hamburger menu (icon `application-menu`, no Quit
  in it); beyond that a menu bar sits above the toolbar (S44), toggled with Ctrl+M (S45).
- **Layout.** Sidebar on the leading side; contextual panels such as an inspector on the trailing
  side (S44).
- **Text.** Title case for most text; sentence case for sentences, tooltips, placeholders and labels
  beside controls; imperative labels; no "you"; dialog titles echo their command; room for strings
  50 % longer in translation (S44).
- **Shortcuts** are user-configurable: Preferences Ctrl+Shift+comma, find next F3, replace Ctrl+R,
  Delete to the bin and Shift+Delete for good, full screen Ctrl+Shift+F, rename F2, What's This
  Shift+F1 (S45). Nothing is reachable only through a shortcut or a context menu (S44).
- **Status.** Inline messages, passive notifications and system notifications with low, normal or
  critical urgency, the critical ones staying until dismissed; blue, orange and red never alone
  (S44).
- **Accessibility tests** use the keyboard, Orca and a system font size of 14; focus looks unlike
  selection; with animations off, elements change at once or show a still image such as a static
  busy indicator (S44).
- **Dialog buttons.** Qt's `KdeLayout`, its fallback on Linux, puts the accept button left of
  Cancel, as Windows does (S46). **Unverified:** whether the settings command reads "Configure
  Spurwerk…" in KDE practice.

## 6. Accessibility settings and AccessKit

### 6.1 How the platforms report their settings

| Setting | Windows | macOS | Linux (GNOME, KDE) |
|---|---|---|---|
| Light or dark | `UISettings.GetColorValue` for the foreground colour: light means dark mode (S7) | `NSApplication.effectiveAppearance` (S32) | Portal `color-scheme`: no preference, dark, light (S42); GSettings `color-scheme` (S43) |
| High contrast | `ThemeSettings.HighContrast`, `SPI_GETHIGHCONTRAST`; the user's contrast colours as system colours (S6, S16) | `accessibilityDisplayShouldIncreaseContrast` (S32) | Portal `contrast` (S42); GSettings `high-contrast` (S43); libadwaita `high-contrast` (S41) |
| Reduced motion | `UISettings.AnimationsEnabled`, `SPI_GETCLIENTAREAANIMATION` (S7, S16) | `accessibilityDisplayShouldReduceMotion` (S32) | Portal `reduced-motion` (S42); GSettings `enable-animations` (S43) |
| Reduce transparency | None in the sources read | `accessibilityDisplayShouldReduceTransparency` (S32) | None in the sources read |
| Shapes as well as colour | None in the sources read | `accessibilityDisplayShouldDifferentiateWithoutColor` (S32) | GSettings `show-status-shapes` (S43); not in the portal (S42) |
| Text scale | `UISettings.TextScaleFactor`, 1.0 to 2.25, with a change event (S7) | None found; no Dynamic Type on macOS (S21) (**unverified**) | GSettings `text-scaling-factor`, 0.5 to 3.0 (S43); no portal key (S42) |
| Accent colour | `UISettings.GetColorValue` with `UIColorType.Accent` (S7) | `NSColor.controlAccentColor` (S32) | Portal `accent-color` (S42); GSettings `accent-color` (S43) |
| Change notice | `TextScaleFactorChanged`, `ColorValuesChanged` (S7); others not read | `accessibilityDisplayOptionsDidChangeNotification` (S32) | Portal `SettingChanged` signal (S42) |
| Message duration | `SPI_GETMESSAGEDURATION`: how long notification pop-ups stay (S16) | None in the sources read | None in the sources read |

- Windows also reports whether access-key underlines show (`SPI_GETKEYBOARDCUES`), the lines per
  wheel notch (`SPI_GETWHEELSCROLLLINES`, default 3), the hover time and the focus border width
  (S16). macOS has `NSFont.preferredFont(forTextStyle:)` from macOS 11, but whether a user setting
  scales it is **unverified** (S32).
- A Flatpak app reads the portal (interface version 2); whether it can read the GSettings keys
  outside the portal (`text-scaling-factor`, `show-status-shapes`) is **unverified**.

### 6.2 AccessKit

AccessKit's schema crate is at 0.25.2 (2026-10-25); its Windows (0.35.3), macOS (0.27.3), Unix
(0.24.2) and winit (0.34.3) adapters were released on 2026-12-06 (S48). Its schema follows
Chromium's; the adapter keeps the tree, which suits immediate-mode toolkits with stable IDs; the
adapters reach rough parity across UI Automation, NSAccessibility and AT-SPI over D-Bus, without
rich text; a web adapter is only planned (S47). What the adapters pass on (S47):

| AccessKit role | UI Automation | NSAccessibility | AT-SPI |
|---|---|---|---|
| Button | Button | Button (CheckBox when toggled) | Button (ToggleButton when toggled) |
| CheckBox, Slider | CheckBox, Slider | CheckBox, Slider | CheckBox, Slider |
| List, ListItem | List, ListItem | List, Group | List, ListItem |
| Tree | Tree | Outline | Tree |
| Group | Group | Group | Panel |
| GenericContainer | Group | Unknown | Section |
| Canvas | Image | Image | Canvas |
| Window | Window | Group (the window itself is native) | Frame |
| Dialog | Window | Window | Dialog |
| Label | Text | StaticText | Label |
| TextInput | Edit | TextField | Entry |
| Alert | Text | Group | Notification |

- **Live regions.** A node is `Off`, `Polite` or `Assertive` (S49). Windows sets the LiveSetting
  property and raises the LiveRegionChanged event, not UI Automation's notification event; macOS
  posts an announcement request, high priority for assertive and medium otherwise; AT-SPI emits an
  announcement with the politeness. All three announce when a live node's name changes, Windows
  and macOS also when such a node is added (S47).
- **Actions.** The schema has 22 actions, among them Focus, Increment, Decrement, SetValue,
  ScrollIntoView, ShowTooltip and ShowContextMenu (S49). The Windows adapter implements the Invoke,
  Toggle, Value, RangeValue, Selection, SelectionItem, ExpandCollapse, Text, ScrollItem and Window
  patterns; the macOS adapter implements press, increment, decrement, pick, focus, set value,
  scroll to visible and text selection, but no show-menu action (S47).
- **Settings.** AccessKit carries none. winit 0.30.13, the latest stable release, knows a light and
  a dark theme only, as does the pre-release 0.31.0-beta.5 (S50); whether eframe reports high
  contrast, reduced motion or text scale is O-34 and O-37.

## 7. Cross-platform conventions

"Same" means one behaviour on every platform; "Adapt" means the `ui-kit` element or the shortcut
table switches per platform. Linux follows GNOME (O-36); KDE is named where it differs.

| Convention | Windows | macOS | GNOME (KDE) | Recommendation |
|---|---|---|---|---|
| Primary modifier | Ctrl (S4) | ⌘; Control avoided (S26) | Ctrl; Shift+Ctrl reverses; no Alt or Super shortcuts (S35) | Adapt: one logical modifier, ⌘ on macOS and Ctrl elsewhere (egui's `command`, S51), shown in each platform's notation |
| Undo, redo | Ctrl+Z, Ctrl+Y (S4) | ⌘Z, ⇧⌘Z; the item names the action (S26) | Ctrl+Z, Shift+Ctrl+Z (S35, S45) | Adapt redo, adding Shift+Ctrl+Z on Windows; the menu item names the action everywhere |
| Save, find | Ctrl+S; Ctrl+F, F3 next, Ctrl+H replace (S4) | ⌘S, ⌘F, ⌘G next (S26) | Ctrl+S; Ctrl+F, Ctrl+G next, Ctrl+H replace (S35); KDE F3 next, Ctrl+R replace (S45) | Same with the logical modifier; find next and replace adapt |
| Settings shortcut | None found (S4, S13) | ⌘-comma, App menu (S24, S31) | Ctrl+comma, primary menu (S34, S35); KDE Ctrl+Shift+comma (S45) | Adapt: ⌘-comma on macOS, Ctrl+comma elsewhere |
| Close, quit | Ctrl+W or Ctrl+F4 closes (S3, S4); Exit is Alt+F4 (S18) | ⌘W, ⌘Q (S26) | Ctrl+W, Ctrl+Q; Alt+F4 is the system's (S35) | Adapt: Exit with Alt+F4 on Windows, ⌘Q on macOS, Ctrl+Q on Linux; Ctrl+W or ⌘W closes the active document view |
| Delete | Del with undo, Shift+Del without (S4) | ⌘-Delete moves to the Trash in Finder (S52); not in the HIG table | Not listed (S35); KDE Delete, Shift+Delete (S45) | Same: Delete removes the selection as an undoable command; no shortcut bypasses undo |
| Zoom | Ctrl+plus, Ctrl+minus, Ctrl+0 (S4) | No app zoom keys in the HIG table (**unverified**); Option-⌘-equals and -hyphen zoom the screen (S26) | Ctrl+plus, Ctrl+minus, Ctrl+0 (S35) | Same with the logical modifier |
| Select all | Ctrl+A (S4) | ⌘A (S26) | Ctrl+A; Shift+Ctrl+A deselects (S35) | Same with the logical modifier |
| Escape | Cancels transient UI and dialogs (S3, S10) | Cancels, as does ⌘-period (S26, S28) | Closes transient containers, cancels a drag (S35, S36) | Same: Esc cancels the innermost transient state and never commits; ⌘-period too on macOS |
| Pane cycling | F6, Shift+F6, built by the app (S3) | No app pane key in the HIG; the system's Control-F6 moves to the next panel, Control-Tab to the next control group (S26) | F9 toggles a side pane (S35) | Same: F6 and Shift+F6 cycle the docked panels |
| Access keys | Alt plus a character, shown as key tips (S3) | None | Alt mnemonics on every menu item (S34, S35) | Adapt: Windows and Linux only, kept with their label in the language pack |
| Dialog button order | Do-it buttons left, safe button right (S10) | Default trailing, Cancel leading (S28) | Cancel first, affirmative right (S39); Qt's KDE layout as Windows (S46) | Adapt: the dialog element places buttons by role |
| Default button | Optional; accent style, Enter, initial focus; the safest command (S10, S18) | Answers Return, never destructive; Cancel never the default (S28) | Return, except for destructive actions (S39) | Same: only a safe, likely action is the default; none for destructive or irreversible ones |
| Menu bar | Menu bar silhouette for editing apps (S1, S11) | Global menu bar with every command (S24) | Header bar and primary menu, no menu bar pattern (S34); KDE menu bar beyond about 15 actions (S44) | Adapt: global menu bar on macOS, in-window menu bar on Windows and Linux; every command in it |
| Capitalisation | Sentence case for all text (S2, S9, S17) | Title style for menus, buttons and panel titles; sentence case for tooltips (S24, S28, S29) | Header caps for headings, buttons, menu items and tooltips (S38); KDE title case, sentence-case labels (S44) | Open for @greluc (§9); the proposal is sentence case everywhere |
| Ellipsis | When more information is needed; not on About, Options, Properties or Settings (S18) | When more input is needed; "Settings…" (S24, S28) | When input or confirmation is needed; not on Preferences or Properties (S38) | Same rule with the U+2026 character; the settings label follows its platform |
| Settings name | "Settings" (S13); "Options", neither "Preferences" nor a "Settings" menu item, in the legacy guide (S18) | "Settings…" (S24, S31) | "Preferences" (S34); KDE **unverified** | Adapt the label per platform |
| Focus ring | 2 px outer, 1 px inner border (S5), keyboard only (S3) | Ring on text fields, highlight in lists (S26); a system focus colour (S22) | Not found in the HIG; KDE: focus unlike selection (S44) | Same: one two-tone ring from design tokens on keyboard focus, canvas objects included |
| Scrolling | System lines per wheel notch, default 3 (S16) | Scrolling and pinch zoom are standard; systemwide gestures are not redefined (S30) | Wheel scrolls, Ctrl+wheel zooms; panning views zoom with the wheel (S36) | Same for lists, with the system's amount; one canvas scheme everywhere (§9) |
| Context menus | Right-click, press-and-hold (S11); Shift+F10 (S53); never the only route, no shortcuts shown (S18) | Control-click, secondary click; items also in the menu bar; no shortcuts (S30) | Secondary click; Menu or Shift+F10 (S35, S36) | Same: secondary click, long press, Menu key and Shift+F10, canvas objects included; every item also elsewhere |
| Tooltips | Hover, focus, press-and-hold; show the accelerator (S4, S11) | Hover; verb first; 60–75 characters at most; sentence case (S29) | Every header bar control; header caps; never essential (S39); KDE on hover and press-and-hold (S44) | Same: hover and keyboard focus, name and shortcut, sentence case, never the only carrier |
| Target size | Touch 7.5 mm, about 40 epx; more for severe consequences (S12) | 28 pt default, 20 pt minimum (S27) | Not stated | Same tokens: pointer targets at least 24 logical px (part 01), touch surfaces at least 40 |
| Window controls | Caption buttons on the right (S1) | Top-left corner (S52); not stated in the HIG (S25) | Placement from the portal's `button-placement` (S42) | Same: native window decorations, no custom title bar |
| Notifications | Few; focus sessions hold them back (S14) | Not for errors; title-style title (S31) | Only for events while the user is elsewhere (S39); KDE urgency levels (S44) | Same: in-app first; system notifications opt-in, for finished background work, never for safety events |

### 7.1 Where the platforms conflict

- **Dialog button order** is the one visible conflict: Windows and Qt's KDE layout put the action
  left of Cancel, macOS and GNOME right of it. A fixed order breaks one platform's habit exactly
  where it matters, in confirmations; placing buttons by role costs one rule in the dialog element.
- **Redo, quit, the settings command and access keys** differ in keys and labels only; they adapt
  cheaply, because shortcuts live in one table and labels in the language packs (ADR-0006).
- **Capitalisation** does not adapt cheaply: per-platform casing doubles every affected `en-GB`
  label, has no counterpart in German, and automatic title-casing fails across languages. Windows,
  KDE's labels and tooltips, and Apple's tooltips already use sentence case, which narrows the
  conflict to buttons, menu items and titles on macOS and GNOME.
- **Menu bar.** Windows and macOS expect one in an editing app; GNOME's header bar serves small
  apps, and KDE's limit of about 15 global actions puts a workbench on the menu bar side, which
  supports the gap-fill O-36 foresees.
- **High contrast** follows two models: Windows hands the app the user's own colours (S6), while
  macOS and GNOME switch the app to a higher-contrast style of its own palette (S22, S37).

### 7.2 Keys for the emergency stop

Checked on 2026-12-09 for the default shortcut of the emergency stop (R-SAFE-10, part 01 §8 item
2): a non-character key on every keyboard that no platform or assistive technology reserves.
"Free" means no default binding in the sources read; a key bound only together with a screen
reader's own modifier counts as free when pressed alone. Versions: Windows 11, macOS 27, GNOME 51,
KDE Plasma 6.8.4 (S77), NVDA 2026.3.2 (S78), JAWS 2027 (S80), winit 0.30.13 (S82), whose
pre-release 0.31.0-beta.5 has the same keys (S83).

| Candidate | Platforms | Assistive technologies | Keyboards | Result |
|---|---|---|---|---|
| Shift+Escape | Free on Windows 11, macOS 27, GNOME 51 and KDE Plasma 6; nearby are Ctrl+Shift+Esc (Task Manager), Ctrl+Esc (Start, and System Activity in KDE) and ⌥⌘Esc (Force Quit) (S53, S52, S68, S69, S72) | Free in Narrator, NVDA, JAWS, VoiceOver, Orca, Windows Magnifier and macOS Zoom; Shift alone pauses NVDA's speech (S54, S55, S63, S64, S71, S78, S80) | Every keyboard, without an Fn layer; winit delivers Escape with the Shift modifier (S82) | Default |
| Pause | Free; only Win+Pause opens Settings (S53) | Free (S54, S71, S78, S80) | Desktop keyboards; missing on most laptops (S84) and on Apple keyboards (S65) | Second default where the key exists |
| F12, Shift+F12 | Free when pressed alone; reserved for debuggers as a system-wide hot key on Windows (S57); a media key by default on Macs and many laptops (S62, S66, S84) | Free when pressed alone (S54, S78, S80) | Present, but needs Fn on Macs and many laptops | Rejected: without Fn the stop would silently not fire |
| Ctrl+F12 | Show Desktop in KDE Plasma 6 (S72, S76) | – | As F12 | Rejected |
| Scroll Lock | Free (S53, S68, S72) | Free | Missing on laptops and Apple keyboards; a toggle with a lamp (S58, S65) | Rejected |
| F9 | Toggles the side pane in the GNOME HIG (S35); the Japanese input method reserves F6 to F10 while text is selected (S60, S61); a media key on Macs (S66) | Free when pressed alone | As F12 | Rejected |
| F11 | Fn-F11 shows the desktop on macOS (S52) | Free | As F12 | Rejected |
| Ctrl+Space, Ctrl+Shift+Space, Ctrl+Alt+Space | Input-method and input-source switching on Windows and macOS (S53, S52); ⇧⌘Space asks Siri on macOS 27 (S52) | Holding Ctrl+Alt+Space shows the desktop in Windows Magnifier (S55); ⌃⌥ is the VoiceOver modifier (S63) | Every keyboard | Rejected |
| Ctrl+Backspace | Deletes a word in text (S53) | Free | Every keyboard | Rejected |
| Ctrl+Period | Punctuation switch of the Chinese input method (S59); ⌘-period cancels on macOS (§7) | Free | Every keyboard | Rejected |
| Ctrl+Escape | Start menu on Windows, System Activity in KDE (S53, S72) | Free | Every keyboard | Rejected |
| Numeric keypad, Insert, Caps Lock | Mouse Keys on every platform (S56, S67, S70, S73) | Screen-reader commands and modifiers (S54, S63, S71, S78, S80) | Keypad missing on laptops | Rejected |

Further reserved keys found on the way, beyond those of §8 item 3:

- Windows: Ctrl+Esc, Ctrl+Shift+Esc, Alt+Esc, Win+Pause, Ctrl+Space; Ctrl+Period and Shift+Space
  in input methods (S53, S59, S60);
- macOS: Fn-F11, ⌃Space, ⌃⌥Space, ⇧⌘Space, ⌥⌘Esc (S52);
- GNOME: Alt+Esc, Super+Esc (S68, S69);
- KDE Plasma: Ctrl+F12, Ctrl+Esc, Ctrl+Alt+Esc, and Ctrl+F9 for Present Windows (S72, S75);
- screen readers: the numeric keypad, Insert and Caps Lock (S54, S63, S71, S78, S80).

Not verified: whether keys reach the app during Narrator's scan mode, an open VoiceOver menu or
rotor, NVDA or JAWS menus, macOS menu tracking, input-method composition or Magnifier reading;
what a PC keyboard's Pause key delivers on macOS. KDE's defaults come from S72 to S76, not from
KWin's own binding file; NVDA's commands come from S78, of whose user guide (S79) only the first
100 000 characters were read; JAWS's older keystroke list (S81) served as a cross-check only.
Chrome opens its task manager on Shift+Esc (S85), which matters for the web interface only.

## 8. Implications for the design system

1. A platform profile in the design system holds the modifier, redo, quit, settings label and
   shortcut, find next, access keys and dialog button order; `ui-kit` elements read it, so view
   code never branches on the operating system (R-UI-21, R-UI-23).
2. Every command is in a menu bar: the global one on macOS, one in the window on Windows and Linux,
   the latter a stated gap-fill for GNOME that KDE's rule supports (R-UI-3, R-UI-21).
3. Shortcut tables use the logical modifier and the standard bindings of §7 and avoid every key a
   platform reserves (Windows logo and Application keys, Ctrl+Alt, Alt+letter, Alt+F4 to Alt+F8,
   Option-⌘ screen zoom, Super); the emergency-stop shortcut is chosen under the same rule (R-UI-3),
   from the keys checked in §7.2.
4. Docked panels are named regions, cycled with F6 and Shift+F6 and exposed as named groups in the
   accessibility tree (R-UI-3, R-UI-25).
5. The dialog element places buttons by role per platform, makes only safe actions the default,
   maps Esc to cancel and labels buttons with specific verbs, never OK, Yes or No (R-UI-23).
6. One two-tone focus ring from design tokens appears on keyboard focus on every focusable element,
   canvas objects included, and passes the contrast check in every bundled theme (R-UI-3, R-UI-14,
   R-UI-16).
7. On Windows a contrast theme hands the app the user's own colours; following it faithfully needs
   a theme derived from them at run time rather than a bundled palette (R-UI-10, R-UI-16, R-UI-26).
8. The system text scale (Windows 1.0 to 2.25, GNOME 0.5 to 3.0) multiplies the text tokens; macOS
   reports none in the sources read, so the app's UI scale serves there; text wraps or clips with a
   tooltip instead of overflowing (R-UI-4, R-UI-26).
9. Reduced motion sets animation durations to zero (04 §7.8), and each animated state gets a still
   form: a static busy indicator, a steady alarm instead of a blinking one, a fade instead of a
   move (R-UI-14, R-UI-26).
10. On macOS, Reduce Transparency makes translucent token colours opaque and Increase Contrast
    selects the high-contrast theme; Liquid Glass is not imitated (R-UI-10, R-UI-14, R-UI-26).
11. Shapes and labels for states are always on, which covers Differentiate Without Color and GNOME's
    status-shapes setting without a switch of their own (R-UI-5).
12. The plan canvas and the control panel expose their objects inside a container that screen
    readers traverse; AccessKit maps Canvas to an image on Windows and macOS, so the M0 spike
    chooses the role (R-UI-25, O-37).
13. Announcements in operation use live nodes, assertive for the emergency stop and short circuits
    and polite otherwise, since all three adapters announce a live node's name (R-UI-24).
14. Context menus open from the keyboard and through AccessKit's ShowContextMenu action, and every
    item is also in the menu bar or the inspector, because the macOS adapter has no show-menu
    action (R-UI-3, R-UI-25).
15. Target-size tokens: pointer targets at least 24 logical px, 28 by default; touch surfaces of the
    control panel and throttles at least 40; the emergency stop and track power larger and set
    apart from edges and other controls (R-UI-6, R-UI-29).
16. Tooltips appear on hover and on keyboard focus, name the control and its shortcut and never
    carry essential information (R-UI-3, R-UI-23).
17. The `en-GB` writing style takes active voice, verbs on buttons, errors next to their cause with
    the fix, the ellipsis rule of §7 and Unicode punctuation; capitalisation as decided under §9
    (R-UI-23, R-L10N-1).
18. In-app feedback comes first: toasts stay at least as long as the Windows message duration, and
    safety events never depend on system notifications, which focus modes hold back (R-UI-23,
    R-UI-24).
19. The settings window applies changes at once and offers light, dark and "follow the system", as
    Windows and GNOME ask (S13, S37), although Apple advises against an app's own appearance
    setting (S22) (R-UI-10).

## 9. Open questions

1. **Capitalisation (for @greluc).** Sentence case for every element in `en-GB`, a stated deviation
   from macOS and GNOME for buttons, menu items and titles; or per-platform casing, which doubles
   these messages in every language pack.
2. **Windows contrast themes (for @greluc; ADR-0010 rule 5, R-UI-10).** Keep the bundled
   high-contrast themes on Windows, or add a theme built at run time from the user's system
   colours; either way the safety tokens and their fallback (R-UI-16) need a rule for it.
3. **Text scale above 200 % (for @greluc; R-UI-4, R-UI-26).** Windows allows 225 % and GNOME 300 %,
   while R-UI-4 stops at 200 %: raise the range, or clamp it and say so.
4. **Native macOS menu bar.** Which crate an egui app uses for it, and whether that crate needs a
   row in the native-code register (04 §11); checked in M0. Answered 2026-12-23: `muda`, under the
   register's system-bindings row (ADR-0056).
5. **Access keys in egui.** Whether underlined access keys and Alt activation can be built in
   `ui-kit`; checked in M0.
6. **Canvas navigation.** Wheel zoom or wheel scroll, drag pan or a pan tool, on mouse and
   touchpad; settled with part 03's findings on drawing applications.
7. **AccessKit in practice (O-37).** The container role for canvas objects; whether Narrator, NVDA,
   VoiceOver and Orca read AccessKit's live-region events; context menus on macOS.
8. **Settings reporting (O-34, O-37).** What eframe reports; otherwise the `platform` port reads the
   APIs of §6.1, on Linux through the portal from inside a Flatpak.
9. **KDE.** Whether Linux keeps one GNOME profile or detects KDE for its button order,
   Ctrl+Shift+comma, F3 and Ctrl+R; KDE's settings label is **unverified**.
10. **Unverified platform facts**, to check before a decision rests on them: macOS shortcuts for
    app zoom; an app-readable macOS text size; window decorations on Wayland under GNOME.
11. **Japanese input method.** It reserves F6 to F10 while text is selected (S60, S61), which
    touches pane cycling with F6 and the menu bar's F10 (§7); whether that conflicts in practice
    is checked in M0.

## 10. Sources

Apple's HIG pages are `https://developer.apple.com/design/human-interface-guidelines/<page>`;
they were read through the page data under `https://developer.apple.com/tutorials/data/design/`,
and the version given is the latest change-log entry. GNOME's pages are under
`https://developer.gnome.org/hig/` and KDE's under `https://develop.kde.org/hig/`.

| Ref | Source | Version or edition | Checked |
|---|---|---|---|
| S1 | Microsoft, [Design Windows apps](https://learn.microsoft.com/en-us/windows/apps/design/), [Layout](https://learn.microsoft.com/en-us/windows/apps/design/layout/), [App silhouettes](https://learn.microsoft.com/en-us/windows/apps/design/basics/app-silhouette), [Title bar](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design) | Updated 2026-10-08, 2026-02-19, 2026-06-27, 2026-07-14 | 2026-12-09 |
| S2 | Microsoft, [Typography](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography), [Color](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/color), [Iconography](https://learn.microsoft.com/en-us/windows/apps/design/iconography/), [Motion](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/motion) | Updated 2026-07-14, 2026-10-14, 2026-07-14, 2026-07-14 | 2026-12-09 |
| S3 | Microsoft, [Keyboard interactions](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-interactions), [Keyboard accessibility](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/keyboard-accessibility) | Updated 2026-11-10, 2026-11-10 | 2026-12-09 |
| S4 | Microsoft, [Keyboard accelerators](https://learn.microsoft.com/en-us/windows/apps/develop/input/keyboard-accelerators) | Updated 2026-08-28 | 2026-12-09 |
| S5 | Microsoft, [Visual feedback](https://learn.microsoft.com/en-us/windows/apps/develop/input/guidelines-for-visualfeedback) | Updated 2026-11-17 | 2026-12-09 |
| S6 | Microsoft, [Contrast themes](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes) | Updated 2026-08-29 | 2026-12-09 |
| S7 | Microsoft, [Text scaling](https://learn.microsoft.com/en-us/windows/apps/develop/input/text-scaling), [UISettings.TextScaleFactor](https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.textscalefactor), [UISettings.AnimationsEnabled](https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.animationsenabled), [UIColorType](https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uicolortype), [Support Dark and Light themes in Win32 apps](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-windows-themes) | Updated 2026-06-25; API pages 2025-11-21; Win32 themes page 2026-12-02 | 2026-12-09 |
| S8 | Microsoft, [Accessibility overview](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-overview) | Updated 2026-08-26 | 2026-12-09 |
| S9 | Microsoft, [Writing style](https://learn.microsoft.com/en-us/windows/apps/design/style/writing-style) | Updated 2026-06-27 | 2026-12-09 |
| S10 | Microsoft, [Dialog controls](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs) | Updated 2026-07-17 | 2026-12-09 |
| S11 | Microsoft, [Menus and context menus](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/menus-and-context-menus), [Tooltips](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tooltips) | Updated 2026-10-14, 2026-06-25 | 2026-12-09 |
| S12 | Microsoft, [Targeting](https://learn.microsoft.com/en-us/windows/apps/develop/input/guidelines-for-targeting) | Updated 2026-11-17 | 2026-12-09 |
| S13 | Microsoft, [Guidelines for app settings](https://learn.microsoft.com/en-us/windows/apps/design/app-settings/guidelines-for-app-settings) | Updated 2026-06-25 | 2026-12-09 |
| S14 | Microsoft, [Notifications design basics](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-ux-guidance) | Updated 2026-04-21 | 2026-12-09 |
| S15 | Microsoft, [UI Automation overview](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-uiautomationoverview) | Updated 2025-07-16 | 2026-12-09 |
| S16 | Microsoft, [SystemParametersInfoW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow) | Updated 2026-12-04 | 2026-12-09 |
| S17 | Microsoft Style Guide, [Capitalization](https://learn.microsoft.com/en-us/style-guide/capitalization), [Ellipses](https://learn.microsoft.com/en-us/style-guide/punctuation/ellipses) | Updated 2026-10-15 | 2026-12-09 |
| S18 | Microsoft, Windows 7 guidelines: [Menus](https://learn.microsoft.com/en-us/windows/win32/uxguide/cmd-menus), [Keyboard](https://learn.microsoft.com/en-us/windows/win32/uxguide/inter-keyboard) | Legacy, not updated since Windows 7; pages updated 2026-07-26, 2025-05-12 | 2026-12-09 |
| S19 | Microsoft, [Fluent 2 Design System](https://fluent2.microsoft.design/), [Accessibility](https://fluent2.microsoft.design/accessibility) | No date shown | 2026-12-09 |
| S20 | Apple HIG, Layout (`layout`) | Change log 2026-09-09 | 2026-12-09 |
| S21 | Apple HIG, Typography (`typography`) | Change log 2025-12-16 | 2026-12-09 |
| S22 | Apple HIG, Color (`color`), Dark Mode (`dark-mode`) | Change logs 2025-12-16, 2024-08-06 | 2026-12-09 |
| S23 | Apple HIG, Materials (`materials`), Motion (`motion`) | Change logs 2025-09-09, 2025-09-09 | 2026-12-09 |
| S24 | Apple HIG, The menu bar (`the-menu-bar`), Menus (`menus`) | Change logs 2025-06-09, 2026-06-08 | 2026-12-09 |
| S25 | Apple HIG, Toolbars (`toolbars`), Sidebars (`sidebars`), Split views (`split-views`), Panels (`panels`), Windows (`windows`) | Change logs 2025-12-16, 2026-06-08, 2025-06-09, none shown, 2025-06-09 | 2026-12-09 |
| S26 | Apple HIG, Keyboards (`keyboards`), Focus and selection (`focus-and-selection`), Undo and redo (`undo-and-redo`) | Change logs 2025-06-09, 2023-10-24, none shown | 2026-12-09 |
| S27 | Apple HIG, Accessibility (`accessibility`), VoiceOver (`voiceover`) | Change logs 2025-06-09, 2025-03-07 | 2026-12-09 |
| S28 | Apple HIG, Alerts (`alerts`), Buttons (`buttons`) | Change logs 2024-02-02, 2025-12-16 | 2026-12-09 |
| S29 | Apple HIG, Writing (`writing`), Offering help (`offering-help`) | Change logs 2025-12-16, 2023-12-05 | 2026-12-09 |
| S30 | Apple HIG, Context menus (`context-menus`), Pointing devices (`pointing-devices`) | Change logs 2023-12-05, 2026-10-28 | 2026-12-09 |
| S31 | Apple HIG, Settings (`settings`), Notifications (`notifications`) | Change logs 2024-06-10, 2023-10-24 | 2026-12-09 |
| S32 | Apple, AppKit: [NSWorkspace](https://developer.apple.com/documentation/appkit/nsworkspace), [NSAccessibilityProtocol](https://developer.apple.com/documentation/appkit/nsaccessibilityprotocol), [NSAccessibility](https://developer.apple.com/documentation/appkit/nsaccessibility), [NSFont.preferredFont(forTextStyle:options:)](https://developer.apple.com/documentation/appkit/nsfont/preferredfont(fortextstyle:options:)), [NSApplication.effectiveAppearance](https://developer.apple.com/documentation/appkit/nsapplication/effectiveappearance), [NSColor.controlAccentColor](https://developer.apple.com/documentation/appkit/nscolor/controlaccentcolor) | No version shown; read through the page data | 2026-12-09 |
| S33 | GNOME HIG, [index](https://developer.gnome.org/hig/), [Design principles](https://developer.gnome.org/hig/principles.html) | No date shown | 2026-12-09 |
| S34 | GNOME HIG, Header bars, Windows, Utility panes (`patterns/containers/`); Menus, Buttons (`patterns/controls/`) | No date shown | 2026-12-09 |
| S35 | GNOME HIG, [Keyboard](https://developer.gnome.org/hig/guidelines/keyboard.html), [Standard keyboard shortcuts](https://developer.gnome.org/hig/reference/keyboard.html) | No date shown | 2026-12-09 |
| S36 | GNOME HIG, [Pointer and touch](https://developer.gnome.org/hig/guidelines/pointer-touch.html), [Adaptive](https://developer.gnome.org/hig/guidelines/adaptive.html) | No date shown | 2026-12-09 |
| S37 | GNOME HIG, [Accessibility](https://developer.gnome.org/hig/guidelines/accessibility.html), [UI styling](https://developer.gnome.org/hig/guidelines/ui-styling.html) | No date shown | 2026-12-09 |
| S38 | GNOME HIG, [Writing style](https://developer.gnome.org/hig/guidelines/writing-style.html), [Typography](https://developer.gnome.org/hig/guidelines/typography.html) | No date shown | 2026-12-09 |
| S39 | GNOME HIG, Dialogs, Tooltips, Notifications, Toasts (`patterns/feedback/`) | No date shown | 2026-12-09 |
| S40 | GTK, [Accessibility](https://docs.gtk.org/gtk4/section-accessibility.html) | GTK 4.25.2 documentation | 2026-12-09 |
| S41 | libadwaita, [Adw.StyleManager](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.StyleManager.html) | libadwaita 1.10.0 | 2026-12-09 |
| S42 | Flatpak, [XDG Desktop Portal: Settings](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html) | Interface version 2 | 2026-12-09 |
| S43 | GNOME, [gsettings-desktop-schemas](https://github.com/GNOME/gsettings-desktop-schemas): `org.gnome.desktop.interface`, `org.gnome.desktop.a11y.interface` | Branch `master` on GNOME's GitHub mirror | 2026-12-09 |
| S44 | KDE HIG, [index](https://develop.kde.org/hig/), `kde_app_design`, `layout_and_nav`, `text_and_labels`, `powerful_when_needed`, `status_changes`, `accessibility` | No date shown | 2026-12-09 |
| S45 | KDE Frameworks, [KStandardShortcut](https://api.kde.org/kstandardshortcut.html) | KDE Frameworks 6; no release number shown | 2026-12-09 |
| S46 | Qt, [QDialogButtonBox](https://doc.qt.io/qt-6/qdialogbuttonbox.html), [qplatformdialoghelper.cpp](https://github.com/qt/qtbase/blob/dev/src/gui/kernel/qplatformdialoghelper.cpp) (button layouts) | Qt 6.12.1 documentation; source on branch `dev` | 2026-12-09 |
| S47 | AccessKit, [repository](https://github.com/AccessKit/accesskit): README, `README-APPLICATION-DEVELOPERS.md`, `adapters/windows/src/{node,adapter}.rs`, `adapters/macos/src/{node,event}.rs`, `adapters/atspi-common/src/node.rs` | Branch `main` | 2026-12-09 |
| S48 | crates.io, [accesskit](https://crates.io/crates/accesskit), [accesskit_windows](https://crates.io/crates/accesskit_windows), [accesskit_macos](https://crates.io/crates/accesskit_macos), [accesskit_unix](https://crates.io/crates/accesskit_unix), [accesskit_winit](https://crates.io/crates/accesskit_winit) | 0.25.2 (2026-10-25); 0.35.3, 0.27.3, 0.24.2, 0.34.3 (2026-12-06) | 2026-12-09 |
| S49 | docs.rs, [accesskit](https://docs.rs/accesskit/latest/accesskit/): `Action`, `Live`, `Role` | 0.25.2 | 2026-12-09 |
| S50 | docs.rs, [winit `Theme`](https://docs.rs/winit/latest/winit/window/enum.Theme.html), [0.31.0-beta.5](https://docs.rs/winit/0.31.0-beta.5/winit/window/enum.Theme.html) | 0.30.13, latest stable; 0.31.0-beta.5 pre-release (2026-12-08) | 2026-12-09 |
| S51 | docs.rs, [egui `Modifiers`](https://docs.rs/egui/latest/egui/struct.Modifiers.html) | 0.38.0 | 2026-12-09 |
| S52 | Apple Support, [Mac keyboard shortcuts](https://support.apple.com/en-us/102650), [Move and arrange app windows on Mac](https://support.apple.com/guide/mac-help/work-with-app-windows-mchlp2469/mac) | Published 2026-09-14; user guide for macOS 27 | 2026-12-09 |
| S53 | Microsoft Support, [Keyboard shortcuts in Windows](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec) | No date shown | 2026-12-09 |
| S54 | Microsoft Support, [Appendix B: Narrator keyboard commands](https://support.microsoft.com/en-us/windows/appendix-b-narrator-keyboard-commands-and-touch-gestures-8bdab3f4-b3e9-4554-7f28-8b15bd37410a) | Windows 11 standard layout; no date shown | 2026-12-09 |
| S55 | Microsoft Support, [Keyboard shortcuts for Magnifier](https://support.microsoft.com/en-us/accessibility/windows/magnifier/keyboard-shortcuts-for-magnifier) | Windows 11; no date shown | 2026-12-09 |
| S56 | Microsoft Support, [Windows keyboard shortcuts for accessibility](https://support.microsoft.com/en-us/windows/windows-keyboard-shortcuts-for-accessibility-021bcb62-45c8-e4ef-1e4f-41b8c1fc87fd) | No date shown | 2026-12-09 |
| S57 | Microsoft Learn, [RegisterHotKey](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey) | Updated 2025-07-01 | 2026-12-09 |
| S58 | Microsoft Support, [Turn off Scroll Lock](https://support.microsoft.com/en-us/office/turn-off-scroll-lock-a78492cc-c124-4782-a38b-df46669520e0) | No date shown | 2026-12-09 |
| S59 | Microsoft Support, [Microsoft Simplified Chinese IME](https://support.microsoft.com/en-us/windows/microsoft-simplified-chinese-ime-9b962a3b-2fa4-4f37-811c-b1886320dd72) | No date shown | 2026-12-09 |
| S60 | Microsoft Support, [Microsoft Japanese IME](https://support.microsoft.com/windows/microsoft-japanese-ime-da40471d-6b91-4042-ae8b-713a96476916) | No date shown | 2026-12-09 |
| S61 | Microsoft Support (ja-JP), [Some function keys aren't working the way they did before](https://support.microsoft.com/ja-jp/windows/hardware/input-devices/some-function-keys-aren-t-working-the-way-they-did-before) | Windows 10 2004 and later; no date shown | 2026-12-09 |
| S62 | Apple Support, [How to use the function keys on your Mac](https://support.apple.com/en-us/102439) | Published 2025-12-08 | 2026-12-09 |
| S63 | Apple, VoiceOver User Guide: [General commands](https://support.apple.com/guide/voiceover/cpvokys01/mac), [Keyboard commands](https://support.apple.com/guide/voiceover/vo2681/mac) | Content for macOS 26, selector lists 27; no date shown | 2026-12-09 |
| S64 | Apple, Mac User Guide: [Zoom in on your Mac screen](https://support.apple.com/guide/mac-help/mchl779716b8/mac) | macOS 27 | 2026-12-09 |
| S65 | Apple, Mac User Guide: [Windows keys on a Mac keyboard](https://support.apple.com/guide/mac-help/windows-keys-on-a-mac-keyboard-cpmh0152/mac) | macOS 27 | 2026-12-09 |
| S66 | Apple, MacBook Pro Essentials: [Magic Keyboard for MacBook Pro](https://support.apple.com/en-ae/guide/macbook-pro/apdab672d5e9/mac) | 2026, macOS 27 | 2026-12-09 |
| S67 | Apple, Mac User Guide: [Mouse Keys](https://support.apple.com/guide/mac-help/mh27469/mac) | macOS 27 | 2026-12-09 |
| S68 | GNOME Help, [Useful keyboard shortcuts](https://help.gnome.org/users/gnome-help/stable/shell-keyboard-shortcuts.html) | Branch gnome-51 | 2026-12-09 |
| S69 | GNOME Help, [Set keyboard shortcuts](https://help.gnome.org/users/gnome-help/stable/keyboard-shortcuts-set.html) | Branch gnome-51 | 2026-12-09 |
| S70 | GNOME Help, [Mouse Keys](https://help.gnome.org/users/gnome-help/stable/mouse-mousekeys.html) | Branch gnome-51 | 2026-12-09 |
| S71 | [Orca help](https://help.gnome.org/users/orca/stable/): the Orca modifier, controlling Orca, flat review, mouse, where am I, reading, speech settings, time and date, tables, structural navigation, find, debugging | Branch gnome-51 | 2026-12-09 |
| S72 | KDE documentation, [Common keyboard shortcuts](https://docs.kde.org/stable_kf6/en/khelpcenter/fundamentals/kbd.html) | `stable_kf6`; no revision shown | 2026-12-09 |
| S73 | KDE documentation, [Accessibility](https://docs.kde.org/stable_kf6/en/plasma-desktop/kcontrol/kcmaccess/index.html) | Plasma 6.6, 2026-05-10 | 2026-12-09 |
| S74 | KDE documentation, [Plasma shortcuts](https://docs.kde.org/stable_kf6/en/plasma-desktop/plasma-desktop/shortcuts.html) | No revision shown | 2026-12-09 |
| S75 | KDE [bug 508187](https://bugs.kde.org/show_bug.cgi?id=508187) and KWin [commit ef387180](https://invent.kde.org/plasma/kwin/-/commit/ef387180c57687936c2ce071a6606f0fc049db8e) | 2026-01-22; fixed in 6.7.0, picked into 6.6 | 2026-12-09 |
| S76 | KDE [bug 514985](https://bugs.kde.org/show_bug.cgi?id=514985) | Resolved as later on 2026-11-14, for Plasma 7.0 | 2026-12-09 |
| S77 | KDE, [announcements](https://kde.org/announcements/) | Plasma 6.8.4, 2026-12-01 | 2026-12-09 |
| S78 | NV Access, [NVDA Commands Quick Reference](https://download.nvaccess.org/documentation/keyCommands.html) | NVDA 2026.3.2 | 2026-12-09 |
| S79 | NV Access, [NVDA User Guide](https://download.nvaccess.org/documentation/userGuide.html) | NVDA 2026.3.2; first 100 000 characters read | 2026-12-09 |
| S80 | Freedom Scientific, [JAWS hotkeys](https://www.freedomscientific.com/training/jaws/hotkeys/) | No version shown; the current release is JAWS 2027 (November 2026) | 2026-12-09 |
| S81 | Freedom Scientific, [JAWS keystrokes](https://support.freedomscientific.com/content/html/jawshq/JAWS-Keystrokes.html) | Last revised 2013-09-12; a cross-check only | 2026-12-09 |
| S82 | docs.rs, winit [`KeyCode`](https://docs.rs/winit/latest/winit/keyboard/enum.KeyCode.html), [`NamedKey`](https://docs.rs/winit/latest/winit/keyboard/enum.NamedKey.html), [`WindowEvent`](https://docs.rs/winit/latest/winit/event/enum.WindowEvent.html) | 0.30.13, latest stable | 2026-12-09 |
| S83 | docs.rs, [winit 0.31.0-beta.5 `KeyCode`](https://docs.rs/winit/0.31.0-beta.5/winit/keyboard/enum.KeyCode.html) | Pre-release | 2026-12-09 |
| S84 | Lenovo, [ThinkPad T14s Gen 4 user guide: keyboard shortcuts](https://download.lenovo.com/pccbbs/pubs/t14s_gen4/ug/html_en/en/Use_the_keyboard_shortcuts.html) | No date shown | 2026-12-09 |
| S85 | Google, [Chrome keyboard shortcuts](https://support.google.com/chrome/answer/157179?hl=en) | No date shown | 2026-12-09 |
