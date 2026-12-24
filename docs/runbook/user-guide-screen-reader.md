# Screen-reader pass through the user guide

> **Doc type:** Living reference — current. Last reviewed: 2026-12-23.

The user guide is read with a screen reader once per milestone that changes it (ADR-0019,
R-DOC-9). CI already checks its HTML, its links and what axe-core finds; this pass finds what only a
listener notices.

## 1. Platforms and screen readers

| Platform | Screen reader | Browser | Who |
|---|---|---|---|
| Windows 11 | NVDA, the latest stable version | Firefox and Edge | From the first milestone with a guide, **once a tester is available (O-74)**; @greluc in the pass before 1.0 |
| Debian 13 under GNOME | Orca | Firefox | As above |
| macOS 26 | VoiceOver | Safari | **Waits for a Mac (O-74)** |

A milestone is accepted without this pass while no tester is available; its notes then name the pass
as not done (O-73).

## 2. Preparation

1. Build the guide from the commit under test in both languages, or open it on spurwerk.org.
   *Check: the first page shows the version.*
2. Choose the pages: the start page, the search, every page that the milestone added or changed, and
   one page each with a table, a figure, a code block and a note.
3. Start the screen reader with its default settings and note its version and the browser's.

## 3. Steps

The critical workflow is: find the page for a question, read it, and follow its instructions.

| | Step | Expected |
|---|---|---|
| ☐ | Open the start page | Title and language are announced; German pages are read with a German voice |
| ☐ | Use the first tab stop | It skips to the content |
| ☐ | List landmarks and headings | One main region; headings give the outline without a gap in level |
| ☐ | Open the contents and go to a chapter | The current page and the state of a folded chapter are read |
| ☐ | Search for "emergency stop" and open a hit | The number of results is announced; focus reaches the list |
| ☐ | Read a page from top to bottom | The order makes sense, and nothing is read twice or left out |
| ☐ | Read a figure | Its alternative text says what a reader needs for the step |
| ☐ | Read a table | Headers are read with the cells |
| ☐ | Follow one instruction | Keys and names of controls are read as the app names them |
| ☐ | Change the theme and the language | Name and state of both controls are read, and the place in the text is kept |
| ☐ | Leave the page by a link and come back | Link texts make sense on their own; focus returns to the link |

## 4. Recording findings

One table per platform, screen reader and language in the pull request of the milestone, with the
columns page, step, what was heard, expected, and issue. Record no person, only platform, screen
reader, browser and their versions (O-73). A mistake in a text is fixed in both languages in the
same pull request; everything else becomes an issue with the label `accessibility`, created with
@greluc's yes.

**The result is checked** by comparing the table with section 3: every step on every chosen page
has "as expected" or a finding.
