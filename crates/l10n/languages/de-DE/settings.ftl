# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

settings-title = { $platform ->
    [linux] Einstellungen
   *[other] Einstellungen
}

settings-pages = Seiten

settings-general = Allgemein

settings-shortcuts = Tastenkürzel

settings-language = Sprache
settings-language-choice = { $name }, { $percent } %

settings-theme = Theme
settings-theme-mode = Profilmodus
settings-mode-default = Profilvorgabe
settings-mode-dark = Dunkel
settings-mode-light = Hell
settings-mode-dark-contrast = Hoher Kontrast, dunkel
settings-mode-light-contrast = Hoher Kontrast, hell

settings-theme-system = System

settings-theme-missing = Nicht installiert ({ $name })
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

settings-xwayland = Über XWayland ausführen
settings-xwayland-hint = Gilt ab dem nächsten Start von Spurwerk in einer Wayland-Sitzung. Die Fenster kehren dann an ihre Plätze zurück. Unter GNOME mit gebrochener Skalierung kann Text unscharf wirken.

display-no-x11 = XWayland ist hier nicht nutzbar, deshalb läuft Spurwerk über Wayland.

settings-not-saved = Die Einstellungen konnten nicht gespeichert werden. Sie gelten bis zum Beenden. Prüfe, ob der Datenordner beschreibbar ist.

settings-protected = Diese Version kann die Einstellungsdatei nicht lesen und ersetzt sie nicht. Änderungen gelten bis zum Beenden.

settings-control-size = Größe der Bedienelemente
settings-control-size-automatic = Automatisch
settings-control-size-comfortable = Komfortabel
settings-control-size-compact = Kompakt
settings-control-size-touch = Touch
settings-control-size-touch-only = Nur Touch-Eingabe ist verfügbar. Ihre bevorzugte Größe bleibt gespeichert.
