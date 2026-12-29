# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

workspace-plan = Planen
workspace-plan-description = Gleisplan zeichnen und Höhen, Verdrahtung und Landschaft entwerfen

workspace-simulate = Simulieren
workspace-simulate-description = Züge auf der virtuellen Anlage fahren lassen

workspace-build = Bauen
workspace-build-description = Listen, Schablonen und Unterlagen für den Bau der Anlage erhalten

workspace-manage = Verwalten
workspace-manage-description = Fahrzeuge, Decoder und Wartung pflegen

workspace-operate = Betreiben
workspace-operate-description = Züge, Weichen, Fahrstraßen und Signale steuern

menu-bar = Menüleiste
menu-explain = Erklärung anzeigen
menu-dismiss-explanation = Erklärung schließen

menu-file = Datei

menu-track = Gleis

menu-drawing = Zeichnung

menu-hide = Spurwerk ausblenden
menu-hide-others = Andere ausblenden
menu-show-all = Alle einblenden
menu-bar-refused = macOS hat die Menüs nicht übernommen. Du findest sie oben im Fenster.
menu-view = Ansicht

workspaces = Arbeitsbereiche

command-settings = { $platform ->
    [linux] Einstellungen
    [macos] Einstellungen …
   *[windows] Einstellungen
}

command-full-screen = { $state ->
    [full] Vollbild verlassen
   *[normal] Vollbild …
}
menu-help = Hilfe
context-menu = Befehle für diese Stelle
command-guide = Handbuch
guide-missing = Das Handbuch fehlt in dieser Installation. Installiere Spurwerk neu, um es zurückzubekommen.
guide-not-opened = Kein Programm hat das Handbuch geöffnet. Öffne diese Datei in einem Webbrowser: { $file }
command-quit = Beenden

panel-track-plan = Gleisplan

panel-objects = Objekte
panel-findings = Befunde
panel-layers = Ebenen

panel-inspector = Eigenschaften
panel-catalogue = Katalog

panel-control-panel = Stellpult
panel-control-panel-description = Hier werden Weichen, Fahrstraßen und Signale gestellt

panel-throttles = Fahrregler
panel-throttles-description = Hier werden Züge gefahren

panel-parts = Teile
panel-parts-file = Teile aus Datei

panel-documents = Unterlagen
panel-documents-description = Enthält Schablonen und Pläne für den Bau

panel-rolling-stock = Fahrzeuge

panel-decoders = Decoder
panel-decoders-description = Zeigt die Decoder und ihre Einstellungen

panel-titles = Panels

panel-menu = Menü von { $panel }

panel-separator = Größe von { $panel }

panel-move = Verschieben nach …

panel-float = Eigenes Fenster

panel-move-title = { $panel } verschieben

panel-move-window = Fenster

panel-move-beside = Panel dort

panel-move-side = Lage

panel-side-same = In derselben Gruppe

panel-side-left = Links davon

panel-side-right = Rechts davon

panel-side-above = Darüber

panel-side-below = Darunter

panel-move-confirm = Verschieben

main-window = Hauptfenster

panel-list = { $panels }, { $panel }

panel-window-title = { $panels } – Spurwerk

panels-all-float = Alle Panels haben eigene Fenster. Wird ein solches Fenster geschlossen, kommen seine Panels zurück.

floating-notice = Eigenes Fenster

floating-notice-text = Screenreader können das neue Fenster noch nicht vorlesen. Wird es geschlossen oder im Menü des Panels „Verschieben nach …“ gewählt, kommt das Panel ins Hauptfenster zurück.

notice-never-again = Nicht mehr anzeigen

notices-title = Mit Problemen gestartet

dialog-close = Schließen

dialog-cancel = Abbrechen

full-screen-title = Vollbild
full-screen-monitor = Monitor
full-screen-order = Die Monitore sind von links nach rechts gezählt.
monitor-name = Monitor { $number } ({ $width } × { $height })
monitor-name-here = Monitor { $number } ({ $width } × { $height }), hier

## Tables in panels

column-sorted-ascending = { $title }, aufsteigend sortiert
column-sorted-descending = { $title }, absteigend sortiert
