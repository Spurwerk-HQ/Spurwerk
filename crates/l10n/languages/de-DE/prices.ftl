# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## What parts cost

price = { $amount } { $currency }
price-none = Keiner
parts-price = Einzelpreis
parts-cost = Gesamtpreis
parts-sum = Summe: { $price }
parts-sum-gaps = { $count ->
        [one] In der Summe fehlt { $count } Zeile ohne Preis oder Menge.
       *[other] In der Summe fehlen { $count } Zeilen ohne Preis oder Menge.
    }

parts-no-prices = Für diese Teile ist kein Preis bekannt. Drücke die Eingabetaste auf einem Teil, um einen einzutragen, oder importiere eine Preisliste über „Preise …“ im Menü Datei.

## The prices that the user keeps

command-prices = Preise …
prices-title = Preise
prices-hint = Diese Preise gehören dir. Sie bleiben auf diesem Computer und gelten für jedes Projekt.
prices-empty = Du hast noch keine Preise. Importiere die Preisliste eines Händlers oder Herstellers als CSV-Datei oder trage einen Preis im Panel Teile ein.
prices-import = Importieren …
prices-change = Ändern …
prices-remove = Preis entfernen
prices-undo = Rückgängig
prices-redo = Wiederholen

## The price of one article

price-title = Preis von { $brand } { $number }
price-amount = Preis für ein Stück
price-no-amount = Das ist kein Preis. Gib eine Zahl bis { $largest } ein.
price-currency = Währung
price-currency-hint = Ihre drei Buchstaben, etwa EUR, CHF oder USD
price-no-currency = Eine Währung hat drei Buchstaben, etwa EUR.
price-keep = Preis übernehmen

## What the columns of a list from a file hold

list-separator = Spalten getrennt durch
list-semicolon = Semikolon
list-comma = Komma
list-tab = Tabulator
list-choose-column = Spalte wählen
list-one-brand = Für alle dieselbe
list-brand-name = Marke aller Artikel
list-column = Spalte { $place }
list-column-title = { $place }: { $title }

## What a price list would change, before it changes anything

price-list-title = Preise importieren
price-list-price = Preis
price-list-decimal-sign = Dezimalzeichen
price-list-point = Punkt, wie in 12.50
price-list-comma = Komma, wie in 12,50
price-list-unknown = Auch unbekannte Artikel behalten
price-list-unknown-hint = Ihre Preise zählen, sobald der Katalog den Artikel kennt.
price-list-incomplete = Gib an, in welchen Spalten Nummer und Preis stehen, und nenne Marke und Währung. Dann siehst du hier, was sich ändern würde.
price-list-nothing = Diese Datei ändert keinen Preis.
price-list-taken = { $count ->
        [one] { $count } Preis wird übernommen.
       *[other] { $count } Preise werden übernommen.
    }
price-list-replaced = { $count ->
        [one] { $count } davon ersetzt einen Preis, den du hast. Er steht oben in der Liste.
       *[other] { $count } davon ersetzen Preise, die du hast. Sie stehen oben in der Liste.
    }
price-list-unmatched = { $count ->
        [one] Den Artikel aus { $count } Zeile kennt der Katalog nicht.
       *[other] Die Artikel aus { $count } Zeilen kennt der Katalog nicht.
    }
price-list-unreadable = { $count ->
        [one] { $count } Zeile ist nicht lesbar und wird ausgelassen.
       *[other] { $count } Zeilen sind nicht lesbar und werden ausgelassen.
    }
price-list-article = Artikel
price-list-action = { $count ->
        [one] { $count } Preis übernehmen
       *[other] { $count } Preise übernehmen
    }
price-row-replaces = Ersetzt { $price }
price-row-fields = Nicht lesbar (Zeile { $line })
price-row-brand = Marke fehlt (Zeile { $line })
price-row-number = Nummer fehlt (Zeile { $line })
price-row-price = Kein Preis (Zeile { $line })
price-row-currency = Andere Währung (Zeile { $line })
price-row-formula = Formel statt Text (Zeile { $line })
price-row-long-text = Text zu lang (Zeile { $line })
price-row-unknown = Unbekannter Artikel, ausgelassen
price-row-unknown-kept = Unbekannter Artikel, wird behalten
price-row-new = Neu
price-row-same = Wie bisher
price-row-repeated = Eine spätere Zeile zählt

## When something goes wrong

list-other-kind = { $file } ist keine Tabelle, die Spurwerk lesen kann. Exportiere die Liste als CSV-Datei.
prices-not-changed-title = Preise nicht geändert
prices-no-space = Auf dem Datenträger ist kein Platz mehr. Nichts wurde geändert.
prices-too-many = Das sind mehr Preise, als Spurwerk behalten kann. Nichts wurde geändert.
prices-not-written = Spurwerk kann deine Preise nicht schreiben. Nichts wurde geändert.
prices-unread-title = Preise nicht verfügbar
prices-unread = Spurwerk kann die Datei mit deinen Preisen nicht lesen. Es lässt die Datei, wie sie ist, und zeigt keine Preise.
