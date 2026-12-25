# Your vehicles

The Collection holds the vehicles that you own. It belongs to you and not to a Project, so every
Project shows the same one.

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

Spurwerk never replaces a file of the Collection that it cannot read. It says so after the start, and
you cannot change the Collection until the cause is gone.

- **The file is damaged:** quit Spurwerk and move the file `collection.zip` out of the folder
  `collection` in your [data folder](data.md#where). After the next start the Collection is empty, and
  you can restore an earlier version.
- **Another version of Spurwerk saved the file:** use the newest version of Spurwerk.
- **The file cannot be reached:** check that you may read and write in the data folder, and start
  Spurwerk again.
