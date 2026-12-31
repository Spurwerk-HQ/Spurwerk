# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

settings-title = { $platform ->
    [linux] Einstellungen
   *[other] Einstellungen
}

settings-pages = Seiten

settings-general = Allgemein

settings-saving = Sichern

settings-shortcuts = Tastenkürzel

settings-language = Sprache
settings-language-choice = { $name }, { $percent } %

settings-theme = Theme
settings-theme-safety-values = Einige Farben oder Größen dieses Themes würden Sicherheitselemente oder Sicherheitszustände verbergen. Spurwerk verwendet stattdessen die seines Basis-Themes: { $tokens }
settings-theme-low-contrast = { $count ->
    [one] { $count } Farbkombination dieses Themes hat zu wenig Kontrast.
   *[other] { $count } Farbkombinationen dieses Themes haben zu wenig Kontrast.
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
