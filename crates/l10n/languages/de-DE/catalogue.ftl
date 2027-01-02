# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

### The Catalogue: the articles that a plan is built from, and where they come from

## Programs whose files can be imported

import-xtrackcad-name = XTrackCAD
import-xtrackcad-description = Liest die Gleise aus den Parameterdateien von XTrackCAD.
import-csv-name = CSV
import-csv-description = Liest Listen von Artikeln aus CSV-Dateien.
import-anyrail-name = AnyRail
import-anyrail-description = Liest die Artikel der Gleise in Plänen aus AnyRail.
article-file-kind = Dateien mit Artikeln
file-type-xtp = XTrackCAD-Parameterdatei
file-type-cus = Eigene Artikel aus XTrackCAD
file-type-xtq = Grunddaten von XTrackCAD

## The dialog with the data sets that were imported from other programs

command-data-sets = Importierte Artikel …
data-sets-title = Importierte Artikel
data-sets-hint = Jeder Datensatz stammt aus einer Datei eines anderen Programms. Er bleibt auf diesem Computer; Projekte verweisen nur auf seine Artikel.
data-sets-empty = Noch ist nichts importiert. Importiere eine Datei, die ein Programm auf diesem Computer mitbringt, etwa eine Parameterdatei von XTrackCAD.
data-sets-name = Datensatz
data-sets-program = Programm
data-sets-articles = Artikel
data-sets-state = Zustand
data-sets-earlier = Frühere Version
data-sets-import = Importieren …
data-set-remove = Datensatz entfernen
data-sets-undo = { $edit ->
    [import] Import rückgängig machen
   *[removal] Entfernen rückgängig machen
}
data-sets-redo = { $edit ->
    [import] Import wiederholen
   *[removal] Entfernen wiederholen
}

## What an import would bring, before it changes anything

import-title = Artikel importieren
import-found = { $count ->
    [one] { $name } enthält { $count } Artikel, der importiert werden kann.
   *[other] { $name } enthält { $count } Artikel, die importiert werden können.
}
import-nothing = { $name } enthält keinen Artikel, der importiert werden kann.
import-other-version = Eine andere Version dieses Datensatzes ist schon importiert. Projekte behalten die Version, die sie verwenden.
import-same-version = Diese Datei ist schon importiert.
import-left-out = { $count ->
    [one] { $count } Eintrag wird ausgelassen. Er steht am Anfang der Liste.
   *[other] { $count } Einträge werden ausgelassen. Sie stehen am Anfang der Liste.
}
import-other-entries = { $count ->
    [one] { $count } Eintrag ist kein Gleis, etwa ein Gebäude oder Fahrzeug, und wird nicht importiert.
   *[other] { $count } Einträge sind keine Gleise, etwa Gebäude und Fahrzeuge, und werden nicht importiert.
}
import-list = Einträge
import-entry = Eintrag
import-number = Nummer
import-track-or-reason = Gleis oder Grund
import-result = Ergebnis
track-straight = Gerade, { $length }
track-curve = Bogen, { $radius }, { $angle }
track-other = { $ends ->
    [one] Gleis mit { $ends } Ende, { $length }
   *[other] Gleis mit { $ends } Enden, { $length }
}
import-no-scale = { $place ->
    [line] Maßstab unbekannt (Zeile { $line })
   *[none] Maßstab unbekannt
}
import-unreadable-entry = { $place ->
    [line] Nicht lesbar (Zeile { $line })
   *[none] Nicht lesbar
}
import-no-shape = { $place ->
    [line] Gleis hat Lücken (Zeile { $line })
   *[none] Gleis hat Lücken
}
import-other-shapes = Verschiedene Formen mit dieser Nummer
import-flexible = Flexgleis, hat keine feste Form
import-other-file = { $place ->
    [line] Andere Datei, importiere sie ebenfalls (Zeile { $line })
   *[none] Andere Datei, importiere sie ebenfalls
}
import-long-text = { $place ->
    [line] Name oder Nummer zu lang (Zeile { $line })
   *[none] Name oder Nummer zu lang
}
import-action = { $count ->
    [one] { $count } Artikel importieren
   *[other] { $count } Artikel importieren
}
import-done = { $name } ist importiert.

## A file that cannot be imported

import-failed-title = Datei nicht importiert
import-missing = Es gibt keine Datei { $file }. Vielleicht wurde sie verschoben oder umbenannt.
import-denied = { $file } ist geschützt und kann nicht gelesen werden.
import-foreign-file = { $file } enthält keine Artikel, die Spurwerk importieren kann. Es liest Parameterdateien von XTrackCAD und Pläne aus AnyRail.
import-unread-version = { $file } hat die Version { $version } ihres Formats, die Spurwerk nicht liest.
import-damaged = { $file } ist beschädigt und kann nicht importiert werden.
import-too-large = { $file } ist größer, als eine solche Datei sein kann. Sie wird nicht importiert.
import-unreadable = { $file } kann nicht gelesen werden.

## Articles that a Project refers to and this computer does not have

missing-articles-title = Artikel fehlen
missing-articles = Einige Stücke erscheinen ohne ihr Gleis, weil diese Datensätze nicht auf diesem Computer sind:
missing-data-set = { $name } ({ $program })
missing-data-set-version = { $name } ({ $program }), in anderer Version importiert
missing-articles-advice = Importiere dieselben Dateien, mit denen das Projekt geplant wurde. Die Stücke bleiben in jedem Fall im Projekt.

## The Catalogue on the disk

catalogue-not-changed-title = Katalog nicht geändert
catalogue-no-space = Auf dem Datenträger ist kein Platz mehr. Nichts wurde geändert.
catalogue-too-large = Der Datensatz ist größer, als der Katalog aufnehmen kann. Nichts wurde geändert.
catalogue-not-written = Spurwerk kann seinen Katalog nicht schreiben. Nichts wurde geändert.
catalogue-unread-title = Katalog unvollständig
catalogue-unread = { $count ->
    [one] { $count } importierter Datensatz ist beschädigt oder stammt aus einer neueren Version von Spurwerk. Er bleibt, wie er ist, und wird nicht verwendet. Fehlen Artikel, importiere ihre Datei erneut.
   *[other] { $count } importierte Datensätze sind beschädigt oder stammen aus einer neueren Version von Spurwerk. Sie bleiben, wie sie sind, und werden nicht verwendet. Fehlen Artikel, importiere ihre Dateien erneut.
}
catalogue-shipped-unread = { $count ->
    [one] { $count } mitgelieferter Datensatz lässt sich nicht verwenden, daher fehlen seine Artikel. Das Protokoll nennt den Grund. Installiere Spurwerk neu, um ihn zu reparieren.
   *[other] { $count } mitgelieferte Datensätze lassen sich nicht verwenden, daher fehlen ihre Artikel. Das Protokoll nennt den Grund. Installiere Spurwerk neu, um sie zu reparieren.
}

## The panel "Catalogue"

catalogue-empty = Der Katalog enthält noch keine Artikel. Importiere eine Datei, die ein anderes Programm mitbringt, etwa eine Parameterdatei von XTrackCAD.
catalogue-search = Artikel suchen
catalogue-clear-search = Suche leeren
catalogue-results = { $count } Artikel
catalogue-size = Größe
catalogue-size-all = Alle Größen
catalogue-size-name = { $scale }, { $gauge }
catalogue-scale = 1:{ $ratio }
catalogue-scale-name = { $name } (1:{ $ratio })
catalogue-brand = Marke
catalogue-brand-all = Alle Marken
catalogue-articles = Artikel
catalogue-number = Nummer
catalogue-name = Name
catalogue-read-only = Dieses Projekt ist schreibgeschützt, daher lässt sich nichts platzieren.
catalogue-no-layer = Die aktive Ebene ist ausgeblendet oder gesperrt. Wähle im Panel „Ebenen“ eine andere, um Gleise zu platzieren.
catalogue-other-version = Das Projekt nutzt eine andere Version dieses Artikels, die hier fehlt. Importiere jene Version, um weitere zu platzieren.

## The details of an article

article-details = Einzelheiten …
article-title = Artikel { $number }
article-values = Eigenschaften des Artikels
article-property = Eigenschaft
article-value = Wert
article-certainty = Status
article-source = Quelle
article-number = Artikelnummer
article-former-number = Frühere Nummer
article-name = Name
article-system = Gleissystem
article-with-tolerance = { $value } ± { $tolerance }
article-unknown = Nicht bekannt
article-inapplicable = Trifft nicht zu
article-provisional = Vorläufig
article-confirmed = Bestätigt
article-source-edition = { $title }, { $edition }
article-checked = Geprüft

## The measures of track, as rows of that dialog

measure-length = Länge
measure-crossing-length = Länge des kreuzenden Gleises
measure-radius = Radius
measure-inner-radius = Innerer Radius
measure-outer-radius = Äußerer Radius
measure-angle = Winkel
measure-inner-angle = Innerer Winkel
measure-outer-angle = Äußerer Winkel
measure-lead = Weg bis zum Bogen
measure-diameter = Durchmesser
measure-division = Winkel zwischen Gleisen
measure-spacing = Abstand der Gleise
measure-tracks = Anzahl der Gleise
measure-side = Seite

command-update-articles = Artikel aktualisieren …
update-title = Artikel aktualisieren
update-nothing = Das Projekt nutzt jeden Artikel so, wie der Katalog ihn anbietet, oder der Katalog enthält ihn nicht. Solche Artikel bleiben, wie sie sind.
update-choice = Artikel
update-all = Alle
update-no-joints = Alle Verbindungen halten. Die Stücke bleiben an ihrem Platz; nichts ändert sich, bevor du Aktualisieren wählst.
update-joints = { $count ->
    [one] Eine Verbindung löst sich; sie steht zuerst. Die Stücke bleiben an ihrem Platz; nichts ändert sich, bevor du Aktualisieren wählst.
   *[other] { $count } Verbindungen lösen sich; sie stehen zuerst. Die Stücke bleiben an ihrem Platz; nichts ändert sich, bevor du Aktualisieren wählst.
}
update-list = Was sich ändert
update-article = Artikel
update-in-project = Im Projekt
update-in-catalogue = Im Katalog
update-pieces = { $one } und { $other }
update-joint = Verbindung
update-joined = Verbunden
update-parted = Löst sich
update-version = Version
update-not-here = Fehlt auf diesem Computer
update-offered = Vorhanden
update-evidence = Quellen
update-same-values = Alle Werte sind gleich
update-track-length = Länge des Gleises
update-shape = Form
update-other-shape = Andere Form
update-apply = Aktualisieren
