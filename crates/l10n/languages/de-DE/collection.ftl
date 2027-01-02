# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The Collection: everything that the user owns, in one file for all Projects

command-save-collection = Bestand speichern
command-collection-versions = Frühere Versionen des Bestands …

collection-undo = { $edit ->
    [add] Hinzufügen von Fahrzeugen rückgängig machen
    [change] Änderung an einem Fahrzeug rückgängig machen
    [remove] Löschen von Fahrzeugen rückgängig machen
    [restore] Wiederherstellen einer Version rückgängig machen
   *[none] Rückgängig
}
collection-redo = { $edit ->
    [add] Hinzufügen von Fahrzeugen wiederholen
    [change] Änderung an einem Fahrzeug wiederholen
    [remove] Löschen von Fahrzeugen wiederholen
    [restore] Wiederherstellen einer Version wiederholen
   *[none] Wiederholen
}

collection-unsaved = Der Bestand hat Änderungen, die nicht gespeichert sind.

collection-recovery = Spurwerk wurde beendet, bevor die Änderungen am Bestand gespeichert waren. Eine Version wurde { $age } gesichert. Die Datei des Bestands ist unverändert.
collection-versions-title = Frühere Versionen des Bestands
collection-versions-hint = Eine Version tritt an die Stelle des ganzen Bestands. Du kannst das rückgängig machen, und die Datei ändert sich erst, wenn du speicherst.

collection-read-only-title = Bestand kann nicht geändert werden
collection-unreachable = Spurwerk kann die Datei des Bestands nicht lesen und ersetzt sie nicht. Prüfe deinen Zugriff auf den Ordner deiner Daten und starte Spurwerk neu.
collection-damaged-with-versions = Die Datei des Bestands ist beschädigt. Spurwerk kann die neueste lesbare Version wiederherstellen; die letzte wurde { $age } gesichert. Die beschädigte Datei wird nicht gelöscht, sie bleibt unter anderem Namen im Ordner deiner Daten.
collection-damaged-without-versions = Die Datei des Bestands ist beschädigt, und Spurwerk hat keine frühere Version davon. Du kannst mit einem leeren Bestand beginnen. Die beschädigte Datei wird nicht gelöscht, sie bleibt unter anderem Namen im Ordner deiner Daten.
collection-recover = Neueste Version wiederherstellen
collection-recover-empty = Mit leerem Bestand beginnen
collection-recovered = Der Bestand ist wieder so, wie er { $age } gesichert wurde.
collection-recovered-empty = Der Bestand ist jetzt leer. Die beschädigte Datei liegt noch im Ordner deiner Daten.
collection-not-recovered-title = Bestand nicht wiederhergestellt
collection-recover-no-space = Der Platz reicht nicht, um die beschädigte Datei neben einer neuen zu behalten. Schaffe Platz und versuche es noch einmal.
collection-recover-denied = Die Datei des Bestands oder ihr Ordner ist geschützt. Erlaube Spurwerk, dort zu schreiben, und versuche es noch einmal.
collection-recover-not-written = Die Datei des Bestands kann nicht ersetzt werden. Prüfe, ob der Ordner deiner Daten erreichbar ist, und versuche es noch einmal.
collection-other-version = Eine andere Version von Spurwerk hat den Bestand gespeichert, und diese ersetzt ihn nicht. Nutze die neueste Version von Spurwerk, um ihn zu ändern.

collection-not-saved-title = Bestand nicht gespeichert
collection-save-no-space = Für den Bestand ist kein Platz mehr. Schaffe Platz und speichere noch einmal. Deine Änderungen sind noch da.
collection-save-denied = Die Datei des Bestands oder ihr Ordner ist geschützt. Erlaube Spurwerk, dort zu schreiben, und speichere noch einmal. Deine Änderungen sind noch da.
collection-save-too-large = Der Bestand ist zu groß für seine Datei. Die Datei wurde nicht verändert.
collection-save-not-written = Die Datei des Bestands kann nicht geschrieben werden. Prüfe, ob der Ordner deiner Daten erreichbar ist, und speichere noch einmal. Deine Änderungen sind noch da.
collection-not-kept = Spurwerk kann keine Versionen des Bestands sichern. Endet das Programm jetzt, gehen ungespeicherte Änderungen verloren. Speichere den Bestand.

collection-not-changed-title = Bestand nicht geändert
collection-full = Im Bestand ist kein Platz für weitere Fahrzeuge. Lösche welche, die du nicht mehr besitzt.
collection-vehicle-gone = Das Fahrzeug ist nicht mehr im Bestand.
collection-version-unreadable = Diese Version kann nicht gelesen werden. Wähle eine andere.

## The vehicles of the Collection: the panel "Rolling stock" in the workspace "Manage" and the form for one vehicle

vehicles-empty = Hier stehen die Fahrzeuge, die du besitzt. Sie gehören zu dir und sind in jedem Projekt dieselben.
vehicles-add = Fahrzeug hinzufügen …
vehicles-import = Importieren …
vehicles-change = Ändern …
vehicles-remove = Löschen
vehicle-selected = Ausgewählt

vehicle-add-title = Fahrzeug hinzufügen
vehicle-title = Fahrzeug
vehicle-add = Hinzufügen
vehicle-apply = Übernehmen
vehicle-needs-name = Fülle mindestens eines der ersten fünf Felder aus. Alles andere kann leer bleiben.
vehicle-text-too-long = Ein Text ist zu lang. In ein Feld passen 200 Zeichen, in die Notiz 10.000.
vehicle-name = Name
vehicle-manufacturer = Hersteller
vehicle-article-number = Artikelnummer
vehicle-railway-company = Bahngesellschaft
vehicle-railway = Bahn
vehicle-road-number = Betriebsnummer
vehicle-length-over-buffers = Länge über Puffer
vehicle-length-over-couplings = Länge über Kupplung
vehicle-width = Breite
vehicle-bogie-distance = Drehzapfenabstand
vehicle-size-unreadable = Gib eine Länge bis { $most } ein, zum Beispiel { $example }.
vehicle-note = Notiz

## Vehicles from files of other programs

command-import-vehicles = Fahrzeuge importieren …
vehicle-import-title = Fahrzeuge importieren
vehicle-import-file-kind = Fahrzeuge anderer Programme
import-rocrail-name = Rocrail-Pläne
import-rocrail-description = Liest die Lokomotiven und Wagen aus Plänen von Rocrail.
file-type-rocrail-plan = Rocrail-Plan

vehicle-import-found = { $count ->
    [one] { $name } enthält { $count } Fahrzeug. Entscheide, ob es in deinen Bestand kommt.
   *[other] { $name } enthält { $count } Fahrzeuge. Wähle die aus, die in deinen Bestand kommen sollen.
}
vehicle-import-none = { $name } enthält kein Fahrzeug, das importiert werden kann.
vehicle-import-some-known = { $count ->
    [one] { $count } Fahrzeug ist wohl schon im Bestand und nicht ausgewählt.
   *[other] { $count } Fahrzeuge sind wohl schon im Bestand und nicht ausgewählt.
}
vehicle-import-all = Alle auswählen
vehicle-import-no-one = Keines auswählen
vehicle-import-list = Fahrzeuge in der Datei
vehicle-import-add = { $count ->
    [one] { $count } Fahrzeug hinzufügen
   *[other] { $count } Fahrzeuge hinzufügen
}
vehicle-import-done = { $count ->
    [one] { $count } Fahrzeug zum Bestand hinzugefügt
   *[other] { $count } Fahrzeuge zum Bestand hinzugefügt
}
vehicle-import-added = Wird hinzugefügt
vehicle-import-left-out = Wird ausgelassen
vehicle-import-known = Schon vorhanden
vehicle-import-added-again = Wird noch einmal ergänzt
vehicle-foreign-file = Aus { $file } kann Spurwerk keine Fahrzeuge lesen. Es liest Pläne aus Rocrail.

## The second list of that dialog: what else the file holds

vehicle-import-rest = Folgendes kann Spurwerk noch nicht verwenden. In deiner Datei bleibt es erhalten.
vehicle-import-rest-list = Anderer Inhalt der Datei
vehicle-import-no-entries = Die Datei hat keine Fahrzeuge
vehicle-import-unusable = Fahrzeug ohne brauchbaren Namen; es wird ausgelassen
vehicle-import-odd-length = Die Länge { $length } kann nicht stimmen und entfällt
unused-panel = Symbole des Stellpults
unused-blocks = Blöcke
unused-turnouts = Weichen
unused-signals = Signale
unused-sensors = Rückmeldekontakte
unused-outputs = Schaltausgänge
unused-routes = Fahrstraßen
unused-schedules = Fahrpläne
unused-actions = Automatische Aktionen
unused-devices = Verbindungen zur Hardware
unused-modules = Module der Anlage
unused-trains = Züge
unused-addresses = Adressen von Fahrzeugen
unused-functions = Funktionen von Fahrzeugen
unused-decoder-values = Werte von Decodern
unused-speeds = Geschwindigkeiten von Fahrzeugen
unused-pictures = Bilder von Fahrzeugen
unused-vehicle-data = Andere Daten von Fahrzeugen
unused-more-vehicles = Fahrzeuge, die nicht mehr in den Bestand passen
