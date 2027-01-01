# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Themes and languages: adding, checking and removing packs of the user

command-packs = Themes und Sprachen …
packs-title = Themes und Sprachen
packs-profile-hint = Wähle eine ZIP-Datei oder in einem Ordner die Datei profile.theme.toml oder language.toml. Spurwerk zeigt erst, was es gefunden hat, und installiert dann.
packs-empty = Noch ist kein Theme und keine Sprache hinzugefügt.
packs-name = Name
packs-kind = Art
packs-version = Version
packs-state = Zustand
packs-refused = Nicht benutzt
packs-refusal = Es wird nicht benutzt: { $cause }
packs-outdated = Früherer Stand
packs-kept = Seine Dateien sind nicht mehr brauchbar. Bis du Spurwerk schließt, gilt der Stand von vorher: { $cause }
packs-install = Installieren …
packs-remove = Entfernen …
packs-authors = Für etwas Eigenes beginne mit einer Vorlage. Hast du Dateien im Datenordner geändert, lies sie neu ein.
packs-theme-template = Vorlage für ein Theme …
packs-language-template = Vorlage für eine Sprache …
packs-reload = Neu einlesen

pack-theme = Theme
pack-language = Sprache

pack-choose-title = Theme oder Sprache installieren
pack-file-kind = Themes und Sprachen

pack-report-title = Theme oder Sprache gefunden
pack-new-theme = Theme { $name }, Version { $version }.
pack-new-language = Sprache { $name }, Version { $version }.
pack-other-theme-version = Theme { $name }. Version { $version } ersetzt Version { $old }.
pack-other-language-version = Sprache { $name }. Version { $version } ersetzt Version { $old }.
pack-unusable = Das lässt sich erst installieren, wenn die Fehler behoben sind.
pack-without-findings = Daran ist nichts falsch.
pack-install = Installieren
pack-replace = Ersetzen

pack-findings = Ergebnis der Prüfung
pack-finding-weight = Art
pack-finding-place = Stelle
pack-finding-text = Befund
pack-error = Fehler
pack-warning = Warnung
pack-note = Hinweis
pack-place = { $file }, Zeile { $line }

pack-default-and-dark = Profilvorgabe und Dunkel
pack-mode-value-replaced = { $mode } — { $token } würde ein Sicherheitselement oder einen Sicherheitszustand verbergen. Spurwerk verwendet den Wert des Basis-Themes.
pack-renamed-token = { $former } heißt jetzt { $token }. Es funktioniert weiterhin.
pack-mode-low-contrast = { $mode } — { $foreground } auf { $background } hat einen Kontrast von { $ratio } zu 1. Erforderlich sind mindestens { $minimum } zu 1.
pack-mode-just-below-contrast = { $mode } — Der Kontrast von { $foreground } auf { $background } liegt knapp unter { $minimum } zu 1, dem erforderlichen Mindestwert.
pack-no-font = Auf diesem Computer gibt es keine Schrift namens { $family }. Zeichen, die den Schriften von Spurwerk fehlen, erscheinen als Kästchen.
pack-right-to-left = Dieser Text läuft von rechts nach links. Spurwerk kann ihn noch nicht in der richtigen Reihenfolge zeigen.
pack-unknown-variable = Die Meldung { $message } benutzt { $variable }, was Spurwerk ihr nicht mitgibt.
pack-missing-variable = Die Meldung { $message } lässt { $variable } weg.
pack-too-large-message = Die Meldung { $message } ist zusammen mit den Texten, auf die sie verweist, zu groß. Spurwerk zeigt sie in einer anderen Sprache.
pack-obsolete-message = Die Meldung { $message } gibt es in Spurwerk nicht mehr.
pack-missing-message = Die Meldung { $message } ist nicht übersetzt und erscheint auf Englisch.
pack-more-findings = Es gibt mehr Befunde, als diese Liste zeigt. Behebe zuerst diese und prüfe dann erneut.

pack-remove-title = Entfernen?
pack-remove-text = { $name } wird aus dem Datenordner gelöscht. Falls du es gerade benutzt, kehrt Spurwerk zu etwas Mitgeliefertem zurück.
pack-remove = Entfernen

pack-installed = Installiert. Du kannst es in den Einstellungen wählen.
pack-removed = Entfernt
packs-reloaded = Themes und Sprachen neu eingelesen
template-written = Die Vorlage liegt im Ordner { $folder }.

pack-failed-title = Nichts wurde geändert
pack-failed = Das ging nicht: { $cause }

theme-template-title = Vorlage für ein Theme speichern
theme-template-name = mein-theme
language-template-title = Vorlage für eine Sprache speichern
language-template-name = meine-sprache
