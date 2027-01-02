# ADR-0063 — The help command opens the guide through pages that lead on

> **Doc type:** Decision record — Accepted. Last reviewed: 2027-01-02.

- **Status:** Accepted on 2027-01-02. Completes ADR-0019 rule 4, which leaves the route to a new ADR where the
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
- Ubuntu's Firefox is a Snap. Its interface `system-packages-doc` lets it read `/usr/share/doc` and a
  few other folders with documentation, but not the rest of `/usr/share` (snapd and the recipe of the
  Snap, read on 2026-12-25).
- The portal `OpenURI` of xdg-desktop-portal 1.22.2 (read on 2026-12-25) turns a path below `/app`
  into that of the installation on the host. A browser outside any sandbox gets this path and so
  reads every page. For a browser that is a Flatpak or a Snap itself, the portal exports the one file
  alone.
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
   `share/doc/spurwerk/guide` below the prefix on Linux, where the Firefox of Ubuntu reads it as well,
   in the resources of the bundle on macOS.
4. **The language** is that of the user interface when the guide has it, else English.
5. **A search of our own.** The script of our theme searches mdBook's index for sections that contain
   every word typed, also inside other words. The guide holds no script of a third party.
6. **The Flatpak goes the same way.** The `xdg-open` of its runtime hands the page to the portal
   `OpenURI`, which needs no permission. A browser that runs in a sandbox of its own cannot follow the
   page that leads on; the user guide says so.

## Consequences

- One route serves every platform, and a test of the guide's build proves that each page leads to an
  anchor that exists.
- A new topic needs an entry in `book.toml` besides its section.
- The browser shows the page that leads on for an instant.
- Linux packages need `xdg-utils`, which the DEB and RPM packages declare.
- With a browser in a sandbox, the guide of the Flatpak and of the AppImage does not open beyond the
  first page. The DEB package works with the Firefox of Ubuntu.
- Someone who installs the DEB or RPM package without its documentation has no guide; the program
  runs all the same and names the missing guide.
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
