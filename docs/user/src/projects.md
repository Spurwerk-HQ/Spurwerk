# Projects {#projects}

A Project holds everything about one layout. It is one file with the ending `.spwk`, which you can
copy, move and back up like any other file.

## Begin, open and save a Project {#files}

| What you want | Menu *File* | Windows and Linux | macOS |
|---|---|---|---|
| Begin an empty Project | *New* | Ctrl+N | ⌘N |
| Open a file | *Open…* | Ctrl+O | ⌘O |
| Write to the same file | *Save* | Ctrl+S | ⌘S |
| Write to another file | *Save as…* | Ctrl+Shift+S | ⇧⌘S |
| Go to another open Project | *Open Projects…* | Ctrl+Shift+O | ⇧⌘O |
| Put the Project away | *Close Project* | Ctrl+W | ⌘W |

The title of the window shows the name of the Project. *(changed)* means that something is not saved
yet. If you close the Project or quit then, Spurwerk asks whether to save.

Several Projects can be open at once. The window shows one of them, and each keeps its own undo history
and its own unsaved changes. This way you can copy track from one Project and paste it into another.

You can keep working while a file is written. If the program or the computer stops at that moment,
the old file stays as it was.

You can also open a Project from a terminal: `spurwerk Harbour.spwk`.

*Open…* and *Save as…* show the dialog of your operating system for choosing a file. On Linux, your desktop
provides it through *XDG Desktop Portal*: the package `xdg-desktop-portal` and the portal for your desktop.
Without them, Spurwerk asks for the path of the file: type it, or copy it in the file manager and paste
it. Spurwerk adds the ending when you save, says when the folder does not exist and asks before it
replaces a file.

## Open a layout of another program {#import}

Spurwerk opens the layouts of XTrackCAD, WinTrack and AnyRail and plans in the format OMRIF as Projects. The files of
XTrackCAD have the ending `.xtc`, or `.xtce` with their attachments; a part of a layout has the ending
`.xti`, and a layout that XTrackCAD saved by itself `.bkp` or `.ckp`. Import the articles of the track that
you use first; see [Import articles from other programs](articles.md#import).

1. Choose *File > Import layout…* and choose the file.
2. Look at the list. Places in the file that need your attention stand first, with their line. Then come
   the pieces of track, the drawings and notes, the vehicles, and at last everything that is left out.
3. Choose *Open as Project*. The layout opens as a new Project without a file. Save it to keep it. The
   original file stays as it is.
4. If the file holds vehicles, the next dialog asks which of them belong in your Collection; see
   [Import vehicles](collection.md#import).

A piece becomes an article if the Catalogue has one of the same maker, number, size and shape. Every other
piece becomes free track with the shape that it has in the file. The *Inspector* shows under *Imported from*
what the other program called it. Joined track stays joined, even across a small gap. Where a layout of XTrackCAD
interrupts a rail, the joint is insulated.

Heights come along, and with them the grades; so does track that is hidden or lies on a bridge or on roadbed. See
[Heights and grades](plan.md#heights).

### Plans from WinTrack {#plans-from-wintrack}

*Import layout…* also opens plans of WinTrack with the ending `.tra`. Spurwerk reads the format 7.1. If
a plan has another one, a message names it.

- WinTrack does not save the scale. Set it in the [Project settings](#settings).
- It numbers articles in its own way. For some, Spurwerk derives the number of the maker from that of WinTrack, for example for the
  Elite track of Tillig. The list names what it derived. If that is right, check *Use the suggested
  articles*. Without it, these pieces stay free track.
- A plan says where one end of each piece is; Spurwerk finds the others from the pieces beside it. Where
  no piece shows an end, such as the empty stalls of a turntable, the end is missing.
- Of a building or a tree, the plan holds only the place and a number. A marker, a diamond with a dot, keeps
  that place on the plan. The *Inspector* shows the number under *Imported from*. You can move or delete a marker
  like other drawings.

### Plans from AnyRail {#plans-from-anyrail}

*Import layout…* also opens plans of AnyRail with the ending `.any`. If AnyRail saved a plan in a version of its
format that Spurwerk does not read, a message names it.

- To plan on with the articles of the plan, [import them](articles.md#import) from the same file first.
  Without them, the track becomes free track.
- Older plans do not hold their scale, and Spurwerk does not know every scale that AnyRail offers. The list
  says so. Set the scale in the [Project settings](#settings).
- The ends of two joined pieces can lie apart in such a plan. The pieces stay joined, and the list names every
  gap that is larger than 1.5 mm.
- Buildings, trees and other parts without track become drawings, each as one object. So do groups. Only the track in
  a group comes in as single pieces.
- Lines and areas that let the plan shine through become opaque. Electrical sections and the pictures in areas
  are left out.

### Plans in the format OMRIF {#plans-in-the-format-omrif}

Several programs export plans with the ending `.omrif`, AnyRail for example. *Import layout…* opens them. The
pieces keep their shape, joints and heights, but the file names no articles, so all of them become free
track. Set the scale in the [Project settings](#settings), because the format does not hold it. Where a
section of the track ends, the joint is insulated.

You can also [export your Project](export.md#omrif) in this format.

### Drawings and notes {#drawings-and-notes}

Lines, areas and texts keep their shape, colour, width and layer. Each becomes a drawing object of its own.
On the plan, dark colours look lighter on a dark background, so that you can see them.

A building of an XTrackCAD layout comes in as one object with all its lines and areas. The *Inspector* names it
under *Imported from*. *Drawing > Ungroup* turns it into its single lines, areas and texts. Table edges and
benchwork keep [what they stand for](plan.md#drawing).

Notes keep their text and their link to the web. A document that belongs to a note is not in the file: the
list names it. Attach it to the note yourself, with *Drawing > Attached files…*. The note about the whole
layout comes to the corner where the measures of the plan begin.

## Set scale, gauge and limits {#settings}

*File > Project settings…* holds what applies to the whole layout:

- **Name of the layout** stands on printed plans and lists.
- **Size** is the usual name of the scale, such as *H0*. It sets the scale and the gauge. *Line* offers
  the gauges of that size, narrow ones such as *H0m* included. They follow the European standard NEM 010
  and the American standard NMRA S-3.2. Where the two differ, *Line* offers both values. Names that only
  the American standard has show the ratio, because *HO (1:87.1)* and *H0* look alike.
- **Scale** and **Gauge** take any other value, for example 1:76 with 16.5 mm.
- **Limit the radius of curves** marks every curve below the smallest radius as an error on the plan.
- **Largest gap** and **Largest kink** say how far two ends of track may differ to count as joined.
  Joints that exist stay when you change them. **Gap that moving closes** and **Kink that turning
  closes** say up to where *Track > Join* moves track instead of laying new track between the ends.
- **Grid spacing** is the distance between the dots behind the plan.

Each change takes effect at once, and you can undo it.

## Files in a Project {#files-in-project}

*Drawing > Attached files…* lists the files that belong to the selected note. *Attach…* copies a file
of up to 50 MiB into the Project, so it is still there when the original has moved. All files together
can have 200 MiB.

- Give the file a title. Spurwerk does not keep the name of the original file.
- For an image, write what it shows, so that people who do not see it know too. If it only decorates,
  mark it as decoration.
- *Export…* writes the file to your disk again, to open it in another program.
- *Remove* takes the file away from the note. The next time you save, it is gone from the Project too.

From photos and other JPEG and PNG images, Spurwerk removes the metadata, such as the place, the time
and the camera. Every other file stays exactly as it is, with its own metadata, for example the name of
its author. Whoever gets the Project can read them.

## Undo {#undo}

*Edit > Undo* takes the last change back, and *Redo* does it again. The menu names the change. You can
undo every change since you opened the Project, also after saving.

## Earlier versions {#versions}

Every 10 minutes Spurwerk keeps a version of each open Project if something in it is not saved. When
you save, it also keeps what the file held before. These versions are in the data folder; your file
changes only when you save.

If the program ends without saving, for example after a power cut, the next start offers the last
version:

- *Restore* opens it as a Project without a file. Save it to keep it.
- *Discard changes* gives the changes up.
- *Not now* leaves the version where it is. Spurwerk asks again after the next start.

*File > Earlier versions…* lists the versions of all your Projects, the newest first. The one you
open becomes a Project without a file, so nothing is replaced.

The page *Saving* of the settings sets how often Spurwerk keeps a version and how many it keeps of each
Project; the oldest ones go first. If you turn *Keep versions automatically* off, a crash loses
everything since you last saved.

## If a file does not open {#problems}

- **The file is damaged:** Spurwerk opens what it can read, says which part is missing and does not
  let you change the Project. Choose *Save a copy…* to go on without that part. The damaged file is
  never replaced.
- **An earlier version saved the file:** Spurwerk converts it, and the next time you save, the file has
  the new form. If a part cannot be converted, it is missing, as in a damaged file.
- **A newer version saved the file:** you can look at the Project if the file can be read. Update
  Spurwerk to change it.
- **Articles are missing:** the Project opens, but some pieces show without their track. See
  [Articles are missing](articles.md#missing).
- **A version for testing saved the file:** such versions, whose number has an ending such as
  `-beta.1`, open only files that they saved themselves.
