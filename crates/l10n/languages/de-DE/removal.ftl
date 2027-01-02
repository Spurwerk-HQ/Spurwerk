# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

### Deleting the data of the user, before an uninstall or on its own.

command-remove-data = Alle Spurwerk-Daten entfernen …

removal-title = Spurwerk-Daten entfernen
removal-hint = Was du hier auswählst, wird endgültig gelöscht, auch die früheren Versionen deiner Projekte. Projektdateien außerhalb dieser Ordner bleiben.
removal-pre-releases-title = Daten anderer Vorabversionen
removal-pre-releases-hint = Jede Vorabversion von Spurwerk hat ihre eigenen Daten. Wenn du eine Version nicht mehr benutzt, kannst du ihre Daten löschen. Das lässt sich nicht rückgängig machen.
removal-keep-all = Alle behalten
removal-delete = Löschen
removal-back-up = Ausgewählte Daten vorher sichern …
removal-ask-again = Beim nächsten Start wieder fragen
removal-own = Daten dieser Version, { $size }
removal-pre-release = Version { $version }, { $size }
removal-chosen = Gewählter Datenordner, { $size }
removal-with-pre-releases = Damit werden auch die Daten der Vorabversionen { $versions } gelöscht.
removal-may-miss-some = Nicht alles war lesbar. Es kann deshalb mehr Daten geben als hier gezeigt.
removal-working = Spurwerk kümmert sich um deine Daten …
removal-done-title = Ergebnis
removal-deleted = Gelöscht: { $folder }
removal-in-use = { $folder } bleibt, weil ein anderes Programm ihn benutzt. Beende zuerst dieses Programm.
removal-chosen-left = { $folder } bleibt, weil er mit --data-root oder SPWK_DATA_ROOT gewählt wurde. Lösche ihn selbst, wenn ihn nichts anderes mehr benutzt.
removal-foreign = { $folder } bleibt, weil darin andere Dateien als die Daten von Spurwerk liegen.
removal-disk = { $folder } ließ sich nicht vollständig löschen. Prüfe, ob du ihn ändern darfst und ob eine Datei darin geöffnet ist.
