# Comparable tools and design systems

> **Doc type:** Living reference — current. Last reviewed: 2026-12-09.

Part 04 of the research of R-UI-22 (ADR-0012 rule 2): how model railway programs, technical
open-source applications and railway interlocking displays present the tasks Spurwerk shares with
them, and how three technical design systems build their tokens, themes and states. Method and
citation format: [README](README.md). The programs' features are inventoried in
[02](../../plan/02-tool-survey.md) and not repeated; this part looks only at UI and interaction
patterns. The owner's direction for the look (simple, clear and technical, flat, without
decoration, one dark violet as a sparing accent) frames the implications in §6.

## 1. Scope and reading

- **What was read.** Public manuals, help pages, release notes and repository files at each
  publisher, on 2026-12-08, and checked again on 2026-12-09. No program was installed or run,
  nothing was downloaded, and no PDF or Word file was opened; the files that would settle an open
  point are named in §7.
- **Third-party material.** AnyRail, LiveRail, iTrain and TrainController were read only in their
  public documentation (ADR-0004). JMRI is GPL-2.0-only: its help pages were read and paraphrased,
  nothing of its code, data, text or images is taken over (ADR-0004 rule 2). For every source:
  patterns in our own words, no wording beyond a few words, no images.
- **Unreachable sources.** The Rocrail wiki, the FreeCAD wiki, Inkscape's keyboard reference and
  Légifrance refused automated reading on both days (the French order was read on Ineris' AIDA
  portal instead); the TrainController vendor page returned no content. What rests on them is
  **unverified**, as is every railway display colour in §4 that no regulation names (§4.1);
  Wikipedia is only a pointer.

## 2. Model railway programs

### 2.1 XTrackCAD

Current release 5.3.1 HS1; 5.4.0 exists as a test source package of 2026-11-11 (S2).

- **Workbench.** One window: menu bar, toolbar, the Hot Bar (a scrolling strip of the library's
  turnouts and structures), the canvas with rulers, and a status bar with scale, track count,
  cursor position and, during some commands, fields for exact values; a separate map window shows
  the whole layout and moves the view (S1).
- **Placing track.** A piece picked in the Hot Bar is drawn in blue while it can still move, snaps
  when dragged near a free endpoint and is fixed with the Space bar; Shift and a click turn a curve
  the other way first. Ends may lie side by side unjoined until a command or magnetic snap joins
  them (S1).
- **Keyboard.** Ctrl-based shortcuts grouped by menu; Ctrl+Shift and the arrows move the
  selection, Escape deselects, Page Up and Page Down zoom, the arrows pan (S1).
- **Colours and accessibility.** The pages read name neither (S1); 02 §1.1 records an exception
  colour for violations.

### 2.2 JMRI

Production release 5.16 of 2026-07-16; test releases 5.17.7 of 2026-12-06 and 5.19.1 of
2026-11-15 (S8). The Layout Editor and the Control Panel Editor are closest to Spurwerk's plan
canvas and control panel.

- **Edit and operate.** Both editors separate an edit mode from an operating mode (S3, S4). In the
  Layout Editor, edit mode shows the toolbar and connection points and enables popup menus, and in
  operation a click throws a turnout; its toolbar sits on any edge of the panel or floats as a
  tabbed toolbox with zoom and cursor coordinates (S3).
- **Drawing track.** Items are placed with Shift and a click; a track segment is drawn by
  Shift-dragging between connection points, coloured red when free, yellow when partly and green
  when fully connected. An unknown turnout is drawn with both legs or a question mark, an
  inconsistent one with neither leg or a cross. Undo, redo, arrow keys and Delete act on the
  selection (S3). The Control Panel Editor places items by dragging them from a palette with one
  tab per item type (S4).
- **Occupancy colours.** In the Layout Editor each block has its own occupied and unoccupied
  colour and an alternate one for blocks allocated but free (S3). The indicator track of the
  Control Panel Editor has fixed states: occupied yellow, allocated to a warrant green, train
  position blue, not in use (unknown or out of service) grey, power error red, and clear without a
  stated colour; the only other cue is an optional train name on track that a train under a warrant
  occupies (S5).
- **Throttle.** Three resizable parts: address (number or roster entry); control (speed-step mode,
  slider, forward and reverse, an emergency stop button, and idle, which slows to zero with the
  decoder's momentum); functions (one button each, latching by default, momentary on request). The
  slider runs 0 to 100 with direction buttons, or through zero from reverse to forward; the help
  warns that a click near it can start or reverse a locomotive unexpectedly (S6).
- **Throttle keyboard.** An editable key map: speed by keypad keys or arrows, larger steps by Page
  Up and Page Down, direction by the up and down arrows, idle by Space, stop by Escape, functions by
  keypad digits with modifiers, single letters to focus a part. No listed key stops every throttle
  (S6).
- **Emergency stop and track power.** One emergency stop per throttle; an optional throttle toolbar
  adds "stop all" and a power button whose icon is green for on, red for off and yellow for unknown
  (S6). A separate power window has on, off and, where supported, idle per connection (S7).
- **Accessibility.** No help page read mentions screen readers (S3 to S7); whether JMRI's windows
  reach screen readers is **unverified**.

### 2.3 AnyRail

Version 7.24.0 of December 2026, Windows only (S10, 02 §1.4).

- **Workbench.** A ribbon, a quick-access toolbar, context tabs that appear for the selected kind of
  item and glow green, and a right-click menu with commonly used functions (S9).
- **Placing track.** R and Shift+R rotate by 90°; Shift and a click append a piece to the last one,
  T turns that piece round so its next endpoint connects, and M moves it to the next free endpoint
  of the piece it joins; Escape clears the selection. The view moves by mouse only (wheel,
  modifiers, right-drag); no keys for panning, zooming or moving between pieces are listed (S9).
- **Display and accessibility.** Track as centre line, rails, detailed with sleepers, or centre line
  with roadbed; blue dots mark the endpoints about to connect and a red diamond an inaccurate
  connection; no accessibility chapter in the pages read (S9).

### 2.4 LiveRail

Version 2.2.0 of December 2026 (S13).

- **Workbench.** Every stage has the same frame: a band of six stages across the top with a
  progress line under each, a tool row, the stage's parts on the left, the board in real
  millimetres, a collapsible pane on the right for the selected item, and a status line with zoom,
  pointer position and board size (S11).
- **Placing track.** Pick a part and click; Shift keeps it in hand, each new piece joins the end of
  the last, and Escape or a right-click puts it away (S11). Flex track takes two clicks and locks to
  45° and 90°; track crossing without enough clearance gets red dots; parallel track shows a faded
  preview (S12).
- **Colours.** The positive rail red and the negative blue, amber where only one rail is fed, unfed
  track grey, fully fed track green in the Top and Basic views; a short circuit gets a warning
  triangle where it arises (S11, S12).
- **Throttle and power.** The simulator's DCC handset has address entry, a speed slider and a lit
  forward indicator, and the simulator has a power on and off switch (S11). Panel parts since
  2.2.0 include a master power button (S13); no page read names an emergency stop (§7).
- **Settings.** Light and dark switch, UI size 80 to 200 % (also Ctrl with plus, minus, zero),
  units, grade format, grid; Escape as the general way back; no high-contrast, colour-vision or
  reduced-motion setting (S11).

### 2.5 iTrain, Rocrail and TrainController

- **iTrain** 6.0.5 of 2026-11-23; its manuals are PDFs and were not read (S14). Locomotives and
  trains are listed beside the switchboard (the track diagram); an overview shows large layouts
  whole, further views have tabs or go to second screens; a click switches a turnout or signal, one
  click sets a route, a double-click opens properties. Digit keys set speed in steps of 10 km/h,
  Shift extends the range, letter keys switch functions. Block colours, emergency stop, track power
  and accessibility are not on the HTML pages (S14).
- **Rocrail** refused automated access (S15); the **TrainController** vendor page returned no
  content (S16), and the product is discontinued (02 §3). Their UI is **unverified** here.

### 2.6 Patterns across the programs

| Task | XTrackCAD | JMRI | AnyRail | LiveRail | iTrain |
|---|---|---|---|---|---|
| Workbench | Menu, toolbar, parts strip, canvas, map window, status bar with value fields | One window per editor or tool; toolbar on any edge or floating | Ribbon with context tabs, quick-access toolbar, popup menu | Stage band, tools row, parts list, board, selection pane, status line | Vehicle list beside the switchboard; extra views on other screens |
| Placing track | Pick, snap to a free endpoint, fix with Space | Shift-drag between connection points | Click or drag; keys join to the next endpoint | Pick and click; Shift keeps the part in hand | – |
| Panel states | – | Per-block colours; indicator track occupied yellow, allocated green, train blue, not in use grey, power error red | – | Rails red and blue, one rail fed amber, unfed grey, short circuit triangle | Not on HTML pages |
| Emergency stop, track power | – | Per throttle; optional stop all and power icon green, red or yellow | – | Power switch in the simulator; master power button on panels | Not on HTML pages |
| Accessibility | None documented | Throttle key map only | None documented | UI size 80–200 %; light and dark | Keyboard driving only |

Findings:

1. No program documents screen-reader support or high contrast; second cues for states are rare
   (JMRI's turnout question mark or cross and optional train name, LiveRail's short-circuit
   triangle). R-UI-24 and R-UI-25 have no model among them.
2. Model programs depart from the prototype's colours: JMRI shows occupied track yellow where the
   sources of §4 agree on red, and uses one red for "power off" and for a power error on track.
3. No program read keeps a global emergency stop in one fixed, always visible place; JMRI's is per
   throttle, with "stop all" only in an optional toolbar.
4. Pick and snap with keys to fix, rotate or join to the next free endpoint is common (XTrackCAD,
   AnyRail, LiveRail), and edit and operate are two states of one panel (JMRI).

## 3. Technical open-source applications

- **KiCad** 10.0 (S17). Top toolbar for file, zoom, edit and the active layer; left toolbar for
  display options; right toolbar for tools, related tools grouped in palettes opened by a long
  press; a properties panel; an appearance panel with tabs for layers, object types and nets that
  also saves presets and viewports; a selection filter by object type; a status bar and a message
  panel describing the selection (S17). A tool stays active until another is chosen or Escape is
  pressed; Escape returns to the selection tool, a second Escape clears the selection, and the
  right-click menu depends on selection and tool. Ctrl+F1 lists the hotkeys; any action can get
  one, and the map is an importable file. Layer colours change through user colour themes;
  inactive layers can be dimmed or hidden (S17). The manual has no accessibility section (S17); on
  the developer list in June 2026 the lead developer named standard menus and dialogs and better
  contrast as the work so far, and asked for a written proposal before any code (S18).
- **FreeCAD** 1.1 of 2026-03-24, current patch 1.1.3 of 2026-07-25 (S19). 1.1 added a theme editor
  with theme tokens for its style sheets, shortcut hints in the status bar and a search in the
  preferences (S19). The wiki on its interface refused automated access (S20); its workbench
  layout is **unverified** here, and no accessibility statement was found (S19).
- **Inkscape** 1.4.4 of 2026-05-06 (S21). Its default key map binds tools to single letters, most
  also to a function key, rotation to the bracket keys and scaling to the comma and full-stop keys
  (with modifiers for other steps), the command palette to the question mark and deselection to
  Escape (S22). The keyboard reference refused automated access (S23); arrow-key use on the canvas
  and the accessibility state are **unverified**.

Findings:

1. Tool modes with Escape as the one way back, a context menu by tool and selection, and a
   properties panel for the selection are shared by KiCad and LiveRail.
2. Single-key tools (Inkscape) and a complete, editable key map kept as a file (KiCad, JMRI
   throttles) are the established keyboard answer for canvas applications.
3. Colour themes are user files over named entries (KiCad, FreeCAD 1.1 tokens), the shape of
   ADR-0010's theme packs; dimming the inactive (KiCad) focuses a dense view without decoration.
4. None of the three documents screen-reader access to its canvas; R-UI-25 cannot borrow a
   solution here.

## 4. Interlocking and railway control displays

### 4.1 What could be read

- **Germany.** Operating rules for screen interlockings (ESTW) are internal guidelines of the
  infrastructure manager; no public text was found, so the rule that sets display colours is
  **unverified**. The Eisenbahn-Signalordnung on the federal law portal (last amended 2015-08-31)
  covers lineside signals; its published text names blue only for a catenary sign and no violet,
  but names no red or green light either, so it does not carry the whole signal catalogue (S26).
- **United Kingdom.** RSSB lists GKRT0025 "Signalling Control and Display Systems", issue 1; the
  catalogue page shows no status, date or content, and the document was not read (S30). A 2003 IRSE
  paper reports that UK standards then left alarms and visual coding of VDU signalling to designers,
  and describes adding human-factors rules (S31). No other openly published operator display
  standard was found; lineside signal rules were checked only for violet (§4.4).

### 4.2 German and Swiss-modelled displays

- **Relay panels.** States are shown by lamps of several colours; signal symbols repeat the aspect
  (red stop, green proceed, white for shunting and substitute aspects, flashing for substitute
  aspects and readiness), and buttons are colour-coded by kind (S27, pointer). Training material
  found by search describes yellow-lit track sections as a positive indication that they are free
  (PDF, not read; **unverified**).
- **Screen interlockings.** The screen diagram follows the relay panel, more coarsely, and must be
  "signal-safe": operators may rely on it, and an image the computers cannot confirm blinks. A
  magnified view (Lupe) and an area overview exist; routes are entered as start and destination by
  keyboard, tablet or mouse (S25, pointer).
- **Colours.** Simulator and enthusiast sources agree on red for occupied track (S28, S29), green
  for a set train route and blue for a set shunting route (S24, S28, S29); they differ on free
  track (yellow in S28, white in S29) and flank protection (yellow in S24, turquoise in S29, a
  source modelled on Swiss interlockings). A locked element has a red background behind its
  label, and the start and destination buttons turn violet while a route is entered (S24). All
  **unverified** as prototype rules.

### 4.3 UK VDU displays

A simulator of UK panels shows unoccupied track grey, occupied track red, and a failed track circuit
red like an occupied one, without saying whether this is the prototype's rule (S32); a set route in
white appears only in secondary sources found by search (**unverified**). IECC workstations show the
control area on screens and set routes by trackerball and buttons (S33, pointer).

### 4.4 Violet and purple

- **France.** Article 102 of annex VII (ground signals, protection signals) of the order of 19 March
  2012 for the national network defines the violet square as an order to stop before the signal
  (S34). That it serves sidings and shunting tracks rests on a pointer (S35, **unverified**).
- **Belgium.** An older form of the small stop signal showed a purple light where the newer shows
  red (S36, pointer without a source; **unverified**).
- **Switzerland.** Search results from the Swiss operating rules R 300.2, editions 2024 and 2025,
  name violet as the signal colour for piggyback trains; the Word file was not read (S37,
  **unverified**).
- **Germany.** No violet signal or display colour was found in a primary source (S26).
- **Displays.** The only display use found is an enthusiast wiki's generic operating view, where
  violet marks the start and destination buttons chosen while a route is entered (S24). No source
  gives violet a fixed meaning for a track state, route, protection or fault.

### 4.5 Colour meanings side by side

| State | Generic and German ESTW (S24, S28) | Swiss-modelled ESTW (S29) | UK simulator (S32) | JMRI indicator track (S5) |
|---|---|---|---|---|
| Free, no route | Yellow (S28) | White | Grey | Clear, colour not stated |
| Occupied | Red (S28) | Red | Red | Yellow |
| Train route set | Green | Green | Not stated; white in secondary sources (**unverified**) | Green (allocated) |
| Shunting route set | Blue | Blue | – | – |
| Flank protection | Yellow (S24) | Turquoise | – | – |
| Train position | – | – | – | Blue |
| Locked | Red background on the label (S24) | – | – | – |
| Fault or unknown | Unsafe image blinks (S25) | – | Failed track circuit red, like occupied | Power error red; not in use grey |
| Route being entered | Violet start and destination buttons (S24) | – | – | – |

### 4.6 Findings

1. Red for occupied, green for a train route and blue for a shunting route recur in the German and
   Swiss-modelled sources, with free track neutral. No public regulation backs them, but users who
   know interlockings will expect them.
2. Conventions differ by country and between prototype and model programs; one fixed set suits only
   some users, so the colours belong in theme tokens.
3. Violet has no fixed meaning on any display found, and its lineside meanings are restrictive
   (a stop signal in France, an old Belgian stop light). A dark violet accent is free on the
   control panel as long as it carries no state; it must never mean "proceed" or "route set".
4. The prototype marks an image it cannot trust, while the UK simulator draws a failed track circuit
   like occupancy: Spurwerk needs a distinct "unknown or fault" state.
5. Blinking carries meaning on prototype panels, which runs into WCAG's limit on blinking content
   (part 01, §8 question 9).

## 5. Technical design systems

### 5.1 IBM Carbon

Release v11.122.1 of 2026-12-03, licence Apache-2.0 (S43).

- **Tokens.** Palette colours (Gray 10, Blue 60 …) sit under core tokens named by category, role
  and state (background, layer, field, border, text, link, icon, support, focus, interactive);
  component tokens serve one component only. Layers nest, each a container on the one below with
  hover, active and selected variants, and fields and subtle borders follow their layer (S38).
- **Themes.** White and Gray 10 (light), Gray 90 and Gray 100 (dark); roles stay, values change,
  and products may override or add tokens; no high-contrast theme (S39). Nested layers take white
  and Gray 10 in turn in the light themes and go one step lighter per level in the dark ones (S40).
- **Colour role.** Neutral greys dominate and separate zones by small value steps; one blue family
  is the action colour, other colours are used sparingly (S40).
- **Status.** A support group of its own: error red, success green, warning yellow, information
  blue, major caution orange, minor caution yellow, undefined purple (S38). The status pattern
  reserves purple for outliers and undefined states and grey for drafts, ranks attention in three
  levels, and asks for at least two of colour, shape and symbol and 3:1 between indicators and
  against the background (S41).
- **Focus.** A 2 px border from a focus token, blue on light and white on dark themes, with an inset
  border where needed for 3:1 (S40).
- **Density and tables.** Rows of 24, 32, 40 (default), 48 or 64 px, one size per layout, with
  header, toolbar and pagination following it; optional zebra stripes, hover on every row, a
  toolbar of at most five table-wide actions, a batch-action bar on selection, three-state sorting,
  expandable rows and skeleton rows while loading (S42).

### 5.2 Microsoft Fluent 2

`@fluentui/react-components` 9.75.3, licence MIT; fonts and icons under separate terms (S49).

- **Tokens.** Global tokens hold raw values; alias tokens give them meaning (S44). Aliases are named
  by role, rank and state: neutral foreground 1 to 5 and background 1 to 8, brand background with
  hover and pressed, two focus strokes, spacing from none to XXXL, font sizes on base and hero
  ramps, stroke widths from thin to thickest (S48).
- **Themes.** Light, dark and high contrast, plus brand variants (S44); the high-contrast theme maps
  status colours onto three roles, canvas, canvas text and highlight (S48).
- **Colour role.** Neutral, shared and brand palettes. The brand colour marks buttons, calls to
  action and selected states and should not fill large surfaces; shared colours carry status (red
  danger, yellow caution, green positive) and never decorate (S45).
- **Status.** Status tokens for danger, warning and success only. The palette tokens fall into a
  status group (red, green, dark orange, yellow, berry, marigold, light green) and a persona group
  that holds purple, grape, lavender and the other hues (S48).
- **Focus.** Focus keeps the control's colour and thickens its outline (S45); the two focus strokes
  are white and black in the light theme (S48), an inner and outer ring by inference
  (**unverified**).
- **Density and accessibility.** A 4 px base unit, spacing from 0 to 56 px, no named density modes
  (S46); 4.5:1 for text, 3:1 for large text and non-text parts, focus kept when a temporary surface
  closes, focus order left to right and top to bottom (S47).

### 5.3 GNOME libadwaita

Version 1.10.0 (S50 to S52), licence LGPL version 2.1 per its `COPYING` (S53).

- **Tokens.** Named colours as CSS variables for surfaces (window, view, header bar, sidebar, card,
  popover, dialog), the accent, four status colours and the GNOME palette; derived helper variables
  must not be overridden (S50).
- **Themes.** Light and dark by a colour scheme the app may prefer or force; high contrast follows
  the system, cannot be switched off by the app and combines with dark; extra style sheets for dark,
  high contrast and both (S51). High contrast raises border opacity from 15 to 50 % and dim opacity
  from 55 to 90 % (S50).
- **Accent.** The system accent by default, from nine presets including purple, which an app may
  override (S50, S51). Each accent has a background value and a separate "standalone" value for
  text and icons on neutral surfaces, darker in light and lighter in dark, derived by clamping its
  Oklab lightness; an override of the one must override the other too. The accent marks what is
  important, interactive or active, never large surfaces or many items in a view (S50).
- **Status.** Destructive, success, warning and error, each with background and standalone values;
  error and destructive share theirs (S50). Style classes apply them, also to entries for
  validation (S52).
- **Density and focus.** No global density setting (toolbars use 6 px spacing, a compact style only
  for status pages); boxed lists and sidebars but no data-table style; no focus-ring description
  (S52). The style manager reports colour scheme, high contrast, accent and the document and
  monospace fonts, not reduced motion (S51).

### 5.4 Side by side

| Aspect | Carbon | Fluent 2 | libadwaita |
|---|---|---|---|
| Layers | Palette, role tokens, component tokens | Global and alias tokens | Named variables, derived helpers |
| Themes | Two light, two dark, overridable | Light, dark, high contrast, brand variants | Light, dark, high contrast, combinable |
| High contrast | None | Mapped onto three contrast roles | Owned by the system; opacities raised |
| Brand or accent | One blue family for actions | Actions and selection, never large surfaces | System accent, never large surfaces; separate text value |
| Status | Seven support tokens, purple for undefined | Danger, warning, success | Destructive, success, warning, error |
| Focus | 2 px token border, inset for contrast | Thicker outline, two focus tokens | Not documented |
| Density | Five table row sizes | 4 px ramp, no modes | Fixed spacing, no modes |
| Licence | Apache-2.0 | MIT, assets separate | LGPL 2.1 |

### 5.5 Findings

1. All three keep status colours in a group of their own, apart from the brand or accent, and two
   reserve the accent for actions and selection, never large surfaces: the owner's sparing violet
   is the established pattern.
2. Carbon gives purple to "undefined" status and Fluent puts berry in its status palette; with a
   violet accent, no Spurwerk status or state may be purple, or the accent reads as a state.
3. libadwaita shows that an accent needs two values per theme: a fill behind light text, and a text
   and icon colour with enough contrast on every surface.
4. High contrast is a small set of roles (Fluent) or owned by the system (libadwaita); Carbon has
   none. Both models fit R-UI-10 and R-UI-26.
5. The design system takes patterns, not code, values or assets (ADR-0004 rule 3); copied values
   would need a row in 06 §7 under the licences above.

## 6. Implications for the design system

1. **Accent for interaction only.** The dark violet marks focus, the selected object, the active
   tool and the one primary action, never a state, a status or a large surface (R-UI-14, R-UI-23).
2. **Two accent values per theme.** The accent token has a fill and a text-and-icon value, each
   checked for contrast on every bundled theme's surfaces (R-UI-10, R-UI-16).
3. **Status apart from the accent.** Error, warning, success and information are a token group of
   their own, and no status or state is violet or purple (R-UI-14, R-UI-16).
4. **Control-panel states as tokens.** Free, occupied, train route, shunting route, flank
   protection, locked, train position and unknown are tokens with a pattern or symbol each, their
   defaults after the German conventions of §4 (R-UI-5, R-UI-14, R-UI-19).
5. **Unknown is not occupied.** Missing feedback, a power error or a failed detector gets its own
   symbol and is never drawn like occupancy (R-UI-5, R-UI-16, R-UI-24).
6. **Blinking never alone.** A state the prototype shows by blinking also has a symbol or text, and
   blinking can be stopped (R-UI-5, R-UI-24, R-UI-26).
7. **Fixed places for the safety controls.** The emergency stop is visible in the same place in
   every workspace and window, and track power shows its state by symbol and text, not only green
   and red (R-UI-3, R-UI-16, R-UI-23).
8. **Throttle key map.** Throttles get a documented key map for speed, direction, stop, functions
   and focus between their parts, editable like every shortcut (R-UI-3, R-UI-23).
9. **Tool modes with one way back.** Canvas tools are modes; Escape drops the tool, then the
   selection; the context menu depends on tool and selection; keys fix, rotate and join a track
   piece to the next free endpoint (R-UI-3, R-UI-23, R-UI-25).
10. **Key map as data.** The app lists its shortcuts and exports them as a file for the user guide
    and the gallery (R-UI-3, R-UI-17).
11. **Neutral layers, dimming, one density scale.** Surfaces separate by small steps of neutral
    tokens, inactive objects are dimmed by one token, and tables and lists use a few row sizes on
    one base unit, dense by default (R-UI-4, R-UI-6, R-UI-14, R-UI-23).
12. **High contrast from few roles.** The high-contrast themes map every token onto a small set of
    roles and follow the system setting (R-UI-10, R-UI-16, R-UI-26).
13. **Edit and operate apart, a second cue everywhere.** The control panel has an editing and an
    operating state, and every state on both canvases carries a pattern, symbol or label (R-UI-5,
    R-UI-23, R-UI-25).

## 7. Open questions

1. **Default control-panel colours.** German ESTW conventions as default, a neutral set, or
   regional sets (Germany, Switzerland, United Kingdom) as bundled token sets? For @greluc.
2. **Violet on the control panel.** Given the restrictive lineside meanings (§4.4), is violet kept
   off the control panel entirely, or only off its states? For @greluc.
3. **Prototype rules.** The colours of §4 need a primary source before they are called faithful to
   the prototype. Candidates, not fetched: RSSB GKRT0025 and the older British Rail specification
   BR 1878 (rssb.co.uk); the sample of the DB textbook "Elektronische Stellwerke bedienen"
   (bahn-fachverlag.de); the ESTW Simulator manual (estw-simulator.de); ESTW lecture notes of TU
   Dresden. Fetching them needs @greluc's yes.
4. **Sources to read by hand.** The Swiss R 300.2 (Word file), the railway-technical.com page on UK
   route signalling (certificate error), the Rocrail wiki, the FreeCAD wiki, Inkscape's keyboard
   reference and the iTrain 6 manual (PDF).
5. **LiveRail's emergency stop.** 02 §1.2 lists an emergency stop among the panel parts; the 2.2.0
   notes name a master power button, and neither the features page, the home page nor the wiki
   names an emergency stop, so 02 needs a source or a correction.
6. **Violet and the blue shunting route.** Whether a dark violet accent and a blue shunting route
   stay distinguishable for every colour-vision type is for part 03 and the synthesis.

## 8. Sources

All first read 2026-12-08 and checked again 2026-12-09.

| Ref | Source | Version or edition | Checked |
|---|---|---|---|
| S1 | XTrackCAD project wiki, pages FirstSteps, KeyboardShortcuts, FirstLayout, Concepts, SourceForge, <https://sourceforge.net/p/xtrkcad-fork/wiki/> | No date shown | 2026-12-09 |
| S2 | XTrackCAD files, SourceForge, <https://sourceforge.net/projects/xtrkcad-fork/files/> | 5.3.1 HS1; 5.4.0 source of 2026-11-11 | 2026-12-09 |
| S3 | Layout Editor help, JMRI, <https://www.jmri.org/help/en/package/jmri/jmrit/display/LayoutEditor.shtml> | Help for 5.16 and test releases, notes up to 5.19.2 | 2026-12-09 |
| S4 | Control Panel Editor help, JMRI, <https://www.jmri.org/help/en/package/jmri/jmrit/display/ControlPanelEditor.shtml> | No version shown | 2026-12-09 |
| S5 | Item Palette help, JMRI, <https://www.jmri.org/help/en/package/jmri/jmrit/display/ItemPalette.shtml> | No version shown | 2026-12-09 |
| S6 | Throttle help: Basic Throttle Window, Advanced Throttle Control, Throttle toolbar, JMRI, <https://www.jmri.org/help/en/html/tools/throttle/> | No version shown | 2026-12-09 |
| S7 | Power Control help, JMRI, <https://www.jmri.org/help/en/package/jmri/jmrit/powerpanel/PowerPanelFrame.shtml> | No version shown | 2026-12-09 |
| S8 | Download page, JMRI, <https://www.jmri.org/download/> | 5.16 (2026-07-16); tests 5.17.7 (2026-12-06), 5.19.1 (2026-11-15) | 2026-12-09 |
| S9 | AnyRail online manual, chapters on hotkeys, adding track, moving and connecting track, flip, context tabs and popup menus, track appearance, DRail Software, <https://www.anyrail.com/AR7Docs/en/> | Manual for version 7, no date shown | 2026-12-09 |
| S10 | AnyRail download page, DRail Software, <https://www.anyrail.com/download> | 7.24.0 (December 2026) | 2026-12-09 |
| S11 | LiveRail wiki, pages on the window, keyboard shortcuts, settings, feeding the track and driving a DCC locomotive, <https://liverail.io/wiki/> | No date shown | 2026-12-09 |
| S12 | LiveRail features and home page, <https://liverail.io/features>, <https://liverail.io/> | No version shown | 2026-12-09 |
| S13 | LiveRail releases, <https://liverail.io/releases> | 2.2.0 (December 2026) | 2026-12-09 |
| S14 | iTrain pages background, screenshots and installation, Berros, <http://berros.eu/en/itrain/> | 6.0.5 (2026-11-23) | 2026-12-09 |
| S15 | Rocrail wiki, <https://www.rocrail-wiki.net/> | Refused automated access (HTTP 403) | 2026-12-09 |
| S16 | TrainController vendor site, Freiwald Software, <https://www.freiwaldsoftware.de/> | No content returned | 2026-12-09 |
| S17 | PCB Editor manual, KiCad, <https://docs.kicad.org/10.0/en/pcbnew/pcbnew.html> | 10.0, the only version listed | 2026-12-09 |
| S18 | Developer list thread on accessibility for visually impaired users, KiCad, <https://groups.google.com/a/kicad.org/g/devlist/c/Ffn_prmka5E> | First post 2026-06-16 | 2026-12-09 |
| S19 | FreeCAD 1.1 release notes, FreeCAD project, <https://freecad.github.io/Website/download/releases/1-1/> | 1.1 (2026-03-24); 1.1.3 (2026-07-25) | 2026-12-09 |
| S20 | Interface, FreeCAD wiki, <https://wiki.freecad.org/Interface> | Refused automated access (bot protection) | 2026-12-09 |
| S21 | Release page, Inkscape, <https://inkscape.org/release/> | 1.4.4 (2026-05-06) | 2026-12-09 |
| S22 | Default key map `share/keys/inkscape.xml`, Inkscape, <https://gitlab.com/inkscape/inkscape/-/raw/1.4.x/share/keys/inkscape.xml> | Branch 1.4.x | 2026-12-09 |
| S23 | Keyboard and mouse reference, Inkscape, <https://inkscape.org/doc/keys.html> | Refused automated access (HTTP 403) | 2026-12-09 |
| S24 | "Generische Bedienebene", SignalWiki, <https://wiki.railsignalling.org/index.php?title=Generische_Bedienebene> | Enthusiast wiki, last edited 2019-01-24 | 2026-12-09 |
| S25 | "Elektronisches Stellwerk", Wikipedia (de), <https://de.wikipedia.org/wiki/Elektronisches_Stellwerk> | Pointer only | 2026-12-09 |
| S26 | Eisenbahn-Signalordnung 1959, Bundesamt für Justiz, <https://www.gesetze-im-internet.de/eso_1959/BJNR210220959.html> | Last amended 2015-08-31 | 2026-12-09 |
| S27 | "Relaisstellwerk" (reached from "Spurplanstellwerk"), Wikipedia (de), <https://de.wikipedia.org/wiki/Relaisstellwerk> | Pointer only | 2026-12-09 |
| S28 | "Bedienung", ESTWsim, <https://www.estwsim.de/cms/index.php/info/bedienung> | Hobby simulator, no date shown | 2026-12-09 |
| S29 | "Was macht ein Stellwerk?", Siggsoftware, <https://siggsoftware.ch/wordpress/was-macht-ein-stellwerk/> | Hobby site modelled on SBB interlockings, 2016-03-23 | 2026-12-09 |
| S30 | GKRT0025 "Signalling Control and Display Systems", RSSB standards catalogue, <https://www.rssb.co.uk/standards-catalogue/CatalogueItem/GKRT0025-Iss-1> | Issue 1; status not shown; document not read | 2026-12-09 |
| S31 | "The application of human factors to the development of UK standards for VDU-based signalling control systems", IRSE Australasian Section, <https://irse.org.au/resource/2003-november-nick-and-slamen-the-application-of-human-factors-to-the-development-uk-standards-for-vdu-based-signalling-control-systems/> | Paper of 2003-11-28, abstract only | 2026-12-09 |
| S32 | "Signalling principles", SimSig wiki, <https://www.simsig.co.uk/Wiki/Show?page=signallingprinciples> | Simulator documentation, no date shown | 2026-12-09 |
| S33 | "Integrated Electronic Control Centre", Wikipedia (en), <https://en.wikipedia.org/wiki/Integrated_Electronic_Control_Centre> | Pointer only | 2026-12-09 |
| S34 | Arrêté du 19 mars 2012, annexe VII, article 102, Légifrance, <https://www.legifrance.gouv.fr/loda/article_lc/LEGIARTI000044536147>, read in the consolidated text on AIDA, Ineris, <https://aida.ineris.fr/reglementation/arrete-190312-fixant-objectifs-methodes-indicateurs-securite-reglementation> | In force, amended 2014, 2015 and 2019, consolidation date not shown; Légifrance refused automated access (HTTP 403) | 2026-12-09 |
| S35 | "French railway signalling", Wikipedia (en), <https://en.wikipedia.org/wiki/French_railway_signalling> | Pointer only | 2026-12-09 |
| S36 | "Belgian railway signalling", Wikipedia (en), <https://en.wikipedia.org/wiki/Belgian_railway_signalling> | Pointer only, statement without a source | 2026-12-09 |
| S37 | R 300.2, Swiss operating rules, Federal Office of Transport (BAV), <https://www.bav.admin.ch/dam/de/sd-web/twJcZY5dXrS-/r-300-2-a2025.docx> | Edition A2025, in force since 2025-12-14 per BAV's FDV page; Word file, search results only | 2026-12-09 |
| S38 | Color tokens, Carbon Design System, IBM, <https://carbondesignsystem.com/elements/color/tokens/> | Page updated 2026-09-25 | 2026-12-09 |
| S39 | Themes overview, Carbon Design System, IBM, <https://carbondesignsystem.com/elements/themes/overview/> | Page updated 2026-08-12 | 2026-12-09 |
| S40 | Color overview, Carbon Design System, IBM, <https://carbondesignsystem.com/elements/color/overview/> | Page updated 2026-09-25 | 2026-12-09 |
| S41 | Status indicator pattern, Carbon Design System, IBM, <https://carbondesignsystem.com/patterns/status-indicator-pattern/> | Page updated 2026-08-12 | 2026-12-09 |
| S42 | Data table usage, Carbon Design System, IBM, <https://carbondesignsystem.com/components/data-table/usage/> | Page updated 2026-09-30 | 2026-12-09 |
| S43 | Carbon repository, `LICENSE` and releases, IBM, <https://github.com/carbon-design-system/carbon> | v11.122.1 (2026-12-03); Apache-2.0 | 2026-12-09 |
| S44 | Design tokens, Fluent 2, Microsoft, <https://fluent2.microsoft.design/design-tokens> | No date shown | 2026-12-09 |
| S45 | Color, Fluent 2, Microsoft, <https://fluent2.microsoft.design/color> | No date shown | 2026-12-09 |
| S46 | Layout, Fluent 2, Microsoft, <https://fluent2.microsoft.design/layout> | No date shown | 2026-12-09 |
| S47 | Accessibility, Fluent 2, Microsoft, <https://fluent2.microsoft.design/accessibility> | No date shown | 2026-12-09 |
| S48 | Fluent UI tokens package: `types.ts`, `alias/lightColor.ts`, `alias/highContrastColorPalette.ts`, `global/colors.ts`, Microsoft, <https://github.com/microsoft/fluentui/tree/master/packages/tokens> | Branch master | 2026-12-09 |
| S49 | Fluent UI `LICENSE`, Microsoft, <https://github.com/microsoft/fluentui/blob/master/LICENSE>, and the npm registry entry of `@fluentui/react-components`, <https://registry.npmjs.org/@fluentui/react-components/latest> | 9.75.3; MIT | 2026-12-09 |
| S50 | CSS Variables, libadwaita, GNOME, <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/css-variables.html> | 1.10.0 | 2026-12-09 |
| S51 | Styles & Appearance and `AdwStyleManager`, libadwaita, GNOME, <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/styles-and-appearance.html> | 1.10.0 | 2026-12-09 |
| S52 | Style Classes, libadwaita, GNOME, <https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/style-classes.html> | 1.10.0 | 2026-12-09 |
| S53 | libadwaita `COPYING` (GitHub mirror), <https://github.com/GNOME/libadwaita/blob/main/COPYING>, and the release directory, <https://download.gnome.org/sources/libadwaita/> | LGPL version 2.1; newest release 1.10.0 (2026-09-14) | 2026-12-09 |
