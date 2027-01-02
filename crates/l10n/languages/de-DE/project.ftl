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
command-save = Speichern
command-save-as = Speichern unter …

command-undo = { $edit ->
    [settings] Änderung der Projekteinstellungen rückgängig machen
    [place] { $count ->
        [one] Einfügen von { $count } Stück rückgängig machen
       *[other] Einfügen von { $count } Stücken rückgängig machen
    }
    [remove] { $count ->
        [one] Löschen von { $count } Stück rückgängig machen
       *[other] Löschen von { $count } Stücken rückgängig machen
    }
    [move] { $count ->
        [one] Verschieben von { $count } Stück rückgängig machen
       *[other] Verschieben von { $count } Stücken rückgängig machen
    }
    [connect] Verbinden rückgängig machen
    [disconnect] Trennen rückgängig machen
    [bridge] Schließen der Lücke rückgängig machen
    [split] Teilen rückgängig machen
    [merge] Zusammenfügen rückgängig machen
    [lock] { $count ->
        [one] Sperren von { $count } Stück rückgängig machen
       *[other] Sperren von { $count } Stücken rückgängig machen
    }
    [unlock] { $count ->
        [one] Entsperren von { $count } Stück rückgängig machen
       *[other] Entsperren von { $count } Stücken rückgängig machen
    }
    [move-to-layer] { $count ->
        [one] Ebenenwechsel von { $count } Stück rückgängig machen
       *[other] Ebenenwechsel von { $count } Stücken rückgängig machen
    }
    [add-layer] Neue Ebene rückgängig machen
    [change-layer] Änderung einer Ebene rückgängig machen
    [remove-layer] Löschen einer Ebene rückgängig machen
   *[none] Rückgängig
}

command-redo = { $edit ->
    [settings] Änderung der Projekteinstellungen wiederholen
    [place] { $count ->
        [one] Einfügen von { $count } Stück wiederholen
       *[other] Einfügen von { $count } Stücken wiederholen
    }
    [remove] { $count ->
        [one] Löschen von { $count } Stück wiederholen
       *[other] Löschen von { $count } Stücken wiederholen
    }
    [move] { $count ->
        [one] Verschieben von { $count } Stück wiederholen
       *[other] Verschieben von { $count } Stücken wiederholen
    }
    [connect] Verbinden wiederholen
    [disconnect] Trennen wiederholen
    [bridge] Schließen der Lücke wiederholen
    [split] Teilen wiederholen
    [merge] Zusammenfügen wiederholen
    [lock] { $count ->
        [one] Sperren von { $count } Stück wiederholen
       *[other] Sperren von { $count } Stücken wiederholen
    }
    [unlock] { $count ->
        [one] Entsperren von { $count } Stück wiederholen
       *[other] Entsperren von { $count } Stücken wiederholen
    }
    [move-to-layer] { $count ->
        [one] Ebenenwechsel von { $count } Stück wiederholen
       *[other] Ebenenwechsel von { $count } Stücken wiederholen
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
path-dialog-hint = Der ganze Pfad mit allen Ordnern. Du kannst ihn aus dem Dateimanager einfügen.
path-dialog-open = Öffnen
path-dialog-save = Speichern
path-dialog-not-whole = Gib den ganzen Pfad ein, beginnend mit dem Laufwerk oder dem Wurzelordner.
path-dialog-no-file = Diese Datei gibt es nicht. Prüfe den Pfad.
path-dialog-no-folder = Den Ordner gibt es nicht. Prüfe den Pfad.
path-dialog-is-folder = Das ist ein Ordner. Ergänze den Namen einer Datei.
path-dialog-denied = Auf diesen Ort darfst du nicht zugreifen. Wähle einen anderen Ordner.
path-dialog-unreachable = Dieser Ort ist nicht erreichbar. Wähle einen anderen Ordner.
path-dialog-replace-title = Datei ersetzen?
path-dialog-replace-text = „{ $file }“ gibt es schon. Der Inhalt geht verloren.
path-dialog-replace = Ersetzen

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
   *[track] Der Gleisplan ist beschädigt und fehlt.
}
project-part-newer = { $part ->
    [settings] Die Einstellungen des Projekts stammen aus einer neueren Version und fehlen.
    [articles] Die Artikel des Projekts stammen aus einer neueren Version und fehlen.
   *[track] Der Gleisplan stammt aus einer neueren Version und fehlt.
}
project-read-only-damaged = Du kannst eine Kopie ohne das Fehlende speichern und mit ihr weiterarbeiten. Die beschädigte Datei bleibt, wie sie ist.
project-read-only-newer = Eine neuere Version von Spurwerk hat diese Datei gespeichert. Hier kannst du das Projekt ansehen. Aktualisiere Spurwerk, um es zu ändern.
project-save-copy = Kopie speichern …

project-not-saved-title = Projekt nicht gespeichert
project-save-no-folder = Den Ordner für { $file } gibt es nicht. Speichere das Projekt in einem anderen Ordner.
project-save-denied = { $file } oder der Ordner ist geschützt. Speichere das Projekt in einem anderen Ordner oder unter einem anderen Namen.
project-save-no-space = Für { $file } ist kein Platz mehr. Schaffe Platz oder speichere das Projekt auf einem anderen Laufwerk.
project-save-too-large = Das Projekt ist zu groß für eine Datei. { $file } wurde nicht verändert.
project-save-damaged-original = { $file } ist die beschädigte Datei selbst und wird nicht ersetzt. Speichere die Kopie unter einem anderen Namen.
project-save-not-written = { $file } kann nicht geschrieben werden. Speichere das Projekt in einem anderen Ordner.
