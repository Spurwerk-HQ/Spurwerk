# Plan canvas and 3D view

> **Doc type:** Living spec — version 1b. Last reviewed: 2027-01-01.

How the plan canvas draws, navigates, selects, snaps and overlays, how its objects reach keyboard
and screen-reader users, and how to edit grades in 3D. The control panel shares the navigation
and the accessible alternative ([15](15-control-panel-and-throttle.md)). Sources: R-TRK-7,
R-TRK-7a, R-TRK-10, R-CHK-1, R-CHK-1a, R-UI-5, R-UI-25, R-UI-29, ADR-0012, the
[synthesis](../research/05-synthesis.md) §2.3, §2.7 and §2.9, and parts 02 §6.2, §7 and §8,
03 §3.1 and §3.2 and 04 §2.6 and §6 of the research.

## 1. Decisions

| Question | Decision, 2026-12-09 (@greluc) |
|---|---|
| Mouse wheel | Scrolls; with Ctrl (⌘ on macOS) it zooms at the pointer; a setting makes the plain wheel zoom |
| Grid | Dots, switchable in the view |
| Polarity colours | Orange for polarity A, turquoise and dashed for polarity B |

## 2. Layers

Drawn from back to front:

1. `canvas.background`;
2. the grid: dots at the grid spacing of the Project in `canvas.grid-minor`, every fifth in
   `canvas.grid-major`; dots closer than 8 dip on screen are left out, and the view's grid switch
   hides them all;
3. room and benchwork outlines in `text.secondary`; a drawing object that stands for a table edge or
   for benchwork takes this colour unless it has one of its own, and keeps its place in item 5;
4. the filled areas of drawing objects, layer by layer, in a tint: three tenths of their colour on
   `canvas.background`, so that grid, track and words on them stay readable. An area is filled if its
   edge has at most 5,000 points and does not cross itself so often that its triangles have more than
   20,000, and the edges of all filled areas of a plan have at most 100,000 points together; further
   areas show only their edge;
5. track, layer by layer, and over it the lines and words of the drawing objects in the same order:
   a layer's colour is Project data (ADR-0010 rule 11); a new
   layer starts in `text.primary`, and a colour the user picks below 3:1 against
   `canvas.background` gets a warning in the layer settings; inactive layers draw in
   `text.disabled` and take no input. A piece whose article is missing is a **placeholder**: a
   crossed square of `size.icon-small` at its place, and from there a line in `pattern.dash` with
   `stroke.control` to each of its joints, all in the colour of its layer. It is selected, moved and
   deleted like track, and a joint between two placeholders is drawn halfway between them;
   Track shows how it lies: **hidden track** has dashed rails and no sleepers, dash and gap 1 and 0.5
   gauges long, and its centre line dash and gap of 4 and 2; covered sleepers are not drawn; **roadbed**
   has a thin line in `text.secondary` on either side, 1.1 gauges from the middle, and a **bridge** a
   heavier one in the colour of the layer. Every line of track begins and ends with half a dash, so
   that joined track goes on without a seam. The track of a plan takes at most 2,000,000 points and
   sleepers, which is about 10 km of hidden track in H0; further track is drawn roughly, with whole
   lines of a few parts and without sleepers, which takes at most 500,000 points more, and after that
   every curve is a straight line. The ways of placeholders have at most 20,000 dashes in a
   view; further ones are solid. The lines, letters and symbols over the track take at most 250,000
   points in a view; further ones are drawn roughly, with as many points again: straight, solid lines
   from corner to corner, the frame of an ellipse or a text, and a filled square for a symbol. The
   selection and what the user draws or measures (item 7) have the same room once more, so that they are
   seen in any plan;
6. the overlay of the active facet (§5);
7. the selection, its handles and snap feedback (§4);
8. the focus ring.

A drawing object can have a **look of its own**, which an import brings (13 §13): a colour, a width and
a pattern of its lines, and whether its area is filled. A colour below 4.5:1 against
`canvas.background` is shown lighter or darker until it has that contrast; the Project keeps the
colour as it is. A heavy line has twice the usual width at every zoom; a width on the layout grows with
the plan and is never below the usual one. The patterns are counted in line widths, dash and gap in
turn: dashed 3, 2; dotted 1, 3; dash and dot 8, 3, 1, 3; dash and two dots 8, 3, 1, 3, 1, 3; centre
line 14, 3, 4, 3; phantom line 14, 3, 4, 3, 4, 3. A locked layer takes the look of its objects away,
apart from the pattern.

The panel "Layers" lists the layers, the lowest first, with the number of their objects and what
keeps the user from working on them. Its current row is the **active layer**, on which new objects go;
the form below changes its name, colour, visibility and lock and whether it is a module. A colour is
entered as `#` and six hexadecimal digits; empty stands for `text.primary`. Only an empty layer that is
not the last one can be deleted, so no object disappears with its layer.

## 3. Navigation and tools

| Input | Action |
|---|---|
| Wheel | Scrolls vertically; with Shift horizontally |
| Ctrl+wheel (⌘ on macOS) | Zooms at the pointer |
| Touchpad | Two fingers pan, a pinch zooms |
| Middle button drag, or Space held with a drag | Pans |
| Ctrl+plus, Ctrl+minus, Ctrl+0 (⌘ on macOS) | Zoom in, zoom out, zoom to 100 % (part 02 §7) |
| "Zoom to fit" | Fits the layout, moving with `motion.slow` |
| Touch (R-UI-29) | Drag pans or moves, a pinch zooms, a long press opens the context menu |

- "Mouse wheel zooms" in the settings swaps the wheel and Ctrl+wheel for users of CAD programs.
- **Tools are modes** with two indicators: the tool line below the plan
  ([12](12-components-containers.md) §11) and the pointer shape (part 03 §3.2); the tool's button in
  `accent.fill` joins them with the toolbar. The button "Done" of the line puts a tool or a piece
  in hand away. Escape drops the tool back to Select, then clears the selection.
- The tools and their pointers: *Select and move* (arrow), *Draw track* (crosshair), *Cut track*
  (cell). They are radio items of the menu "Track"; their buttons follow with the toolbar of the
  panel ([10](10-components-actions.md) §3), which needs the icons of
  [09](09-iconography.md).
- The tools for **drawing objects** (R-TRK-12) are radio items of the menu "Drawing": *Line*,
  *Dimension line*, *Rectangle* and *Ellipse* are drawn from one point to another (crosshair), *Text*
  and *Note* are placed with a click (crosshair), which opens the dialog for the words. The tool stays
  until Escape. Text begins with letters of 30 mm on the layout, and a dimension line runs 50 mm beside
  its points.
- An end of a dimension line goes to an endpoint, joined or free, else to the nearest place on track,
  and holds on to it: when that track moves, turns, changes its shape or gives way to another piece,
  the end follows in the same edit. It lets go when the user moves the line away or deletes the last
  piece there. "New drawing object by measures…" begins with a dimension line from end to end of the
  one selected piece, or between the nearest ends of two, so the keyboard needs no coordinates.
- **Ruler, protractor and "Distance along the track"** (R-TRK-12, R-TRK-20) are radio items of the menu "Drawing" too. They measure and
  change nothing, so they also work in a read-only Project, and what they show belongs to neither the
  Project nor an export. The ruler takes two points, the protractor its vertex and a point on
  each side. "Distance along the track" takes two points, which go to the nearest track, and shows the
  shortest way that a train can take between them without turning back, or says that there is none;
  its arrow keys also go to joints. A click sets a point, a drag one at each of its ends; the points
  of the other two go to free endpoints and the grid like the ends of a drawing object. The result stays until the next point begins anew. The
  label at the last point is a `Status` node, announced politely while the user works with the
  keyboard. By keyboard, measuring starts at a free end of the focused piece, else at the start of
  the focused object or in the middle of the view:

  | Key | Action |
  |---|---|
  | Arrow keys | Go to the next free endpoint in that direction |
  | Alt+arrow keys (Option on macOS) | Move the point by the nudge step; with Shift by ten steps |
  | Enter | Sets the point |
  | Escape | Takes the points away, then puts the instrument away |

- *Draw track* draws a straight between two points. From a free endpoint within `size.target-min`
  it goes on without a kink, as a straight near its direction and as an arc elsewhere; to a free
  endpoint it arrives without one. The outline of the new track, the ring of §4 and a label with
  length, radius and angle show the result before release. Digits typed during the drag set the length,
  measured from the joined end; Backspace takes the last one back. The track keeps the minimum radius of the Project:
  an arc that would be tighter takes that radius and ends as near to the pointer as it can, and where
  no curve between two free endpoints keeps it, the label says so and nothing is drawn.
- The commands of the menu "Track" add a straight or a curve at the free end of the selected piece
  and select it, so a layout grows by keyboard alone; the inspector then takes exact values.
- Single-key tool shortcuts act only while the canvas has focus, which WCAG 2.2 SC 2.1.4 allows,
  and can be remapped like every shortcut.
- The **context menu** of the plan and of the list of objects depends on the tool and the selection; each
  of its items is also in the menu bar or the inspector (part 02 §8 item 14). A secondary click on an
  object outside the selection selects it first, one beside all track selects nothing; the Menu key
  takes the focused object where nothing is selected.

  | State | What the menu holds |
  |---|---|
  | A selection | Cut, Copy, Paste, Delete and Lock or Unlock, always in this order; then, as far as they do something now, the commands for drawing objects, joints and shapes, new track, more selection, arranging and turning. A group that would make more than 15 items is left to the menu bar |
  | No selection | Paste, Select all, new track and new drawing objects by measures, zoom, grid |
  | A piece in hand | Turning it, and "Select and move", which puts it away |
  | Another tool | The tools of its family, and "Select and move" |
- The panel "Catalogue" lists the articles as a table of number, name and brand under the search field
  ([11](11-components-input.md) §7) and the lists "Size" and "Brand". "Size" starts at the scale and
  gauge of the Project where the Catalogue has articles in it. Enter or a click on a row takes the article
  **in hand** and moves the focus to the canvas. Above the table, a sentence says why nothing can be
  placed. An empty Catalogue shows one sentence and the way to the import. "Details…" above the table
  opens a dialog of the width for previews ([12](12-components-containers.md) §3) about the current row:
  a table of property, value, status, source and the day of the last check, first the numbers with
  their brands, the name, the track system and the size, then the measures. "Not known" and "Does not
  apply" stand in the column of the values, "Provisional" and "Confirmed" in that of the status.
- A **piece in hand** shows the outline of §4 and follows the pointer with its leading endpoint. It snaps
  to a free endpoint nearby; a click places it, and the next piece of the same article goes on at its
  end. Its label is a `Status` node, announced politely while the user works with the keyboard.
  A turnout over a straight line, with no free endpoint nearby, turns onto the line, and its label names
  the piece it fits into. A click then fits it in: track makes way, straights of the track system fill
  what is left, and a toast tells the gap that none of them fills.
  A straight beside a straight goes to the track spacing of its track system, or else to that of the
  standard for its scale, and a curve beside a curve of the next radius of the system goes around the
  same centre. Ends that are close lie side by side, and the label names the piece and the distance.
  Flexible track takes two steps: the first click or Enter fixes its start, then its end follows the
  pointer and the arrow keys, and the second lays it. It joins free endpoints without a kink, and its
  label gives length, radius and turn, or says why it cannot be laid there; it stays in hand then.
  Escape frees the start first.
- With the keyboard, a piece in hand starts at a free end of the focused piece (part 04 §6 item 9):

  | Key | Action |
  |---|---|
  | Arrow keys | Go to the next free endpoint in that direction; with a turnout also to the joints within straight track |
  | Alt+arrow keys (Option on macOS) | Move the piece by the nudge step without snapping; with Shift by ten steps |
  | Ctrl+R, Ctrl+Shift+R (⌘ on macOS) | Let the next endpoint of a joined piece lead; turn any other piece right or left by 15° |
  | Enter | Places the piece |
  | Escape | Puts the piece away |

  Without a piece in hand, "Turn left" and "Turn right" turn the selection by 15° about its middle.

## 4. Selection, focus and snapping

- **Selection** draws the object's outline in `selection.indicator` with
  `stroke.selection-indicator` and square handles of `size.handle` at its ends, each hit within
  `size.target-min`. The selection is shared by all workspaces, the object list and the inspector
  ([04](../../plan/04-architecture.md) §7.1).
- A **drawing object** takes its layer's colour. A line, a dimension line and the outline of a shape take
  a click within `size.target-min`, a text and a note on their whole area; the inside of a rectangle or
  an ellipse stays free for what lies in it. A note shows as the information symbol of `size.icon-small`.
- A **marker** stands for an object of an imported layout that the file names by a number alone, such as a
  building or a tree (R-IO-8a). It is a diamond of `size.icon-small` with a dot in its middle, in the
  colour of its layer: its shape tells it apart from track, from a note and from the crossed square of a
  placeholder. It is selected, moved, copied and deleted like a note; the inspector shows what the file
  says about it. Only an import makes markers, so no tool and no dialog offers them.
- A **group** is one object of several figures, such as an imported building. Each figure looks as it
  would alone; a click on any of them selects the group, whose highlight is the box around it. What a
  drawing object stands for is named in the object list, in its accessible name and in the inspector,
  so that it never rests on the colour (R-UI-5).
- **Focus** on a canvas object is the two-tone ring around its bounds; it differs from the
  selection in shape and colour, and both can show at once.
- **Snapping:** while a piece is dragged, the target endpoint shows as a ring in `accent.edge`, and
  a label beside the pointer gives the resulting angle and gap before release (part 03 §3.2).
  Holding Alt (Option on macOS) places the piece without snapping; R-UI-29 adds a switch for
  touch.
  While "Snap to grid" is on in the menu "View", what joins nothing goes to the nearest dot of the
  grid: the endpoint next to the pointer of moved pieces, the leading endpoint of the piece in hand,
  and both ends of drawn track. The ends of a drawing object go to a free endpoint nearby or to the grid.
- **Copying:** pasted pieces go on the active layer and are selected. Each paste into the Project they
  were copied from lies one step of the grid further to the right and below; the first paste into
  another Project keeps their place. The view moves until it shows them. Where an article stands in
  the way, a dialog names it and nothing changes. The clipboard of the platform gets the names of the
  pieces as text.
- **Mirroring and lining up** are commands of the menu "Track". Selected pieces are mirrored about
  their middle, and an article that is not its own mirror image becomes its counterpart of the same
  brand; where the Catalogue holds none, a dialog names the articles and nothing changes. Groups of
  joined pieces line up with the group that holds the focused piece by the place or the direction in
  which they begin.
- **Preview:** while a dialog for new track is open, the canvas shows that track as an outline in
  `selection.indicator`, as while the user draws.
- **Joining** closes the gap between the nearest free ends of two selected pieces. Ends within the limit
  of the Project settings meet by moving the smaller group of joined pieces, and a toast says how far
  it moved and turned. Otherwise new track fills the gap, no tighter than the minimum radius. Where
  several kinds of track fit, an input dialog lets the user choose and names the smallest radius and
  the length. Where none fits, a toast says why.
- **Cutting** free and flexible track needs no question. For an article, a confirmation dialog asks first,
  because its parts cannot be joined into one piece again.
- **Parallel track and easements** open an input dialog from the menu "Track". Its first choice is that
  of the track system of the pieces, or else of the standard for the scale or gauge of the Project, its text names the resulting measures, and
  what does not fit is said as an error in the dialog while its fields stay open. The easement of two
  pieces is found again by selecting the same two, the easement itself or all three.
- **Track by its measures** opens an input dialog from the menu "Track", for a new piece at the free end
  or for another shape of the selected one. Its first choice is the kind of the shape: straight, arc by
  its start, its centre or its two ends, circle, clothoid or Bézier curve. Another kind keeps the way as
  far as it can, and a text gives the largest deviation from the way before. A kind that cannot follow the
  piece within 0.1 mm is refused as an error until the user changes a measure.
- **The length of a straight run and the place of a turnout** on its line each have an input dialog in the
  menu "Track". A field takes the length or the distance that the user would like, and a drop-down list
  offers up to nine that the track system can make next to it, the nearest chosen. The canvas previews
  the choice. A loop that would open and locked track are named as an error instead of the fields.
- **Drawing objects by their measures** open an input dialog from the menu "Drawing", for a new one or
  for the selected one. Another kind keeps the place and the words. The inspector shows the same fields.
  A link has to be a web address with http or https and no user name; "Open link" hands it to the
  browser, and nothing else opens it.
- The **handle** at a free end of the only selected piece bends it if it is free or flexible track. The
  other end keeps its place and its direction, and a straight that joins nothing turns about it. Ring,
  label, minimum radius and typed length are those of *Draw track*.
- Exact values are typed in the inspector, never only dragged (part 03 §3.1).
- Free track from an imported layout shows a section "Imported from" with the format and the brand,
  number and name that the file gives. The fields can be read and copied, not changed.

## 5. Overlays

Each facet of the layout model has its overlay; one is active at a time, chosen in the view.

| Overlay | Drawing | Second cue |
|---|---|---|
| Polarity, electrical facet | Rail of polarity A in `canvas.polarity-a`, solid; polarity B in `canvas.polarity-b` with `pattern.dash` | The dash; the labels "A" and "B" in the legend and the inspector |
| Isolating gap | A short bar across the rail in `text.primary` | Its shape |
| Polarity conflict | The finding marker at the point where A meets B | Error symbol and text |
| Feeder | A filled dot on the rail with a short lead | Its shape and its name |
| Heights and grades | Endpoint heights and signed grades in per cent along the track in `type.number-caption`, on `canvas.background`: heights that the user has set and grades in `text.primary`, heights that follow from them in `text.secondary` | An arrow shows the direction in which the grade is read, to the right or upwards; the inspector says which heights are worked out |
| Blocks and feedback sections | A bracket along the track with the block name | The name |
| Findings of the checks | A marker with the status symbol at the object, `size.icon-small` | Symbol and the findings list |
| Measurements | Dimension lines in `text.secondary` with figures in `type.number-caption` | The figures |
| Distance along the track | The way in `selection.indicator` with `stroke.selection-indicator` along the middle of the track, with the dots of the ruler at the points | The length, or that there is no way, in the label |
| Ruler, protractor | Line, marks and arc in `text.secondary` with `stroke.control`, dots of `size.handle` in `selection.indicator` at the points. The marks are at least `space.2` apart, at powers of ten of the unit, or at halves, quarters and so on of an inch | The figures in the label |

- Heights and grades never cover each other: where there is no room for all, set heights go before
  grades and grades before the other heights. A grade is shown only where its label is not longer than
  the track. Joined ends of the same height have one label.
- The bars of insulated joints belong to the track and show in every view, also without the polarity
  overlay.
- At a zoom where the two rails of a track lie less than 3 dip apart, a track draws as one line and
  the polarity overlay shows a split line along it.
- A finding's marker is drawn over everything else, on a disc of `surface.panel`, so that its
  symbol keeps its contrast; a note takes the information symbol. Where markers would cover each
  other, only that of the worst finding is shown, until the user zooms in. A click on a marker, like its `Click`,
  selects the pieces and opens the findings list at that row; the pointer over it shows its name.
- The findings list is a table with the columns severity, finding and where, the worst first.
  Choosing a row selects its pieces and brings its place into view; Enter goes there. A check shows
  at most 10,000 findings and, behind them, one that says that there are more, at the first piece
  left out. The check for track on other track ends when comparing all track would take too long,
  and says so in a note behind its findings, at the piece where it ended.
- Mark an excessive grade with the warning symbol at the affected track. The finding names the
  gauge, actual grade, exceeded limit and its source. Show enough precision to distinguish the
  two percentages. The warning leaves the track colour unchanged and allows the edit.
- Orange and turquoise have the same lightness, so polarity B always carries its dash
  ([03](03-colour-and-themes.md) §12).

## 6. The accessible alternative

Everything on the plan canvas and the control panel is reachable by keyboard and screen reader
(R-UI-25) in three ways: focusable objects on the canvas, the object list, and the inspector.

| Input | Action on a canvas |
|---|---|
| Tab | Enters the canvas at the focused or first object; the next Tab leaves it |
| Arrow keys | Move the focus to the nearest object in that direction |
| Shift+arrow keys | Move the focus and add the object to the selection |
| Space | Selects the focused object, or removes it from the selection |
| Alt+arrow keys (Option on macOS) | Move the selection by the nudge step; with Shift by ten steps |
| Enter | Opens the focused object in the inspector |
| Shift+F10, Menu key | Opens the context menu of the focused object |
| F6 | Moves to the next panel, such as the object list |

Each object is a node in an AccessKit subtree of the canvas. AccessKit maps its `Canvas` role to
an image on Windows and macOS (part 02 §6.2), so the canvas is a container instead. The first
choice are the graphics roles of AccessKit 0.25.2, and where an adapter drops a role, the fallback
is used. On Windows the M0 spike found both sets usable (O-37): UI Automation receives
`GraphicsDocument` as a document, `GraphicsObject` as a pane, `GraphicsSymbol` as an image and the
fallback as group and button, and NVDA and Narrator read every node of the graphics roles by its
name. On Linux, AT-SPI receives `GraphicsDocument` as a document frame, `GraphicsObject` as a
panel, `GraphicsSymbol` as an image and the fallback as panel and push button, and Orca reads every
node of the graphics roles by its name; with the fallback, Orca speaks only the canvas's name when
the focus enters the canvas, so the graphics roles stay the first choice. Neither set carries the
selected state to UI Automation, and Orca does not speak it from AT-SPI, so on Windows and Linux
the description says it ([08](08-component-format.md) §2). VoiceOver is checked later (O-74).

| Canvas element | Role, first choice | Fallback | Name, for example | States and actions |
|---|---|---|---|---|
| Plan canvas, control panel | `GraphicsDocument` | `Group` | "Plan, layer Station" | Scroll actions, `SetScrollOffset` |
| Track piece, turnout on the plan | `GraphicsObject` | `Group` | "Turnout W3, 24611 left" | Selected; `Focus`, `Click` selects, `ShowContextMenu` |
| Placeholder on the plan | `GraphicsObject` | `Group` | "Placeholder 12, 24611" | As a track piece |
| Drawing object on the plan | `GraphicsObject` | `Group` | "Note, Buy a signal" | As a track piece; its value is the length of a dimension line or the whole text |
| Free endpoint | `GraphicsSymbol` | `Button` | "Free end of W3, 15°" | `Click` brings the piece in hand or the next point of a measurement there; without either it adds the piece to the selection, so that "Join" can follow |
| Finding marker | `GraphicsSymbol` | `Button` | "Error: polarity conflict at W3" | `Click` opens the finding |
| Block on the control panel | `GraphicsObject` | `Group` | "Block B4, occupied, ICE 512" | `ShowContextMenu` |
| Turnout, signal, button on the control panel | `Button` | `Button` | "Turnout W3, set left, locked" | `Click` operates, `ShowContextMenu` |
| Layer, overlay | `Group` | `Group` | "Overlay polarity" | None |

- While the view moves, only the focused object is a node, since the place of every object changes
  with each frame; all objects in view are nodes again once it has rested for 0.2 s.
- While a joint of the plan is insulated, the object list has a column that says which rails.
- The object list is a table ([12](12-components-containers.md) §5) of every object of the canvas
  with its name, which begins with its kind, its layer and its state, filtered by the view; it
  shares the selection with the canvas. Once the plan has several layers or a hidden one, a drop-down
  list "Layer" above it limits it to one layer, also to a hidden one, whose name says so.
- Names come from Fluent messages with the object's data as variables; a state change of the
  focused object is announced politely.

## 7. The 3D view

- The 3D view shows nothing that is not also available elsewhere (R-UI-25, ADR-0012); it is never
  the only way to a value or an action.
- In the Plan workspace, select a path in 3D and set an endpoint height or target grade in the
  inspector's [number field](11-components-input.md#2-number-field). Show the resulting grade
  and direction on the selected track in 3D and any warning as in §5. The object list and
  inspector offer the same edit and results by keyboard and screen reader, including the
  direction in words.
- Its tokens are `scene.background`, `scene.ground` and `scene.grid`; the selected object takes
  `selection.indicator` as its outline. Materials of models are article or Project data, not
  tokens.
- Drag orbits, Shift+drag pans, the wheel follows §3; arrow keys orbit, Ctrl+plus and Ctrl+minus
  zoom. The view is a `Group` in the accessibility tree with a text summary of the camera and the
  selection.
