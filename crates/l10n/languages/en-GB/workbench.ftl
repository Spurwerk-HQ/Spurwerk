# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Workspaces: the activities the main window is divided into

# Name of the workspace for the track plan, heights, wiring and scenery. Shown as a tab.
workspace-plan = Plan
# What the workspace "Plan" is for. Shown in the workspace while it is empty and in the component list.
workspace-plan-description = Draw the track plan and design heights, wiring and scenery

# Name of the workspace for test runs without real trains. Shown as a tab.
workspace-simulate = Simulate
# What the workspace "Simulate" is for. Shown in the workspace while it is empty and in the component list.
workspace-simulate-description = Run trains on the virtual layout

# Name of the workspace for lists, documents and commissioning. Shown as a tab.
workspace-build = Build
# What the workspace "Build" is for. Shown in the workspace while it is empty and in the component list.
workspace-build-description = Get lists, templates and documents for building the layout

# Name of the workspace for rolling stock, decoders and maintenance. Shown as a tab.
workspace-manage = Manage
# What the workspace "Manage" is for. Shown in the workspace while it is empty and in the component list.
workspace-manage-description = Look after rolling stock, decoders and maintenance

# Name of the workspace for the control panel, throttles and automation. Shown as a tab.
workspace-operate = Operate
# What the workspace "Operate" is for. Shown in the workspace while it is empty and in the component list.
workspace-operate-description = Control trains, turnouts, routes and signals

## Menu bar and commands

# Name of the menu bar for screen readers.
menu-bar = Menu bar

# Title of the first menu, with the commands for files and for the program itself.
menu-file = File

# Title of the menu that chooses what the window shows.
menu-view = View

# Name of the row of tabs that switches between the workspaces, for screen readers.
workspaces = Workspaces

# Command that opens the settings. $platform is windows, macos or linux, each with a name of its own.
command-settings = { $platform ->
    [linux] Preferences
    [macos] Settings…
   *[windows] Settings
}

# Command that ends the program.
command-quit = Quit

## Notices

# Title of a dialog at the start that lists what the program runs without, such as a damaged settings file.
notices-title = Started with problems

# Button that closes a dialog and has no other effect.
dialog-close = Close
