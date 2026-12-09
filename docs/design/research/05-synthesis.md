# Synthesis

> **Doc type:** Living reference — current. Last reviewed: 2026-12-09.

Part 05 of the research of R-UI-22 (ADR-0012 rule 2). It collects parts 01 to 04 into the rules
that version 1 of the design system (R-UI-23) starts from, and into the questions that need
@greluc before or with it. It is not the design system: a rule here names what the design system
must settle, and the design system settles it with values, components and patterns. Each rule
points to the part and section that holds its findings and sources; a rule that rests on an
**unverified** finding says so.

## 1. What the research settles

- **Everything Spurwerk draws is custom.** WCAG2ICT exempts what the platform software provides;
  egui draws every widget, tooltip and canvas itself, so no exemption applies, and the conformance
  target of O-36 turns into concrete demands on tokens, components, patterns and tests (01 §1,
  §2.3).
- **The canvases carry the weight.** The plan canvas and the control panel meet the target only
  through an accessible alternative that is complete, current and reachable, and through their own
  objects as accessibility nodes (01 §2.4, R-UI-25).
- **The platforms agree more than they differ.** Their conventions differ in keys, labels, button
  order and capitalisation; all but capitalisation adapt cheaply through one platform profile
  (02 §7).
- **Colour has fixed meanings in control work.** Indicator and safety standards give red, yellow,
  green and blue fixed meanings, and none to violet; colour-vision research makes every state need
  a second cue (03 §4, §5; the standards' colour tables are **unverified**).
- **Comparable model railway programs are no model for accessibility.** None documents screen-
  reader support, high contrast or a cue beyond colour for track states, and none keeps a global
  emergency stop in one fixed place (04 §2).
- **Technical design systems share one structure.** Neutral layers, role tokens over a palette, a
  status group apart from the brand or accent, and an accent used sparingly for actions and
  selection (04 §5).

## 2. Rules for version 1 of the design system

### 2.1 Principles

1. **Quiet by default.** Neutral surfaces separated by small steps; saturation and colour go to
   what needs attention or carries meaning (03 §4.1, **unverified**; 04 §5).
2. **Every meaning twice.** No state, status or finding is shown by colour alone; a pattern,
   symbol, label or position carries it as well, in every theme (01 §2.3 SC 1.4.1; 03 §5.3).
3. **Keyboard and screen reader are first-class.** Every function is reachable by keyboard, and
   every object on a canvas by the accessible alternative (01 §2.4; R-UI-3, R-UI-25).
4. **Undo over confirmation, and safety never waits.** Edits are undoable commands; only
   consequential irreversible actions are confirmed, and the emergency stop never is (01 §2.3
   SC 3.3.4; 03 §3.4; R-SAFE-8).
5. **One app with platform-shaped edges.** One design everywhere; keys, labels, menu bar and
   dialog button order come from a platform profile that `ui-kit` reads, so view code never
   branches on the operating system (02 §8).

### 2.2 Design tokens and themes

1. **Layers.** Palette values, role tokens named by role, rank and state, and component tokens for
   one component only (04 §5.1, §5.2; ADR-0010).
2. **Declared contrast pairs.** The token set names which tokens meet: text 4.5:1, large text
   (24 dip, or 18.67 dip bold) 3:1, non-text parts 3:1; the theme check tests every pair in every
   bundled theme (01 §2.3 SC 1.4.3, 1.4.11; R-UI-16).
3. **Status apart from the accent.** Error, warning, success and information are a token group of
   their own; no status or state uses the accent's hue (04 §5.5, §6).
4. **Two accent values per theme.** A fill value behind light text and a text-and-icon value on
   neutral surfaces, both checked for contrast (04 §5.3; 03 §8).
5. **High contrast from a few roles.** The high-contrast themes map every token onto a small set
   of roles; how far they follow the system's own contrast colours is O-78 (02 §6.1, §7.1;
   04 §5.4).
6. **Lengths in logical pixels** that equal the platform's density-independent unit, to be
   confirmed in M0 (01 §1, §8; O-37).
7. **Motion tokens.** Durations of about 100 to 400 ms, none on frequent actions, zero under
   reduced motion; every animated state has a still form, such as a static busy indicator or a
   steady alarm; nothing blinks more than three times per second, and blinking stops within five
   seconds or on acknowledgement (01 §2.3 SC 2.2.2, 2.3.1; 02 §8; 03 §7).
8. **Translucency is optional.** Translucent token colours become opaque when the platform asks
   for reduced transparency (02 §6.1, §8).

### 2.3 Colour and state

1. **Fixed meanings in every view and theme:** red for danger, stop and emergency, yellow for an
   abnormal condition, green for normal, blue for an action required (03 §4.3 to §4.5,
   **unverified** in detail).
2. **Robust red and green.** Every red or green safety token keeps 3:1 lightness contrast to its
   surface and neighbours, and has a shape, pattern or label; the Dark theme is the weakest case
   for red (03 §5.1, §8).
3. **A colour-vision check.** The theme check simulates protan, deutan and tritan vision with
   published matrices and flags state pairs that collapse (03 §5.2; R-UI-16, R-UI-17).
4. **Control-panel states as tokens:** free, occupied, train route, shunting route, flank
   protection, locked, train position and unknown, each with a pattern or symbol; their default
   colours are O-81 (04 §4.5, §6).
5. **Unknown is not occupied.** Missing feedback, a power error or a failed detector has a state
   and symbol of its own (04 §4.6).
6. **Track power by symbol and label,** because red and green are ambiguous for an energised
   state (03 §4.3; 04 §6).
7. **A print style** with its own tokens that meet the contrast and non-colour rules on paper
   (01 §3.3).

### 2.4 The accent colour

@greluc asked whether a dark violet can serve as the accent. The research finds:

- No indicator or safety standard read gives violet a meaning (03 §4.5), and no interlocking
  display found gives it a fixed state; an enthusiast wiki's generic German operating view uses
  violet for the start and destination buttons while a route is entered (04 §4.4).
- At the lineside, violet is restrictive where it occurs: the French violet square orders a stop,
  on sidings and shunting tracks (that use **unverified**), and an older Belgian stop light showed
  violet (**unverified**) (04 §4.4).
- Colour-blind viewers see violet as blue (03 §5.1), and the German conventions draw a set
  shunting route in blue (04 §4.2): the accent and any blue state must differ in lightness and
  shape.
- Carbon reserves purple for an undefined status (04 §5.1), which is one more reason that no
  status or state may share the accent's hue.
- A dark colour reaches high contrast on light surfaces but not on dark ones, so the accent needs
  a lighter value in the dark themes (03 §8; 04 §5.3).

**Result:** a dark violet can be the accent if it marks interaction only (the selected object,
the active tool, the primary action, links) and never a state, a status or a large surface.
Whether it appears on the control panel at all is part of O-81.

### 2.5 Typography

1. **Tabular figures** for every number that changes in place or stands in a column (addresses,
   CVs, speed steps, coordinates, times), a zero distinct from O, and distinct 1, I and l
   (03 §6.1).
2. **A text floor** set as an x-height angle at a stated viewing distance and converted into
   logical pixels; the viewing distance is open (03 §6.1, §9).
3. **The face** is chosen in version 1 from the comparison of 03 §6.2; only the Noto and IBM Plex
   families cover Arabic, Hebrew and CJK, so any other choice makes language packs for those
   scripts bring their own font (04 §7.6, O-28). Bundled fonts need their licence rule (O-82).
4. Whether egui applies OpenType features such as `tnum` is an M0 check (03 §9).

### 2.6 Layout, density and targets

1. **Reflow.** Panels, dialogs, lists and forms work at 320 dip wide with vertical scrolling;
   canvases, data tables and toolbars may scroll in two dimensions (01 §2.3 SC 1.4.10).
2. **Targets.** Pointer targets at least 24 dip, touch surfaces of the control panel and throttles
   at least 40; the emergency stop and track power larger and set apart from edges and other
   controls (01 §2.3 SC 2.5.8; 02 §7, §8).
3. **Density.** A few row sizes on one base unit, dense by default for a desktop workbench
   (04 §5.1, §6).
4. **Titled windows.** Every window and dialog names its purpose and the Project (01 §2.3
   SC 2.4.2).

### 2.7 Keyboard, focus and pointer

1. **One focus ring** from tokens, two-tone, distinct from selection, on every focusable element
   and canvas object, never fully covered (01 §2.3 SC 2.4.7, 2.4.11; 02 §7, §8).
2. **Shortcuts** use the logical modifier and the standard bindings, avoid every key a platform or
   assistive technology reserves, act as single characters only while their panel has focus, and
   can be remapped; the key map is data that the guide and the gallery list (01 §2.3 SC 2.1.4;
   02 §7, §8; 04 §6).
3. **Panels** are named regions, cycled with F6 and Shift+F6 (02 §7, §8).
4. **Escape** cancels the innermost transient state and never commits; on a canvas it drops the
   tool, then the selection (02 §7; 04 §6).
5. **Pointer input** acts on release and cancels when the pointer leaves; every drag, pinch and
   modifier-click has a single-pointer, sequential alternative and an exact numeric entry
   (01 §2.3 SC 2.5.1, 2.5.2, 2.5.7; 03 §8).
6. **Context menus** open by secondary click, long press, the Menu key and Shift+F10, and every
   item is also reachable elsewhere (02 §7, §8).

### 2.8 Components and patterns

1. **Dialogs** place buttons by role per platform, make only a safe, likely action the default,
   map Escape to cancel and label buttons with specific verbs (02 §7.1, §8).
2. **Tooltips** appear on hover and keyboard focus, can be dismissed with Escape and hovered, stay
   until dismissed and never carry essential information (01 §2.3 SC 1.4.13; 02 §7).
3. **Forms** have visible labels with units, errors in text next to their cause with the fix, and
   pre-filled multi-step flows; credential fields accept paste (01 §2.3 SC 3.3.1 to 3.3.8).
4. **Announcements** use live nodes, assertive for the emergency stop and a short circuit and
   polite otherwise, summarised under load (01 §2.3 SC 4.1.3; 02 §6.2; R-UI-24).
5. **Faults behave like alarms** with a priority, a defined response and a summary; plan findings
   look different (03 §4.2).
6. **Notifications** are in-app first; a safety event never depends on a system notification
   (02 §7, §8).
7. **Tool modes** are visible in the tool, the cursor and a status label; snap targets show
   before release (03 §3, §8).
8. **Disclosure** has at most two levels in the inspector and in dialogs (03 §3.5).
9. **Menu bar.** The global menu bar on macOS, a menu bar in the window on Windows and Linux,
   with every command in it; on GNOME this is a stated gap-fill (02 §7.1, O-36).
10. **Settings** apply at once; the theme follows the system by default, and light and dark can be
    chosen as Windows and GNOME expect, although Apple advises against an app's own appearance
    setting (02 §8; R-UI-10).

### 2.9 Canvases and the accessible alternative

1. Every canvas object is an accessibility node with a role, a name from its article and ID, its
   states and the actions assistive technology can perform; the design system holds a
   role-mapping table for the domain objects (01 §2.4, §3.4).
2. AccessKit maps its Canvas role to an image on Windows and macOS, so the container role for
   canvas objects is chosen in the M0 spike (02 §6.2, O-37).
3. The object list and the inspector carry every piece of information and every function of the
   canvases and stay current (01 §2.4, §3.4).

### 2.10 Operation and safety

1. **The emergency stop** sits in the same place in every workspace and window, is never covered,
   needs no confirmation and has a non-character shortcut that no assistive technology reserves;
   how it looks and when it fires is O-80 (01 §2.3 SC 2.1.4, 2.5.2; 04 §6; R-SAFE-8, R-SAFE-10).
2. **The live backend is always visible:** every operating view shows by symbol and label whether
   it drives real hardware or the virtual layout (03 §3.2, §8).
3. **Editing and operating differ** visibly on the control panel (04 §6).
4. **Focus never sends a hardware command,** and throttles have a documented, editable key map
   (01 §2.3 SC 3.2.1; 04 §6).

### 2.11 Writing style

Active voice, verbs on buttons, the unit in the label, errors with their fix, the ellipsis only
where more input follows, no reference by colour, shape or position alone, link texts that name
their target, and the label and accessible name from one Fluent message; capitalisation is O-79
(01 §2.3 SC 1.3.3, 2.4.4, 2.5.3; 02 §7, §8; R-L10N-1).

### 2.12 Documents and web pages

1. Export dialogs ask for title, language and text alternatives, and the PDF check offers a fix
   per problem (01 §3.2, §3.3; ADR-0013).
2. The token source can be exported to CSS for the web pages, which meet the set-based criteria,
   text spacing and full reflow, and never override the user's own colour and text settings
   (01 §3.6).
3. One Help location in the app and on every web page links to the guide's chapter
   "Accessibility" (01 §3.5; R-DOC-9).

## 3. Questions for @greluc

Each is registered in [`open-points.md`](../../open-points.md). @greluc decided all five on
2026-12-09; the outcomes are in the register and in the [design system](../system/README.md).

| Point | Question | From |
|---|---|---|
| O-78 | How the app follows the platform's accessibility settings: Windows contrast themes hand the app the user's own colours while R-UI-10 and ADR-0010 rule 5 switch to a bundled theme; Windows allows text scaling to 225 % and GNOME to 300 % while R-UI-4 stops at 200 %; EN 301 549 11.7 names more settings than R-UI-26 and lets the app keep values of its own as long as one mode follows the platform | 01 §3.4, §8; 02 §6.1, §9 |
| O-79 | Capitalisation of UI texts: sentence case everywhere, a stated deviation from macOS and GNOME, or casing per platform | 02 §7.1, §9 |
| O-80 | The emergency-stop control: whether it fires on press (an essential exception under SC 2.5.2), its default shortcut, whether it borrows red on yellow from machinery although the software is no safety device (R-SAFE-6), and its symbol | 01 §8; 03 §4.4, §9 |
| O-81 | Default colours of the control-panel states (German conventions, a neutral set or regional sets) and whether the accent appears on the control panel at all | 04 §4, §7 |
| O-82 | Bundled fonts: their row in the register of cleared sources (06 §7) and a rule in ADR-0004 for fonts under the SIL Open Font Licence | 03 §6.2, §9 |

Smaller questions that version 1 answers itself, or with @greluc in its review: the canvas
navigation scheme (02 §9), whether Linux detects KDE (02 §9), the viewing distance of the text
floor (03 §9), whether CV writes are confirmed one by one or per batch (01 §8), and which channel
gives accessibility support under EN 301 549 clause 12 (01 §8).

## 4. Checks for the M0 spike

- Whether egui's logical pixel equals the platform's unit on each platform (01 §8).
- What AccessKit carries in practice: language, actions, value changes, table semantics,
  relations, announcements and the container role of canvas objects (01 §8; 02 §9; O-37).
- What eframe reports of high contrast, reduced motion and text scale (02 §9; O-34).
- OpenType features in egui (03 §9), a native macOS menu bar and access keys (02 §9).

## 5. What stays unverified

- The colour and display rules of the paywalled standards (ISA-101, ISO 11064, IEC 60073,
  IEC 60204-1, ISO 13850, ISO 3864-1) and the principles of ISO 9241-110 (03 §4, §9; 01 §4).
- The display colours of prototype interlockings, for which no public rule was found (04 §4, §7).
- Some platform facts, listed in 02 §9.
- Documents that would close these gaps are downloads, each needing @greluc's yes; parts 03 and 04
  name them.
