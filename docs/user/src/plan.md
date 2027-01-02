# The track plan {#the-track-plan}

The panel *Track plan* in the workspace *Plan* shows your layout from above. You can lay track of the
makers from the Catalogue, and draw track that belongs to no maker.

The line below the plan names the tool that you use and says what the mouse does with it. *Done* puts the
tool away and takes you back to selecting.

## Move around {#move}
| What you want | Mouse and touchpad | Keys |
|---|---|---|
| Move the plan | Turn the wheel, with Shift sideways. Or drag with the middle button, or with the left one while you hold Space | |
| Zoom in and out | Turn the wheel while you hold Ctrl, or pinch with two fingers | Ctrl+Plus, Ctrl+Minus |
| Show the real size | | Ctrl+0 |
| Show the whole layout | *View > Zoom to fit* | |

On macOS, hold ⌘ instead of Ctrl. If you would rather zoom with the wheel alone, turn on *Mouse wheel
zooms* in the settings.

A closer look shows more: first the middle of the track, then its rails, then the sleepers.

## Place articles {#place}

The panel *Catalogue* lists the articles you can lay. How they get there is described under
[Articles of track](articles.md).

1. Type part of a number or a name into the search field. *Size* and *Brand* narrow the list further.
2. Click the article. A piece of it is now in your hand and follows the pointer.
3. Click on the plan to place it. Near a free end of other track the piece joins it, and a ring marks
   that end. Hold Alt to place it without joining.

**Flexible track:** the first click fixes where it begins, and the second lays it to where the pointer is.
In between, it bends with the pointer and joins free ends without a kink. It keeps the smallest radius that
you set for the Project; where that is impossible, the text beside it says so and nothing is laid. A piece
may be longer than the one you buy: the parts list counts how many pieces it takes. Press Esc to choose
another beginning. You change its shape later with *Track > Change shape…*.

**Track side by side:** a straight that you hold near a straight goes to the distance its track system has
between two tracks. If the system names none, that is the distance of the standard for the scale.
A curve that you hold near a curve goes around the same centre, if the two have neighbouring radii of the
system. The text beside the piece says how far the two lie apart. With the keyboard, use
*Track > Parallel track…*.

The next piece of the same article then goes on at the end of the last one. Press Esc when you are done.

With the keyboard, press the down arrow in the search field to reach the list, and Enter to take an
article. On the plan these keys work:

| Keys | What they do with the piece in your hand |
|---|---|
| Arrow keys | Go to the next free end in that direction |
| Ctrl+R, Ctrl+Shift+R | Turn the piece. At a free end, its next end goes there |
| Alt+arrow keys | Move the piece by 1 mm, with Shift by 10 mm |
| Enter | Place the piece |
| Esc | Put the piece away |

## Draw track {#lay}

Choose *Track > Draw track* and drag from one point to another.

- In an empty place you get a straight.
- From the free end of other track, the new track goes on without a kink: straight on if you drag
  straight ahead, otherwise as a curve. A ring marks the free end.
- To the free end of other track, the new track arrives without a kink.
- The new track keeps the smallest radius that you set for the Project. If you drag further aside, the
  curve takes that radius and ends as near to the pointer as it can.

A label beside the pointer shows the length, the radius and the angle. While you drag, you can type how
long the track shall be; the pointer then only gives its direction and its bend. Hold Alt to ignore free ends nearby. Press
Esc to go back to selecting.

You can also build piece by piece: *Add straight* and *Add curve* in the menu *Track* add to the free end
of the selected piece and select the new one. Set its exact length, radius and angle in the panel
*Inspector*. If nothing is selected, the new piece lies below the rest of the plan.

To change free or flexible track later, select only that piece and drag the square at a free end. The
other end stays where it is, and joined track goes on without a kink.

To enter the measures of new track, choose *New track by measures…*. *Change shape…* does the same for the
selected piece. Both offer these shapes:

- a straight,
- an arc from its start, around a centre or between two ends,
- a circle, for new track only,
- a clothoid, which bends more and more evenly from one radius to the other,
- a Bézier curve, which two handles pull into its form.

If you choose another shape, the track keeps its way as far as that shape allows, and the dialog tells you
how far it deviates at most. Where no track of that shape can follow the piece, you have to change a
measure before you can apply it.

To lay track beside other track, select it and choose *Parallel track…* in the menu *Track*. Set the
side, the number of tracks and the distance. It starts with the distance for which the track system of
the pieces is made, if the Catalogue knows it. For the usual scales the dialog offers the distances of
the European standard NEM 112 for open line and for stations, and those of the American NMRA RP-7.1 for
three periods. Below the field stands which edition the distance comes from. Left and right are seen along the piece that has
the focus. Turnouts among the selected pieces get no parallel.

## Ease the way into a curve {#easement}

An easement is a curve between a straight and an arc that gets tighter bit by bit. Trains enter the arc
without a jerk, and long vehicles stand out less from each other. Select the straight and the arc, or
two arcs, and choose *Easement…* in the menu *Track*.

- *Normal* has the offset of the standard NEM 113 for the gauge of the Project, *Sharp* is half as long
  and *Broad* half as long again.
- *Clothoid of your own length* takes the length that you enter.
- *None* takes the easement away.

The far ends of both pieces stay where they are. The dialog tells you the length, how far the arc moves
away from the straight, and its new radius, which is a little smaller than before. Both pieces have to
be free or flexible track.

## Draw lines, texts and notes {#drawing}

The menu *Drawing* adds what is no track: a platform edge, a wall, a name or a reminder.

| Tool | How to use it |
|---|---|
| Line | Drag from one end to the other |
| Dimension line | Drag from one point to another. It runs beside them and shows their distance. On track, its ends hold on: they follow when you move the track |
| Rectangle, Ellipse | Drag from one corner to the opposite one |
| Text | Click where the text begins, and type it. Its letters have a size on the layout, so they grow and shrink with the plan |
| Note | Click on the place, and type the note. The plan shows only a small symbol |

A tool stays until you press Esc. Ends go to free ends of track nearby, those of a dimension line to any
place on track. Hold Alt to prevent that.

To enter all measures yourself, choose *New drawing object by measures…*. With one or two pieces of
track selected, it begins with a dimension line that measures them. *Change drawing object…*, like
the panel *Inspector*, changes the object that you selected. There you can also give a note a link to
a page on the web. *Open link* in the menu *Drawing* opens it in your browser.

A note can also hold files, such as a photo, a drawing or a manual: select it and choose *Attached
files…* in the menu *Drawing*. [Files in a Project](projects.md#files-in-project) says what happens to
them.

Drawing objects lie on layers and take their colour, like track. Only those from an imported layout can have
a colour, line type and filled area of their own, which you cannot change yet. You select, move, turn, mirror, copy,
lock and delete them like track too. The checks and the parts list leave them out.

A line or an area can stand for something on the layout. Select it and choose at *Stands for* in the *Inspector*:

- **Table edge:** an edge of the table that carries the layout.
- **Benchwork:** a piece of timber, for a line only. You can enter its profile, width and height and
  whether it lies on edge or flat.
- **Building:** the outline of a building or of another object beside the track.

Table edges and benchwork are drawn in a quiet colour of their own, so that track stands out.

## Measure {#measure}

*Ruler*, *Protractor* and *Distance along the track* in the menu *Drawing* measure on the plan and
change nothing.

- **Ruler:** click two points, or drag from one to the other. It shows the distance, the direction and
  the way to the right and up.
- **Protractor:** click the point between the two sides, then a point on each side. It shows the angle.
- **Distance along the track:** click two points on track. It shows the shortest way that a train can
  take between them without turning back, and marks it on the plan.

Points go to free ends of track nearby. Hold Alt to prevent that. With the keyboard, the arrow keys go
from free end to free end, Alt with an arrow key moves the point by 1 mm, and Enter sets it. When you measure along the track, they
also stop at joints, and the point stays on the track. Esc
takes the points away, and pressed again puts the instrument away.

## Join and cut track {#join}

| Command in the menu *Track* | What it does |
|---|---|
| Cut track | Cuts the piece that you click in two |
| Join | Joins the free ends of two selected pieces that are nearest to each other |
| Separate | Parts the selected pieces from all other track |
| Cut in the middle | Cuts the selected piece into two halves |
| Make one piece | Makes one piece of two that are joined |

What *Join* does depends on how far the ends are apart:

- **A small gap:** Spurwerk moves the smaller group of joined pieces until the ends meet, and tells you
  how far it moved. You set the limit with *File > Project settings…*, in the section *Joints*.
- **A larger gap:** new track closes it. If several kinds of track fit, you choose one, and the plan shows
  it while the dialog is open. The track never gets tighter than the smallest radius of the Project.
  If nothing fits, Spurwerk says so and changes nothing.

Before Spurwerk cuts an article, it asks you. The two parts cannot be made one piece again, and the
panel *Parts* goes on counting the whole article. Turnouts and crossings cannot be cut.

While a dialog for new track is open, the plan shows the track that you would get.

## Change straight track {#straight}

You can put a turnout into track that is already laid. Take the turnout from the panel *Catalogue* and
hold it over a straight line. It turns onto the line, and the text beside it says that it fits. Click,
and Spurwerk takes away the track under it and fills the rest with straights of the same track system.
If no straight fills the last bit, a gap stays open and Spurwerk tells you how long it is. With Alt
held down, the turnout is placed without changing the line.

| Command in the menu *Track* | What it does |
|---|---|
| Change length… | Makes the selected straight track longer or shorter |
| Slide turnout… | Moves the selected turnout along the straight track beside it |

Both commands open a dialog. Type the length or the distance you would like. The dialog offers those next
to it that straights of the track system can make, and the plan shows the one you choose. The smaller
part of the layout beside the track moves along.

A track that is part of a loop keeps its length, because the loop would open. For articles that you
imported, Spurwerk uses straights of the same brand, scale and gauge, because the files name no track
system.

## Select {#select}

- **One piece:** click it.
- **Several pieces:** hold Ctrl or Shift and click, or drag a rectangle around them. The rectangle
  takes the pieces that lie wholly inside.
- **Everything:** choose *Edit > Select all*.
- **Track that belongs together:** select a piece and choose *Edit > Select connected track*, or *Select
  up to the turnouts* for the track between two turnouts.
- **The way between two pieces:** select both and choose *Edit > Select shortest way*. The panel
  *Inspector* shows how long the track between them is.
- **All pieces of an article:** select one of them and choose *Edit > Select same articles*.

Pieces on hidden or locked layers stay out.

A coloured outline shows what is selected.

A right click on the plan or in the panel *Objects* opens a menu with the commands for what lies under
the pointer. On a touchscreen, press and hold. With the keyboard, press the Menu key or Shift+F10. While
you draw, measure or place a piece, the menu holds other tools and the way back to *Select and move*.

The panel *Objects* lists every piece of track and every drawing object in a table and shares the selection with the plan. Where rails
are insulated, the column *Insulation* says which. Click
the title of a column to sort by it, and click it again to turn the order round. To jump to an object,
type the beginning of its name. If the plan has several layers, choose one at *Layer* to list only its
objects, even while the layer is hidden.

## Move and delete {#edit}

Drag a selected piece to move everything that is selected. Near a free end of other track, the pieces
turn and join it when you let go. A ring marks that end, and a label says how far the pieces turn and
which gap closes. Hold Alt to place them without joining.

*Track > Turn left* and *Turn right* turn the selected pieces by 15° about their middle. To turn several by
another angle, enter it at *Turn by* in the panel *Inspector*; a positive angle turns against the clock.

*Track > Mirror left to right* and *Mirror top to bottom* mirror the selected pieces about their middle.
A left turnout then becomes the right turnout of the same brand. If the Catalogue holds none, nothing
changes, and Spurwerk tells you which article is concerned.

To line up several pieces with the piece you chose last, choose *Align in a row*, *Align in a column* or
*Align directions* in the menu *Track*. Pieces that are joined to each other move together.

*View > Show grid* shows the dots of the grid or hides them.

While *View > Snap to grid* is on, pieces that join nothing go to the nearest dot of the grid, whether
you move, place or draw them. You set the distance of the dots in the settings of the Project.

*Edit > Copy* and *Cut* remember the selected pieces, and *Paste* places copies of them on the active
layer: beside the originals, or in the same place if you have gone to another Project since. That
Project gets the articles of the pieces too. If it uses another version of one of them, nothing is
pasted, and Spurwerk tells you which. If it has another scale, Spurwerk asks first, because the pieces
keep their size.

*Edit > Lock* keeps the selected pieces from being moved or deleted, and *Unlock* frees them again.
*Edit > Undo* takes back every change. If Spurwerk cannot make a change, a message at the corner of the
window says why.

## Set exact values {#values}

The panel *Inspector* shows the values of what you selected. Type a new one and press Enter, or change
it in steps with the arrow keys and with Page Up and Page Down. Esc takes back what you typed.

- *Length*, *Radius* and *Angle* can be changed for track that is no article of a manufacturer. The
  piece keeps its start.
- *X* and *Y* say where the piece starts, and *Direction* where it leads from there: 0° is to the
  right, 90° upwards.
- *Joints* lists the ends that are joined to other track. Choose there which rails the joint insulates.
  *Left* and *right* are seen in the direction in which the track leaves the piece. A bar across the
  rail marks an insulated joint on the plan.
- *Layer* and *Locked* apply to everything that is selected.

You may type any unit, such as `25.4 mm`, `3 cm`, `3/4 in` or `1' 2 1/2"`. Choose the unit in which
Spurwerk shows lengths under *Lengths* in the settings.

## Heights and grades {#heights}

Select one piece of track. Under *Heights and grades* in the panel *Inspector*, enter the height of an end,
measured from the height 0 of your layout. It is enough to set a few heights: between two of them,
Spurwerk lets the track rise evenly and works out the others. An empty field shows such a height as
*worked out*. To remove a height, empty its field.

Below stands the grade from one end to the other, up or down. *View > Heights and grades* shows heights
and grades on the plan. The arrow at a grade points in the direction in which it is read: with a plus sign the track
rises that way, with a minus sign it falls. Where there is no room for all, zoom in.

Under *Track bed* you say for one or several pieces whether they lie on the table, on roadbed or on a
bridge, whether they are hidden from view, as in a tunnel, and whether their sleepers are covered, as in a
street. Hidden track is dashed.

## Work with layers {#layers}
Layers keep parts of a layout apart, such as its levels. The panel *Layers* lists them with the
number of their objects. The selected layer is the active one, and new track and new drawing objects go on it.

- *Add layer* makes a new layer. *Delete layer* works only while the layer is empty.
- *Visible* shows or hides the layer. *Locked* protects its objects, and nothing new goes on it.
- *Module* marks a part of the layout that can be used on its own.
- *Colour of the objects* takes a colour such as `#C62828`. Leave it empty for the colour of the theme.

Move objects to another layer in the inspector.

## Check the plan {#check}

While you work, Spurwerk checks the plan and marks what it finds:

| Finding | What it means |
|---|---|
| Error: Radius | The track is curved more tightly than the minimum radius of the project allows |
| Warning: Gap | Two ends of track nearly meet but are not joined |
| Warning: Lies on other track | Two pieces of the same layer cover each other or cross without a crossing |
| Note: Lies on track of another layer | Track of two layers crosses. That is fine where one passes over the other |
| Note: Free end | Nothing is joined to this end. That is fine for the end of a siding |
| Note: Not joined to the rest | No train gets from this track to the longest part of the layout |
| This check found more than is shown | A check shows 10,000 findings at most. Solve some of them to see the others |
| This check stopped before it had looked at all the track | Very much long track lies close together, and comparing all of it would take too long |

The panel *Findings*, behind the panel *Objects*, lists what the checks found. Choose a row to select the
track and to see it on the plan, or press Enter to go there. A click on a mark in the plan leads to its row.
If marks would cover each other, you see only the worst one. Zoom in to see the others.

## Work with the keyboard or a screen reader {#keyboard}

Press Tab until the plan has the focus.

| Keys | What they do |
|---|---|
| Arrow keys | Go to the next object in that direction |
| Shift+arrow keys | Go there and select it too |
| Space | Select the object, or take it out of the selection |
| Alt+arrow keys | Move the selection by 1 mm, with Shift by 10 mm |
| Delete | Delete the selection |
| Enter | Go to the panel *Inspector* |
| Menu key or Shift+F10 | Open the menu for the selection |
| Esc | Select nothing |

Screen readers read the kind and the number of each piece, the words of each text and note, and whether it is selected or locked.
