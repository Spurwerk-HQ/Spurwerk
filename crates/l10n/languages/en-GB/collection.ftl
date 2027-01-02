# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The Collection: everything that the user owns, in one file for all Projects

# Command in the menu "File" that writes the Collection to its file.
command-save-collection = Save Collection
# Command in the menu "File" that opens the list of the versions that the program kept of the Collection.
command-collection-versions = Earlier versions of the Collection…

# Command in the menu "Edit" while the workspace "Manage" is shown. $edit says what it undoes, and is "none" where there is nothing.
collection-undo = { $edit ->
    [add] Undo adding vehicles
    [change] Undo change of a vehicle
    [remove] Undo deletion of vehicles
    [restore] Undo restoring a version
   *[none] Undo
}
# Command in the menu "Edit" that does again what was undone in the Collection. $edit as for "collection-undo".
collection-redo = { $edit ->
    [add] Redo adding vehicles
    [change] Redo change of a vehicle
    [remove] Redo deletion of vehicles
    [restore] Redo restoring a version
   *[none] Redo
}

# Text of the dialog "Save changes?" that asks about the Collection when the user quits.
collection-unsaved = The Collection has changes that are not saved.

# Text of the dialog "Restore unsaved changes?" about the Collection. $age is the text of "version-age", such as "5 minutes ago".
collection-recovery = Spurwerk ended before the changes of the Collection were saved. It kept a version { $age }. The file of the Collection has not been changed.
# Title of the dialog with all versions that the program kept of the Collection.
collection-versions-title = Earlier versions of the Collection
# Text above the list in that dialog.
collection-versions-hint = A version takes the place of the whole Collection. You can undo that, and the file changes only when you save.

# Title of the dialog that says why the Collection can only be read.
collection-read-only-title = Collection cannot be changed
# The platform did not let the program read the file. Shown in that dialog and in the panel "Rolling stock".
collection-unreachable = Spurwerk cannot read the file of the Collection and does not replace it. Check your access to the folder of your data and restart Spurwerk.
# The file is damaged, and the program kept versions. Shown in that dialog and in the panel "Rolling stock", above the button "collection-recover". $age is the text of "version-age" for the newest version, such as "5 minutes ago".
collection-damaged-with-versions = The file of the Collection is damaged. Spurwerk can restore the newest version that it can read; it kept the last one { $age }. The damaged file is not deleted, it stays in the folder of your data under another name.
# The file is damaged, and there is no version of it. Shown in the same places, above the button "collection-recover-empty".
collection-damaged-without-versions = The file of the Collection is damaged, and Spurwerk has no earlier version of it. You can begin with an empty Collection. The damaged file is not deleted, it stays in the folder of your data under another name.
# Button under "collection-damaged-with-versions", in the dialog and in the panel.
collection-recover = Restore newest version
# Button under "collection-damaged-without-versions", in the dialog and in the panel.
collection-recover-empty = Begin with an empty Collection
# Shown for a short time after "collection-recover". $age as for "collection-damaged-with-versions", but for the version that was restored.
collection-recovered = Restored the version of the Collection kept { $age }.
# Shown for a short time after "collection-recover-empty", or after "collection-recover" if no version could be read.
collection-recovered-empty = The Collection is empty now. The damaged file is still in the folder of your data.
# Title of the dialog that says why the damaged file is still in its place. The dialog has the button "collection-recover" or "collection-recover-empty" again.
collection-not-recovered-title = Collection not restored
# The disk is full.
collection-recover-no-space = There is no space left to keep the damaged file beside a new one. Free some space and try again.
# The user has no right to write the file.
collection-recover-denied = The file of the Collection or its folder is protected. Allow Spurwerk to write there and try again.
# Another reason, such as a drive that was removed.
collection-recover-not-written = The file of the Collection cannot be replaced. Check that the folder of your data can be reached and try again.
# Another version of the program saved the file. Shown in that dialog and in the panel "Rolling stock".
collection-other-version = Another version of Spurwerk saved the Collection, and this one does not replace it. Use the newest version of Spurwerk to change it.

# Title of the dialog that says why the Collection was not written.
collection-not-saved-title = Collection not saved
# The disk is full.
collection-save-no-space = There is no space left for the Collection. Free some space and save again. Your changes are still there.
# The user has no right to write the file.
collection-save-denied = The file of the Collection or its folder is protected. Allow Spurwerk to write there and save again. Your changes are still there.
# The Collection is larger than the format allows.
collection-save-too-large = The Collection is too large for its file. The file was not changed.
# Another reason, such as a drive that was removed.
collection-save-not-written = The file of the Collection cannot be written. Check that the folder of your data can be reached and save again. Your changes are still there.
# Text of the dialog "No version kept" about the Collection.
collection-not-kept = Spurwerk cannot keep versions of the Collection. If the program ends now, unsaved changes are lost. Save the Collection.

# Title of the dialog that says why an edit of the Collection did not happen.
collection-not-changed-title = Collection not changed
# The Collection holds as many vehicles as it can.
collection-full = The Collection has no room for more vehicles. Delete some that you no longer own.
# The user changed or deleted a vehicle that is not in the Collection any more.
collection-vehicle-gone = The vehicle is no longer in the Collection.
# The earlier version that the user chose cannot be read.
collection-version-unreadable = This version cannot be read. Choose another one.

## The vehicles of the Collection: the panel "Rolling stock" in the workspace "Manage" and the form for one vehicle

# Shown in the panel while the Collection has no vehicle, above the button "vehicles-add".
vehicles-empty = This list shows the vehicles that you own. They belong to you and are the same in every Project.
# Button in the panel. Opens the form for a new vehicle.
vehicles-add = Add vehicle…
# Button in the panel. Asks for a file of another program and shows its vehicles.
vehicles-import = Import…
# Button in the panel. Opens the form with the data of the selected vehicle.
vehicles-change = Change…
# Button in the panel. Deletes the selected vehicles; "Undo" brings them back.
vehicles-remove = Delete
# Said by screen readers about a row of the list that is selected.
vehicle-selected = Selected

# Title of the form for a new vehicle.
vehicle-add-title = Add vehicle
# Title of the form with the data of a vehicle that is in the Collection.
vehicle-title = Vehicle
# Button of the form that puts the new vehicle into the Collection.
vehicle-add = Add
# Button of the form that changes the vehicle.
vehicle-apply = Apply
# Text above the fields. "One of the first five fields" are those from "vehicle-name" to "vehicle-road-number".
vehicle-needs-name = Fill in at least one of the first five fields. Everything else can stay empty.
# Replaces the text above the fields if one of them is too long.
vehicle-text-too-long = A text is too long. A field takes 200 characters and the note 10,000.
# Label of a field and title of a column: what the vehicle is called, such as "Class 218".
vehicle-name = Name
# Label of a field and title of a column: who makes the model.
vehicle-manufacturer = Manufacturer
# Label of a field and title of a column: the number of the model at its manufacturer.
vehicle-article-number = Article number
# Label of a field: the railway company whose vehicle the model shows.
vehicle-railway-company = Railway company
# Title of the column with the railway companies. Keep it short, because the column is narrow.
vehicle-railway = Railway
# Label of a field and title of a column: the number that is written on the vehicle, such as "218 217-8".
vehicle-road-number = Road number
# Label of a field: the length of the model over its buffers, or that of the body if it has none.
vehicle-length-over-buffers = Length over buffers
# Label of a field: the length that the model takes up in a train, from coupling to coupling.
vehicle-length-over-couplings = Length over couplings
# Label of a field: the greatest width of the model.
vehicle-width = Width
# Label of a field: the distance between the pivots of the bogies, or between the outer axles without bogies.
vehicle-bogie-distance = Bogie distance
# Below a field for a size that cannot be read. $example and $most are lengths with their unit, such as "250 mm".
vehicle-size-unreadable = Enter a length up to { $most }, for example { $example }.
# Label of the field for what the user wants to note about the vehicle.
vehicle-note = Note

## Vehicles from files of other programs

# Command in the menu "File". It asks for a file of another program and shows the dialog vehicle-import-title.
command-import-vehicles = Import vehicles…
# Title of the platform's dialog for the file and of the dialog in which the user chooses among its vehicles.
vehicle-import-title = Import vehicles
# Type of file in the platform's dialog: every file of another program whose vehicles can be read.
vehicle-import-file-kind = Vehicles of other programs
# Name of an importer; "Rocrail" is the name of a program and stays as it is.
import-rocrail-name = Rocrail plans
# Hint below the name of the importer.
import-rocrail-description = Reads the locomotives and cars from plans of Rocrail.
# Type of file: files with the extension "xml" that Rocrail writes.
file-type-rocrail-plan = Rocrail plan

# First text of the dialog. $name is the name of the file, $count the number of its vehicles.
vehicle-import-found = { $count ->
    [one] { $name } holds { $count } vehicle. Choose whether to add it to your Collection.
   *[other] { $name } holds { $count } vehicles. Choose the ones that you want to add to your Collection.
}
# The same if the file holds no vehicle.
vehicle-import-none = { $name } holds no vehicle that can be imported.
# Second text: the Collection holds vehicles with the same name, manufacturer, article number, railway company and road number. $count is their number.
vehicle-import-some-known = { $count ->
    [one] { $count } vehicle seems to be in the Collection already and is not chosen.
   *[other] { $count } vehicles seem to be in the Collection already and are not chosen.
}
# Button above the list. Chooses every vehicle in it.
vehicle-import-all = Choose all
# Button above the list. Leaves every vehicle out.
vehicle-import-no-one = Choose none
# Name of the list, for screen readers.
vehicle-import-list = Vehicles in the file
# Button that puts the chosen vehicles into the Collection. $count is their number.
vehicle-import-add = { $count ->
    [one] Add { $count } vehicle
   *[other] Add { $count } vehicles
}
# Message after that. $count is the number of the added vehicles.
vehicle-import-done = { $count ->
    [one] { $count } vehicle added to the Collection
   *[other] { $count } vehicles added to the Collection
}
# In the last column of the list, which is narrow: the vehicle is chosen.
vehicle-import-added = Is added
# The vehicle is not chosen.
vehicle-import-left-out = Is left out
# The vehicle is not chosen because the Collection seems to hold it.
vehicle-import-known = Already there
# The Collection seems to hold the vehicle, but the user chose it.
vehicle-import-added-again = Is added once more
# The file is none of a program whose vehicles can be read. $file is its name.
vehicle-foreign-file = { $file } is no file that Spurwerk can read vehicles from. It reads plans of Rocrail.

## The second list of that dialog: what else the file holds

# Text above the list.
vehicle-import-rest = Spurwerk cannot use the following yet. Your file keeps it.
# Name of the list, for screen readers.
vehicle-import-rest-list = Other contents of the file
# In the last column: the file is a plan without any vehicle.
vehicle-import-no-entries = The file has no vehicles
# The entry has neither a name nor a number that would tell which vehicle it is.
vehicle-import-unusable = Vehicle without a usable name; it is left out
# A length in the file cannot be that of a vehicle. $length is the length with its unit.
vehicle-import-odd-length = The length { $length } cannot be right and is left out
# The drawn panel with its track symbols.
unused-panel = Symbols of the control panel
# Parts of the track in which only one train may be.
unused-blocks = Blocks
# Turnouts and crossings with their addresses.
unused-turnouts = Turnouts
# Signals beside the track.
unused-signals = Signals
# Contacts that report trains.
unused-sensors = Feedback contacts
# Lights and other things that are switched.
unused-outputs = Switched outputs
# Ways through a station that are set as a whole.
unused-routes = Routes
# When and where trains run.
unused-schedules = Schedules
# What the other program does on its own when something happens.
unused-actions = Automatic actions
# Command stations and other hardware that the other program talks to.
unused-devices = Hardware connections
# The parts that a modular layout is made of.
unused-modules = Modules of the layout
# Several vehicles that run as one train.
unused-trains = Trains
# The digital addresses of vehicles.
unused-addresses = Addresses of vehicles
# Light, sound and other functions of vehicles.
unused-functions = Functions of vehicles
# Settings that are stored in decoders.
unused-decoder-values = Values of decoders
# How fast vehicles run at which speed step.
unused-speeds = Speeds of vehicles
# Names of picture files that belong to vehicles.
unused-pictures = Pictures of vehicles
# What the file says about vehicles beside all that, such as hours of operation.
unused-vehicle-data = Other data of vehicles
# The file holds more vehicles than the Collection takes at most; those behind them are left out. Their
# number stands beside it. The preview of a layout uses the text too.
unused-more-vehicles = Vehicles that no longer fit into the Collection
