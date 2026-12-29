# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Track power: the control at the trailing end of the row above the panels

track-power = Gleisspannung
track-power-off = Gleisspannung aus
track-power-off-short = Aus
track-power-on = Gleisspannung ein
track-power-on-short = Ein
track-power-switching-on = Gleisspannung wird eingeschaltet …
track-power-switching-on-short = Schaltet ein …
track-power-switching-on-compact = Ein…
track-power-switching-off = Gleisspannung wird ausgeschaltet …
track-power-switching-off-short = Schaltet aus …
track-power-switching-off-compact = Aus…
track-power-partly-on = Gleisspannung teilweise ein
track-power-partly-on-short = Teilweise ein
track-power-partly-on-compact = Teil
track-power-unknown = Gleisspannung unbekannt
track-power-unknown-short = Unbekannt
track-power-unknown-compact = ?

operation-busy = Der Befehl wurde nicht ausgeführt, weil der Betrieb überlastet ist. Prüfe die Anlage und versuche es dann noch einmal.

## Emergency stop: the control at the trailing end of the row above the panels, and the band that
## opens below it while the layout is stopped

emergency-stop = Nothalt
emergency-stop-active = Nothalt aktiv
emergency-stop-short = Halt
emergency-stop-cause-control = Nothalt über das Bedienelement auf dem Bildschirm ausgelöst.
emergency-stop-cause-shortcut = Nothalt über das Tastenkürzel ausgelöst.
emergency-stop-cause-window-watchdog = Die App hat nicht mehr reagiert. Die Überwachung hat den Nothalt ausgelöst.
emergency-stop-cause-runtime-watchdog = Der Betrieb der Anlage hat nicht mehr reagiert. Die Überwachung hat den Nothalt ausgelöst.
emergency-stop-cause-quitting = Das Beenden hat den Nothalt ausgelöst.
emergency-stop-cause-system-end = Das Ende der Sitzung hat den Nothalt ausgelöst.
emergency-stop-cause-station = Nothalt an { $name } ausgelöst.
emergency-stop-cause-lost-connection = Verbindung zu { $name } verloren. Das hat den Nothalt ausgelöst.
emergency-stop-unconfirmed = Nicht jede Zentrale hat den Nothalt bestätigt. Es können noch Züge fahren. Nutze den Halt am Gerät selbst.
emergency-stop-complete = Bestätigt: alle Lokomotiven angehalten, Gleisspannung aus.
emergency-stop-sending = { $name }: wird gesendet
emergency-stop-sent = { $name }: gesendet
emergency-stop-confirmed = { $name }: bestätigt
emergency-stop-lost = { $name }: verloren. Keine Bestätigung. Nutze den Halt am Gerät selbst.
emergency-stop-no-station = Es ist keine Zentrale verbunden.
emergency-stop-release = Nothalt aufheben
emergency-stop-released = Nothalt aufgehoben. Die Gleisspannung ist aus.
emergency-stop-released-only = Nothalt aufgehoben.
emergency-stop-released-unconfirmed = Nothalt aufgehoben, aber nicht von jeder Zentrale bestätigt. Es können noch Züge fahren. Nutze den Halt am Gerät selbst.
emergency-stop-close-warning = Warnung schließen
emergency-stop-details = Nothaltmeldungen
emergency-stop-release-short = Lösen
emergency-stop-close-short = Schließen
emergency-stop-confirmed-short = OK
emergency-stop-pending-short = Gefahr
emergency-stop-none-short = Ohne

## Status bar: the row at the bottom of the main window while a command station is connected

status-bar = Status
connection-watchdog-on = { $name }: Verbindungsüberwachung an
connection-watchdog-off = { $name }: Verbindungsüberwachung nicht an
connection-watchdog-none = { $name }: ohne Verbindungsüberwachung
connection-lost = { $name }: Verbindung verloren
no-stop-input = Kein Nothalt außerhalb der App ist eingerichtet

## Quitting: the question before the program lets go of a layout whose tracks may have power

quit-stops-title = Anlage anhalten und beenden?
quit-stops-layout = Das Beenden hält die ganze Anlage an: Alle Lokomotiven halten, und die Gleisspannung geht aus.
quit-stop = Anhalten und beenden
