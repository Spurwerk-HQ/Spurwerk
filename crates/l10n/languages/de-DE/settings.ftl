# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

settings-title = { $platform ->
    [linux] Einstellungen
   *[other] Einstellungen
}

settings-pages = Seiten

settings-general = Allgemein

settings-appearance = Aussehen

settings-saving = Sichern

settings-shortcuts = Tastenkürzel

settings-language = Sprache
settings-language-choice = { $name }, { $percent } %

settings-pre-releases = Nach anderen Vorabversionen fragen
settings-pre-releases-hint = Beim Start bietet Spurwerk an, die Daten nicht mehr benutzter Vorabversionen zu löschen.

settings-follow-system = Dem Aussehen des Systems folgen
settings-follow-system-hint = Hell oder Dunkel und hoher Kontrast wechseln mit dem System.
settings-follow-system-scheme = Hell oder Dunkel wechselt mit dem System.
settings-follow-system-contrast = Das System verlangt hohen Kontrast, deshalb gilt statt der Themes unten eines mit hohem Kontrast.
settings-follow-system-unknown = Dieses System bevorzugt weder Hell noch Dunkel, deshalb gilt das Theme unten.
settings-follow-system-no-scheme = Dieses System meldet nicht, ob es hell oder dunkel ist, deshalb gilt das Theme unten.
settings-follow-system-no-contrast = Dieses System meldet keinen hohen Kontrast. Wähle selbst ein solches Theme, wenn du es brauchst.
settings-system-safety-colours = Einige Sicherheitsfarben wären auf den Farben des Systems schlecht zu sehen. Spurwerk verwendet stattdessen andere: { $tokens }
settings-light-theme = Helles Theme
settings-dark-theme = Dunkles Theme
settings-reduce-motion = Bewegung reduzieren
settings-reduce-motion-system = Das System verlangt das schon.
settings-reduce-motion-unreported = Dieses System meldet nicht, ob du weniger Bewegung möchtest.

settings-theme = Theme
settings-theme-mode = Profilmodus
settings-light-theme-mode = Modus für das helle Theme
settings-dark-theme-mode = Modus für das dunkle Theme
settings-mode-default = Profilvorgabe
settings-mode-dark = Dunkel
settings-mode-light = Hell
settings-mode-dark-contrast = Hoher Kontrast, dunkel
settings-mode-light-contrast = Hoher Kontrast, hell
settings-theme-safety-values = Einige Farben oder Größen dieses Themes würden Sicherheitselemente oder Sicherheitszustände verbergen. Spurwerk verwendet stattdessen die seines Basis-Themes: { $tokens }
settings-theme-low-contrast = { $count ->
    [one] { $count } Farbkombination dieses Themes hat zu wenig Kontrast.
   *[other] { $count } Farbkombinationen dieses Themes haben zu wenig Kontrast.
}

settings-theme-values-and-contrast = Spurwerk verwendet für { $tokens } die Werte des Basis-Themes. { $count ->
    [one] { $count } weiteres Farbpaar hat zu wenig Kontrast.
   *[other] { $count } weitere Farbpaare haben zu wenig Kontrast.
}

settings-scale = Skalierung

settings-scale-percent = { $percent } %

settings-lengths = Längen
settings-lengths-millimetres = Millimeter
settings-lengths-centimetres = Zentimeter
settings-lengths-inches = Zoll mit Nachkommastellen
settings-lengths-fractions = Zoll mit Brüchen
settings-wheel = Mausrad zoomt
settings-wheel-hint = Auf Plänen verschiebt das Rad dann bei gedrückter Taste { $key }.
settings-xwayland = Über XWayland ausführen
settings-xwayland-hint = Gilt ab dem nächsten Start von Spurwerk in einer Wayland-Sitzung. Die Fenster kehren dann an ihre Plätze zurück. Unter GNOME mit gebrochener Skalierung kann Text unscharf wirken.

display-no-x11 = XWayland ist hier nicht nutzbar, deshalb läuft Spurwerk über Wayland.

settings-not-saved = Die Einstellungen konnten nicht gespeichert werden. Sie gelten bis zum Beenden. Prüfe, ob der Datenordner beschreibbar ist.

settings-protected = Diese Version kann die Einstellungsdatei nicht lesen und ersetzt sie nicht. Änderungen gelten bis zum Beenden.

settings-autosave = Versionen automatisch sichern
settings-autosave-on = Nach einem Absturz bietet Spurwerk die letzte Version an. Die Datei des Projekts ändert sich nur, wenn du speicherst.
settings-autosave-off = Nach einem Absturz sind alle Änderungen seit dem letzten Speichern verloren.
settings-autosave-interval = Eine Version sichern alle
settings-autosave-minutes = { $count ->
    [one] { $count } Minute
   *[other] { $count } Minuten
}
settings-autosave-versions = Versionen je Projekt
settings-autosave-count = { $count ->
    [one] { $count } Version
   *[other] { $count } Versionen
}

settings-control-size = Größe der Bedienelemente
settings-control-size-automatic = Automatisch
settings-control-size-comfortable = Komfortabel
settings-control-size-compact = Kompakt
settings-control-size-touch = Touch
settings-control-size-touch-only = Nur Touch-Eingabe ist verfügbar. Ihre bevorzugte Größe bleibt gespeichert.
