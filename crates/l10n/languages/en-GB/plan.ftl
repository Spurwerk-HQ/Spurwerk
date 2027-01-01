# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The plan of the layout and the pieces of track on it

# Name of the drawing of the layout, read by screen readers.
plan-canvas = Plan
# The same name with the layer that new track goes on. $layer is its name, or its number if it has none.
plan-canvas-on-layer = Plan, layer { $layer }

# Name of a piece of track, in lists and for screen readers. $kind is its kind, $number a number that the program gave it. In a "slip" two tracks cross and trains can also change from one to the other. "Easement" is track whose curve gets tighter evenly; "bent" is track in any other shape.
piece-name = { $kind ->
    [straight] Straight { $number }
    [curve] Curve { $number }
    [turnout] Turnout { $number }
    [curved-turnout] Curved turnout { $number }
    [crossing] Crossing { $number }
    [slip] Slip { $number }
    [turntable] Turntable { $number }
    [transfer-table] Transfer table { $number }
    [flex] Flex track { $number }
    [easement] Easement { $number }
    [bent] Bent track { $number }
    [placeholder] Placeholder { $number }
   *[other] Track piece { $number }
}
# Name of a piece of track that is an article of a manufacturer. $article is the number of the article, such as 24611; $kind and $number are those of "piece-name".
piece-name-with-article = { piece-name }, { $article }
# Name of something drawn on the plan that is no track, in lists and for screen readers. $kind is its kind, $number a number that the program gave it.
drawing-name = { $kind ->
    [line] Line { $number }
    [dimension] Dimension line { $number }
    [rectangle] Rectangle { $number }
    [ellipse] Ellipse { $number }
    [path] Drawing { $number }
    [marker] Marker { $number }
    [group] Group { $number }
    [table-edge] Table edge { $number }
    [benchwork] Benchwork { $number }
    [building] Building { $number }
    [text] Text { $number }
   *[note] Note { $number }
}
# Name of a text, a note or an imported object on the plan. $text is the beginning of what the user wrote or of what the imported file calls it; $kind and $number are those of "drawing-name".
drawing-name-with-text = { drawing-name }: { $text }

# Said by screen readers about an object of the plan that is selected.
piece-selected = Selected
# Said by screen readers about an object of the plan that is locked against changes.
piece-locked = Locked
# Said by screen readers about an object of the plan that is selected and locked against changes.
piece-selected-and-locked = Selected, locked

# Label beside the pointer while pieces are dragged. $right and $up are how far they have moved, with the unit, negative to the left and down.
plan-moved = Right { $right }, up { $up }
# Label beside the pointer while dragged pieces are about to join the end of another. $angle is how far they turn for it, $gap the distance that closes, with the unit.
plan-joining = Joins: turn { $angle }°, gap { $gap }
# Label at the piece of an article that is about to be placed, while it joins nothing. $article is its number, $angle how far it is turned against the clock.
plan-hand-free = { $article }: turned { $angle }°
# Label at the piece of an article that is about to be placed, while it joins the end of another. $article is its number, $piece the name of the other piece, such as "Straight 3", $angle how far it is turned against the clock and $gap the distance that closes, with the unit.
plan-hand-joining = { $article } at { $piece }: turned { $angle }°, gap { $gap }
# Label at a turnout that is about to be placed, while it would take the place of a part of straight track. $article is its number, $piece the name of a piece of that track, such as "Straight 3", $angle how far it is turned against the clock.
plan-hand-in-line = { $article } fits into { $piece }: turned { $angle }°
# Label at the piece of an article that is about to be placed, while it lies beside another as the track system has it. $article is its number, $piece the name of the other piece, such as "Straight 3", $angle how far it is turned against the clock and $distance how far the two lie apart, with the unit.
plan-hand-beside = { $article } beside { $piece }: turned { $angle }°, distance { $distance }
# Name of a free end of track for screen readers. $piece is the name of the piece, such as "Straight 3", $angle the direction in which the end points, against the clock from the right.
plan-free-end = Free end of { $piece }, { $angle }°
# Label beside the pointer while a straight is drawn. $length is its length with the unit, $angle its direction, against the clock from the right.
plan-drawn-line = Straight: { $length }, { $angle }°
# Label beside the pointer while a curve is drawn. $length is its length and $radius its smallest radius, both with the unit, $angle how far it turns against the clock.
plan-drawn-bend = Curve: { $length }, radius { $radius }, { $angle }°
# Label beside the pointer while no track leads there, because it would have to turn back.
plan-drawn-no-way = No curve leads there without a kink
# Label beside the pointer while no track can be drawn between two free ends. $radius is the minimum radius of the Project with the unit.
plan-drawn-too-tight = Too tight: the minimum radius is { $radius }

## The ruler and the protractor

# Label at the point where a measurement will begin. $x and $y are its coordinates with the unit, $x to the right and $y up.
plan-measured-point = X { $x }, Y { $y }
# Label of the ruler. $distance is the distance between its two points and $angle its direction against the clock from the right; $right and $up are the way from the first point to the second, negative to the left and down. Lengths have their unit.
plan-measured-way = { $distance } at { $angle }°: right { $right }, up { $up }
# Label of the protractor. $angle is the angle between the ways from its first point to the two others, up to 180.
plan-measured-angle = Angle: { $angle }°
# Label of the tool "Distance along the track". $distance is the length of the shortest way that a train can take between the two points, with its unit.
plan-measured-track = { $distance } along the track
# Label of the tool "Distance along the track" when no train can go from one point to the other without turning back, or when a point does not lie on track.
plan-measured-no-track = No way along the track

# Label beside the pointer while a rectangle or an ellipse is drawn. $width and $height are its size with the unit.
plan-drawn-frame = { $width } × { $height }

## Commands for the plan, in the menus "Edit" and "View"

# Command that selects every object of the plan except those on hidden or locked layers.
command-select-all = Select all
# Command that selects all track that is joined to the selected pieces, directly or through other pieces.
command-select-connected = Select connected track
# Command that selects the track around the selected pieces up to the next turnouts.
command-select-run = Select up to the turnouts
# Command that selects the shortest way along the track between the two selected pieces.
command-select-way = Select shortest way
# Command that selects every piece of the articles that the selected pieces belong to.
command-select-same = Select same articles
# Command that copies the selected objects and takes them away.
command-cut = Cut
# Command that copies the selected objects, so that they can be pasted into any Project.
command-copy = Copy
# Command that places copies of the objects that were copied or cut last.
command-paste = Paste
# Command that takes the selected objects of the plan away.
command-delete = Delete
# Command that locks the selected objects against changes.
command-lock = Lock
# Command that lets the selected objects be changed again.
command-unlock = Unlock
# Command that shows the plan larger.
command-zoom-in = Zoom in
# Command that shows the plan smaller.
command-zoom-out = Zoom out
# Command that shows the plan in its real size on the screen.
command-zoom-full-size = Zoom to 100 %
# Command that shows the whole plan.
command-zoom-fit = Zoom to fit
# Command with a check mark: while it is on, the plan shows dots at the grid spacing of the Project.
command-show-grid = Show grid
# Command with a check mark: while it is on, objects that are moved, placed or drawn go to the nearest dot of the grid on the plan.
command-snap-to-grid = Snap to grid
# Command with a check mark: while it is on, the plan shows the heights of the ends of track and the grades between them.
command-show-heights = Heights and grades

## The line below the plan, which names the tool in use, and the empty plan. Where the hint does not fit it is cut, so the most important words come first

# Name of what the user does while a piece from the Catalogue hangs at the pointer, in the place of the name of a tool.
tool-place = Place a piece
# Hint beside "Place a piece". The ring appears at free ends of other track near the piece.
tool-place-hint = Click where the piece belongs. A ring marks the track that it joins.
# Button at the end of the line. It puts the tool or the piece away and goes back to selecting. Keep it short.
tool-end = Done
# Hint beside the tool "Select and move".
tool-select-hint = Click to select. Drag to move the selection or to select several objects.
# The same in a Project that can only be looked at.
tool-select-only-hint = Click to select. Drag to select several objects.
# Hint beside the tool "Draw track".
tool-draw-hint = Drag from one point to another. From a free end, the track goes on without a kink.
# Hint beside the tool "Cut track".
tool-cut-hint = Click the track where you want to cut it.
# Hint beside the tools "Line" and "Dimension line".
tool-line-hint = Drag from one end to the other.
# Hint beside the tools "Rectangle" and "Ellipse".
tool-area-hint = Drag from one corner to the opposite one.
# Hint beside the tool "Text".
tool-text-hint = Click where the text begins.
# Hint beside the tool "Note".
tool-note-hint = Click the place that the note is about.
# Hint beside the tool "Ruler".
tool-ruler-hint = Click two points, or drag from one to the other.
# Hint beside the tool "Protractor", which measures an angle.
tool-protractor-hint = Click the point between the two sides, then a point on each side.
# Hint beside the tool "Distance along the track".
tool-track-way-hint = Click two points on track.
# Shown in the middle of a plan that has nothing in it, above the button of the next message.
plan-empty = Your layout goes here. Take track from the Catalogue, or draw it with the tools in the menu Track.
# Button below that text; it goes to the panel "Catalogue".
plan-empty-catalogue = Go to the Catalogue

## The panel "Objects", a table of everything in the plan

# Shown instead of the table while the plan has nothing in it.
objects-empty = The plan is empty.
# Shown in place of the list of objects when every object lies on a hidden layer.
objects-all-hidden = All objects are on hidden layers.
# Shown in place of the list of objects when the layer chosen above it has none.
objects-none-on-layer = No objects on this layer.
# First choice of the field "Layer" above the list of objects: the objects of all layers that the plan shows. In a narrow field, so it has to be short.
objects-layers-shown = All shown
# Choice of the field "Layer" above the list of objects: a layer that the plan does not show. $name is the name of the layer.
objects-layer-hidden = { $name } (hidden)
# Title of the column with the names of the objects, such as "Straight 2".
objects-name = Name
# Title of the column with the layer of the plan that each object lies on.
objects-layer = Layer
# Name of a layer of the plan that the user gave no name. $number is a number that the program gave it.
layer-without-name = Layer { $number }
# Title of the column that says what is special about an object, such as "Locked".
objects-state = State
# Title of the column of the object list that tells which rails the joints of a piece interrupt.
objects-insulation = Insulation
# Stands in the column "Insulation" when the joints of a piece differ in the rails that they interrupt.
objects-insulated-several = Several joints insulated
# State of a piece of track whose article this computer does not have, so that its shape is unknown.
objects-missing = Article missing
# State of a piece of track that is locked against changes and whose article this computer does not have.
objects-missing-and-locked = Article missing, locked

## The panel "Layers", a table of the layers of the plan with a form for the active one

# Title of the column with the names of the layers.
layers-name = Layer
# Title of the column with the number of objects on each layer: pieces of track, lines, texts and so on. Keep it short.
layers-objects = Objects
# Title of the column that says what is special about a layer, such as "Locked".
layers-state = State
# Read aloud with the row of the layer that the user works on; new track goes on it.
layers-active = active
# State of a layer that the plan does not show.
layers-hidden = Hidden
# State of a layer whose objects cannot be changed.
layers-locked = Locked
# State of a layer that the plan does not show and whose objects cannot be changed.
layers-hidden-and-locked = Hidden, locked
# Label of the field for the name of the active layer.
layer-name = Name
# Check box: the plan shows the layer.
layer-visible = Visible
# Check box: the objects of the layer cannot be changed, and nothing new goes on it.
layer-locked = Locked
# Check box: the layer holds a module, a part of the layout that can be used on its own.
layer-module = Module
# Hint below that check box.
layer-module-hint = A part of the layout that can be used on its own.
# Label of the field for the colour of the track and the drawing objects of the layer.
layer-objects-colour = Colour of the objects
# Hint below that field. The value is a colour as in web pages.
layer-colour-hint = Such as #C62828. Leave it empty for the colour of the theme.
# Error below that field.
layer-colour-wrong = Enter # and six digits from 0 to 9 and A to F, such as #C62828.
# Hint below that field: the colour differs little from the ground of the plan.
layer-colour-faint = This colour is hard to see on the plan.
# Button that adds a layer on top of the others.
layer-add = Add layer
# Button that deletes the active layer. It works only while the layer is empty.
layer-remove = Delete layer

## The panel "Inspector", a form with the values of the selected objects

# Shown instead of the form while nothing is selected.
inspector-empty = Select something in the plan to see its values.
# Heading of the form while several objects are selected. $count is how many.
inspector-several = { $count ->
    [one] { $count } object
   *[other] { $count } objects
}
# Name of the first part of the form, with the measures of the track.
inspector-track = Track
# Length of a piece of track along its longest way.
inspector-length = Length
# Length of all selected pieces of track together.
inspector-total-length = Total length
# Radius of a curve of track, up to the middle of the track.
inspector-radius = Radius
# Angle by which a curve of track turns.
inspector-angle = Angle
# Label of the length of the shortest way along the track between two selected pieces, without the pieces themselves.
inspector-way-between = Way between
# The least radius that a piece of track has along its way.
inspector-smallest-radius = Smallest radius
# Heading of the part of the form with what the file of another program says about a piece of track that no article matches.
inspector-imported = Imported from
# Label of the name of the program whose file the piece came from. Beside the field, so it has to be short.
inspector-imported-format = Format
# Label of the brand that the file names for the piece. Beside the field, so it has to be short.
inspector-imported-brand = Brand
# Label of the article number that the file names for the piece. Beside the field, so it has to be short.
inspector-imported-number = Number
# Label of the name that the file gives the piece. Beside the field, so it has to be short.
inspector-imported-name = Name
# Heading of the part of the form that says where the object lies.
inspector-position = Position
# How far the start of the object lies to the right of the origin of the plan.
inspector-x = X
# How far the start of the object lies above the origin of the plan.
inspector-y = Y
# Direction of the track at its start, 0 to the right and 90 to the top of the plan.
inspector-direction = Direction
# Heading of the part of the form with the joints between the object and the track beside it.
inspector-joints = Joints
# Label of the choice of what a joint does. $number is the number of the end of the object, from 1.
inspector-joint = End { $number }
# The joint conducts in both rails.
joint-conducting = Conducting
# The joint is insulated in the left rail, seen in the direction in which the track leaves the object.
joint-insulated-left = Left rail insulated
# The joint is insulated in the right rail, seen in the direction in which the track leaves the object.
joint-insulated-right = Right rail insulated
# The joint is insulated in both rails.
joint-insulated-both = Both rails insulated

# Heading of the part of the form with the heights of the ends of a piece of track and its grades.
inspector-heights = Heights and grades
# Label of the height of one end of the track. $number is the number of the end, from 1. Beside the field, so it has to be short.
inspector-height = Height { $number }
# Stands in the empty field of a height that the user has not set: the one that follows from the heights set elsewhere. $height is a number such as 12.5; its unit stands behind the field.
inspector-height-worked-out = { $height } (worked out)
# Stands in the empty field of a height that neither the user has set nor other heights tell.
inspector-height-unknown = Not set
# Label of the grade of the track from one end to another. $from and $to are the numbers of the ends, from 1. Beside the field, so it has to be short.
inspector-grade = Grade { $from } to { $to }
# A grade in words. $percent is a number without a sign, such as 2.5; $way is "up", "down" or "level" where the track neither rises nor falls.
grade-in-words = { $way ->
    [up] { $percent } % up
    [down] { $percent } % down
   *[level] Level
}
# A grade beside the track in the plan, with its sign and as short as possible. $percent and $way as above.
grade-signed = { $way ->
    [up] +{ $percent } %
    [down] −{ $percent } %
   *[level] 0 %
}

# Heading of the part of the form that says what the track lies on and what covers it.
inspector-bed = Track bed
# Label of the choice of what the track lies on. Beside the field, so it has to be short.
inspector-support = Lies on
# The track lies on the table or on the ground of the layout.
support-ground = Table or ground
# The track lies on roadbed: a strip that carries it above the table.
support-roadbed = Roadbed
# The track lies on a bridge.
support-bridge = Bridge
# Check box: the track cannot be seen from above, as in a tunnel.
inspector-hidden = Hidden from view
# Check box: no sleepers can be seen, as on track in a street.
inspector-sleepers-covered = Sleepers covered
# Heading of the part of the form that says what a drawing object stands for on the layout.
inspector-purpose = Meaning
# Label of the choice of what a drawing object stands for, such as a table edge. Beside the field, so it has to be short.
inspector-stands-for = Stands for
# The drawing object stands for nothing on the layout; it only explains the plan.
purpose-sketch = Nothing
# The drawing object is an edge of the table that carries the layout.
purpose-table-edge = Table edge
# The drawing object is a piece of the timber that carries the layout.
purpose-benchwork = Benchwork
# The drawing object is the outline of a building or of another object beside the track.
purpose-building = Building
# Label of the choice of the cross-section of a piece of timber. Beside the field, so it has to be short.
inspector-profile = Profile
# Cross-section of a piece of timber: a single board.
profile-rectangular = Rectangular
# Cross-section of a piece of timber: two boards joined in the form of the letter L.
profile-l-girder = L-girder
# Cross-section of a piece of timber: two boards joined in the form of the letter T.
profile-t-girder = T-girder
# Label of the field with the width of the cross-section of a piece of timber, its shorter side. Beside the field, so it has to be short.
inspector-timber-width = Width
# Label of the field with the height of the cross-section of a piece of timber, its longer side. Beside the field, so it has to be short.
inspector-timber-height = Height
# Label of the choice of the side that a piece of timber lies on. Beside the field, so it has to be short.
inspector-laid = Laid
# The piece of timber lies on its narrow side.
laid-on-edge = On edge
# The piece of timber lies on its wide side.
laid-flat = Flat
# Heading of the part of the form with the layer and the lock.
inspector-arrangement = Arrangement
# Label of the field that turns all selected objects about their middle by the angle typed into it, against the clock. Beside the field, so it has to be short.
inspector-turn-by = Turn by
# The layer of the plan on which the object lies.
inspector-layer = Layer
# Check box: the object cannot be moved, changed or deleted.
inspector-locked = Locked

## The menu "Track"

# Tool in the menu "Track": the mouse selects and moves objects.
command-tool-select = Select and move
# Tool in the menu "Track": the mouse draws new track.
command-tool-draw = Draw track
# Tool in the menu "Track": a click cuts a piece of track in two.
command-tool-cut = Cut track
# Tool in the menu "Drawing": measures the distance between two points of the plan.
command-tool-ruler = Ruler
# Tool in the menu "Drawing": measures the angle between two ways from a point of the plan.
command-tool-protractor = Protractor
# Tool in the menu "Drawing": measures the shortest way along the track between two points on it.
command-tool-track-way = Distance along the track
# Command that adds a straight at the free end of the selected piece.
command-add-straight = Add straight
# Command that adds a curve to the left at the free end of the selected piece.
command-add-curve-left = Add curve to the left
# Command that adds a curve to the right at the free end of the selected piece.
command-add-curve-right = Add curve to the right
# Command that opens a dialog, in which the user enters the measures of new track.
command-new-shape = New track by measures…
# Command that opens a dialog, which lays track parallel to the selected track.
command-parallel-track = Parallel track…
# Command that turns the piece of track that is about to be placed, or else the selected pieces, against the clock.
command-turn-left = Turn left
# Command that turns the piece of track that is about to be placed, or else the selected pieces, with the clock.
command-turn-right = Turn right
# Command that mirrors the selected pieces so that their left and right sides change places on the plan.
command-mirror-left-to-right = Mirror left to right
# Command that mirrors the selected pieces so that their upper and lower sides change places on the plan.
command-mirror-top-to-bottom = Mirror top to bottom
# Command that moves the selected pieces up or down until all begin at the same height on the plan.
command-align-row = Align in a row
# Command that moves the selected pieces left or right until all begin one above the other on the plan.
command-align-column = Align in a column
# Command that turns the selected pieces until all lead in the same direction.
command-align-direction = Align directions
# Command that joins the free ends of the two selected pieces, with new track between them if they are apart.
command-join-track = Join
# Command that parts the selected pieces from all track that they are joined to.
command-separate-track = Separate
# Command that cuts the selected piece in its middle.
command-halve-track = Cut in the middle
# Command that makes one piece of track of the two that are selected.
command-merge-track = Make one piece
# Command that opens a dialog, which eases the way from the one of the two selected pieces into the other. An easement is a curve that gets tighter bit by bit.
command-ease-track = Easement…
# Command that opens a dialog, in which the user enters another shape for the selected piece.
command-change-shape = Change shape…
# Command that opens a dialog, in which the user gives the selected straight track another length.
command-lengthen-track = Change length…
# Command that opens a dialog, in which the user slides the selected turnout along the straight track beside it.
command-slide-turnout = Slide turnout…

## What the checks of the plan find

# How bad a finding of the checks is: the layout breaks a limit or cannot work.
severity-error = Error
# How bad a finding of the checks is: the layout may not work as planned.
severity-warning = Warning
# How bad a finding of the checks is: something that is often intended, such as the end of a siding.
severity-note = Note
# Name of the marker of a finding on the plan, read by screen readers. $severity is "Error", "Warning" or "Note", $text says what was found, $pieces names the pieces of track.
finding-marker = { $severity }: { $text }, { $pieces }
# The two pieces of track that a finding is about, by their names.
finding-pieces = { $one } and { $other }
# Finding: a piece of track is curved too tightly. $radius is its smallest radius, $minimum the smallest that the user allows, both with the unit.
finding-radius = Radius { $radius } is below the minimum of { $minimum }
# Finding: two ends of track nearly meet but are not joined. $gap is their distance with the unit.
finding-gap = Gap of { $gap }
# Finding: nothing is joined to an end of track.
finding-loose-end = Free end
# Finding: two pieces of the same layer lie on each other or cross without a crossing.
finding-overlap = Lies on other track
# Finding: two pieces of different layers lie on each other. That is right where one passes over the other.
finding-overlap-layers = Lies on track of another layer
# Finding: this part of the track is not joined to the longest part of the layout. $length is a length with its unit.
finding-stranded = Not joined to the rest, { $length } long
# Stands after the last finding of a check that found more than the findings list and the plan can hold.
finding-more = This check found more than is shown
# Stands after the last finding of the check "Track on other track" if comparing all the track would take too long.
finding-incomplete = This check stopped before it had looked at all the track
# Name of the check that compares radii with the minimum of the project.
check-minimum-radius-name = Minimum radius
# What the check "Minimum radius" does.
check-minimum-radius-description = Finds track with a radius below the minimum of the project.
# Name of the check that looks for ends of track without a connection.
check-loose-ends-name = Free ends and gaps
# What the check "Free ends and gaps" does.
check-loose-ends-description = Finds ends of track that nothing is joined to.
# Name of the check that looks for track on top of other track.
check-overlaps-name = Track on other track
# What the check "Track on other track" does.
check-overlaps-description = Finds track that lies on other track or crosses it without a crossing.
# Name of the check that looks for parts of the track without a connection to the rest.
check-stranded-track-name = Separate track
# What the check "Separate track" does.
check-stranded-track-description = Finds parts of the track that are not joined to the longest one.

## The panel "Findings", a table of what the checks found

# Shown instead of the table while the checks find nothing.
findings-empty = The checks find nothing.
# Title of the column that says how bad a finding is.
findings-severity = Severity
# Title of the column that says what was found.
findings-text = Finding
# Title of the column that names the pieces of track.
findings-pieces = Where

## The dialog "Parallel track", which lays track beside the selected track

# Title of the dialog.
parallel-title = Parallel track
# Button that lays the track and closes the dialog.
parallel-lay = Lay track
# Label of the field for the side of the selected track on which the new track lies.
parallel-side = Side
# Choice in the field "Side".
parallel-left = Left
# Choice in the field "Side".
parallel-right = Right
# Explains the field "Side". The focused piece is the one of the selected pieces with the focus ring.
parallel-side-hint = Seen along the focused piece, from its first endpoint on.
# Label of the field for the number of new tracks next to each other.
parallel-count = Number of tracks
# Label of the field that chooses a standard distance between tracks.
parallel-place = Standard distance
# Choice in the field "Standard distance": the distance between stations. NEM 112 is the number of a standard.
parallel-open-line = Open line (NEM 112)
# Choice in the field "Standard distance": the distance inside stations. NEM 112 is the number of a standard.
parallel-station = Station (NEM 112)
# Choice in the field "Standard distance": the distance for American railways since 1969. NMRA RP-7.1 is the number of a standard.
parallel-since-1969 = Since 1969 (NMRA RP-7.1)
# Choice in the field "Standard distance": the distance for American railways between 1920 and 1969. NMRA RP-7.1 is the number of a standard.
parallel-since-1920 = 1920 to 1969 (NMRA RP-7.1)
# Choice in the field "Standard distance": the distance for American railways before 1920 and for narrow gauge. NMRA RP-7.1 is the number of a standard.
parallel-before-1920 = Before 1920, narrow gauge (NMRA RP-7.1)
# Choice in the field "Standard distance": the distance for which a track system is made. $name is the name of the system, such as "C Track".
parallel-system = { $name } (track system)
# Stands in the field "Standard distance" while the distance is another one.
parallel-own-distance = Other distance
# Label of the field for the distance between the centres of neighbouring tracks.
parallel-distance = Distance
# Explains the field "Distance".
parallel-distance-hint = From the centre of one track to the centre of the next. In curves, long vehicles need a larger distance than on straight track.
# Error in the dialog: a curve is so tight that the track on its inner side would have no radius left.
parallel-too-far = On this side, a curve is too tight for this distance. Choose a smaller one, fewer tracks or the other side.

## Joining two free ends and cutting track

# Title of the dialog that chooses the track between two free ends.
join-title = Join track
# Button that lays the track and closes the dialog.
join-apply = Join
# Label of the field that chooses the kind of track.
join-kind = Track between the ends
# Choice in the field "Track between the ends": a single straight or a single arc.
join-plain = One straight or arc
# Choice in the field "Track between the ends": a straight piece and an arc that touches it.
join-straight-and-arc = Straight and arc
# Choice in the field "Track between the ends": a curve whose radius changes all the time.
join-bent = Smooth curve
# Tells what the chosen track is like. $radius is its smallest radius and $length its length, each with its unit.
join-result = Smallest radius { $radius }, length { $length }.
# Message after two free ends were joined by moving track. $count is the number of pieces that moved, $gap the distance with its unit and $angle the angle in degrees by which they turned.
join-moved = { $count ->
    [one] Joined: one piece moved by { $gap } and turned by { $angle }°.
   *[other] Joined: { $count } pieces moved by { $gap } and turned by { $angle }°.
}
# Title of the question before an article is cut.
cut-title = Cut this article?
# Text of the question. $name is the name of the piece, such as "Straight 12, 24188".
cut-text = { $name } becomes two parts that cannot be made one piece again. The parts list goes on counting the whole article. You can undo the cut.
# Button that cuts the article.
cut-apply = Cut

## The dialogs "Change length" and "Slide turnout", which lay straight track anew

# Title of the dialog that gives straight track another length.
lengthen-title = Change length
# Button that carries out the dialog "Change length".
lengthen-apply = Change
# Label of the field for the length that the user would like.
lengthen-wish = Length
# Label of the field that offers the lengths which the track can have, those next to the wanted one.
lengthen-offers = Possible length
# Explains the field "Possible length".
lengthen-hint = The lengths next to the wanted one that straights of the track system add up to. The smaller side of the track beside it moves along.
# Title of the dialog that slides a turnout along its line.
slide-title = Slide turnout
# Button that carries out the dialog "Slide turnout".
slide-apply = Slide
# Label of the field for the distance by which the user would like to slide the turnout.
slide-wish = Distance
# Label of the field that offers the distances by which the turnout can slide, those next to the wanted one.
slide-offers = Possible distance
# Explains the field "Possible distance".
slide-hint = The distances next to the wanted one for which straights of the track system fill both sides. A negative distance leads the other way. Track at the branch moves along.
# Error in both dialogs: the Catalogue has no straights that add up to another length.
refit-nothing = Straights of this track system make no other length here. Import more articles, or bridge a gap with free track.
# Notice after a turnout took the place of straight track. $length is the length of the gap that is left, with its unit.
fitted-with-gap = No straight of this track system fills the last { $length }. The gap stays open.

## The dialog "Easement", which eases the way from one piece of track into a tighter one

# Title of the dialog. An easement is a curve between a straight and an arc that gets tighter bit by bit.
easement-title = Easement
# Button that carries out the choice and closes the dialog.
easement-apply = Apply
# Label of the field that chooses the easement.
easement-kind = Easement
# Explains the field "Easement"; "Normal" is one of its choices. $standard is the number of a standard, such as NEM 113. $edition is the year of its edition. $date is the day on which the value was read there.
easement-kind-origin = Normal has the offset of { $standard } for the gauge of the Project (edition { $edition }, read on { $date }).
# Explains the field "Easement" where it offers no easements of usual length.
easement-no-gauge = Sharp, normal and broad easements need a gauge in the Project settings for which NEM 113 has a value.
# Choice in the field "Easement": the pieces follow each other directly.
easement-none = None
# Choice in the field "Easement": half as long as the normal one.
easement-sharp = Sharp
# Choice in the field "Easement": the usual length.
easement-normal = Normal
# Choice in the field "Easement": half as long again as the normal one.
easement-broad = Broad
# Choice in the field "Easement": a clothoid whose length the user enters. A clothoid is the curve whose curvature grows evenly.
easement-clothoid = Clothoid of your own length
# Label of the field for the length of the clothoid.
easement-length = Length
# Tells what the choice makes of the track. $length is the length of the easement, $offset how far it moves the curve away from the straight, $radius the radius of the tighter piece afterwards; all with their unit.
easement-result = Length { $length }, offset { $offset }. The radius of the curve becomes { $radius }.
# Error in the dialog: the two pieces are too short for the easement.
easement-too-long = The pieces are too short for this easement. Choose a shorter one or lengthen the pieces.

## The dialogs "New track by measures" and "Shape", which take the measures of a piece of track

# Title of the dialog that makes new track.
shape-new-title = New track by measures
# Button that lays the new track and closes the dialog.
shape-lay = Lay track
# Title of the dialog that gives a piece of track another shape.
shape-change-title = Shape of the track
# Button that gives the piece its new shape and closes the dialog.
shape-apply = Apply
# Label of the field that chooses the kind of the shape.
shape-kind = Shape
# Choice in the field "Shape".
shape-straight = Straight
# Choice in the field "Shape": an arc given by the place and the direction in which it begins.
shape-arc = Arc from its start
# Choice in the field "Shape": an arc given by the centre of its circle.
shape-arc-around = Arc around a centre
# Choice in the field "Shape": an arc given by its two ends.
shape-arc-on-chord = Arc between two ends
# Choice in the field "Shape".
shape-circle = Circle
# Choice in the field "Shape": a curve whose curvature grows evenly.
shape-clothoid = Clothoid
# Choice in the field "Shape": a curve that two handles pull into its form.
shape-bezier = Bézier curve
# Label of the field for the place of the start from left to right.
shape-start-x = Start X
# Label of the field for the place of the start from bottom to top.
shape-start-y = Start Y
# Label of the field for the place of the end from left to right.
shape-end-x = End X
# Label of the field for the place of the end from bottom to top.
shape-end-y = End Y
# Label of the field for the place of the centre of a circle from left to right.
shape-centre-x = Centre X
# Label of the field for the place of the centre of a circle from bottom to top.
shape-centre-y = Centre Y
# Label of the field for the place of the handle at the start of a Bézier curve from left to right.
shape-first-handle-x = Handle 1 X
# Label of the field for the place of the handle at the start of a Bézier curve from bottom to top.
shape-first-handle-y = Handle 1 Y
# Label of the field for the place of the handle at the end of a Bézier curve from left to right.
shape-second-handle-x = Handle 2 X
# Label of the field for the place of the handle at the end of a Bézier curve from bottom to top.
shape-second-handle-y = Handle 2 Y
# Label of the field for the direction in which the track begins.
shape-direction = Direction
# Label of the field for the angle at which an arc begins, seen from the centre of its circle.
shape-from = Begins at
# Label of the field for the length of the track.
shape-length = Length
# Label of the field for the radius of an arc.
shape-radius = Radius
# Label of the field for the angle by which an arc turns.
shape-angle = Angle
# Label of the field for the side to which an arc turns.
shape-side = Turns to the
# Choice in the field "Turns to the".
shape-left = Left
# Choice in the field "Turns to the".
shape-right = Right
# Label of the field for the radius at the start of a clothoid.
shape-start-radius = Start radius
# Label of the field for the radius at the end of a clothoid.
shape-end-radius = End radius
# Explains the fields "Start radius" and "End radius".
shape-radii-hint = 0 is straight. A radius below 0 turns to the right.
# Tells what the measures make of straight track. $length is the length with its unit.
shape-result-straight = Length { $length }.
# Tells what the measures make of curved track. $length is the length, $radius the smallest radius; both with their unit.
shape-result-curve = Length { $length }, smallest radius { $radius }.
# Says how closely the new shape follows the piece as it lies now. $distance is the largest distance between the two with the unit.
shape-deviation = Largest deviation from the way before: { $distance }.
# Explains that the new shape is not the same way in another form, so that the far end may move. $distance is the largest distance from the way before with the unit.
shape-deviates = The track leads another way than before, by up to { $distance }. What no longer meets it comes apart.
# Error in the dialog: the user chose another kind of shape, and none of that kind follows the piece. $distance is the largest distance from the way before with the unit.
shape-no-such-way = This shape cannot follow the piece: it would lead another way, by up to { $distance }. To lay it like that, change a measure.
# Error in the dialog: the two ends of an arc do not lie on one circle of this radius.
shape-radius-too-small = The ends lie further apart than a circle of this radius is wide.
# Error in the dialog: the measures make no track.
shape-impossible = These measures make no track.

## The menu "Drawing" and the dialogs for a drawing object: a line, a dimension line, a rectangle, an ellipse, a text or a note on the plan

# Command that opens the dialog for a new drawing object.
command-new-drawing = New drawing object by measures…
# Command that opens the dialog for the selected drawing object.
command-change-drawing = Change drawing object…
# Command that replaces the selected groups of drawings, such as an imported building, by the lines, areas and texts that they consist of.
command-ungroup = Ungroup
# Command that opens the link of the selected note in the web browser, and title of the dialog that says why it does not open.
command-open-link = Open link
# Shown when no web browser opened the link of a note. $address is the address of the page.
link-not-opened = No program opened the link. Open this address in a web browser: { $address }
# Title of the dialog for a new drawing object whose kind the user chooses.
drawing-new-title = New drawing object
# Title of the dialog that changes a drawing object.
drawing-change-title = Change drawing object
# Button that adds the drawing object to the plan and closes the dialog.
drawing-add = Add
# Label of the field that chooses the kind of a new drawing object.
drawing-kind = Kind
# Kind of drawing object: a straight line. Also the tool that draws one.
drawing-line = Line
# Kind of drawing object: a line that gives the distance of two points. Also the tool that draws one.
drawing-dimension = Dimension line
# Kind of drawing object: a rectangle. Also the tool that draws one.
drawing-rectangle = Rectangle
# Kind of drawing object: an ellipse or a circle. Also the tool that draws one.
drawing-ellipse = Ellipse
# Kind of drawing object: text that the plan shows. Also the tool that places it and the title of its dialog.
drawing-label = Text
# Kind of drawing object: a note, which the plan shows as a small symbol. Also the tool that places it and the title of its dialog.
drawing-note = Note
# Label of the field with the words of a text or a note.
drawing-text = Text
# Label of the field with the address of a web page that a note leads to. Keep it short.
drawing-link = Link
# Error below the field "Link".
drawing-link-wrong = A link begins with https:// or http://.
# Label of the field for how far a dimension line runs beside the points that it measures. Keep it short.
drawing-offset = Distance
# Label of the field for the size of the letters on the layout. Keep it short.
drawing-text-size = Text size
# Label of the field for the width of a rectangle or an ellipse.
drawing-width = Width
# Label of the field for the height of a rectangle or an ellipse on the plan.
drawing-height = Height
# Label of the field for how far to the right a note lies.
drawing-place-x = Place X
# Label of the field for how far up on the plan a note lies.
drawing-place-y = Place Y
# Hint in the dialog while the field "Text" is empty.
drawing-text-missing = Enter the text that the plan shows.
# Error in the dialog: the text has more than 10,000 characters.
drawing-text-too-long = The text is too long.
# Error in the dialog: both ends of a line lie at the same place, for example.
drawing-impossible = These measures show nothing.

## Why the Project did not take an edit. Each appears in a toast at the corner of the window.

# Toast for a reason that has no words of its own.
refused = Nothing was changed: the plan does not allow this.
# Toast: an object, a layer or an end of track that the edit is about is no longer there.
refused-gone = Nothing was changed: what this is about is no longer on the plan.
# Toast: the article of a piece is missing, so the program does not know its shape.
refused-shape-missing = Nothing was changed: the article of a piece is missing. Import it first.
# Toast: at least one of the objects, or the layer it lies on, is locked.
refused-locked = Nothing was changed: something in the selection or its layer is locked. Unlock it first.
# Toast: an end of track that was to be joined is joined to another one.
refused-connected = Nothing was changed: the end is already joined to other track. Separate it first.
# Toast: two ends of track do not meet closely enough to be joined.
refused-apart = Nothing was changed: the ends do not meet. Move them together or close the gap with track.
# Toast: a piece of track with a fixed shape cannot be cut, joined into one piece or bent.
refused-fixed-article = Nothing was changed: an article keeps its shape. It cannot be bent or made one piece with other track, and track with several ways cannot be cut.
# Notice: the command needs straight track beside the selected or held piece, and there is none.
refused-not-straight = Nothing was changed: there is no straight track here that can be laid anew.
# Notice: the turnout needs more straight track than there is.
refused-no-room = Nothing was changed: the straight track here is too short.
# Notice: the change would pull apart track that leads back to itself.
refused-closed-loop = Nothing was changed: the track is part of a loop that would open.
# Track between the two ends would have a smaller radius than the Project allows.
refused-too-tight = Nothing was changed: track between these ends would be tighter than the smallest radius of the Project. Move the ends further apart.
# Toast: no known article is the mirror image of the one that was to be mirrored.
refused-no-counterpart = Nothing was changed: the Catalogue has no mirrored article for a piece.
# Toast: a layer that still holds objects, or the only one, was to be deleted.
refused-layer-in-use = Nothing was changed: the layer still holds objects, or it is the only one.
# Toast: a curve with these values does not exist.
refused-curve = Nothing was changed: no track has this shape.
# Toast: a value is larger or smaller than the plan can hold.
refused-out-of-range = Nothing was changed: a value is out of range.
# Toast: the plan cannot hold more objects, or its track would have more curves than a plan can have.
refused-full = Nothing was changed: the plan can hold no more objects.
# Toast: a file was to be attached to a note, or notes with files were pasted.
refused-too-many-files = Nothing was changed: the Project can hold at most 900 attached files with 200 MiB in all.
# Toast: the Project already has another version of the same article.
refused-other-version = Nothing was changed: the Project uses the article in another version.
