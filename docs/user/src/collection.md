# Your vehicles {#your-vehicles}

The Collection holds the vehicles that you own. It belongs to you and not to a Project, so every
Project shows the same one.

## Add and change vehicles {#vehicles}

The panel *Rolling stock* in the workspace *Manage* lists your vehicles.

- *Add vehicle…* opens a form. Fill in at least one of the first five fields: name, manufacturer,
  article number, railway company or road number. Everything else can stay empty.
- To change a vehicle, double-click it, or select it and press Enter.
- *Delete* removes all selected vehicles. Select several with Shift or Ctrl; on macOS, with Shift or
  Command.
- A click on the title of a column sorts the list by it, and another click turns the order round.

**Length over buffers** is the length of the model without its couplings; if it has no buffers, that of the
body. **Length over couplings** is what it takes up in a train. **Bogie distance** is measured between the
pivots of the bogies, or between the outer axles if there are none. You can type a unit with every
length, such as `7.5 in`.

In the workspace *Manage*, *Edit > Undo* takes back the last change of the Collection. In the other
workspaces it belongs to the Project.

## Import vehicles from other programs {#import}

Spurwerk reads locomotives and cars from plans of Rocrail with the ending `.xml`.

1. Choose *File > Import vehicles…*, or *Import…* in the panel *Rolling stock*, and choose the file.
2. The list names every vehicle with what becomes of it. All are chosen, except those that seem to be in
   your Collection already, because their first five fields are the same. A click or the space bar
   chooses a vehicle or leaves it out.
3. Read the second list. It names what in the file needs your attention, and what Spurwerk cannot use
   yet, such as turnouts, routes and the functions of vehicles.
4. Choose *Add … vehicles*. *Edit > Undo* in the workspace *Manage* takes them all back at once.

Your file and the open Project stay as they are.

The layouts of XTrackCAD can hold vehicles too. After you [open such a layout](projects.md#import), the
same dialog asks about them.

## Save the Collection {#save}

*File > Save Collection* writes your changes to the data folder. When you save a Project, Spurwerk
saves the Collection too. If you quit with changes that are not saved, Spurwerk asks what to do with
them.

## Go back to an earlier version {#versions}

Spurwerk keeps versions of the Collection as it does [of your Projects](projects.md#versions), with the
same settings. After a crash, the next start offers the last one.

*File > Earlier versions of the Collection…* lists them, the newest first. *Restore* puts the chosen
version in place of the whole Collection. You can undo that, and the file changes only when you save.

## If the Collection cannot be changed {#problems}

Spurwerk never replaces a file of the Collection on its own if it cannot read it. It says so after the
start, and you cannot change the Collection until the cause is gone.

- **The file is damaged:** choose *Restore newest version* in the message or in the panel *Rolling
  stock*. If Spurwerk has no earlier version, the button is *Begin with an empty Collection*. The
  damaged file is not deleted: it stays as `collection.unused.zip` in the folder `collection` of your
  [data folder](data.md#where), and another one later gets a number.
- **Another version of Spurwerk saved the file:** use the newest version of Spurwerk.
- **The file cannot be reached:** check that you may read and write in the data folder, and start
  Spurwerk again.
