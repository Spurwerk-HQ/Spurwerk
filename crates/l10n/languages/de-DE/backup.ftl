# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

### Backing up the data of the user and restoring it.

command-back-up = Daten sichern …
command-restore = Daten wiederherstellen …

backup-title = Daten sichern
backup-hint = Die Sicherung ist eine Datei, die du auf jedem Computer wiederherstellen kannst. Sie enthält Pfade deiner Projekte und Namen von Computern aus deinen Einstellungen, aber nie Passwörter.
backup-save = Datei wählen und sichern …
backup-source = Daten in { $folder }
backup-data = Daten des Programms
backup-projects = Projekte
backup-projects-hint = Projekte kommen so in die Sicherung, wie du sie zuletzt gespeichert hast.
backup-add-folder = Projekte eines Ordners hinzufügen …
backup-add-folder-title = Ordner mit Projekten

data-settings = Einstellungen
data-collection = Sammlung
backup-collection-hint = So, wie du sie zuletzt gespeichert hast
data-catalogue = Eigene Artikel
data-prices = Eigene Preise
data-languages = Eigene Sprachen
data-themes = Eigene Themes

backup-file-kind = Sicherung
backup-file-name = Spurwerk-Sicherung { $day }
backup-file-name-undated = Spurwerk-Sicherung
backup-progress = { $percent } % erledigt
backup-saved = Die Sicherung „{ $file }“ ist gespeichert.
backup-left-out = { $more ->
    [0] Nicht enthalten, weil andere Systeme solche Namen nicht erlauben: { $files }.
    [one] Nicht enthalten, weil andere Systeme solche Namen nicht erlauben: { $files } und { $more } weitere Datei.
   *[other] Nicht enthalten, weil andere Systeme solche Namen nicht erlauben: { $files } und { $more } weitere Dateien.
}

backup-failed-title = Die Sicherung wurde nicht gespeichert
restore-failed-title = Es wurde nichts wiederhergestellt
backup-inside-data = Dieser Ort liegt im Datenordner von Spurwerk; dort ginge die Sicherung zusammen mit den Daten verloren. Wähle einen anderen Ordner, am besten auf einem anderen Datenträger.
backup-no-backup = Die Datei ist keine Sicherung von Spurwerk, oder sie ist unvollständig.
backup-newer = Diese Sicherung stammt von einer neueren Version von Spurwerk. Aktualisiere Spurwerk, um sie wiederherzustellen.
backup-damaged = { $more ->
    [0] Diese Dateien in der Sicherung sind beschädigt: { $files }.
    [one] Diese Dateien in der Sicherung sind beschädigt: { $files } und { $more } weitere Datei.
   *[other] Diese Dateien in der Sicherung sind beschädigt: { $files } und { $more } weitere Dateien.
}
backup-too-large = Das ist mehr, als eine Sicherung fasst. Lass einige Projekte oder große Themes weg, oder speichere mehrere Sicherungen.
backup-no-space = Auf dem Datenträger ist kein Platz mehr.
backup-denied = Auf diesen Ordner oder eine der Dateien darfst du nicht zugreifen.
backup-missing = Eine Datei oder ein Ordner ist nicht mehr da.
backup-disk = Der Datenträger ist nicht benutzbar. Prüfe, ob er angeschlossen ist, und versuche es noch einmal.

restore-title = Daten wiederherstellen
restore-choose-title = Sicherung wählen
restore-choose = Sicherung wählen …
restore-can-undo = Spurwerk hat die Daten noch, die beim letzten Wiederherstellen ersetzt wurden.
restore-undo = Letztes Wiederherstellen rückgängig machen
restore-is-due = Die Daten, die du zuletzt gewählt hast, werden beim nächsten Start wiederhergestellt.
restore-call-off = Beim nächsten Start nicht wiederherstellen
restore-called-off = Beim nächsten Start wird nichts wiederhergestellt.
restore-checking = Sicherung wird geprüft
restore-origin = Erstellt am { $date } mit Spurwerk { $version }. Alle Dateien sind unbeschädigt.
restore-origin-undated = Erstellt mit Spurwerk { $version }. Alle Dateien sind unbeschädigt.
restore-data-hint = Jeder Teil, den du wählst, ersetzt beim nächsten Start den jetzigen. Du kannst das danach rückgängig machen.
restore-projects-hint = Den Ordner für die Projekte wählst du als Nächstes.
restore-files = { $count ->
    [one] { $count } Datei
   *[other] { $count } Dateien
}
restore-start = Wiederherstellen
restore-folder-title = Ordner für die wiederhergestellten Projekte
restore-taken-title = Einige Projekte gibt es schon
restore-taken = { $more ->
    [0] Im Ordner gibt es schon: { $files }.
    [one] Im Ordner gibt es schon: { $files } und { $more } weitere Datei.
   *[other] Im Ordner gibt es schon: { $files } und { $more } weitere Dateien.
}
restore-taken-keep = Vorhandene behalten
restore-taken-rename = Wiederherstellen und vorhandene umbenennen
restore-done-title = Wiederhergestellt
restore-projects-done = { $count ->
    [0] Es wurde kein Projekt wiederhergestellt.
    [one] { $count } Projekt ist wiederhergestellt.
   *[other] { $count } Projekte sind wiederhergestellt.
}
restore-data-done = Die Daten des Programms werden ersetzt, wenn Spurwerk das nächste Mal startet.
restore-quit = Jetzt beenden
restore-later = Später
