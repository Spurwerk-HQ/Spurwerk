# Interaction patterns

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-29.

The patterns that recur across components and workspaces: what the platform profile holds, what
Escape and Enter do, how keyboard focus, selection, undo and confirmation work, how destructive
actions and decoder writes are guarded, and where feedback and messages go. Sources: R-UI-3,
R-UI-21, R-UI-23, R-DEC-4, R-SAFE-8, the [synthesis](../research/05-synthesis.md) §2.5 to §2.9,
and parts 01 §8, 02 §7 and §8 and 03 §3 of the research.

## 1. Decisions

| Question | Decision, 2026-12-09 (@greluc) |
|---|---|
| Look of destructive actions | A standard button with its label in `status.error-text` and its border in `status.error` |
| Confirming decoder writes | One confirmation per write batch with every change listed; the old values are backed up first |

## 2. The platform profile

One profile per platform holds what differs (part 02 §8 item 1). `ui-kit` passes its values
to Flieder UI. View code never asks for the operating system.

| Entry | Windows | macOS | Linux |
|---|---|---|---|
| Primary modifier | Ctrl | ⌘ | Ctrl |
| New, open, save, save as | Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S | ⌘N, ⌘O, ⌘S, ⇧⌘S | Ctrl+N, Ctrl+O, Ctrl+S, Shift+Ctrl+S |
| Title of the main window | Project, state and program: "Harbour (changed) – Spurwerk" | Project and state (part 02 §7) | As macOS |
| Undo | Ctrl+Z | ⌘Z | Ctrl+Z |
| Redo | Ctrl+Y and Ctrl+Shift+Z | ⇧⌘Z | Shift+Ctrl+Z |
| Quit | Alt+F4 | ⌘Q | Ctrl+Q |
| Settings | "Settings", no shortcut | "Settings…", ⌘-comma | "Preferences", Ctrl+comma |
| Find next | F3 | ⌘G | Ctrl+G |
| Access keys | Alt plus a letter | None | Alt plus a letter |
| Dialog button order | Action buttons first, Cancel last | Cancel first, the default last | Cancel first, the action last |
| Modifier for nudging and placing without snapping | Alt | Option | Alt |
| Workspaces, in their order | Ctrl+1 to Ctrl+5 | ⌘1 to ⌘5 | Ctrl+1 to Ctrl+5 |
| Full screen | F11 | None yet | F11 |
| User guide, last in the menu bar under "Help" | F1 | None yet | F1 |
| Notation of shortcuts | Ctrl+Shift+S | ⇧⌘S | Shift+Ctrl+S |

Full screen, checked on 2026-12-23: Microsoft lists F11 for the size of the active window, and
GNOME's guidelines name no key, so F11 on Linux is our own choice. Apple lists Control-Command-F,
which the key map cannot hold, as it knows one primary modifier; until it knows Control as well,
macOS has the menu item and a shortcut the user sets.

User guide, checked on 2026-12-23: GNOME's guidelines and Microsoft's Win32 guide give F1 to help.
Apple's list of shortcuts has Shift-Command-? for the Help menu, which waits until the
key map knows that key.
F1 works in an open dialog too and opens the chapter for what is on the screen (ADR-0063).

Linux follows GNOME (O-36); whether KDE gets a profile of its own is open (part 02 §9 item 9).

## 3. Escape and Enter

- **Escape** cancels the innermost transient state and never commits: it closes a menu, popover or
  tooltip, cancels a drag, a route being entered or a text edit, drops the active tool, then the
  selection, and cancels a dialog. On macOS ⌘-period does the same (part 02 §7).
- **Enter** activates the default button of a dialog, which is only ever a safe, likely action;
  a dialog whose main action is destructive or irreversible has no default button.
- Shift+Escape is the emergency stop ([16](16-safety-controls.md) §5) and is never used for
  anything else.

## 4. Keyboard and focus

- Every command is in the menu bar (part 02 §8 item 2) and in the command search, which lists each
  command with its shortcut and so teaches it (part 03 §3.3).
- The key map is data: the app lists its shortcuts, lets the user change them and exports them for
  the user guide and the gallery (part 04 §6 item 10). A new binding is checked against the keys
  of part 02 §7.2 and the app's own bindings.
- F6 and Shift+F6 cycle the docked panels and the notice band; Tab moves within a panel in reading
  order; no panel traps the focus.
- The focus indicator shows on keyboard focus only, on every focusable element, canvas objects
  included ([05](05-layout-and-density.md) §3).
- Shortcuts do not act while an input method is composing text.
- Every focusable widget in `ui-kit` has a fixed id. egui's automatic ids shift when a panel
  appears above, such as the notice band, and egui then drops the focus (O-37).

## 5. Selection

- One selection is shared by all workspaces, the canvases, the object list and the inspector.
- Its mark differs from focus and from every layout state ([03](03-colour-and-themes.md) §5).
- Selecting is not an action: it never changes the layout, the Project or the hardware
  ([01](01-principles.md) §6).

### Personal profile modes

In Appearance, place a labelled [drop-down list](11-components-input.md#5-drop-down-list)
immediately after each theme field that selects a personal profile. Offer **Profile default**,
**Dark**, **Light**, **High contrast dark** and **High contrast light**. Profile default uses
the profile's own settings. The other four choices use its corresponding Flieder palette.
Do not show this list for built-in themes.

Offer every personal profile for both system preferences. Name the mode field for the
theme it belongs to. Remember the fixed, light and dark selections independently, even
when they use the same profile. A different profile starts with Profile default. Reopening
the same selection keeps its mode. A system contrast request takes precedence when
following the system and leaves the saved choices intact.

Tab reaches the mode field after its theme. The field exposes its name and current value,
and the open list exposes each option and its selection. Space opens the list. Arrow keys
move the focus, Enter applies the mode and Escape cancels. Return focus to the field
after closing the list. Show contrast warnings for the selected mode.

## 6. Undo and confirmation

- Every edit of a Project is a command with undo and redo and asks for no confirmation; the menu
  item names the action ("Undo move of 3 objects").
- A confirmation is only for an effect that undo cannot reverse: deleting a file from disk,
  overwriting a backup, removing a user theme or package, writing to a decoder (§8). It names the
  action and its effect, its buttons name the outcome ("Delete project", "Cancel"), never OK, Yes
  or No, and the safe action is the default (part 03 §3.4).
- Commands in operation, such as switching a turnout or setting a route, are never confirmed;
  they can only be countered. The emergency stop needs no confirmation (R-SAFE-8).

- A Project with unsaved changes is put away only after a question: at "Close Project" and "Quit",
  and when the desktop closes the window, then for each such Project in turn (§16). The dialog "Save changes?" names the Project and offers
  "Save", the default, "Discard changes", which is destructive (§7), and "Cancel". After "Save" the
  wish follows only once the file is written; if that fails, the Project stays open and a dialog says
  why.
- The title of the main window says in words that a Project is changed or read-only, never with a
  symbol alone, so that a screen reader reads it with the name of the window.

## 7. Destructive actions

- A destructive button is a standard button with its label in `status.error-text` and its border
  in `status.error` (decided by @greluc on 2026-12-09). A red fill belongs to the emergency stop
  alone, so that it stays unmistakable.
- A destructive button is never the default and sits where the platform's button order puts an
  action; its label names what is destroyed.

## 8. Writing to a decoder

- Before a batch is written, the app reads the decoder's current values and stores them as a
  backup (R-DEC-4).
- One confirmation per batch lists every CV with its meaning, old value and new value, and names
  the backend and track ("Programming track, CS3"). Its action button names the count ("Write 12
  CVs"); there is no default button (decided by @greluc on 2026-12-09).
- The write shows its progress per CV and its outcome per CV as the backend reports it; a failed
  CV keeps its error, and nothing is retried on its own.
- "Restore backup" writes the stored values back; it is the way to reverse a write and asks for
  the same confirmation (part 01 §8 item 10).

## 9. Feedback and progress

| Duration | Feedback |
|---|---|
| Below 1 s | None beyond the result |
| 1 s to 10 s | A busy indicator at the place of the action |
| Over 10 s | Per cent done and a Cancel button |

These follow part 03 §3.5. Long work never blocks the UI: the result arrives as a message, and
the rest of the app stays operable.

## 10. Where messages go

| Kind | Where | Example |
|---|---|---|
| A wrong value | Below its field, with the error symbol, on leaving the field or on commit, never while typing | "The radius must be at least 360 mm." |
| A safety event | The notice band ([16](16-safety-controls.md) §6) | Emergency stop, lost connection |
| A lasting state | The status bar | "Virtual layout", no external stop input |
| An edit that the Project does not take | A toast with the reason and, where there is one, the way out | "Nothing was changed: something in the selection or its layer is locked. Unlock it first." |
| Finished background work | A toast ([12](12-components-containers.md) §10) | "Parts list exported." |
| A decision the user must take | A dialog ([12](12-components-containers.md) §3) | "Delete project?" |
| Results of checks | The findings list and markers ([14](14-plan-canvas.md) §5) | Polarity conflict |

- Every message also goes to the message log, so a toast is never the only route to it.
- Every live node (the status bar's message, a toast, a search field's result count, the notice
  band) has a fixed id in `ui-kit`. When egui's automatic id of a live node changes, for example
  because a panel appears above it, AccessKit's Windows adapter announces its old text again
  (O-37, [emilk/egui#8917](https://github.com/emilk/egui/issues/8917)).
- A live node announces only a change of its text. Flieder UI must announce a repeated
  message again, such as a second "Emergency stop released." (O-37).
- A live node holds one text per frame, so of several messages set in the same frame only the last
  reaches the screen reader. `ui-kit` uses Flieder UI to present the messages one per frame
  (found in the camera-panel prototype, [15](15-control-panel-and-throttle.md) §7).
- An error says what happened and how to fix it, next to its cause ([07](07-writing-style.md)).
- System notifications are opt-in and only for finished background work while the user is in
  another app; never for safety events (part 02 §8 item 18).

## 11. Drag and drop

- Every drag has a keyboard and a menu way to the same result (WCAG 2.2 SC 2.5.7): cut and paste,
  the inspector's values, or keys that move the selection ([14](14-plan-canvas.md) §6).
- Escape cancels a drag; nothing changes until the drop.

## 12. Empty states

An empty view says in one sentence what belongs there and offers the one action that starts it,
such as "No locomotives yet." with "Add locomotive".

## 13. Files of other programs

An import changes nothing before the user has seen what it brings (R-IO-17).

- "Imported articles…" in the menu "File" opens the list of the data sets that were imported
  into the Catalogue: the name of each, its program, the number of its articles and whether a later
  import has taken its place. Its default button "Import…" asks for a file; "Remove data
  set" is destructive and acts at once. The list keeps the history of its own changes until the
  program ends: buttons named "Undo removal" and "Redo import" take the last import or removal back
  and do it again, and are missing while there is nothing to take back.
- After the file is chosen, a dialog with a table shows every entry that is track with its number. Those
  that are left out come first, each with the reason and, if the file consists of lines, its line; the others
  show their kind and measures. The text above says how many entries are left out and whether the
  Catalogue has the data set already. The default button names the number of articles; without any it is
  missing. "Cancel" leaves everything as it was.
- A toast says that the import is done.
- A Project whose pieces come from a data set that this computer lacks opens all the same; those pieces
  show as placeholders. A dialog names the missing data sets and offers "Import…"; it says when only
  another version of one is there. The shapes appear with the import, which is no edit of the
  Project.
- "Update articles…" in the menu "File" compares the articles in use with the Catalogue. A dialog lets
  the user choose all of them or one, and its table names what changes before anything does: the
  joints that come apart first, then every value with its state in the Project and in the Catalogue.
  The default button "Update" is one edit, which undo takes back. Without a difference, the dialog
  says so and has no such button.
- "Import layout…" in the menu "File" asks for the layout of another program. A dialog with a table,
  as wide as one with a preview, says how many pieces of track the file holds and how many of them are
  articles of the Catalogue. The table begins with the entries that need attention, each with its
  line; the pieces follow by their number and name, those that are no article first, each group with
  its count and what becomes of it; then the drawings, notes and markers that are taken over; the kinds of things
  that are left out come last, with their count. A note that belongs to a document needs attention: its
  row names the file without its folders and asks the user to attach it.
  Where the file has no lines, a place is the number of its object. Where it does not name the makers'
  articles, the importer may suggest some: each group names the article it probably is, and the check
  box "Use the suggested articles" above the table, off at first, lets them count. The table shows at
  once what follows from it.
  The default button "Open as Project" opens the result beside the other Projects, unsaved and named
  after the file; without anything to open it is missing. Vehicles in the file are a row of their own.
  If the Collection can be changed, the dialog about them follows (§25); a layout with nothing but
  vehicles leads there with the default button "Choose vehicles…" and opens no Project.
- Price lists are a pattern of their own (§17).

## 14. Asking for a file

The platform's own dialog asks for a file to open or to save. Where the platform shows none, a dialog
of ours takes its place, so that no command ends in a dead end.

- It has the title that the platform's dialog would have and one field, "Path of the file". The field
  begins with the folder of the open Project, else of the last file, else the user's documents,
  followed by the suggested name when a file is written. Characters that one of the platforms refuses
  in names become hyphens in the suggestion.
- The default button is "Open" or "Save". Quotation marks around a pasted path do not count, and a file
  that is written gets its extension.
- What is wrong with a path stands at the field: not whole, no such file, no such folder, a folder
  instead of a file, no access, out of reach.
- A file that exists is replaced only after a confirmation with the destructive button "Replace";
  "Cancel" there leads back to the path.
- Where a new folder is asked for, the platform's dialog asks for the folder around it. The new folder
  gets the suggested name there, with a number behind it if that is taken, and the message that follows
  names it. In our own dialog the field is called "Path of the new folder", the default button is
  "Save", and a folder or file that exists is told at the field: nothing is written into it.
- The window never waits for the disk; a place that does not answer leaves the dialog usable.

## 15. Files that belong to a note

The Project holds a copy of each file, so nothing opens another program and nothing looks for a file
on the disk again (R-TRK-12, ADR-0005 rule 3).

- "Attached files…" in the menu "Drawing" opens a list of the files of the selected note: title, kind,
  size and, for an image, its description, "Missing" or "Decorative". The text above says that whoever
  gets the Project gets the files too.
- "Attach…" is the default button; "Describe…", "Export…" and the destructive "Remove" act on the
  selected row and are missing while there is none. Undo brings a removed file back, so nothing asks
  first. Of a Project that can only be read, only "Export…" remains.
- After a file is attached, a dialog asks for its title; the file's own name is not kept, because it
  often tells more than its owner means to tell. For an image it also asks what the image shows, or for
  the mark that it is only decoration. It can stay empty until the image goes into an exported document.
- The same dialog says what happens to the metadata: an image is stored without them, any other file
  keeps its own, which whoever gets the Project can read (R-SEC-3).
- A file that cannot be attached is named with the reason, and nothing has changed.

## 16. Several open Projects

- "New", "Open…" and an earlier version open a further Project and put nothing away. The window shows
  one Project; the others keep their undo history, their unsaved changes and their earlier versions.
  An empty Project with which nothing was done makes way. A file is open once: opening it again shows
  its Project, and another Project is not saved over it.
- "Open Projects…" in the menu "File" lists them by name, with "Not saved" where that is so, and is
  unavailable while there is only one. "Show" is the default button.
- "Close Project" leads back to the Project shown before; after the last one, an empty Project is
  shown. The window closes only with "Quit".
- Each Project comes back as the user left it: the part of the plan in view, the selection and the
  choice in the layer panel.
- "Quit" shows each Project with unsaved changes and asks about it, and then about the Collection
  (§25); "Cancel" stays with the one shown.
- Track copied in a Project of another scale is pasted only after a confirmation that names both
  scales and says that the track keeps its size (R-TRK-20). Its button is "Paste"; undo takes the
  track away again.

## 17. Prices of the user

The prices belong to the user and serve every Project (R-BLD-1); a Project and the Catalogue hold none.

- "Prices…" in the menu "File" lists them by brand and number. Its default button "Import…" asks for a
  CSV file; "Change…" and the destructive "Remove price" act on the selected row, and "Undo" and "Redo"
  on the last change of the list until the program ends. A button without anything to act on is missing.
- The dialog of the import has the choices beside the preview, as the export has (12 §3): the separator,
  the brand as a column or as one name for all rows, the columns for number and price, the decimal sign,
  the currency, and whether prices of articles are kept that the Catalogue does not know. Each field
  begins with what was recognised in the file. A column is named by its place and the first text in it.
- While a field without which nothing can be read is empty, a sentence stands in place of the preview.
  Then the text says how many prices are taken over, how many of them replace one, how many rows name an
  unknown article and how many cannot be read. The table begins with the prices that replace another,
  each with the price that goes; then come the rows that cannot be read, with the reason and the line,
  and the unknown articles. The default button names the number of prices; without any it is missing.
- The form for the price of one article has its amount, written as the language writes numbers, and its
  currency, which begins with that of the other prices. It opens from the list and from a row of the
  panel "Parts" by Enter or a double click.
- The panel "Parts" shows the price of one piece and of all of them. Above the list stands one total
  for each currency, never a sum of several, and how many rows it leaves out. An article without a price
  says "None"; without any price, a sentence says how to get some.

## 18. A parts list from a file

A list that a shop, another program or the user wrote can be seen beside the parts of the plan (R-IO-7).
It changes neither the Project nor the Catalogue.

- "Import parts list…" in the menu "File" asks for a CSV file. The dialog has the fields of the price
  import (§17) for the separator, the brand and the number, and the columns for the quantity and for the
  name, which the file need not have. The text beside them says how many rows name a known article, an
  unknown one or one that an earlier row has named, and how many cannot be read. The table begins with
  the rows that cannot be read, with the reason and the line, and then the unknown articles. The default
  button names the number of articles; without any it is missing.
- The list opens in the panel "Parts from a file" in the workspace "Build", beside the panel "Parts" and
  never in its place. The first line names the file and says that the list is not from the plan. An
  article that nobody knows stands there with the text of the file.
- "Show" changes between the list and its comparison with the plan. The comparison has a row for each
  article of either side with the quantity that the plan needs, that in the file, and the difference in
  words: "2 missing", "As needed" or "1 left over". No colour says it instead. Parts of the plan without
  a number are counted in a sentence above the table.
- "Close list" puts it away, and so does the end of the program. It stays open while the user changes
  the plan or shows another Project, and the comparison follows.
- While a list is open, "Export…" offers it and the comparison as documents and as CSV. Their titles name
  the file, so that no paper is taken for the parts list of the plan.
- Without a list, the panel says what belongs there and has the button "Import…".

## 19. Themes and languages of the user

"Themes and languages…" in the menu "File" opens one dialog for both, because they are installed,
updated and removed in the same way.

- A table lists what the user added, with name, kind, version and state. Without an entry, a line of
  text takes its place. The bundled ones are not listed; they cannot be removed.
- An entry that cannot be used says "Not used", and one whose files were spoilt while the program runs
  "Earlier state". Below the table stands the reason for the selected entry.
- "Install…" asks for a ZIP file or for the manifest in a folder. Nothing is installed before a second
  dialog has shown what was found: the name with its version, or both versions for an update, and a
  table of all findings with their weight and, where known, file and line, errors first. Below the
  table stands the whole text of the selected finding. With an error, the only button is "Close".
- For a theme, each safety colour replacement and contrast warning starts with the affected mode.
  Check the profile default and all four common modes. Where the profile default uses the common
  Dark palette directly, a single finding names both choices. Settings show only the findings for
  the selected appearance.
- "Remove…" asks first (§7). Whoever removes the theme or language in use gets a bundled theme, or the
  first fallback language.
- For authors, "Theme template…" and "Language template…" write a new folder, and "Read again" takes
  over what was changed in the data folder, without a restart.
- Done work is told by a toast, a failure by a dialog with its reason. Reasons for authors are English
  and name what stands in the file.

## 20. The gallery

The gallery shows every component of `ui-kit` in every state, the overlays of the plan canvas, the
elements of throttles, safety controls and the control panel, and every token, so that a theme can be
judged at one glance (R-UI-17).

- "Gallery…" in the dialog "Themes and languages" (§19) opens it, because a theme is judged where it is
  installed. Closing the gallery leads back there.
- The theme and the scale at its top take effect in the whole window while the gallery is open, and end
  with it. They change no setting, so that a theme that cannot be read is left with Escape.
- A page list ([12](12-components-containers.md) §2) names its pages. Below a heading, each component
  stands at rest, under the pointer, pressed, focused and unavailable, as far as it has the state. The
  examples work, so that each can be tried by pointer and keyboard.
- The controls for safety do nothing, and a sentence above them says so. When one is pressed, the
  gallery says it again. The throttles say that they drive nothing.
- Use the shared preview API for all five states of the control size picker
  ([O-108](../../open-points.md)). Show all four choices and the effective size
  of Automatic. Select Compact in the illustration and pose Comfortable separately.
  Explain any device override. Previews never change keyboard or accessible focus,
  stored choices or the rest of the gallery. Use the real picker in Settings.
- A component without an example fails `cargo xtask check`.

## 21. Settings

The settings hold how the program behaves for this user. What a command does belongs in a menu, and
what applies to one layout in the settings of the Project.

- **Few and grouped.** A setting exists only where no default suits everyone. The page list names the
  pages after what they hold, never "Advanced" or "Other": "General", "Appearance", "Saving" and
  "Shortcuts". A page has at most five settings before a heading divides it; the shortcuts are the
  exception, as they are a list.
- **At once.** A change takes effect and is kept at once; there is no "Save" and no "Apply". The hint of
  a setting that waits for the next start says so. A change moves no focus and opens no window.
- **The same control for the same question.** On or off is a switch ([11](11-components-input.md) §9),
  one of several is a drop-down list, and the shortcut of a command a shortcut field.
- **Nothing disappears.** A setting that has no effect now stays where it is, unavailable, and the
  hint of the setting that decides it says why. Only fields that stand for each other change places:
  the theme for light and the one for dark take the place of the one theme.
- **Labels** begin with the word that people look for. The hint says what follows from the setting, not
  what the control does.
- **The dialog keeps its size** from page to page, except where a page needs more height.
- **Shortcuts** stand below the names of their menus, in the order of the menus. A search finds a
  command by its name and by its keys. "Restore all shortcuts" is available once one was changed, and
  asks first, since no undo brings the user's shortcuts back.
- **What the platform decides** is said where it matters: that the system asks for high contrast or
  reduced motion, or that it reports no preference.

Sources, read 2026-12-24: Microsoft, "Guidelines for app settings" (2026-12-16); GNOME Human Interface
Guidelines on boxed lists and switches; KDE Human Interface Guidelines, "Simple by default"; Nielsen
Norman Group, "Toggle-Switch Guidelines" (2018-07-29); W3C, Understanding WCAG 2.2, criterion 3.2.2
(2026-06-28). Apple's page about settings could not be read, and none of the pages read says anything
about restoring defaults or a search over settings; both rules above for shortcuts are our own.

## 22. Surfaces for planning

What the plan, its lists and the panels around them owe the user. The canvas itself is in
[14](14-plan-canvas.md).

- **The tool shows in two places:** in the pointer's shape and in the tool line below the plan
  ([12](12-components-containers.md) §11), which also says what the pointer does and ends the tool. The
  line is always there, so the plan keeps its place when the tool changes.
- **No tool destroys.** Deleting is a command for a selection, never a mode in which a click deletes.
- **Every edit can be undone,** so none asks first, apart from the cases of §6.
- **The result shows before it happens:** an outline follows the pointer, a ring marks the end that
  the piece joins, and a label names length, radius and angle.
- **Every drag has two other ways:** a field for the exact value in the inspector or a dialog, and
  keys. None needs more than one pointer or a path that has to be followed.
- **Every command is in a menu.** The context menu brings those for the object at hand and the menu bar
  shows the shortcut. Nothing is reachable only by a gesture, a shortcut or the context menu.
- **An unavailable command says why** in its tooltip and in its description for assistive technology.
  The most general reason comes first: the workspace, a Project that can only be looked at, an empty
  clipboard, no layer for new objects, no selection, a locked selection, a missing article. Otherwise
  the text says what to select. A command does not vanish from the menu bar.
- **An empty view leads on** (§12). The empty plan offers the way to the Catalogue as long as no tool
  is in use, and the empty parts list the way to the plan. The list of objects only says that the
  plan is empty, because the plan stands beside it. While something is still being read, a view
  never says that there is nothing.
- **The plan has the middle.** What lists or changes its objects stands beside it, can be moved, and
  gives way before the plan does.
- **What is frequent is visible,** what is rare one step further: the inspector has the values of the
  selection, dialogs have the rest.

Sources, read 2026-12-24, in our own words:
[Nielsen Norman Group on complex applications](https://www.nngroup.com/articles/complex-application-design/),
[direct manipulation](https://www.nngroup.com/articles/direct-manipulation/),
[modes](https://www.nngroup.com/articles/modes/),
[drag and drop](https://www.nngroup.com/articles/drag-drop/),
[progressive disclosure](https://www.nngroup.com/articles/progressive-disclosure/) and
[empty states](https://www.nngroup.com/articles/empty-state-interface-design/);
[KiCad's guidelines for its user interface](https://dev-docs.kicad.org/en/rules-guidelines/ui/);
[QGIS's human interface guidelines](https://docs.qgis.org/latest/en/docs/developers_guide/hig.html);
[GNOME on utility panes](https://developer.gnome.org/hig/patterns/containers/utility-panes.html);
[Microsoft on commanding](https://learn.microsoft.com/en-us/windows/apps/design/controls/commanding);
W3C on the WCAG 2.2 criteria
[2.5.7](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements.html) and
[2.5.8](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html). Blender's guidelines
could not be read. The order of the reasons and the button that ends a tool are our own.

## 23. Backing up and restoring

Both are commands in the File menu, in a group of their own before "Quit". Each leads through one
dialog after another, and "Cancel" leaves everything as it was.

- **Backing up:** the dialog says first what private data a backup holds and what is never in it. All
  parts of the data are ticked, and the Collection's says that it goes in as last saved. The recent
  Projects stand below with their folders, and a button adds those of a folder. The dialog for the file
  comes last, and a refused place leads back to the choice.
- **Restoring:** choosing the file comes first. The program checks all of it, then shows the day, the
  version and the contents; nothing has changed until the user presses "Restore". A part without
  files is not ticked, since restoring it would only empty the present one.
- **Progress** (§9) shows from the start of the work, because its length depends on the files and the
  disk.
- **Projects that are there already** are named in a question whose answers name the outcome: "Keep the
  present ones" or "Restore and rename the present ones". There is no answer that overwrites.
- **Data of the program** comes back at the next start. The last dialog says so and offers "Quit now".
  Until then the command offers to call it off, and afterwards to undo it.
- **A damaged backup** names the damaged files, at most five and the number of the others.
- **A finished backup** is a message with the name of its file. Files that were left out are named in it.

The order of the steps and the limit of five names are our own.

## 24. Deleting the data of the program

Two dialogs offer it: one at a start that finds the data of other pre-releases, and one before an
uninstall or by the command "Remove all Spurwerk data" in the File menu. Both are the same dialog.

- **One check box per folder** names whose data it is and how much, with the path below. The data of
  the running version is ticked before an uninstall; other pre-releases and data folders that the user
  chose never are.
- **What goes with it** stands below the check box: the data of a release names the pre-releases in it.
- **A folder that cannot be deleted** has no check box. A sentence says why: another program uses it, or
  it holds other files.
- **"Delete"** is a destructive action (§7), not the default one, and is there only while something is
  ticked. No second question follows, since the dialog is that question.
- **"Back up the chosen data first…"** stands before it and leads through the dialogs of §23, one file
  per folder. The question comes back afterwards and names the saved files. A backup that failed or was
  called off leads back to it as well, so nothing is deleted before the user decides again.
- **The result** lists every folder: deleted, or why it is still there.
- **At a start** the dialog waits until no other one is open. "Keep all" closes it, and "Ask again at the
  next start" can be turned off there and on again in the settings. A start that finds nothing shows
  nothing.
- **The command** ends the program first, because its data is in use until then, and asks in a window of
  its own that closes once everything is said.

One dialog for all folders and the order of its parts are our own.

## 25. The Collection

The Collection belongs to the user and serves every Project (ADR-0023). It has a file, changes that
are not saved and an undo history of its own.

- The panel "Rolling stock" in the workspace "Manage" lists the vehicles in a table (12 §5) with the
  columns name, manufacturer, article number, railway and road number; a narrow panel leaves out the last
  ones. It begins sorted by name;
  a vehicle without the text of the sorted column stands last in either order. Several can be selected.
- Above the table stand "Add vehicle…", "Change…" while one vehicle is selected, and the
  destructive "Delete" while at least one is. Enter or a double click opens the form, and Delete deletes. Nothing
  asks first, because undo brings the vehicles back. Without a vehicle, a sentence says what belongs there
  and "Change…" and "Delete" are missing.
- "Import vehicles…" in the menu "File" and "Import…" above the table ask for the file of another
  program. A dialog as wide as one with a preview says how many vehicles the file holds. Its choice table
  (12 §5) lists them with the columns of the panel and a last one that says whether the vehicle is added;
  a narrow dialog leaves out the columns before that one. All vehicles are chosen at first except those whose five texts
  equal those of a vehicle in the Collection; the last column says that too. "Choose all" and "Choose none" stand above the
  table. Below it, a second table names the places that need attention, each with its line, and then
  counts by kind what Spurwerk has no use for yet. The default button names the number of chosen vehicles and is
  missing without any. They are added as one edit that undo takes back, no Project changes, and a toast
  says that it is done.
- The form is a dialog with the default button "Add" or "Apply", because a new vehicle needs its texts
  before it exists and one edit takes them all. One of the first five texts is enough. A size takes a
  length in any unit; an empty field means that the size is unknown. A wrong entry is explained at its
  field, and the dialog stays open.
- "Save Collection" in the menu "File" writes it, and so does saving a Project while the Collection has
  changes. It has no shortcut, because the user seldom needs it alone.
- "Quit" asks about its changes after those of the Projects (§16), with the dialog of §6. Whoever has
  just saved a Project is not asked, because the Collection is saved with it. "Close Project" does not
  ask about it.
- In the workspace "Manage", "Undo" and "Redo" act on the Collection and name its last edit; in every
  other workspace they act on the Project.
- After a crash, the changes that autosave kept are offered in a dialog of their own, after that of a
  Project. "Earlier versions of the Collection…" in the menu "File" lists its versions. A version takes
  the place of the whole Collection as an edit that undo takes back, and nothing is saved by it.
- A file that is damaged, that another version of the program wrote or that cannot be read is never
  replaced on its own. A dialog after the start says so with what helps, and so does the panel. The
  list and the form, which then has only "Close", can still be read.
- For a damaged file, that dialog and the panel have a button that restores the newest version that
  can be read. The text says how old the newest one is. Without a version, the button begins with an
  empty Collection, and the text and the label say so. The damaged file stays beside the new one under
  another name, and no damaged file kept before is written over. The restored Collection is saved at
  once, so undo does not bring the damaged state back, and a toast names what was restored. If it
  fails, the damaged file stays in its place, and a dialog says why and has the button again
  (decided 2026-12-25, @greluc).
