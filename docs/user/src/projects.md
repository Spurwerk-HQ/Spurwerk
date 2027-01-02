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

The title of the window shows the name of the Project. *(changed)* means that something is not saved
yet. If you begin or open another Project or quit then, Spurwerk asks whether to save.

You can keep working while a file is written. If the program or the computer stops at that moment,
the old file stays as it was.

You can also open a Project from a terminal: `spurwerk Harbour.spwk`.

*Open…* and *Save as…* show the dialog of your operating system for choosing a file. On Linux, your desktop
provides it through *XDG Desktop Portal*: if it is missing, install the package `xdg-desktop-portal` and the portal
for your desktop.

Without such a dialog, and always while a command station is connected, Spurwerk asks for the path of the file
itself, so that the emergency stop stays within reach. Type the path, or copy it in the file manager and paste it.
Spurwerk adds the ending when you save, says when the folder does not exist and asks before it replaces a file.

## Undo {#undo}

*Edit > Undo* takes the last change back, and *Redo* does it again. The menu names the change. You can
undo every change since you opened the Project, also after saving.

## If a file does not open {#problems}

- **The file is damaged:** Spurwerk opens what it can read, says which part is missing and does not
  let you change the Project. Choose *Save a copy…* to go on without that part. The damaged file is
  never replaced.
- **A newer version saved the file:** you can look at the Project if the file can be read. Update
  Spurwerk to change it.
- **A version for testing saved the file:** such versions, whose number has an ending such as
  `-beta.1`, open only files that they saved themselves.
