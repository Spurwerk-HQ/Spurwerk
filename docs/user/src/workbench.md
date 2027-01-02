# The workbench {#the-workbench}

The main window has a menu bar at the top, a tab for each workspace below it, and the panels of the
current workspace in the rest of the window. On macOS the menus are in the menu bar of the screen.

On Windows and Linux, press Tab, F10 or left Alt to reach the menu bar. Open a context
menu with a secondary click or Shift+F10. Scroll with the wheel or press End to reach the
last command. To find out why a command is grey, use the arrow keys to reach it or rest
the pointer on it. If the explanation does not fit in the tooltip, press F1 or use the help
button. Scroll through the explanation and press Escape to return to the same command.

In standard drop-down lists, press Down on the last option to reach the first. Press Up on the
first option to reach the last. To dismiss the list without choosing an option, press Escape or
click and release outside it.

## Workspaces {#workspaces}
A workspace holds the panels for one kind of work.

| Workspace | What it is for | Keys on Windows and Linux |
|---|---|---|
| Plan | Draw the track plan and design heights, wiring and scenery | Ctrl+1 |
| Simulate | Run trains on the virtual layout | Ctrl+2 |
| Build | Get lists, templates and documents for building the layout | Ctrl+3 |
| Manage | Look after rolling stock, decoders and maintenance | Ctrl+4 |
| Operate | Control trains, turnouts, routes and signals | Ctrl+5 |

Choose a workspace by its tab, in the menu *View* or with its keys. On macOS, hold ⌘ instead of
Ctrl.

## Arrange the panels {#panels}

Every panel has a header with its title and a button for its menu.
If a workspace or panel tab shows a short title or just its icon, rest the pointer on it to read the full title.

- **Move a panel with the mouse:** drag its title to another place. Spurwerk marks where it will go.
- **Move a panel with the keyboard:** open the menu of the panel and choose *Move to…*. Then choose
  the window, the panel it goes next to and the position.
- **Change the size:** drag the line between two panels, or go to the line with Tab and press the
  arrow keys.
- **Go from panel to panel:** press F6, or Shift+F6 to go back.

Spurwerk remembers the arrangement of each workspace.

## Give a panel a window of its own {#floating}

Choose *Float* in the menu of the panel, for example to show it on a second monitor. Close the
window to bring the panel back into the main window. A floating window belongs to its workspace and
is hidden while you work in another one.

Screen readers cannot read a floating window yet. Keep panels in the main window if you use one.

On Linux with Wayland, the desktop decides where a window appears, so Spurwerk cannot put windows
back in their places. You also cannot drop a panel from one window on another in every desktop; use
*Move to…* instead. If you turn on *Run through XWayland* in the preferences, windows return to
their places from the next start on. Text can then look blurred on a desktop with a fractional
scale.

## Fill a monitor {#full-screen}

Choose *View > Full screen…*, or press F11 on Windows and Linux. If you have several monitors, a
dialog asks which one to use. The same command ends full screen.

## Change the shortcuts {#shortcuts}

1. Open the settings with *File > Settings*. On Linux, they are called *Preferences*.
2. Choose the page *Shortcuts*. The commands stand there as in the menus.
3. Search for a command by its name, or for keys to see what they do.
4. Choose the command and press its new keys. Delete removes a shortcut, Esc keeps it.

Spurwerk refuses keys that another command, the system or the emergency stop needs. *Restore all
shortcuts* brings the original ones back.
