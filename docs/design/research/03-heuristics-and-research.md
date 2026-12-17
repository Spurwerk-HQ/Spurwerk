# Heuristics and research

> **Doc type:** Living reference — current. Last reviewed: 2026-12-10.

Part 03 of the research of R-UI-22 (ADR-0012 rule 2): usability heuristics, practice for drawing
and CAD applications, operator interfaces of control systems, colour vision, legibility and type,
and motion. Method and citation format: [README](README.md). Standards and law are part
[01](01-standards-and-law.md), platform guidelines part 02, comparable tools part 04; this part
refers to them and does not repeat them. It records findings, not the style of the design system.

## 1. Scope and reading

- **Sources** were read at their publishers on 2026-12-08 and checked again there on 2026-12-09.
  iso.org and dl.acm.org refused automated reads (HTTP 403): ISO entries were read on
  committee.iso.org, as in part 01, and ACM papers through their OpenAlex records. ISO and IEC
  texts are paywalled; what they say beyond their public abstracts comes from vendors or
  encyclopaedias and is marked **unverified**.
- **Two kinds of work.** Planning on the plan canvas is precise, unhurried and reversible.
  Operation on the control panel and throttles is fast, acts on a physical layout and cannot be
  undone. Several findings apply differently to the two.
- **Terms** follow the glossary; "mode" here is a tool mode of a canvas, never a workspace.

## 2. Usability heuristics

### 2.1 Nielsen's ten heuristics

Published 1994; NN/g reworked the article in 2020 with slightly refined wording, last reviewed it
on 2024-01-30, and states that the heuristics themselves are unchanged (S1).

| # | Heuristic (S1) | Plan, build and manage | Simulate and operate |
|---|---|---|---|
| 1 | Visibility of system status | Active tool, snapping, layer, selection, progress of long checks | Connection, track power, emergency stop per backend, real hardware or virtual layout, fast clock: always on screen |
| 2 | Match between the system and the real world | Glossary terms, the user's units (R-UI-8), article names | The user's signal system and control-panel conventions (part 04) |
| 3 | User control and freedom | Undo and redo for every edit; Escape leaves any tool | Hardware actions cannot be undone; the counter-command sits next to the action |
| 4 | Consistency and standards | One design system for all workspaces; platform conventions (part 02) | One symbol and meaning per state on canvas, control panel and web interface |
| 5 | Error prevention | Constraints and snapping instead of free coordinates; checks before export | The interlocking refuses conflicting routes; confirmations stay rare (§3.4) |
| 6 | Recognition rather than recall | Inspector; command search that shows shortcuts | Labels on blocks, signals and turnouts; addresses one step away |
| 7 | Flexibility and efficiency of use | Shortcuts, command search, numeric entry | Keyboard throttles, configurable shortcuts (R-UI-3) |
| 8 | Aesthetic and minimalist design | Overlays on demand, not all at once | Normal states quiet, abnormal states salient (§4.1) |
| 9 | Help users recognize, diagnose, and recover from errors | A finding names reason, place and fix | A fault names backend, object and next action |
| 10 | Help and documentation | Context help next to tools and checks | Help never stands between the user and the emergency stop |

### 2.2 Shneiderman's Eight Golden Rules

As given in "Designing the User Interface", sixth edition (2016), section 3.3.4 (S2).

| Rule (S2) | Meaning for Spurwerk |
|---|---|
| Strive for consistency | Same action sequence and wording for the same task in every workspace; few, named exceptions |
| Seek universal usability | Novices and experts, older users, assistive technology, other languages (R-UI-4, R-UI-24, ADR-0006) |
| Offer informative feedback | Small feedback for small actions; a visible result for major ones, such as the per-backend confirmation of the emergency stop (R-SAFE-9) |
| Design dialogs to yield closure | Multi-step tasks (wiring a power district, writing CVs) end in a clear "done" |
| Prevent errors | A dangerous input is made impossible rather than warned about; the way out is specific |
| Permit easy reversal of actions | Every Project edit is a command with undo (`AGENTS.md`) |
| Keep users in control | Nothing starts or resumes driving on its own (R-SAFE-3) |
| Reduce short-term memory load | What is used together is shown together: address, CV and speed step beside the vehicle |

### 2.3 ISO 9241-110:2020

Edition 2, confirmed 2025 (S3; part 01 §4). BSI names the changes from 2006: individualisation
folded into controllability, user engagement added, the rest revised (S4). The seven names come
only from a secondary source (S5, **unverified**): suitability for the user's tasks,
self-descriptiveness, conformity with user expectations, learnability, controllability, use error
robustness and user engagement. For Spurwerk: the active tool and the live backend describe
themselves; the user sets pace and order and can stop at any moment; errors are avoided, tolerated
and recovered (§3.4); engagement means predictable behaviour, not decoration. The abstract leaves
out safety-critical specifics (S3), which §4 supplies for operation.

**Where they pull apart.** Minimalism (S1 #8) against status (S1 #1): operation needs a small
fixed status area. Platform consistency against domain convention (S1 #4): the workbench follows
the platform (part 02), the control panel railway practice (part 04). Confirmation against speed:
confirmations cost seconds and wear out with use (S10).

## 3. Practice for drawing and CAD applications

### 3.1 Direct manipulation, selection and inspector

Direct manipulation keeps objects visible, replaces typed commands by physical actions and gives
continuous feedback in small, reversible steps. It is weak for exact values, for repetitive bulk
work and for users with motor or visual impairments; experts move to keys and typed values (S7).
Bier and Stone brought ruler-and-compass construction to precise interactive drawing as an
alternative to grids and constraint solving (S15). Dragging places track; the inspector takes
exact lengths, radii, heights and grades; keys move the selection in steps. A throttle needs a
knob or slider for feel and step keys with a numeric value for exactness. The selection is shared
by all workspaces (04 §7.1), so its mark reads the same on canvas, control panel and lists, and
differs from focus (part 01 §7 item 4) and from every layout state. Complex applications let users
check secondary information without leaving the main view, and gain salience by removing
decoration rather than adding emphasis (S12): the inspector is that view and, with the object
list, the canvases' accessible alternative (R-UI-25).

### 3.2 Modes, tool state and snapping

A mode makes one input produce different results, and mode slips happen when the mode is not
visible. NN/g asks for at least two indicators (such as a highlighted tool and a changed cursor),
calls quasimodes held by a key slip-free but harder to discover, and advises against modes where a
slip loses data or causes physical harm (S6). Canvas tools are modes; Escape returns to selection
(part 01 §7 item 5). The most dangerous mode-like state is no tool: Simulate and Operate share the
control panel and throttles and differ only in the active backend (04 §7.1), so one click moves a
simulated train or a real one. That needs a persistent indication that is not colour alone.

Snap-dragging guides each new point to lines and circles the user is likely to construct (S15).
Traditional snapping is modal: to place an object near, not at, a snap position, users must switch
snapping off. Snap-and-go holds the object at an aligned position instead of pulling it there and
needs no switch; it is a little slower than snapping, and users aligned objects with it up to
138 % (1D) and 231 % (2D) faster than without (S16). Joining track endpoints is the core of track
planning: show the snap target, the resulting angle and gap before release, and keep a way to place
near a target. R-UI-29 asks for a snapping switch on touch; a held key is the keyboard equivalent.

### 3.3 Command search and keyboard-first use

Accelerators are optional: every function stays reachable the slow way, shortcuts are shown where
the slow way is (right-aligned in menus), stay consistent across platforms, never override common
ones, and end in feedback and undo (S11). Hotkeys are fast but slow to learn; changing the feedback
and cost of menu selection sped up learning significantly (S17). Few users adopt shortcuts;
switching costs a temporary dip, and a system that prompted users led them to switch early (S18).
No research on command palettes was found, and NN/g's accelerator article leaves command search
out (S11). Command search rests on recognition rather than recall (S1 #6); listing each command
with its shortcut teaches the shortcut while it is used.

### 3.4 Undo, error prevention and confirmation

Slips come most from experts on autopilot; constraints, good defaults and forgiving input formats
prevent them, and the fix belongs in the design (S9). Confirmations belong to serious, above all
irreversible, consequences; frequent ones are clicked through by habit; they state the specific
action and effect, name the outcome on their buttons, and are backed by undo, which protects
better (S10; S2 rules 5 and 6). Project edits have undo and need no confirmation. Commands in
operation can only be countered; a confirmation for every turnout trains users to click through,
and the emergency stop needs none (R-SAFE-8).

### 3.5 Density and progressive disclosure

Progressive disclosure shows frequent options first and the rest on request; more than two levels
lose users, and frequency of use decides the split (S8). Complex applications reduce clutter
without reducing capability (S12). Density is a real trade-off: at 152 display workplaces habitual
character size averaged 14.29 arcmin, below ISO 9241-303:2011; raising it to 22 arcmin lowered
self-rated productivity by 26 %, and overview tasks such as wide spreadsheets suffered (S41). The
UI scale of 80 to 200 % (R-UI-4) leaves the trade-off to the user. Feedback timing: 0.1 s feels
instant, 1 s keeps the flow, beyond 10 s show percent done and a way to interrupt (S14).

## 4. Operator interfaces of control systems

### 4.1 High-performance HMI (ISA-101) and control centres (ISO 11064)

ISA's page names ISA-101.01-2015 "Human Machine Interfaces for Process Automation Systems" with
ISA-TR101.01-2022 (HMI philosophy) and ISA-TR101.02-2019 (usability and performance): a lifecycle
framework for consistent operator interfaces that reduces operator error and supports situation
awareness. It says nothing on colour, backgrounds, alarm display or hierarchy (S19). A vendor
attributes to ISA-101 at most four display levels (whole area, unit, detail, diagnostics),
displays built from task analysis, and testing in simulation (S22, **unverified**). The core
usually quoted (a muted grey base, colour kept for alarms and abnormal states, alarms coded by
shape, colour and text together) appeared only in search summaries of pages that refused automated
reads, and the ASM Consortium and EPRI papers behind it are PDFs not fetched: **unverified**.
ISO 11064-1:2000 (design principles, confirmed 2026-04-27) and ISO 11064-5:2008 (displays and
controls with their interaction, hardware and software, confirmed 2022-06-30) frame a layout room
as a small control room; their requirements are **unverified** (S23). For the control panel this
points to quiet normal states and saturation only where attention is needed; model railway panels
often colour normal states (part 04).

### 4.2 Alarm presentation

The UK's HSE asks that an alarm direct attention to a condition needing timely action, be useful
and relevant, have a defined response and leave time to respond; it cites EEMUA 191 and an
incident preceded by five hours of alarm flood (S21). ISA-18.2-2016 has reports on rationalisation,
basic alarm design (TR18.2.3-2024) and non-alarm notifications (TR18.2.8-2023); ISA ties
prioritisation to avoiding floods (S20). In operation a short circuit, a lost connection
(R-SAFE-3), an unconfirmed emergency stop (R-SAFE-9) and a missing feedback (R-SAFE-4) behave like
alarms: each needs a priority, a defined response and a summary when many arrive (part 01 §7 item
8). Plan findings are not alarms and must not look like them.

### 4.3 Indicator and actuator colours: IEC 60073 and IEC 60204-1

IEC 60073:2002 (edition 6.0, basic safety publication, stability date 2027) gives meanings to
visual, acoustic and tactile indications (S24). IEC 60204-1:2016+AMD1:2021 (edition 6.1) covers
the electrical equipment of machines; its clause 9, which covers emergency stop among others, was
reorganised (S25). Neither page states colours; this table comes from vendors and is **unverified**.

| Colour | Indicator light (S30) | Actuator (S29, S30) |
|---|---|---|
| Red | Emergency, hazard, immediate action | Emergency stop and emergency switching off, red on yellow reserved for them; stop or off allowed, not beside an emergency stop |
| Yellow | Abnormal condition, approaching a limit | Act on an abnormal condition, interrupt an automatic cycle |
| Green | Normal, safe | Start or on (white preferred); never stop or off |
| Blue | Action required of the operator | Reset |
| White, grey, black | No specific meaning | Start (white preferred), stop or off (black preferred); shape, position or symbol where one colour serves several functions |

Power switchgear reverses red and green (red closed and energised, green open), which the vendor
says IEC 60073 allows when documented (S30, **unverified**). Track power is such an energised
state, so red and green alone cannot carry it unambiguously.

### 4.4 The emergency-stop actuator: ISO 13850

ISO 13850:2015 (edition 3) sets functional requirements and design principles for the emergency
stop function of machinery and leaves electrical implementation to IEC 60204-1; confirmed 2020,
marked for revision on 2026-09-25, with ISO/WD 13850 under development (S26). A vendor attributes
to its chapter 4.3 and to IEC 60204-1 a red actuator on a yellow background, reserved for the
emergency stop, a mushroom or palm shape and latching (S29, **unverified**). The on-screen control
is no machinery emergency-stop device and the software is not a safety device (R-SAFE-6); its
latch, released only by an explicit action, matches ADR-0011 rule 5.

### 4.5 Safety colours and signs: ISO 3864-1 and ISO 7010

ISO 3864-1:2011 (edition 2, confirmed 2022-02-04) sets safety colours and design principles for
safety signs and markings, and excludes signalling in rail, road, river, sea and air traffic
(S27). ISO 7010:2019 (edition 3 with amendments 1 to 11, the last of 2026) registers safety signs
and is to be replaced by ISO/PRF 7010 (S28). The meanings (red prohibition and fire equipment,
yellow warning, blue mandatory, green safe condition) come from S31 and are **unverified**. Signal
aspects are railway signalling, outside ISO 3864, and follow the user's signal system; their red
for "stop" agrees with red for danger. Across §4.1 to §4.5 red means danger, emergency or stop,
yellow abnormal, green normal, blue an action required, as far as the **unverified** sources say;
none of them gives violet a meaning.

## 5. Colour vision

### 5.1 Prevalence and the red-green problem

About one man in twelve has a colour vision deficiency, mostly inherited, red-green being the
most common type (S32). Among people of Northern European ancestry red-green deficiency affects
about one man in twelve and one woman in 200 (X-linked); blue-yellow, in both sexes alike, fewer
than one in 10,000 worldwide (S33). A worldwide review gives about 8 % of European men, 0.4 % of
women, and 4 to 6.5 % of Chinese and Japanese men (S34). Red and green of similar lightness look
alike to red-green colour-blind people, as do yellow-green and yellow; protanopes see dark red as
almost black, so red on dark backgrounds is to be avoided; violet looks the same as blue (S35).
With protanomaly reds look less vivid (S33). Spurwerk's key states are red and green: signal at
danger or clear, occupied or free, polarity, the emergency stop and track power. Dark, the theme
the app starts with (R-UI-10), is the weakest case for red under protanopia, and a dark violet can
read as blue.

### 5.2 Palettes and simulation

Okabe and Ito's palette names eight colours (black, orange, sky blue, bluish green, yellow, blue,
vermilion, reddish purple) that stay distinct for colour-blind and other viewers; they took
reddish purple because violet passes for blue (S35). The values are only in an image (Fig. 16);
the text gives numbers only for vermilion (percentages and hex code disagree), a light red and pure
red, and library reproductions were not checked: **unverified**. Paul Tol's schemes could not be
reached (DNS failure, twice). Machado, Oliveira and Fernandes model normal vision, anomalous
trichromacy by severity and dichromacy in one model, and publish matrices for protan, deutan and
tritan deficiency in steps of 0.1 (S36). Color Oracle 1.3 (2018) is a free full-screen filter for
Windows, macOS and Linux, its algorithm not named (S37). Simulations are not true colour-blind
vision and need checking with colour-blind people (S35), as in the usability tests with users,
which come after release 1.0 (R-UI-28, O-66).

### 5.3 Never colour alone

Success criterion 1.4.1 (level A) asks for a second visual cue wherever colour carries meaning:
text (G14), colour with pattern (G111), among others. A lightness difference of 3:1 counts as a
cue, but a meaning that rests on telling two hues apart, such as green and red outlines, still
needs another indicator (S38 SC 1.4.1). Okabe and Ito add line styles, symbols, hatching and
direct labels instead of a key (S35); IEC 60204-1, as a vendor summarises it, asks for shape,
position or symbol where colours repeat (S29, **unverified**). For Spurwerk (R-UI-5): signal
aspects by lamp position and shape and named in the inspector and announcements; occupancy by fill
or bar with a label; polarity by hatching direction; a locked route by line weight and arrows;
findings by icon shape.

## 6. Legibility and type

### 6.1 Figures, glyphs and size

OpenType 1.9.1 `tnum` replaces proportional figures by figures of uniform width; most fonts, but
not every one, use tabular widths by default, and monospaced designs have no use for it (S39).
Addresses, CVs, speed steps, coordinates, grades and times change in place and stand in columns;
proportional figures make them jitter and misalign. Whether egui applies OpenType features was not
found; if not, the font needs tabular default figures, or numbers use a monospaced face. Low-vision
legibility relies on distinct uprights (1, I, l), distinct similar pairs (p and q) and open
counters, as in Atkinson Hyperlegible (S47). B612 was designed for Airbus cockpit screens with ENAC
and Université de Toulouse III to maximise the distance between character forms (S49). Inter has a
disambiguation set `ss02`, `cv05` (l with tail), `cv08` (I with serif) and a slashed `zero` (S43);
JetBrains Mono raises the lowercase height at standard widths for small sizes (S48). No source read
treats rn and m.

Fluent reading spans a tenfold range of x-height, about 0.2° to 2° of visual angle, which at 40 cm
is 1.4 mm (4 pt) to 14 mm (40 pt) (S40). The measure is the angle of the x-height, so at one point
size a font with a larger x-height reads larger. ISO 9241-303:2011 recommends character heights
that S41 cites without stating them (**unverified**). A floor for small UI text is best set as an
x-height angle at a stated viewing distance, converted into logical pixels and checked against the
platforms' type ramps (part 02).

### 6.2 Font licences and candidates

The OFL FAQ (1.1-update8, November 2026) allows bundling the fonts with software under another
licence, free or not, but not selling them alone (S42 1.3 to 1.5). A modified version may not use
a Reserved Font Name (RFN); a subset counts as modified unless it stays functionally equivalent to
the original, which the FAQ calls hard in practice, or the holder agrees (S42 2.6 to 2.8).
Embedding in documents, PDF included, is allowed (S42 1.12). The FAQ names the GPL only to compare
upgrade clauses (S42 8.8); the FSF's licence list did not answer (HTTP 429, twice). Script subsets
and variable axes below come from the Google Fonts metadata (S51) unless noted; a comparison, not a
choice.

| Family | Licence in the repository | Tabular figures | Scripts | Variable | Latest release |
|---|---|---|---|---|---|
| Inter | OFL-1.1, no RFN (S43) | `tnum`, also `zero`, `ss02` (S43) | Latin, Greek, Cyrillic, Vietnamese | Yes: weight 100–900, optical size 14–32 | v4.1, 2024-11-16 (S43) |
| IBM Plex Sans | OFL-1.1, RFN "Plex" (S44) | Not documented, **unverified** | Latin, Greek, Cyrillic, Vietnamese; separate Plex Sans Arabic, Hebrew, Devanagari, Thai, JP, KR, SC, TC (S44) | Yes: width 75–100, weight 100–700; package plex-sans-variable (S44) | @ibm/plex-sans 1.3.6, 2026-11-18 (S44) |
| IBM Plex Mono | OFL-1.1, RFN "Plex" (S44) | Monospaced | Latin, Cyrillic, Vietnamese; no Greek subset | Yes: plex-mono-variable 1.0.0, 2026-07-30 (S44) | @ibm/plex-mono 2.5.0, 2026-06-11 (S44) |
| Source Sans 3 | OFL-1.1, RFN "Source" (S45) | Not documented, **unverified** | Latin, Greek, Cyrillic, Vietnamese | Yes: weight 200–900 | 3.052R, 2023-04-04 (S45) |
| Noto Sans, Noto Sans Mono | OFL-1.1, no RFN (S46) | Sans not documented, **unverified**; Mono monospaced | Latin, Greek, Cyrillic, Vietnamese, Devanagari; Arabic, Hebrew, CJK in Noto Sans Arabic, Hebrew, CJK (S46) | Yes: width 62.5–100, weight 100–900; CJK variable too (S46) | Sans v2.015, 2024-11-20; Mono v2.014, 2023-09-30; Arabic v2.013, 2025-10-15; Hebrew v3.001, 2024-06-03; CJK Sans 2.004, 2022-01-27 (S46) |
| Atkinson Hyperlegible Next, Mono | OFL-1.1, no RFN, in two repositories archived on 2026-08-13; the Braille Institute's download requires accepting its own licence agreement (S47) | Not documented, **unverified**; Mono monospaced | Latin only, over 150 languages (S47) | Yes: weight 200–800 | No GitHub release; 2.001, 2024-11-20, in both READMEs' changelogs (S47) |
| JetBrains Mono | OFL-1.1, no RFN (S48) | Monospaced | Latin, Greek, Cyrillic, Vietnamese | Yes: weight 100–800 | v2.304, 2023-01-14 (S48) |
| B612, B612 Mono | OFL-1.1, no RFN; README also names EPL-2.0 and EDL-1.0 (S49) | Not documented, **unverified**; Mono monospaced | Latin only | No: four static styles each | No GitHub release; last commit 2020-02-01 (S49) |
| Cascadia Code, Cascadia Mono | OFL-1.1, RFN "Cascadia Code" (S50) | Monospaced | Latin, Greek, Cyrillic, Arabic, Hebrew, Vietnamese (S51) | Yes: weight 200–700 (S50) | v2407.24, 2024-11-27 (S50) |

For O-28: of these, only the Noto and IBM Plex families cover Arabic, Hebrew and CJK together;
with any other choice, language packs for those scripts bring their own font (04 §7.6).

## 7. Motion

Non-essential motion triggered by interaction can cause dizziness, nausea, headaches and
migraine; success criterion 2.3.3 (level AAA, outside O-36) lets users switch it off and points to
the system's reduced-motion setting (S38 SC 2.3.3). Windows reports whether animations are enabled
(S53), the Linux desktop portal has a `reduced-motion` key (S54); part 02 covers the settings.
Apple asks for motion only where it helps, brief feedback, none on frequent interactions, never as
the only carrier of important information, cancellable and never making people wait (S52). NN/g
puts small feedback at about 100 ms, larger changes at 200 to 300 ms, large movements up to 400 ms;
500 ms already drags, and frequent animations should be shorter (S13).

Content may flash at most three times per second unless below the general and red flash
thresholds; saturated red is tested separately (S38 SC 2.3.1, level A). Blinking that starts by
itself, lasts over five seconds and stands beside other content needs a way to pause, stop or hide
it unless essential (S38 SC 2.2.2, level A). Industrial practice flashes an indicator while a
condition is unacknowledged and turns it steady on acknowledgement (S30, **unverified**). Read
together, acknowledgement can serve as the stop mechanism and flash rates stay under three per
second, which bears on part 01's open question 9. In operation, occupancy advancing and trains
moving are information and essential; panel slides and zoom transitions are decoration. The
emergency stop's feedback is immediate and static. 04 §7.8 sets animation durations to zero under
reduced motion, so a blinking state also needs a static cue.

## 8. Implications for the design system

1. **Sparing accent.** One accent only for non-state roles (selection, primary action, identity),
   never for a layout or safety state (S12, §4.1, §4.5; R-UI-14, R-UI-16, R-UI-23).
2. **Accent per theme.** A dark colour has little contrast on dark surfaces; each theme sets its
   accent so marks reach 3:1, checked by `cargo xtask check` (R-UI-10, R-UI-16).
3. **Accent apart from blue.** Violet reads as blue to colour-blind users (S35); no blue state sits
   beside the accent unless lightness and shape separate them (R-UI-5, R-UI-16).
4. **Fixed colour meanings.** Red danger and stop, yellow abnormal, green normal, blue action
   required, in every view and theme (§4.3 to §4.5, partly **unverified**; R-UI-16).
5. **Quiet normal states** in the control panel; saturation goes to states needing attention
   (§4.1, **unverified**; R-UI-16, R-UI-23).
6. **Red on yellow reserved.** If the emergency-stop control uses it, nothing else in any theme
   does (§4.4; R-SAFE-8, R-SAFE-10, R-UI-16).
7. **Track power by symbol and label**, since red and green are ambiguous for an energised state
   (§4.3; R-SAFE-2, R-UI-5, R-UI-16).
8. **Robust red and green.** Every red or green safety token keeps 3:1 lightness contrast to its
   surface and neighbours and has a shape, pattern or label (§5.1, §5.3; R-UI-5, R-UI-16).
9. **Colour-vision check.** The theme check simulates protan, deutan and tritan vision with
   published matrices and flags state pairs that collapse (§5.2; R-UI-16, R-UI-17, R-UI-28).
10. **Live backend visible.** Every operating view shows by symbol and label whether it drives real
    hardware or the virtual layout (§3.2; R-UI-1, R-UI-5, R-SAFE-9).
11. **Tool modes.** Highlighted tool, cursor and status label per tool; snapping by switch and held
    key; snap target, angle and gap shown before release (§3.2; R-UI-3, R-UI-29).
12. **Exact entry beside every drag:** keyboard steps and numeric values for canvas objects and
    throttles (§3.1; R-UI-3, R-UI-6, R-UI-25).
13. **Shortcuts taught in place** by menus and command search (§3.3; R-UI-3).
14. **Undo over confirmation.** Confirm only consequential irreversible commands, naming action
    and outcome; never the emergency stop (§3.4; R-UI-23, R-SAFE-8).
15. **Two disclosure levels at most** in inspector and dialogs (§3.5; R-UI-13, R-UI-23).
16. **Faults like alarms:** priority, defined response, summary under load; plan findings look
    different (§4.2; R-SAFE-3, R-SAFE-4, R-UI-24).
17. **Tabular figures** and a zero distinct from O for every number; distinct 1, I and l in
    identifiers (§6.1; R-UI-14, R-UI-23).
18. **Text floor as an angle** at a stated viewing distance, scaled with the UI scale (§6.1;
    R-UI-4, R-UI-14).
19. **Short, optional motion:** about 100 to 400 ms, none on frequent actions, zero under reduced
    motion, nobody waits for it (§7; R-UI-14, R-UI-26).
20. **Flashing until acknowledged,** under three flashes per second, in small areas, with a static
    cue for reduced motion (§7; R-UI-24, R-UI-26).

## 9. Open questions

1. **Red on yellow for the on-screen emergency stop.** Known from machines, but it suggests a
   safety device the software is not (R-SAFE-6). For @greluc.
2. **Emergency-stop symbol.** Which symbol ADR-0011 reserves, and whether a registered one
   (IEC 60417, ISO 7010) may be reproduced in a GPL application; not checked.
3. **Occupied and route colours.** Red for occupied competes with red for danger and faults;
   part 04's interlocking conventions and @greluc decide.
4. **Grey base.** §4.1 needs ISA-101 itself or the ASM and EPRI papers, downloads that need
   @greluc's yes.
5. **OpenType features in egui** (`tnum`, `zero`, stylistic sets): verify in the M0 spike with O-28.
6. **Fonts and the licence register.** Bundled OFL fonts have no row in 06 §7, and ADR-0004 does
   not mention fonts; for @greluc.
7. **Atkinson Hyperlegible Next licence.** OFL-1.1 in the archived repositories against the
   Braille Institute's agreement; which applies needs checking.
8. **Tabular figures** of Plex Sans, Source Sans 3, Noto Sans, Atkinson Hyperlegible Next and B612
   need checking in the font files, which are downloads.
9. **Viewing distance** behind the text floor (desk, layout room, handheld) and the ISO 9241-303
   values are open.
10. **Unverified details** (IEC 60073 and IEC 60204-1 colour tables, ISO 13850 chapter 4.3,
    ISO 3864-1 meanings, Okabe–Ito values) need their texts before the design system cites them.

## 10. Sources

First read 2026-12-08; all re-read at their publishers on 2026-12-09.

| Ref | Source | Version or edition | Checked |
|---|---|---|---|
| S1 | Jakob Nielsen, "10 Usability Heuristics for User Interface Design", Nielsen Norman Group, <https://www.nngroup.com/articles/ten-usability-heuristics/> | 1994, updated 2020, last reviewed 2024-01-30 | 2026-12-09 |
| S2 | Ben Shneiderman, "The Eight Golden Rules of Interface Design", University of Maryland, <https://www.cs.umd.edu/users/ben/goldenrules.html> | "Designing the User Interface", 6th edition, 2016, §3.3.4 | 2026-12-09 |
| S3 | ISO 9241-110:2020, ISO, <https://committee.iso.org/standard/75258.html> | Edition 2, 2020-05-28, confirmed 2025-10-30 | 2026-12-09 |
| S4 | BS EN ISO 9241-110:2020, BSI Knowledge, <https://knowledge.bsigroup.com/products/ergonomics-of-human-system-interaction-interaction-principles> | Published 2020-06-30, current, under review | 2026-12-09 |
| S5 | "ISO 9241", Wikipedia, <https://en.wikipedia.org/wiki/ISO_9241> | Secondary source | 2026-12-09 |
| S6 | Page Laubheimer, "Modes in User Interfaces", Nielsen Norman Group, <https://www.nngroup.com/articles/modes/> | 2019-04-14 | 2026-12-09 |
| S7 | Samyukta Sherugar, Raluca Budiu, "Direct Manipulation", Nielsen Norman Group, <https://www.nngroup.com/articles/direct-manipulation/> | 2016-08-21, last reviewed 2024-10-14 | 2026-12-09 |
| S8 | Jakob Nielsen, "Progressive Disclosure", Nielsen Norman Group, <https://www.nngroup.com/articles/progressive-disclosure/> | 2006-12-03 | 2026-12-09 |
| S9 | Page Laubheimer, "Preventing User Errors: Avoiding Unconscious Slips", Nielsen Norman Group, <https://www.nngroup.com/articles/slips/> | 2015-08-23 | 2026-12-09 |
| S10 | Jakob Nielsen, "Confirmation Dialogs Can Prevent User Errors: If Not Overused", Nielsen Norman Group, <https://www.nngroup.com/articles/confirmation-dialog/> | 2018-02-18, last reviewed 2026-08-07 | 2026-12-09 |
| S11 | Rachel Krause, Aurora Harley, "Accelerators Maximize Efficiency in User Interfaces", Nielsen Norman Group, <https://www.nngroup.com/articles/ui-accelerators/> | 2024-10-18 | 2026-12-09 |
| S12 | Kate Kaplan, "8 Design Guidelines for Complex Applications", Nielsen Norman Group, <https://www.nngroup.com/articles/complex-application-design/> | 2020-11-08 | 2026-12-09 |
| S13 | Page Laubheimer, "Executing UX Animations: Duration and Motion Characteristics", Nielsen Norman Group, <https://www.nngroup.com/articles/animation-duration/> | 2020-02-09 | 2026-12-09 |
| S14 | Jakob Nielsen, "Response Times: The 3 Important Limits", Nielsen Norman Group, <https://www.nngroup.com/articles/response-times-3-important-limits/> | 1993, 2014 update | 2026-12-09 |
| S15 | Eric A. Bier, Maureen C. Stone, "Snap-dragging", DOI 10.1145/15886.15912, abstract via <https://api.openalex.org/works/doi:10.1145/15886.15912> | SIGGRAPH 1986, Computer Graphics 20(4) | 2026-12-09 |
| S16 | Patrick Baudisch, Ed Cutrell, Ken Hinckley, Adam Eversole, "Snap-and-go", Microsoft Research, <https://www.microsoft.com/en-us/research/?p=154188> | CHI 2005 | 2026-12-09 |
| S17 | Tovi Grossman, Pierre Dragicevic, Ravin Balakrishnan, "Strategies for accelerating on-line learning of hotkeys", DOI 10.1145/1240624.1240865, abstract via OpenAlex | CHI 2007 | 2026-12-09 |
| S18 | Joey Scarr, Andy Cockburn, Carl Gutwin, Philip Quinn, "Dips and ceilings", DOI 10.1145/1978942.1979348, abstract via OpenAlex | CHI 2011 | 2026-12-09 |
| S19 | ISA-101 series, International Society of Automation, <https://www.isa.org/standards-and-publications/isa-standards/isa-101-standards> | ISA-101.01-2015, TR101.01-2022, TR101.02-2019 | 2026-12-09 |
| S20 | ISA-18 series, International Society of Automation, <https://www.isa.org/standards-and-publications/isa-standards/isa-18-series-of-standards> | ISA-18.2-2016 with reports up to 2024 | 2026-12-09 |
| S21 | "Alarm management", Health and Safety Executive, <https://www.hse.gov.uk/humanfactors/topics/alarm-management.htm> | Page dated 2024-10-29 | 2026-12-09 |
| S22 | "ISA-101: Toward a More Effective HMI Strategy", Yokogawa Canada, <https://www.yokogawa.com/ca/library/resources/media-publications/isa-101-toward-a-more-effective-hmi-strategy/> | 2015; secondary source | 2026-12-09 |
| S23 | ISO 11064-1:2000 and ISO 11064-5:2008, ISO, <https://committee.iso.org/standard/19042.html>, <https://committee.iso.org/standard/44691.html> | Part 1 edition 1, confirmed 2026-04-27; part 5 edition 1, confirmed 2022-06-30 | 2026-12-09 |
| S24 | IEC 60073:2002, IEC Webstore, <https://webstore.iec.ch/en/publication/587> | Edition 6.0, 2002-05-22, stability date 2027 | 2026-12-09 |
| S25 | IEC 60204-1:2016+AMD1:2021 CSV, IEC Webstore, <https://webstore.iec.ch/en/publication/71256> | Edition 6.1, 2021-09-15, stability date 2027 | 2026-12-09 |
| S26 | ISO 13850:2015, ISO, <https://committee.iso.org/standard/59970.html> | Edition 3; to be revised since 2026-09-25 | 2026-12-09 |
| S27 | ISO 3864-1:2011, ISO, <https://committee.iso.org/standard/51021.html> | Edition 2, confirmed 2022-02-04 | 2026-12-09 |
| S28 | ISO 7010:2019, ISO, <https://committee.iso.org/standard/72424.html> | Edition 3 with Amd 1 to 11 (2026); to be revised since 2025-03, ISO/PRF 7010 in development | 2026-12-09 |
| S29 | Pushbutton colour FAQs FA28043 and FAQ000283554, Schneider Electric, <https://www.se.com/uk/en/faqs/FA28043/>, <https://www.se.com/uk/en/faqs/FAQ000283554/> | Modified 2025-07-02 and 2026-09-04; secondary source | 2026-12-09 |
| S30 | "IEC 60073 Color Code: Indicator Light & Push Button Guide", VIOX Electric, <https://viox.com/iec-60073-color-code-push-button-indicator/> | 2026-11-27; secondary source | 2026-12-09 |
| S31 | "ISO 3864", Wikipedia, <https://en.wikipedia.org/wiki/ISO_3864> | Secondary source | 2026-12-09 |
| S32 | "Color Blindness", National Eye Institute, <https://www.nei.nih.gov/learn-about-eye-health/eye-conditions-and-diseases/color-blindness> | Updated 2025-11-05 | 2026-12-09 |
| S33 | "Color vision deficiency", MedlinePlus Genetics, <https://medlineplus.gov/genetics/condition/color-vision-deficiency/> | Updated 2026-10-21 | 2026-12-09 |
| S34 | Jennifer Birch, "Worldwide prevalence of red-green color deficiency", DOI 10.1364/JOSAA.29.000313, abstract via Europe PMC | J. Opt. Soc. Am. A 29(3), 2012 | 2026-12-09 |
| S35 | Masataka Okabe, Kei Ito, "Color Universal Design", <https://jfly.uni-koeln.de/color/> | 2002, modified 2008-09-24 | 2026-12-09 |
| S36 | Gustavo M. Machado, Manuel M. Oliveira, Leandro A. F. Fernandes, "A Physiologically-based Model for Simulation of Color Vision Deficiency", UFRGS, <https://www.inf.ufrgs.br/~oliveira/pubs_files/CVD_Simulation/CVD_Simulation.html> | IEEE TVCG 15(6), 2009 | 2026-12-09 |
| S37 | Color Oracle, <https://colororacle.org/> | Version 1.3, 2018-05-05 | 2026-12-09 |
| S38 | Understanding WCAG 2.2, W3C: SC 1.4.1, 2.2.2, 2.3.1, 2.3.3, <https://www.w3.org/WAI/WCAG22/Understanding/> | Pages updated 2026-11-16 (1.4.1, 2.2.2), 2025-09-17 (2.3.1), 2025-09-16 (2.3.3) | 2026-12-09 |
| S39 | Registered features p–t, OpenType specification, Microsoft, <https://learn.microsoft.com/en-us/typography/opentype/spec/features_pt> | OpenType 1.9.1, page updated 2024-05-31 | 2026-12-09 |
| S40 | Gordon E. Legge, Charles A. Bigelow, "Does print size matter for reading?", DOI 10.1167/11.5.8, abstract via Europe PMC | Journal of Vision 11(5):8, 2011 | 2026-12-09 |
| S41 | Kolbe et al., "Analysis of real-world visual ergonomics at the visual display unit", DOI 10.1111/opo.13170, abstract via Europe PMC | Ophthalmic Physiol. Opt. 43(5), 2023 | 2026-12-09 |
| S42 | OFL FAQ, <https://openfontlicense.org/ofl-faq/> | Version 1.1-update8, November 2026 | 2026-12-09 |
| S43 | Inter, <https://rsms.me/inter/>, <https://github.com/rsms/inter> (licence, releases) | v4.1, 2024-11-16 | 2026-12-09 |
| S44 | IBM Plex, <https://github.com/IBM/plex> (README, licence, releases) | Releases up to 2026-11-18 | 2026-12-09 |
| S45 | Source Sans 3, <https://github.com/adobe-fonts/source-sans> (licence, releases) | 3.052R, 2023-04-04 | 2026-12-09 |
| S46 | Noto, <https://github.com/notofonts/latin-greek-cyrillic>, `notofonts/arabic`, `notofonts/hebrew`, `notofonts/noto-cjk` (licence, releases) | Releases as in §6.2 | 2026-12-09 |
| S47 | Atkinson Hyperlegible Next and Mono, <https://github.com/googlefonts/atkinson-hyperlegible-next>, <https://github.com/googlefonts/atkinson-hyperlegible-next-mono> (README, licence); Braille Institute, <https://www.brailleinstitute.org/freefont/> | 2.001 (README changelogs), no GitHub release; archived 2026-08-13 | 2026-12-09 |
| S48 | JetBrains Mono, <https://github.com/JetBrains/JetBrainsMono> (README, licence, releases) | v2.304, 2023-01-14 | 2026-12-09 |
| S49 | B612, <https://github.com/polarsys/b612> (README, licence) | No GitHub release; last commit 2020-02-01 | 2026-12-09 |
| S50 | Cascadia Code, <https://github.com/microsoft/cascadia-code> (README, licence, releases) | v2407.24, 2024-11-27 | 2026-12-09 |
| S51 | Google Fonts family metadata (`METADATA.pb` of the families in §6.2), <https://github.com/google/fonts> | Files as of the check date | 2026-12-09 |
| S52 | "Motion", Human Interface Guidelines, Apple, <https://developer.apple.com/design/human-interface-guidelines/motion> | Updated 2025-09-09 | 2026-12-09 |
| S53 | UISettings.AnimationsEnabled, Microsoft Learn, <https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.animationsenabled> | Page updated 2025-11-21 | 2026-12-09 |
| S54 | org.freedesktop.portal.Settings, XDG Desktop Portal, <https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html> | Interface version 2 | 2026-12-09 |
