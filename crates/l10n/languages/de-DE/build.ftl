# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The parts that a layout needs

parts-empty = Auf dem Plan liegt kein Gleis, das Teile braucht.
parts-show-plan = Zum Plan
parts-of = Teile für
parts-of-all = Alle Ebenen
parts-of-selection = Auswahl
parts-none-selected = Es ist kein Gleis ausgewählt.
parts-none-on-layer = Auf dieser Ebene liegt kein Gleis.
parts-quantity = Menge
parts-name = Teil
parts-number = Nummer
parts-brand = Marke
parts-length = Verlegt
part-quantity = { $count }
part-quantity-unknown = Unbekannt
part-article = Gleisartikel
part-flex = Flexgleis
part-of-third-party = Artikel aus { $tool }, { $collection }
part-lost = Unbekannter Artikel
part-free-track = Gleis ohne Artikel
part-rail-joiner-of = Schienenverbinder für { $system }
part-rail-joiner-any = Schienenverbinder, System unbekannt
part-insulated-rail-joiner-of = Isolierschienenverbinder für { $system }
part-insulated-rail-joiner-any = Isolierschienenverbinder, System unbekannt
part-number-unknown = Unbekannt

## The parts of a list from a file

command-import-parts = Teileliste importieren …
parts-file-empty = Importiere eine CSV-Datei mit Artikeln und Mengen. Du siehst sie hier neben den Teilen des Plans und kannst beides vergleichen.
parts-file-import = Importieren …
parts-file-close = Liste schließen
parts-file-source = Aus { $file }, nicht aus dem Plan
parts-file-view = Anzeigen
parts-file-view-list = Liste der Datei
parts-file-view-comparison = Vergleich mit dem Plan
parts-needed = Benötigt
parts-held = In Datei
parts-balance = Unterschied
balance-missing = { $count ->
        [one] { $count } fehlt
       *[other] { $count } fehlen
    }
balance-exact = Wie benötigt
balance-spare = { $count ->
        [one] { $count } übrig
       *[other] { $count } übrig
    }
comparison-gaps = { $count ->
        [one] { $count } Teil des Plans hat keine Artikelnummer und wird nicht verglichen.
       *[other] { $count } Teile des Plans haben keine Artikelnummer und werden nicht verglichen.
    }

## What a parts list holds, before it is opened

parts-list-title = Teileliste importieren
parts-list-name = Name des Teils
parts-list-no-name = Nicht in der Datei
parts-list-incomplete = Gib an, in welchen Spalten Nummer und Menge stehen, und nenne die Marke. Dann siehst du hier, was die Datei enthält.
parts-list-nothing = In dieser Datei ist kein Teil lesbar.
parts-list-matched = { $count ->
        [one] Der Artikel aus { $count } Zeile steht im Katalog oder im Plan.
       *[other] Die Artikel aus { $count } Zeilen stehen im Katalog oder im Plan.
    }
parts-list-unmatched = { $count ->
        [one] Der Artikel aus { $count } Zeile ist unbekannt. Er bleibt mit dem Text der Datei in der Liste.
       *[other] Die Artikel aus { $count } Zeilen sind unbekannt. Sie bleiben mit dem Text der Datei in der Liste.
    }
parts-list-repeated = { $count ->
        [one] { $count } Zeile nennt einen Artikel noch einmal. Ihre Menge wird addiert.
       *[other] { $count } Zeilen nennen einen Artikel noch einmal. Ihre Menge wird addiert.
    }
parts-list-action = { $count ->
        [one] Liste mit { $count } Artikel öffnen
       *[other] Liste mit { $count } Artikeln öffnen
    }
part-row-quantity = Keine ganze Zahl (Zeile { $line })
part-row-unknown = Unbekannter Artikel
part-row-known = Bekannter Artikel
part-row-added = Zu Zeile { $line } addiert
