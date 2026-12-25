# Screen-reader check of the app

> **Doc type:** Living reference — current. Last reviewed: 2026-12-23.

The critical workflows of the app with a screen reader (R-UI-27, ADR-0012 rule 6). @greluc runs it
once before 1.0, on the release candidate that becomes 1.0 (O-73). It is repeated for every release
once testers with screen readers are available (O-74). A finding does not hold 1.0 up.

## 1. Platforms and screen readers

| Platform | Screen reader | Who |
|---|---|---|
| Windows 11 | NVDA, the latest stable version | @greluc, before 1.0 |
| Windows 11 | Narrator, as shipped | @greluc, before 1.0 |
| Debian 13 under GNOME on Wayland, in the Linux virtual machine | Orca, as shipped | @greluc, before 1.0 |
| macOS 26 | VoiceOver, as shipped | **Waits for a Mac (O-74)** |
| Any of the above | The tester's own, with their own settings | **Waits for testers (O-74)** |

Before the first check by another person, @greluc decides how testers consent and how their data is
handled (O-66, O-74). No personal data of a tester enters the repository.

## 2. Preparation

1. Install the package of the release candidate from its release page, not a local build.
   *Check: the About dialog shows its version.*
2. Start the screen reader with its default settings and note its version.
3. Open the sample Project of the user guide with the virtual layout. No real hardware is connected.
   *Check: the connection list shows only the virtual layout.*
4. Turn the monitor off or cover the window, and put the mouse away. Whatever then cannot be done is
   a finding.

## 3. The workflows

For every step listen for five things: the control has a **name**, a **role**, its **state** and its
**value**, and a change that happens elsewhere is **announced** once.

### Plan

| | Step | Expected |
|---|---|---|
| ☐ | Create a Project and move to the plan canvas by keyboard | The canvas names itself and says how many objects it holds |
| ☐ | Choose a track system and a turnout from the library | List, position in the list and article are read |
| ☐ | Insert the turnout and connect a straight and a curve to it | Each insertion is announced with what it connects to |
| ☐ | Walk along the connected track, object by object | Order follows the track; type, length and open ends are read |
| ☐ | Undo and redo the last step | The step is named |
| ☐ | Open the list of problems and jump to one | Severity is spoken, not only coloured; focus lands on the object |
| ☐ | Save the Project under a new name | The dialog is read, and the result is announced |

### Wire

| | Step | Expected |
|---|---|---|
| ☐ | Set an insulated joint and a feeder at a chosen object | Place and rail are read |
| ☐ | Open the electrical check and read a finding | Text, severity and place are read |
| ☐ | Assign an address to the turnout | Range, error and accepted value are read |
| ☐ | Read the feeder list as a table | Column headers are read with the cells |

### Drive

| | Step | Expected |
|---|---|---|
| ☐ | Connect to the virtual layout and switch the track power on | State before and after is read |
| ☐ | Take a locomotive on a throttle and change speed and direction | Value, unit and direction are read, without a flood while the value moves |
| ☐ | Switch a function and set a route | The new state is announced; a refusal gives its reason |
| ☐ | Read the occupancy of a block as a train passes | The change is announced once |

### Emergency stop

| | Step | Expected |
|---|---|---|
| ☐ | Trigger the stop with its shortcut from the plan canvas, a text field, a menu and a dialog | The stop is announced at once, before anything else is read out |
| ☐ | Find the stop control by keyboard and read its state | Name, state and shortcut are read |
| ☐ | Try to drive while the stop holds | The refusal names the stop |
| ☐ | Release the stop | The confirmation is read, and nothing moves on its own |

## 4. Recording findings

Write one table per platform and screen reader into the pull request of the release:

| Workflow and step | What was heard or missing | Expected | Issue |
|---|---|---|---|

- Record only the platform, the screen reader and its version, never a person (O-73).
- Every finding becomes an issue with the label `accessibility`, created with @greluc's yes, and
  appears in the conformance statement.
- Steps and platforms that nobody checked are named there too.

**The result is checked** by comparing the table with section 3: every step has "as expected" or a
finding with its issue.
