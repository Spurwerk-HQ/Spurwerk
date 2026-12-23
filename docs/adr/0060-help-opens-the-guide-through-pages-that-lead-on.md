# ADR-0060 — The help command opens the guide through pages that lead on

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-23.

- **Status:** Proposed. Completes ADR-0019 rule 4, which leaves the route to a new ADR where the
  system browser does not open a page at its anchor
- **Date:** 2026-12-23
- **Deciders:** @greluc
- **Related:** R-DOC-2 · R-DOC-9 · R-NF-5 · R-NF-14 · O-74 · ADR-0014 · ADR-0019 · ADR-0035 ·
  [04](../plan/04-architecture.md) §8.1, §10

## Context

ADR-0019 rule 4 lets the app open the bundled guide at an anchor in the system browser, and asks to
check on every platform whether the anchor survives.

Tried on Windows 11 on 2026-12-23 with Firefox as the default browser: a file URL with a fragment
opened the page without the fragment, and a file URL with a percent-encoded `ü` in its path did not
open at all. A plain path opened every time, also with a space and an `ü`. Windows takes a path to
a file, and a path has no fragment.

- Windows offers `Launcher.LaunchFileAsync` for a file, which the crate `windows` gives us without
  `unsafe` of ours. It is already a dependency of `platform-native`.
- `xdg-open` and the `open` of macOS take a path as well.
- mdBook writes a page for every entry of `[output.html.redirect]`.
- mdBook's own search needs its script and a library of a third party, and finds a German word only
  from its beginning, because it knows no German stems.

## Decision

1. **A page per topic.** The guide has a page for every topic that the app can ask for, such as
   `help-data.html`. It holds only an immediate redirect to the section and a link to it. The app
   opens this page by its plain path on every platform, so the browser itself adds the anchor.
2. **The platform opens the file.** The port `FileOpener` of `ports-platform` hands a file to its
   default program: through `Launcher.LaunchFileAsync` on Windows, `xdg-open` on Linux and `open` on
   macOS. The app calls it on a thread of its own. When it fails, a dialog names the file, so that
   the user can open it.
3. **The guide lies with the program:** in `guide` beside it on Windows, in
   `share/spurwerk/guide` below the prefix on Linux, in the resources of the bundle on macOS.
4. **The language** is that of the user interface when the guide has it, else English.
5. **A search of our own.** The script of our theme searches mdBook's index for sections that contain
   every word typed, also inside other words. The guide holds no script of a third party.
6. **The Flatpak stays open.** Its guide lies in the sandbox, where the browser of the host cannot
   read it. The slice that builds the Flatpak checks the way through the portal for opening files and
   completes this rule.

## Consequences

- One route serves every platform, and a test of the guide's build proves that each page leads to an
  anchor that exists.
- A new topic needs an entry in `book.toml` besides its section.
- The browser shows the page that leads on for an instant.
- Linux packages need `xdg-utils`, which the DEB and RPM packages declare.
- The search finds parts of German compounds, which ADR-0019 gave up, but does not rank its results.
- Proven so far: Windows on x86-64 with Firefox, and on Linux the call of `xdg-open` with a path that
  contains a space. macOS waits for a Mac (O-74), and a desktop on Linux for the package tests.

## Alternatives considered

- **A file URL with the anchor** — rejected: Windows drops the anchor.
- **Asking Windows for the browser and starting it with the URL** — rejected: it reads the registry
  for the user's choice and starts a program by a command line that is not ours.
- **A small web server in the app** — rejected: a network service for a help page needs an entry in
  the data-flow inventory and a security review.
- **One page for the whole guide, without an anchor** — rejected: R-DOC-2 asks for help on what is
  on the screen.
- **mdBook's own search** — not chosen: it adds a script of a third party and finds fewer German
  words.
