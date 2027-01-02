# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

window-title = { $platform ->
    [windows] { $state ->
        [changed] { $name } (geändert) – Spurwerk
        [read-only] { $name } (schreibgeschützt) – Spurwerk
       *[saved] { $name } – Spurwerk
    }
   *[other] { $state ->
        [changed] { $name } (geändert)
        [read-only] { $name } (schreibgeschützt)
       *[saved] { $name }
    }
}

project-untitled = Unbenannt

menu-edit = Bearbeiten

command-new = Neu
command-open = Öffnen …
command-versions = Frühere Versionen …
command-save = Speichern
command-save-as = Speichern unter …
command-projects = Offene Projekte …
command-close = Projekt schließen
command-export = Exportieren …
command-project-settings = Projekteinstellungen …

command-undo = { $edit ->
    [settings] Änderung der Projekteinstellungen rückgängig machen
    [place] { $count ->
        [one] Einfügen von { $count } Objekt rückgängig machen
       *[other] Einfügen von { $count } Objekten rückgängig machen
    }
    [remove] { $count ->
        [one] Löschen von { $count } Objekt rückgängig machen
       *[other] Löschen von { $count } Objekten rückgängig machen
    }
    [move] { $count ->
        [one] Verschieben von { $count } Objekt rückgängig machen
       *[other] Verschieben von { $count } Objekten rückgängig machen
    }
    [arrange] { $count ->
        [one] Ausrichten von { $count } Objekt rückgängig machen
       *[other] Ausrichten von { $count } Objekten rückgängig machen
    }
    [mirror] { $count ->
        [one] Spiegeln von { $count } Objekt rückgängig machen
       *[other] Spiegeln von { $count } Objekten rückgängig machen
    }
    [connect] Verbinden rückgängig machen
    [disconnect] Trennen rückgängig machen
    [bridge] Schließen der Lücke rückgängig machen
    [split] Teilen rückgängig machen
    [merge] Zusammenfügen rückgängig machen
    [insulate] Isolieren rückgängig machen
    [set-height] Änderung der Höhe rückgängig machen
    [change-bed] { $count ->
        [one] Änderung des Gleisunterbaus von { $count } Gleis rückgängig machen
       *[other] Änderung des Gleisunterbaus von { $count } Gleisen rückgängig machen
    }
    [reshape] Umformen rückgängig machen
    [annotate] Ergänzung der Zeichnung rückgängig machen
    [redraw] Änderung der Zeichnung rückgängig machen
    [set-purpose] Änderung der Bedeutung rückgängig machen
    [ungroup] Aufheben der Gruppierung rückgängig machen
    [attach] Anhängen einer Datei rückgängig machen
    [refit] Änderung am geraden Gleis rückgängig machen
    [ease] Übergangsbogen rückgängig machen
    [lock] { $count ->
        [one] Sperren von { $count } Objekt rückgängig machen
       *[other] Sperren von { $count } Objekten rückgängig machen
    }
    [unlock] { $count ->
        [one] Entsperren von { $count } Objekt rückgängig machen
       *[other] Entsperren von { $count } Objekten rückgängig machen
    }
    [move-to-layer] { $count ->
        [one] Ebenenwechsel von { $count } Objekt rückgängig machen
       *[other] Ebenenwechsel von { $count } Objekten rückgängig machen
    }
    [update-articles] { $count ->
        [one] Aktualisierung von { $count } Artikel rückgängig machen
       *[other] Aktualisierung von { $count } Artikeln rückgängig machen
    }
    [add-layer] Neue Ebene rückgängig machen
    [change-layer] Änderung einer Ebene rückgängig machen
    [remove-layer] Löschen einer Ebene rückgängig machen
   *[none] Rückgängig
}

command-redo = { $edit ->
    [settings] Änderung der Projekteinstellungen wiederholen
    [place] { $count ->
        [one] Einfügen von { $count } Objekt wiederholen
       *[other] Einfügen von { $count } Objekten wiederholen
    }
    [remove] { $count ->
        [one] Löschen von { $count } Objekt wiederholen
       *[other] Löschen von { $count } Objekten wiederholen
    }
    [move] { $count ->
        [one] Verschieben von { $count } Objekt wiederholen
       *[other] Verschieben von { $count } Objekten wiederholen
    }
    [arrange] { $count ->
        [one] Ausrichten von { $count } Objekt wiederholen
       *[other] Ausrichten von { $count } Objekten wiederholen
    }
    [mirror] { $count ->
        [one] Spiegeln von { $count } Objekt wiederholen
       *[other] Spiegeln von { $count } Objekten wiederholen
    }
    [connect] Verbinden wiederholen
    [disconnect] Trennen wiederholen
    [bridge] Schließen der Lücke wiederholen
    [split] Teilen wiederholen
    [merge] Zusammenfügen wiederholen
    [insulate] Isolieren wiederholen
    [set-height] Änderung der Höhe wiederholen
    [change-bed] { $count ->
        [one] Änderung des Gleisunterbaus von { $count } Gleis wiederholen
       *[other] Änderung des Gleisunterbaus von { $count } Gleisen wiederholen
    }
    [reshape] Umformen wiederholen
    [annotate] Ergänzung der Zeichnung wiederholen
    [redraw] Änderung der Zeichnung wiederholen
    [set-purpose] Änderung der Bedeutung wiederholen
    [ungroup] Aufheben der Gruppierung wiederholen
    [attach] Anhängen einer Datei wiederholen
    [refit] Änderung am geraden Gleis wiederholen
    [ease] Übergangsbogen wiederholen
    [lock] { $count ->
        [one] Sperren von { $count } Objekt wiederholen
       *[other] Sperren von { $count } Objekten wiederholen
    }
    [unlock] { $count ->
        [one] Entsperren von { $count } Objekt wiederholen
       *[other] Entsperren von { $count } Objekten wiederholen
    }
    [move-to-layer] { $count ->
        [one] Ebenenwechsel von { $count } Objekt wiederholen
       *[other] Ebenenwechsel von { $count } Objekten wiederholen
    }
    [update-articles] { $count ->
        [one] Aktualisierung von { $count } Artikel wiederholen
       *[other] Aktualisierung von { $count } Artikeln wiederholen
    }
    [add-layer] Neue Ebene wiederholen
    [change-layer] Änderung einer Ebene wiederholen
    [remove-layer] Löschen einer Ebene wiederholen
   *[none] Wiederholen
}

project-unsaved-title = Änderungen speichern?
project-unsaved = { $name } hat Änderungen, die nicht gespeichert sind.
project-unsaved-save = Speichern
project-unsaved-discard = Änderungen verwerfen

project-open-title = Projekt öffnen
project-save-title = Projekt speichern unter
project-file-kind = Spurwerk-Projekte
path-dialog-path = Pfad der Datei
path-dialog-folder = Pfad des neuen Ordners
path-dialog-existing-folder = Pfad des Ordners
path-dialog-choose = Auswählen
path-dialog-hint = Der ganze Pfad mit allen Ordnern. Du kannst ihn aus dem Dateimanager einfügen.
path-dialog-open = Öffnen
path-dialog-save = Speichern
path-dialog-not-whole = Gib den ganzen Pfad ein, beginnend mit dem Laufwerk oder dem Wurzelordner.
path-dialog-no-file = Diese Datei gibt es nicht. Prüfe den Pfad.
path-dialog-no-folder = Den Ordner gibt es nicht. Prüfe den Pfad.
path-dialog-is-folder = Das ist ein Ordner. Ergänze den Namen einer Datei.
path-dialog-is-taken = Diesen Namen gibt es schon. Wähle einen anderen.
path-dialog-denied = Auf diesen Ort darfst du nicht zugreifen. Wähle einen anderen Ordner.
path-dialog-unreachable = Dieser Ort ist nicht erreichbar. Wähle einen anderen Ordner.
path-dialog-replace-title = Datei ersetzen?
path-dialog-replace-text = „{ $file }“ gibt es schon. Der Inhalt geht verloren.
path-dialog-replace = Ersetzen
paste-scale-title = Gleise eines anderen Maßstabs einfügen?
paste-scale-text = Die kopierten Gleise haben den Maßstab { $from }, dieses Projekt den Maßstab { $to }. Die Gleise behalten ihre Größe.
paste-scale-apply = Einfügen
paste-failed-title = Gleise nicht eingefügt
paste-failed = { $count ->
    [one] Dieses Projekt verwendet eine andere Version des Artikels { $articles }. Nichts wurde geändert.
   *[other] Dieses Projekt verwendet andere Versionen der Artikel { $articles }. Nichts wurde geändert.
}
copy-failed-title = Gleise nicht kopiert
copy-failed = { $count ->
    [one] Der Katalog enthält den Artikel { $articles } nicht mehr. Importiere seinen Datensatz erneut und kopiere die Gleise dann.
   *[other] Der Katalog enthält die Artikel { $articles } nicht mehr. Importiere ihre Datensätze erneut und kopiere die Gleise dann.
}
mirror-failed-title = Gleise nicht gespiegelt
mirror-failed = { $count ->
    [one] Der Katalog enthält kein gespiegeltes Gegenstück zum Artikel { $articles }. Nichts wurde geändert.
   *[other] Der Katalog enthält keine gespiegelten Gegenstücke zu den Artikeln { $articles }. Nichts wurde geändert.
}

project-not-opened-title = Projekt nicht geöffnet
project-open-missing = Die Datei { $file } gibt es nicht. Vielleicht wurde sie verschoben oder umbenannt.
project-open-denied = { $file } ist geschützt und kann nicht gelesen werden.
project-open-too-large = { $file } ist größer, als die Datei eines Projekts sein kann. Sie wird nicht geöffnet.
project-open-no-project = { $file } ist kein Projekt, oder ein Teil der Datei fehlt. Wenn du eine Kopie hast, öffne diese.
project-open-broken = { $file } ist beschädigt oder wurde nicht von Spurwerk geschrieben. Wenn du eine Kopie hast, öffne diese.
project-open-other-pre-release = { $file } wurde mit Version { $version } gespeichert. Testversionen öffnen nur ihre eigenen Dateien.
project-open-newer = { $file } wurde mit einer neueren Version von Spurwerk gespeichert. Aktualisiere Spurwerk, um die Datei zu öffnen.
project-open-unreadable = { $file } kann nicht gelesen werden.

project-read-only-title = Projekt schreibgeschützt geöffnet
project-part-damaged = { $part ->
    [settings] Die Einstellungen des Projekts sind beschädigt und fehlen.
    [articles] Die Artikel des Projekts sind beschädigt und fehlen.
    [attachments] Dateien, die zu Notizen gehören, sind beschädigt und fehlen.
   *[track] Der Gleisplan ist beschädigt und fehlt.
}
project-part-newer = { $part ->
    [settings] Die Einstellungen des Projekts stammen aus einer neueren Version und fehlen.
    [articles] Die Artikel des Projekts stammen aus einer neueren Version und fehlen.
    [attachments] Dateien, die zu Notizen gehören, stammen aus einer neueren Version und fehlen.
   *[track] Der Gleisplan stammt aus einer neueren Version und fehlt.
}
project-part-not-migrated = { $part ->
    [settings] Eine frühere Version hat die Einstellungen des Projekts gespeichert. Sie ließen sich nicht umwandeln und fehlen.
    [articles] Eine frühere Version hat die Artikel des Projekts gespeichert. Sie ließen sich nicht umwandeln und fehlen.
    [attachments] Eine frühere Version hat Dateien gespeichert, die zu Notizen gehören. Sie ließen sich nicht umwandeln und fehlen.
   *[track] Eine frühere Version hat den Gleisplan gespeichert. Er ließ sich nicht umwandeln und fehlt.
}
project-read-only-damaged = Du kannst eine Kopie ohne das Fehlende speichern und mit ihr weiterarbeiten. Die Datei selbst bleibt, wie sie ist.
project-read-only-newer = Eine neuere Version von Spurwerk hat diese Datei gespeichert. Hier kannst du das Projekt ansehen. Aktualisiere Spurwerk, um es zu ändern.
project-save-copy = Kopie speichern …

project-not-saved-title = Projekt nicht gespeichert
project-save-no-folder = Den Ordner für { $file } gibt es nicht. Speichere das Projekt in einem anderen Ordner.
project-save-denied = { $file } oder der Ordner ist geschützt. Speichere das Projekt in einem anderen Ordner oder unter einem anderen Namen.
project-save-no-space = Für { $file } ist kein Platz mehr. Schaffe Platz oder speichere das Projekt auf einem anderen Laufwerk.
project-save-too-large = Das Projekt ist zu groß für eine Datei. { $file } wurde nicht verändert.
project-save-other-project = { $file } gehört zu einem anderen offenen Projekt und wird nicht ersetzt. Speichere unter einem anderen Namen.
project-save-damaged-original = { $file } ist die beschädigte Datei selbst und wird nicht ersetzt. Speichere die Kopie unter einem anderen Namen.
project-save-not-written = { $file } kann nicht geschrieben werden. Speichere das Projekt in einem anderen Ordner.

## Earlier versions, which the program keeps by itself, and what is left after a crash

version-age = { $unit ->
    [now] vor weniger als einer Minute
    [minutes] { $count ->
        [one] vor { $count } Minute
       *[other] vor { $count } Minuten
    }
    [hours] { $count ->
        [one] vor { $count } Stunde
       *[other] vor { $count } Stunden
    }
   *[days] { $count ->
        [one] vor { $count } Tag
       *[other] vor { $count } Tagen
    }
}
recovery-title = Ungespeicherte Änderungen wiederherstellen?
recovery-text = Spurwerk wurde beendet, bevor die Änderungen an { $name } gespeichert waren. Eine Version wurde { $age } gesichert. Die Datei des Projekts ist unverändert.
recovery-open = Wiederherstellen
recovery-later = Nicht jetzt
versions-title = Frühere Versionen
versions-hint = Eine Version öffnet sich als neues Projekt ohne Datei. Die Datei, aus der sie stammt, bleibt, wie sie ist.
versions-empty = Es gibt noch keine früheren Versionen. Spurwerk sichert welche, während du arbeitest und immer, wenn du speicherst.
versions-list = Versionen
versions-project = Projekt
versions-kept = Gesichert
versions-changes = Änderungen
projects-title = Offene Projekte
projects-show = Anzeigen
versions-unsaved = Nicht gespeichert
versions-open = Öffnen
autosave-failed-title = Keine Version gesichert
autosave-no-space = Für Versionen deines Projekts ist kein Platz mehr frei. Endet das Programm jetzt, gehen ungespeicherte Änderungen verloren. Speichere das Projekt.
autosave-too-large = Das Projekt ist zu groß, um Versionen davon zu sichern. Endet das Programm jetzt, gehen ungespeicherte Änderungen verloren.
autosave-not-written = Spurwerk kann seine Versionen deines Projekts nicht schreiben. Endet das Programm jetzt, gehen ungespeicherte Änderungen verloren. Speichere das Projekt.
files-lost-title = Dateien sind nicht mehr erreichbar
files-lost = Ein Fehler in Spurwerk hat den Teil beendet, der Dateien liest und schreibt. Bis zum nächsten Start lässt sich nichts öffnen, speichern, importieren oder exportieren.
files-lost-restart = Schließe Spurwerk und starte es neu. Es bietet dir dann die letzte Version an, die es von ungespeicherten Änderungen gesichert hat. Was du danach geändert hast, geht verloren.

## The dialog with the settings of the Project

project-settings-title = Projekteinstellungen
project-settings-name = Name der Anlage
project-settings-name-hint = Steht auf gedruckten Plänen und Listen.
project-settings-track = Gleis
project-settings-size = Nenngröße
project-settings-line = Strecke
line-standard-gauge = { $name }, Normalspur ({ $standard })
line-metre-gauge = { $name }, Meterspur ({ $standard })
line-narrow-gauge = { $name }, Schmalspur ({ $standard })
line-industrial-railway = { $name }, Feldbahn ({ $standard })
line-park-railway = { $name }, Parkbahn ({ $standard })
line-inch-gauge = { $name }, { $inches } Zoll Spurweite ({ $standard })
line-any-gauge = { $name }, jede Spurweite ({ $standard })
standard-origin = { $standard }, Ausgabe { $edition }, gelesen am { $date }.
project-settings-own-value = Eigener Wert
project-settings-scale = Maßstab 1:
project-settings-gauge = Spurweite
project-settings-limit-radius = Bogenradius begrenzen
project-settings-limit-radius-hint = Engere Bögen werden im Plan als Fehler markiert.
project-settings-minimum-radius = Mindestradius
project-settings-joints = Verbindungen
project-settings-joint-gap = Größte Lücke
project-settings-joint-kink = Größter Knick
project-settings-closing-gap = Lücke, die Verschieben schließt
project-settings-closing-kink = Knick, den Drehen schließt
project-settings-plan = Plan
project-settings-grid = Rasterabstand
value-not-set = Nicht festgelegt
