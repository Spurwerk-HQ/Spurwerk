# Standards and law

> **Doc type:** Living reference — current. Last reviewed: 2026-12-23.

Part 01 of the research of R-UI-22 (ADR-0012 rule 2): what WCAG 2.2 read through WCAG2ICT,
EN 301 549 V4.1.1, the ISO 9241 parts, the European Accessibility Act with the BFSG and Section
508 ask of a desktop workbench with self-drawn canvases. Method and citation format:
[README](README.md). The conformance target is decided (O-36) and is not reopened here; this part
turns it into demands on design tokens, components, interaction patterns and tests.

## 1. Scope and reading

- **Target** (O-36, R-UI-24, ADR-0012 rule 3): WCAG 2.2 level AA as WCAG2ICT interprets it, and
  EN 301 549 V4.1.1 clauses 5, 10, 11 and 12 as far as their preconditions apply; web pages of
  Spurwerk WCAG 2.2 level AA as web content and clause 9; no AAA success criterion. In the reading
  O-36 records, no accessibility law binds the app while a private maintainer publishes it free of
  charge, with no shop, no paid service and no e-book function (S9).
- **What Spurwerk is to these standards:** non-web software with a user interface (the desktop
  variant), non-web documents (exported PDFs, the layout book, a PDF edition of the user guide) and
  web content (the web interface of the server variant, the web control panel, the user guide read
  as HTML).
- **Units.** For software, WCAG2ICT replaces the CSS pixel by the platform's density-independent
  unit (points on macOS, effective pixels on Windows), or derives one from the viewing distance
  (S3, "CSS pixel"); this part writes **dip**. Large text is 18 pt, or 14 pt bold (S1 §1.4.3);
  for documents and software WCAG2ICT counts 1.333 CSS pixels per point (S3, "large scale
  (text)"). Theme lengths are logical pixels (ADR-0010 rule 3).
- **Self-drawn UI.** Spurwerk draws its UI with egui on wgpu (ADR-0001), not with native
  controls. WCAG2ICT exempts what the platform software provides (its tooltips under 1.4.13, its
  control sizes under 2.5.8, its unmodified styling under 1.4.11); no exemption reaches a widget,
  tooltip or canvas the app draws itself (S3 §1.4.11, §1.4.13, §2.5.8).
- **EN 301 549 text.** ETSI's public deliverable folder holds it only as a PDF (S5). The
  statements about its clauses in this part were checked against that PDF, V4.1.1, on 2026-12-09
  (S8); what it could not settle stays marked **unverified**.

## 2. WCAG 2.2 read through WCAG2ICT

### 2.1 Editions

- WCAG 2.2 is the W3C Recommendation of 2024-12-12; the publication history lists nothing newer
  (S1, S2). Its 4.1.1 Parsing is obsolete and removed (S1). The new level A and AA criteria are
  2.4.11, 2.5.7, 2.5.8, 3.2.6, 3.3.7 and 3.3.8 (S1).
- WCAG2ICT is the W3C Group Note of 2025-12-11, the latest in its history (S3, S4). It is
  informative guidance and not a standard, so nothing can conform to it; a claim names WCAG 2.2
  as WCAG2ICT interprets it (S3, O-36).

### 2.2 How WCAG2ICT changes the reading for software

- **Terms.** "Web page" becomes a software program, "set of web pages" a set of software
  programs, and "content" includes the user interface; software that presents only its own
  content is not a user agent (S3).
- **Sets of software.** A set needs programs from one author with a common purpose that ship
  together, start independently and link to each other by one consistent method. WCAG2ICT calls
  such sets extremely rare; a standalone program meets the
  set-based criteria 2.4.1, 2.4.5, 3.2.3, 3.2.4 and 3.2.6 automatically (S3). Spurwerk is one
  program, so these criteria bind only its web pages (§3.6).
- **1.4.10 Reflow.** Reflow is expected when the user zooms, resizes a window, dialog or content
  area, or changes the resolution. Two-dimensional layout stays allowed where the content needs it,
  for example a complex interface whose toolbars must stay visible. The criterion is fully met only
  where the platform can show 320 or 256 dip; otherwise the nearest achievable size is the
  benchmark. A mode that cannot reflow, such as a print preview, passes if a reflowing mode offers
  the same information and functions (S3 §1.4.10, notes 5 to 8).
- **1.4.4 Resize Text.** WCAG2ICT proposes 200 % without assistive technology, or the platform's
  maximum where the platform's text sizing stops below 200 % (S3 §1.4.4).
- **1.4.12 Text Spacing.** Applies only to software that uses markup for its UI and lets the
  user override text spacing; the software need not build its own spacing controls (S3 §1.4.12).
  egui builds the UI in code without such markup (ADR-0001), so the desktop UI is outside it;
  web pages are not.
- **2.4.2.** Replaced by "non-web software titled": where the platform supports window or screen
  titles, each window or screen has a title that names its topic or purpose (S3 §2.4.2).
- **2.5.8 Target Size (Minimum).** 24 by 24 dip; controls provided by the platform software are
  exempt, and "same page" becomes the same software (S3 §2.5.8, "CSS pixel").
- **3.2.6, 3.3.7, 3.3.8.** Consistent Help is set-based, with help in the software or linked
  (S3 §3.2.6). Redundant Entry applies as written (S3 §3.3.7). Accessible Authentication applies;
  passwords that unlock the platform are out of scope (S3 §3.3.8).
- **4.1.2 and 4.1.3.** The platform accessibility services are the usual route for name, role,
  state and status messages; standard platform controls mostly comply, so the criteria bite on
  custom-drawn controls (S3 §4.1.2, §4.1.3). Everything Spurwerk draws is custom in this sense.
- **Non-interference.** 1.4.2, 2.1.2, 2.2.2 and 2.3.1 apply to all content, including content not
  relied upon for conformance (S1, conformance requirement 5). This binds the 3D view.

### 2.3 Success criteria and what they ask of Spurwerk

Every level A and AA criterion of WCAG 2.2. "Directly" means WCAG2ICT applies the criterion as
written or with word substitutions only (S3). Canvas specifics follow in §2.4.

| Criterion | Level | Reading for software (S3) | What it asks of Spurwerk |
|---|---|---|---|
| 1.1.1 Non-text Content | A | Directly | **Component:** every icon-only control takes its accessible name from a Fluent message; decorative images are hidden from the accessibility tree. **Test:** the tree tests fail on an unnamed image or control (R-UI-27) |
| 1.2.1–1.2.5 Time-based media | A, AA | Directly | No audio or video content is planned in the app; a video in the tour (R-UI-9) or the guide brings captions and audio description |
| 1.3.1 Info and Relationships | A | Directly; platform accessibility services are the preferred route | **Component:** headings, groups, lists, tables with row and column headers (wiring, feeder and address lists) and label relations are exposed through AccessKit |
| 1.3.2 Meaningful Sequence | A | Directly | **Component:** tree order follows the reading order of a panel, whatever its docking position; inspector fields keep one logical order |
| 1.3.3 Sensory Characteristics | A | Directly | **Writing style:** UI texts and help never point to a control by colour, shape or position alone |
| 1.3.4 Orientation | AA | Directly, except software never shown on rotatable hardware | **Pattern:** no orientation lock; the control panel and throttles work in portrait on touch screens (R-UI-6) |
| 1.3.5 Identify Input Purpose | AA | Only where the technology can mark input purpose | Desktop: whether AccessKit can carry it is an M0 check; web pages mark personal-data fields, such as a log-in |
| 1.4.1 Use of Color | A | Directly | **Token:** every state colour token has a pattern, symbol or label token (R-UI-5, ADR-0010 rule 7). **Test:** the gallery shows each state in greyscale for review |
| 1.4.2 Audio Control | A | Directly; non-interference | **Pattern:** sound that plays on its own for more than 3 s (simulated vehicle sound, alarms) can be paused or stopped, or has a volume of its own |
| 1.4.3 Contrast (Minimum) | AA | Directly | **Token:** text pairs at least 4.5:1, large text at least 3:1; large text from 24 dip, or 18.67 dip bold (S1, S3). **Test:** `cargo xtask check` on every bundled theme (R-UI-16) |
| 1.4.4 Resize Text | AA | 200 %, or the platform's maximum where lower (§2.2) | **Pattern:** UI scale up to 200 % (R-UI-4) and the system text scale (R-UI-26) enlarge all text without loss; truncated text can be read in full (tooltip or inspector). **Test:** gallery at 200 % |
| 1.4.5 Images of Text | AA | Directly | **Token:** icons carry no text, theme-pack SVGs included (R-UI-20); labels of signals, buttons and the emergency stop are live text |
| 1.4.10 Reflow | AA | On zoom, resize and resolution change; 2-D layout where needed (§2.2) | **Pattern:** dialogs, the inspector, lists and forms work at 320 dip wide with vertical scrolling only; the plan canvas, control panel, 3D view, data tables, toolbars and print preview (R-UI-7) may scroll in two dimensions |
| 1.4.11 Non-text Contrast | AA | Directly; "user agent or other platform software" | **Token:** at least 3:1 against adjacent colours for control boundaries, the focus indicator, selection and the graphics needed to understand a state. The design system names the adjacent token pairs so the theme check knows what to compare (R-UI-16, R-UI-17) |
| 1.4.12 Text Spacing | AA | Only with markup the user can override (§2.2) | Desktop: outside it while the UI uses no such markup. Web pages: text tokens survive user overrides of line height 1.5, paragraph spacing 2, letter spacing 0.12 and word spacing 0.16 times the font size (S1) |
| 1.4.13 Content on Hover or Focus | AA | Directly; platform-controlled tooltips exempt | **Component:** tooltip and hover card close with Escape without moving pointer or focus, can be hovered, and stay until the trigger is removed, they are dismissed or their information is no longer valid; egui tooltips are app-drawn and not exempt |
| 2.1.1 Keyboard | A | All functions through the platform keyboard interface | **Pattern:** every command by keyboard (R-UI-3), canvas editing included (§2.4); only path-dependent input, such as a freehand outline, is exempt. **Test:** keyboard-only scripts of the critical workflows |
| 2.1.2 No Keyboard Trap | A | Directly; exit keys follow the platform; non-interference | **Pattern:** Tab or the platform's pane key leaves every panel and canvas; Escape ends a tool mode; closing a dialog returns focus. **Test:** focus-cycle test per view |
| 2.1.4 Character Key Shortcuts | A | Directly; long presses and platform accessibility features are not shortcuts | **Pattern:** single-character shortcuts act only while their panel or canvas has focus, or can be turned off and remapped (R-UI-3); the emergency-stop shortcut, active wherever the focus is (R-SAFE-10), uses a non-character key |
| 2.2.1 Timing Adjustable | A | Directly | **Component:** a notification that closes on a timer keeps its content in a lasting list; confirmations have no countdown. Running trains fall under the real-time exception (S1) |
| 2.2.2 Pause, Stop, Hide | A | Covers all moving or updating content, also decorative; non-interference | **Token:** blinking and animation are motion tokens; blinking stops within 5 s or is turned off, and reduced motion sets them to zero (R-UI-26, 04 §7.8) |
| 2.3.1 Three Flashes or Below Threshold | A | Directly, flashes the software causes included; non-interference | **Token:** the token schema caps every blink and flash at 3 per second, so no theme pack, alarm or emergency-stop indication can exceed it |
| 2.4.1, 2.4.5, 3.2.3 | A, AA, AA | Set-based; met by a single program | Desktop: met. Web pages: skip links, more than one way to reach a guide page, the same navigation on every page |
| 2.4.2 Page Titled | A | Non-web software titled | **Pattern:** every window has a title naming its purpose and the Project: the workbench, floating panels on other monitors (R-UI-2) and dialogs |
| 2.4.3 Focus Order | A | Directly | **Pattern:** panels in docking reading order; a defined order on the canvases (§2.4) |
| 2.4.4 Link Purpose (In Context) | A | "Link" is any control that acts as a hypertext link | **Writing style:** links in help, findings and dialogs name their target |
| 2.4.6 Headings and Labels | AA | Directly | **Writing style:** panel titles, headings and field labels state their purpose; the unit is part of the label (R-UI-8) |
| 2.4.7 Focus Visible | AA | Directly | **Token:** one focus-indicator set (colour, width, offset), visible in every theme and distinct from selection |
| 2.4.11 Focus Not Obscured (Minimum) | AA | Directly; only the initial position of movable content counts | **Pattern:** floating toolbars, notifications and the persistent emergency-stop control (R-SAFE-10) never fully cover the focused item; views scroll it into sight |
| 2.5.1 Pointer Gestures | A | Directly; each software layer answers for its own gestures | **Pattern:** pinch and two-finger gestures (R-UI-29) have single-pointer alternatives such as zoom controls |
| 2.5.2 Pointer Cancellation | A | Directly | **Component:** controls act on release and cancel when the pointer leaves; the emergency stop on press is an open question (§8) |
| 2.5.3 Label in Name | A | Directly | **Component:** the accessible name contains the visible label; both come from one Fluent message |
| 2.5.4 Motion Actuation | A | Directly | No motion input is planned; a throttle that used tilt would need a control alternative and a switch to turn motion off |
| 2.5.7 Dragging Movements | AA | "User agent or other platform software" | **Pattern:** every drag has a single-pointer alternative: docking through a "move to" menu (R-UI-2), sliders by click and step buttons, canvas moves by pick and place (§2.4) |
| 2.5.8 Target Size (Minimum) | AA | 24 dip; platform controls exempt | **Token:** a minimum target size of 24 dip, or spacing so that 24-dip circles around small targets do not overlap; every egui widget counts |
| 3.1.1 Language of Page | A | Language of software: platform locale or an accessibility-supported method | **Component:** the root node carries the BCP 47 tag of the active language pack (ADR-0006); AccessKit support is an M0 check |
| 3.1.2 Language of Parts | AA | May be unachievable where the technology cannot mark it; void for software in EN 301 549 (S8 11.3.1.2) | Desktop: no demand beyond what AccessKit supports. PDFs and web pages mark passages in another language |
| 3.2.1 On Focus | A | Directly | **Pattern:** focus changes no context. The design system goes further for safety: focus never sends a command to hardware |
| 3.2.2 On Input | A | Directly | **Pattern:** changing a field opens no window, moves no focus and switches no workspace unless the control says so beforehand |
| 3.2.4 Consistent Identification | AA | Set-based; EN 301 549 restates it within one program, unless an inconsistency is essential (S8 11.3.2.4) | **Component:** a function has the same icon, label and name in every workspace |
| 3.2.6 Consistent Help | A | Set-based; help in the software or linked | Desktop: met; one Help location anyway. Web pages: the help link sits in the same place on every page |
| 3.3.1 Error Identification | A | Directly | **Component:** an input error names the field and the problem in text and is announced (4.1.3) |
| 3.3.2 Labels or Instructions | A | Directly | **Component:** every input has a visible label with unit and format (R-UI-8) |
| 3.3.3 Error Suggestion | AA | Directly | **Pattern:** input errors and findings offer the fix where one is known |
| 3.3.4 Error Prevention (Legal, Financial, Data) | AA | "Non-web documents or software" | **Pattern:** a change of user data is reversible by undo (every Project edit is a command) or reviewed and confirmed; deleting Collection records and writing CVs, which undo cannot reverse, ask for confirmation |
| 3.3.7 Redundant Entry | A | Directly | **Pattern:** multi-step flows (guided first start, R-UI-9; connection set-up; imports) pre-fill what was entered before |
| 3.3.8 Accessible Authentication (Minimum) | AA | Directly; platform log-in out of scope | **Component:** credential fields for JMRI hosts and MQTT brokers accept paste and password managers; pairing codes can be copied |
| 4.1.2 Name, Role, Value | A | Directly; bites on custom controls | **Component:** every `ui-kit` component exposes name, role, state and value (ADR-0012 rule 5); a role-mapping table for domain objects. **Test:** tree tests (R-UI-27) |
| 4.1.3 Status Messages | AA | Directly; exposed without focus through platform services | **Pattern:** announcements with urgency levels: emergency stop and short circuit first, occupancy, aspects and findings politely and summarised under load (R-UI-24) |

### 2.4 Self-drawn canvases

The plan canvas and the control panel are drawn by the app, so assistive technology sees only
what the app exposes (ADR-0012 Context). R-UI-25 gives them focusable objects, an object list and
the inspector. Under WCAG they count as a conforming alternate version only if they conform
themselves, offer the same information and functions in the same language, are as current as the
canvas and are reachable accessibly (S1, conformance requirement 1). The 3D view relies on them
entirely (R-UI-25) and still owes 1.4.2, 2.1.2, 2.2.2 and 2.3.1 (S1, conformance requirement 5).
Corrected 2026-12-23: WCAG 2.2 defines conformance, and with it the conforming alternate version,
only for web pages (S1 §5.3), and WCAG2ICT does not use the term (S3). For the app the footing is
WCAG2ICT's "Comments on Conformance" (S3), by which information in one part need not conform where
another part offers it in conforming form, except for those four criteria, together with
EN 301 549 §14.3 (§3.4).

| Criterion | Plan canvas | Control panel |
|---|---|---|
| 1.1.1 | The canvas node is named after the Project and view; each track piece, turnout, feeder and finding marker has a name from its article and ID; overlays have a legend node | Each element is named by function and ID; its aspect or occupancy is its value, never only its picture |
| 1.3.1 | Connected endpoints, module, power district and layer reach the object list and inspector as relations or fields | A route lists its elements; a block names its feedback section; the grid is exposed as rows and columns where AccessKit supports it |
| 1.4.1 | Polarity, power districts, feedback sections and findings carry hatching, line style or label (04 §7.2) | Occupied, reserved, route set and signal at danger carry a symbol or pattern as well as colour |
| 1.4.3 | Labels and dimensions sit on a halo or plate token that keeps 4.5:1 over any overlay | Element labels and train numbers keep 4.5:1 on their background, the Dimmed theme included |
| 1.4.11 | Track against background, selected against unselected, and the focus ring reach 3:1 at every zoom | Track, occupancy, route and signal symbols reach 3:1 against their neighbours |
| 1.4.13 | Hover cards on objects follow the tooltip component | Element details follow the tooltip component |
| 2.1.1 | Move focus between objects, select, place from the article list, move and rotate in steps or by numbers, connect endpoints, zoom and pan | Set a route from start to end element, switch a turnout, set a signal, open a throttle, all by keyboard |
| 2.1.2 | Escape ends a tool; Tab or the pane key leaves the canvas; arrows act inside | Same as the plan canvas |
| 2.1.4 | Single-letter tool keys act only while the canvas has focus, and can be remapped | Single-key commands act only while the panel has focus |
| 2.2.2 | Animated overlays and simulation playback can be paused; reduced motion stops them | Blinking routes and aspects stop within 5 s or are turned off; reduced motion stops them |
| 2.3.1 | No highlight flashes more than 3 times per second | Short-circuit and emergency-stop indications stay at 3 flashes per second or below |
| 2.4.3 | Order by the object list, with a command to move focus to the next connected object along the track | Grid reading order, with a command to follow the elements of a route |
| 2.4.7 | Focus ring on the focused object at every zoom, distinct from selection | Same as the plan canvas |
| 2.4.11 | The view pans to the focused object; minimap and floating toolbars never cover it fully | The persistent emergency-stop control sits beside the panel, not over it |
| 2.5.1 | Pinch zoom has zoom controls and keys as alternatives | Same on a touch control panel (R-UI-6) |
| 2.5.2 | Placing commits on release; Escape cancels a drag | Turnout and route controls act on release; moving off cancels |
| 2.5.3 | A visible object label starts its accessible name | A visible button label starts its accessible name |
| 2.5.7 | Pick and place by two clicks, inspector coordinates, selection by click with a multiple-selection switch | A route by clicking start and end element instead of dragging |
| 2.5.8 | Objects at low zoom are tiny: they rely on the equivalent exception through the object list and inspector; handles are at least 24 dip | Element controls are at least 24 dip at default zoom; touch sizes come from part 02 |
| 3.3.1 | A finding names its location in text and has a focusable marker and an entry in the findings list | A refused command (route conflict, locked turnout) is explained in text and announced |
| 3.3.4 | Edits are commands with undo | Hardware commands cannot be undone; the emergency stop needs no confirmation (R-SAFE-8) and changes no data |
| 4.1.2 | Every object is a node with role, name and states such as selected or locked | A turnout exposes position and lock state, a signal its aspect, a block its occupancy |
| 4.1.3 | Findings after a check are announced as a count | Occupancy, aspect changes, emergency stop and short circuit are announced without moving focus (R-UI-24) |

## 3. EN 301 549 V4.1.1

### 3.1 Edition and status

- ETSI lists V4.1.1 in folder `04.01.01_60`, dated 2026-09-02, after drafts of 2025-11-12 and
  2026-06-24 (S5); the folder holds only the PDF, which ETSI names as the reference version (S6,
  S8). Its release of 2026-11-17 announces the fourth edition, requested by the Commission for the
  European Accessibility Act, with updated requirements for web content, documents and software
  (S7).
- V4.1.1 was adopted on 2026-08-24. Its foreword says that clauses 9, 10 and 11 were updated to
  align with WCAG 2.2, and that new annexes map its clauses to Directive (EU) 2019/882 and
  Directive (EU) 2016/2102 (S8, Foreword). The Commission lists no harmonised standard for
  Directive (EU) 2019/882 yet (S10); Ireland's National Disability Authority expects the citation
  on 2026-12-16 (S11, secondary, **unverified**).

### 3.2 Clause 5, generic requirements

A requirement applies only where all its "Where ICT …" preconditions hold, and a "should" clause is
a recommendation that conformance does not need (S8 §14.1). Those that reach Spurwerk, and what
they add beyond WCAG:

- **5.2 Activation of accessibility features:** where the ICT has documented accessibility
  features, a person who needs one can switch it on by a method that supports that need (S8 5.2).
  For Spurwerk: the app's own features (high-contrast themes, reduced motion, UI scale,
  announcement settings) can be switched on by keyboard and screen reader, from the first start
  (R-UI-9).
- **5.4 Preservation of accessibility information during conversion:** where the ICT converts
  information, it keeps the documented accessibility information as far as the target format can
  hold it (S8 5.4): an export keeps names, text alternatives and structure.
- **5.9 Simultaneous user actions:** where a mode of operation needs simultaneous actions, at
  least one mode needs none (S8 5.9), so modifier-plus-click and two-finger gestures have a
  sequential alternative (R-UI-29 switches).
- **5.10 Authoring tools** (5.10 in V4.1.1, S8; 11.8 in V3.2.1 per S9, **unverified**, as V3.2.1
  was not read): software that can create or modify content (S8 §3.1). Spurwerk makes documents
  for people to read (layout book, lists, 1:1 templates) with the user's titles, notes and photos,
  so it is an authoring tool for its PDFs, as O-36 assumes. 5.10.1 limits 5.10.2 to 5.10.5 to
  what the output format can carry; they ask for support in making conforming content, for
  accessibility information kept through transformations, for repair suggestions where the tool
  detects a failure, and for at least one conforming template marked as such (S8 5.10): export
  dialogs ask for title, language and image text alternatives, the PDF check of ADR-0013 offers a
  fix per problem, and bundled document templates conform and say so.

### 3.3 Clause 10, non-web documents

Clause 10 covers documents that are not web pages, downloadable ones included, such as exported
PDFs and a PDF user guide, and is meant to agree with WCAG2ICT (S8 10.0). For documents it voids
2.4.1, 2.4.5 and 4.1.1, asks for a title where the format has an editable title property instead
of 2.4.2, keeps 3.1.2, and applies 3.2.3, 3.2.4 and 3.2.6 within a set of documents (S8 10.2 to
10.4). It adds 10.7: a document does not block the viewer's modes that apply the user's
preference settings, nor override those settings for documented platform accessibility features,
unless that is essential (S8 10.7). Both sources note that a document format whose readers cannot
reflow may be unable to meet 1.4.10 (S3 §1.4.10, note 4; S8 10.1.4.10, note 4), and the standard
points to PDF/UA-1 and PDF/UA-2 as useful (S8 10.0, note 11). For the design system, the print
style (04 §7.7) needs its own tokens that meet 1.4.1, 1.4.3 and 1.4.11 on white paper; document
structure (headings, table headers, reading order, language) belongs to the document model of
ADR-0013.

### 3.4 Clause 11, non-web software

- **11.1 to 11.4** map the WCAG 2.2 A and AA criteria to software. Void: 2.4.1, 2.4.5, 3.1.2,
  3.2.3, 3.2.6 and 4.1.1. Replaced: 2.4.2 by "non-web software titled", 3.2.4 by consistent
  identification within one program (S8 11.1 to 11.4).
- **11.5 Interoperability with assistive technology.** 11.5.2.3, use of the platform
  accessibility services, is a recommendation in V4.1.1, while 11.5.2.5 to 11.5.2.17 stay
  requirements met through those services: object information, rows, columns and headers, values,
  label and parent-child relations, text, the list and execution of actions, tracking and changing
  focus and selection, change notification, and changing states, properties, values and text
  (S8 11.5.2). This goes beyond reading: a screen reader must be able to set a throttle's value,
  switch a turnout through its action and change the selection on a canvas. Whether AccessKit
  carries all of this on each platform is O-37.
- **11.6.2** forbids non-web software to disrupt documented platform accessibility features,
  unless the user asks for it while using the software (S8 11.6.2). Shortcuts, including the
  global emergency-stop shortcut, must not take keys that screen readers, magnifiers or sticky
  keys reserve; part 02 lists them per platform.
- **11.7 User preferences:** software with a UI that is not isolated from its platform uses what
  the user set in the platform's accessibility preferences, unless ignoring a setting is
  essential to its function; the examples are colour filters, contrast, text size, pointer size
  and text cursor. A setting may offer more values of the app's own, as long as one mode keeps to
  the platform's settings (S8 11.7, notes 5 and 6). R-UI-26 names high contrast, reduced motion
  and text scaling; §8 asks whether that is enough.
- **One mode** (S8 §14.3): a requirement counts as met in one mode of operation that offers all
  the same information and functions and is reached by a fully conforming path. That mode must be
  the default for the safety and security requirements, three flashes (11.2.3.1) among them,
  and for the requirements that protect assistive technology, among them 5.2, no keyboard trap
  (11.2.1.2), pause, stop, hide (11.2.2.2) and 11.6.2, where failing them could stop assistive
  technology from reaching the accessible mode. With §2.4 this is the footing of R-UI-25; the 3D
  view meets those requirements itself.
- **Testing:** the normative Annex C tests 11.5.2.5 to 11.5.2.17 by inspection with an
  accessibility inspection tool for the platform (S8 C.11.5.2), and other justified test methods
  are allowed (S8 §14.1). The tree tests of R-UI-27 come close; as R-UI-27 is worded, they check
  names, roles, states and focus order, not yet actions, relations or value changes.

### 3.5 Clause 12, information about products and services

12.1 asks that information about a product in digital form meet clause 9, 10 or 11, depending on
whether it is a web page, a document or part of the software; 12.2 asks the same of information
about a service, support services included. 12.3 asks that documentation of the ICT, on the ICT
or on an official web page, give directly or through a link its accessibility features, how to
use them and how to get support for them (S8 12.1 to 12.3). R-DOC-9 already cites 12.3. For the
design system: context help and the guide follow its writing style, and the Help menu links to
the guide's chapter "Accessibility".

### 3.6 Clause 9 and the web pages

O-36 puts the web interface of the server variant, the web control panel and the user guide read
as HTML under WCAG 2.2 AA as web content and clause 9. What differs from the desktop reading:
the set-based criteria apply (2.4.1, 2.4.5, 3.2.3, 3.2.4, 3.2.6); 1.4.10 applies fully at 320 CSS
pixels, which matters for the web control panel and throttles on phones; 1.4.12 applies; 1.3.5
marks log-in fields; 2.5.8 counts in CSS pixels with only the browser's own controls exempt; 3.3.8
covers the log-in (S1, S3). The stop control on every page of the web interface (R-SAFE-10) sits
in the same place on every page (3.2.3) and is never covered (2.4.11). The design tokens therefore
need an export to CSS with lengths in CSS pixels. Clause 9 is not WCAG 2.2 AA alone: 9.1 to 9.4
with the conformance requirements of 9.6 equal it, and 9.7 adds that a page does not block the
browser's modes that apply the user's preference settings, nor override those settings for
documented platform accessibility features, unless that is essential; CSS that forces its own
colours over the user's, such as `forced-color-adjust`, is the example (S8 9.0, 9.6, 9.7). The CSS
export therefore leaves forced colours and the user's text settings in effect.

## 4. ISO 9241-110, -112 and -171

Orientation only, without a conformance claim (O-36). iso.org refused automated reads (HTTP 403);
the same catalogue entries were read on ISO's committee.iso.org. The principles and requirements
inside the standards are not on the public pages and are **unverified**.

| Part | Current edition | Scope from the public page | Use for the design system |
|---|---|---|---|
| ISO 9241-110 Interaction principles | 2020, edition 2, published 2020-05-28, confirmed 2025-10-30 | General principles for user-system interaction, independent of technology and context; leaves out domain specifics such as safety-critical systems, and leaves out aesthetics and corporate identity; points to -112 for presentation (S12) | Orientation for the principles section; the safety controls need sources beyond it (part 03) |
| ISO 9241-112 Presentation of information | 2025, edition 2, published 2025-06-04, replaces 2017 | Design principles for presenting information through software, in visual, auditory and tactile form, with recommendations per principle; covers printed documents and exported files such as PDF and tables (S13) | Orientation for presentation tokens, the print style and exported documents |
| ISO 9241-171 Software accessibility | 2025, edition 2, published 2025-12-05, replaces 2008 | Requirements and guidance for software usable by people with the widest range of abilities, including temporary and situational limits and older users; covers assistive technology as part of the interactive system, not its design; complements 9241-11 and -210 (S14) | Orientation where WCAG2ICT and EN 301 549 leave software questions open |

## 5. European Accessibility Act and BFSG

O-36 records that neither binds Spurwerk now, and @greluc decided not to seek legal counsel. The
facts behind that reading, checked again:

- **Directive (EU) 2019/882** of 2019-04-17, in force, no amending act listed, applies from
  2025-06-28 (S15, Art. 31). Products: consumer computers and their operating systems, certain
  self-service terminals, consumer communication and media terminals, e-readers. Services:
  electronic communications, audiovisual media access, parts of passenger transport, consumer
  banking, e-books with dedicated software, e-commerce (S15, Art. 2). A service is one under
  Directive 2006/123/EC (S15, Art. 3); supplying a product free of charge counts as making it
  available on the market when done in a commercial activity, a definition that covers products,
  not services (S15, Art. 3; S16, § 2); microenterprises providing services are exempt (S15,
  Art. 4(5)).
- **BFSG** of 2021-07-16, last amended on 2024-05-06, in force from 2025-06-28, lists the same
  products and services and the same definitions, and exempts microenterprises that provide
  services (S16, §§ 1 to 3).
- **Why not now:** a model railway desktop app is neither a listed product nor a listed service,
  and a free app from a private maintainer is no service provided for remuneration (O-36).
- **What would change it** (O-36): the app is no longer published free of charge by a private
  maintainer, or it gets a shop (an e-commerce service), a paid service or an e-book function.
  Then the reading is checked again. Once EN 301 549 V4.1.1 is cited under the Act, meeting the
  normative clauses its clause A.2 lists gives a presumption of conformity with the matching
  essential requirements, within the standard's scope (S8, Foreword and A.2.0; S11); the target
  already uses it.

## 6. Section 508

The Revised 508 Standards (36 CFR part 1194; final rule 2017-01-18, corrected 2018-01-22) bind
US federal agencies that develop, procure, maintain or use ICT. They incorporate WCAG 2.0 A and
AA and exclude 2.4.1, 2.4.5, 3.2.3 and 3.2.4 for non-web software (E207). Chapter 5 asks software
not to disrupt platform accessibility features (502.2.2), to interoperate with assistive
technology (502.3) and to honour platform settings for colour, contrast, font type, font size and
focus cursor (503.2); authoring tools that export PDF 1.7 must also export PDF/UA-1 (504.2.2).
Chapter 6 covers documentation and support (S17). No rule moving it to WCAG 2.1 or 2.2 was found.

**Relevance:** it binds no one in the project; a federal agency using Spurwerk would assess it.
The WCAG 2.2 AA target covers WCAG 2.0 AA except 4.1.1 Parsing. For WCAG 2.0 and 2.1, WCAG2ICT
applies it only where markup is exposed to assistive technology or user agents, and names a PDF
not authored in a markup language as an example that meets it; so it reaches neither egui nor a
PDF the app writes directly rather than from markup (S3). Spurwerk writes PDF 2.0 with PDF/UA-2
(ADR-0013), so the literal PDF 1.7 precondition of 504.2.2 does not hold.

## 7. Implications for the design system

1. **Units.** Theme lengths are logical pixels that equal the platform's dip; the minimum target
   size token is 24 dip (2.5.8, 1.4.10; R-UI-4, R-UI-14).
2. **Contrast pairs.** The token set declares adjacent tokens: text 4.5:1, large text (24 dip,
   18.67 dip bold) 3:1, non-text 3:1 (1.4.3, 1.4.11; R-UI-14, R-UI-16, R-UI-17).
3. **States.** Every state colour token has a pattern, symbol or label token that no theme removes
   (1.4.1, 1.3.3; R-UI-5, R-UI-16).
4. **Focus.** One focus-indicator token set, distinct from selection, on widgets and canvas
   objects, never fully covered (2.4.7, 2.4.11, 1.4.11; R-UI-3, R-UI-25).
5. **Keyboard model.** Canvas focus order, tool modes ended by Escape, single-key shortcuts bound
   to focus and remappable, and a non-character emergency-stop shortcut that takes no key reserved
   by assistive technology (2.1.1, 2.1.2, 2.1.4, 2.4.3; EN 11.6.2; R-UI-3, R-UI-25).
6. **Pointer.** Controls act on release with cancel; every drag, pinch and modifier-click has a
   single-pointer, sequential alternative (2.5.1, 2.5.2, 2.5.7; EN 5.9; R-UI-2, R-UI-6, R-UI-29).
7. **Accessibility tree.** A role-mapping table for domain objects, with actions and value changes
   that assistive technology can perform, checked by tree tests (4.1.2, 1.3.1; EN 11.5.2.5 to
   11.5.2.17; R-UI-4, R-UI-25, R-UI-27).
8. **Announcements.** A status-message pattern with urgency levels and summaries under load,
   without focus changes (4.1.3; R-UI-24).
9. **Motion, flashing and sound.** Blink tokens capped at 3 flashes per second and 5 s, zero
   under reduced motion; sounds over 3 s can be stopped (2.2.2, 2.3.1, 1.4.2; R-UI-14, R-UI-26).
10. **Tooltips.** One tooltip and hover-card component that is dismissable, hoverable and
    persistent (1.4.13; R-UI-23).
11. **Scale and reflow.** Panels and dialogs work at 320 dip wide and at 200 % UI scale; canvases,
    tables and toolbars may scroll in two dimensions (1.4.4, 1.4.10; R-UI-4, R-UI-26).
12. **Safe focus and input.** Focus never sends a hardware command; changes undo cannot reverse
    are confirmed, the emergency stop excepted (3.2.1, 3.2.2, 3.3.4; R-UI-23, R-UI-25).
13. **Forms and errors.** Labels with units, errors in text with a fix, pre-filled flows, paste in
    credential fields (3.3.1 to 3.3.3, 3.3.7, 3.3.8, 2.4.6; R-UI-8, R-UI-9, R-UI-23).
14. **Windows.** Every window and dialog has a title naming its purpose and the Project (2.4.2 as
    non-web software titled; R-UI-2).
15. **Writing style.** No reference by colour, shape or position alone; link texts name targets;
    label and accessible name from one Fluent message (1.3.3, 2.4.4, 2.5.3; R-UI-23).
16. **Platform preferences.** Follow contrast, text size, motion and, if §8 confirms it, pointer
    and text cursor settings; disrupt no accessibility feature (EN 11.6.2, 11.7; R-UI-10, R-UI-26).
17. **Documents.** Print-style tokens meeting contrast and non-colour rules on paper; export
    dialogs with title, language, text alternatives and repair hints (clause 10, EN 5.4, 5.10;
    R-UI-7, R-UI-24).
18. **Web pages.** One token source exported to CSS, with the set-based criteria, text spacing and
    full reflow, no override of the browser's user preferences, and the stop control in one place
    on every page (clause 9, EN 9.7; R-UI-24).
19. **Help.** One Help location in the app and on every web page, linking to the guide's chapter
    "Accessibility" with its support route (3.2.6; EN 12.3; R-UI-24, with R-DOC-9).
20. **Accessible alternative.** Object list and inspector carry all information and functions of
    the canvases, always current (WCAG2ICT, "Comments on Conformance"; EN §14.3; R-UI-25).

## 8. Open questions

1. **Emergency stop on press.** 2.5.2 allows completing an action on the down-event only where
   that is essential. Does the emergency stop fire on press, recorded as essential for safety, or
   on release? For @greluc and the design system.
2. **Default emergency-stop shortcut.** Which non-character key collides with no screen-reader,
   magnifier or platform key on Windows, macOS and Linux (2.1.4, EN 11.6.2, R-SAFE-10)? Part 02
   lists the reserved keys; @greluc chooses. Answered 2026-12-09 (@greluc): Shift+Escape on every
   platform, and Pause where the keyboard has it (part 02 §7.2; design system
   [16](../system/16-safety-controls.md) §5).
3. **EN 301 549 11.7.** The text does not say whether keeping to the platform's contrast setting
   means the platform's own contrast colours or allows a switch to Spurwerk's high-contrast theme
   (R-UI-10); its note 5 allows the app's own values as long as one mode keeps to the platform's
   settings (S8 11.7). Must that mode use the platform's colours, and does R-UI-26 add colour
   filters, pointer size and text cursor? A change of R-UI-26 needs @greluc's approval.
4. **M0 checks under O-37.** Whether egui's logical pixel equals the platform dip on each
   platform (WCAG2ICT names no unit for Linux), and whether AccessKit carries language, actions,
   value changes, table semantics, relations and announcements.
5. **EN 301 549 text.** Answered on 2026-12-09: §3 was checked against the V4.1.1 PDF (S8).
   Still **unverified**: the date of the Official Journal citation (S11, question 7) and the
   V3.2.1 clause number of the authoring-tool requirements (§3.2).
6. **Clause 12.2 and support.** 12.2 counts support services among the services whose
   information must be accessible (S8 12.2). Does the project's issue tracker count as a support
   service, and where do users get accessibility support (R-DOC-9)? For @greluc.
7. **Official Journal.** Recheck the citation of V4.1.1 after 2026-12-16 (S11); it changes no
   requirement.
8. **Context help and 1.4.12.** If the in-app context help renders marked-up rich text with a
   user override, 1.4.12 applies to it; this depends on the renderer chosen later.
9. **Blinking and live updates.** Whether the 5-s limit fits control-panel conventions (parts 03
   and 04), and whether live occupancy counts as essential auto-updating content under 2.2.2.
10. **CV writes.** Under 3.3.4, confirm each write or each batch, and does restoring a CV backup
    (R-DEC-4) count as the way to reverse a write? Answered 2026-12-09 (@greluc): one confirmation
    per batch, after an automatic backup whose restoring reverses the write (design system
    [13](../system/13-patterns.md) §8).

## 9. Sources

| Ref | Source | Version or edition | Checked |
|---|---|---|---|
| S1 | Web Content Accessibility Guidelines (WCAG) 2.2, W3C, <https://www.w3.org/TR/WCAG22/> | W3C Recommendation, 2024-12-12 | 2026-12-09 |
| S2 | WCAG 2.2 publication history, W3C, <https://www.w3.org/standards/history/WCAG22/> | Latest entry 2024-12-12 | 2026-12-09 |
| S3 | Guidance on Applying WCAG 2 to Non-Web ICT (WCAG2ICT), W3C, <https://www.w3.org/TR/wcag2ict-22/> | W3C Group Note, 2025-12-11 | 2026-12-09 |
| S4 | WCAG2ICT publication history, W3C, <https://www.w3.org/standards/history/wcag2ict-22/> | Latest entry 2025-12-11 | 2026-12-09 |
| S5 | EN 301 549 deliverable directory, ETSI, <https://www.etsi.org/deliver/etsi_en/301500_301599/301549/> | V4.1.1, folder dated 2026-09-02, holding only the PDF | 2026-12-09 |
| S6 | Technical committee Human Factors, ETSI, <https://www.etsi.org/technical-groups/hf/> | Lists EN 301 549 V4.1.1 (2026-09) | 2026-12-09 |
| S7 | "ETSI advances digital accessibility across Europe with two standards", ETSI, <https://www.etsi.org/newsroom/press-releases/etsi-advances-digital-accessibility-across-europe-with-two-standards/> | Press release, 2026-11-17 | 2026-12-09 |
| S8 | EN 301 549 V4.1.1 (2026-09) Accessibility requirements for ICT products and services, ETSI/CEN/CENELEC, <https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf> | V4.1.1 (2026-09), adopted 2026-08-24; PDF, the only file in the public folder; read in the clauses cited | 2026-12-09 |
| S9 | Spurwerk open-points register, O-36, and the findings it links, [`open-points.md`](../../open-points.md) | Project record of the decided conformance target; a pointer, not a primary source | 2026-12-09 |
| S10 | Harmonised standards, European Commission, <https://single-market-economy.ec.europa.eu/single-market/goods/european-standards/harmonised-standards_en> | No date shown | 2026-12-09 |
| S11 | "EN 301 549 published", National Disability Authority (Ireland), <https://nda.ie/news/en301549-published> | Secondary source, no date shown | 2026-12-09 |
| S12 | ISO 9241-110 Interaction principles, ISO/TC 159/SC 4, <https://committee.iso.org/standard/75258.html> | 2020, edition 2, confirmed 2025-10-30 | 2026-12-09 |
| S13 | ISO 9241-112 Principles for the presentation of information, ISO, <https://committee.iso.org/standard/87518.html> | 2025, edition 2 | 2026-12-09 |
| S14 | ISO 9241-171 Software accessibility, ISO, <https://committee.iso.org/standard/86308.html> | 2025, edition 2 | 2026-12-09 |
| S15 | Directive (EU) 2019/882 (European Accessibility Act), EUR-Lex, <https://eur-lex.europa.eu/eli/dir/2019/882/oj/eng> | Original act of 2019-04-17, in force, no amendment listed; EUR-Lex returned no text to automated reads on 2026-12-09 | 2026-12-08 |
| S16 | Barrierefreiheitsstärkungsgesetz (BFSG), Bundesamt für Justiz, <https://www.gesetze-im-internet.de/bfsg/BJNR297010021.html> | Of 2021-07-16, last amended 2024-05-06 | 2026-12-09 |
| S17 | Revised 508 Standards and 255 Guidelines, U.S. Access Board, <https://www.access-board.gov/ict/> | Final rule 2017-01-18, corrected 2018-01-22 | 2026-12-09 |
