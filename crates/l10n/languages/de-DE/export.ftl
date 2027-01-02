# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The dialog that asks what is exported

export-title = Exportieren
export-what = Was exportieren
export-format = Format
export-paper = Papier
export-edition = Dokumentfarben
export-edition-dark = Dunkel (Bildschirm)
export-edition-light = Hell (Papier)
export-edition-dark-contrast = Dunkel mit hohem Kontrast
export-edition-light-contrast = Hell mit hohem Kontrast
export-orientation = Ausrichtung
export-portrait = Hochformat
export-landscape = Querformat
export-scale = Maßstab
export-scale-ratio = 1:{ $ratio }
export-scale-ratio-on-pages = 1:{ $ratio } auf { $pages } Seiten
export-picture-size = Größe des Bilds
export-pixels = { $width } × { $height } Pixel
export-layer-colours = Ebenen in ihren Farben
export-layer-colours-hint = Schalte das für einen Drucker ohne Farbe aus. Dann ist alles Gleis schwarz.
export-document-title = Titel
export-title-needed = Gib einen Titel ein. Dieses Format wird nur mit Titel geschrieben.
export-title-advised = Screenreader lesen den Titel zuerst vor. Das Projekt behält ihn.
export-sheet-title = Kurzer Blatttitel
export-sheet-hint = Dieser Titel steht über der Zeichnung. Die Datei behält den vollständigen Projektnamen.
export-sheet-needed = Gib einen kürzeren Titel ein, der in eine Zeile passt.
export-sheet-preview = Der Titel braucht mehr als eine Zeile. Kürze ihn, damit die Zeichnung ihren Maßstab behält.
export-layout-failed = Das Dokument konnte nicht gesetzt werden. Prüfe Sprache und Schriften.
export-language = Sprache der Datei
export-data = Daten in der Datei
export-data-none = Keine
export-data-hint = Andere Programme können die Liste aus der Datei entnehmen. PDF-Betrachter zeigen sie als Anhang.
export-pictures = Bilder der Notizen
export-picture-description = Beschreibung: { $picture }
export-picture-hint = Sag, was zu sehen ist. Screenreader lesen es vor. Das Projekt behält es.
export-picture-needed = Beschreibe das Bild oder markiere es als Schmuck. Nur dann wird dieses Format geschrieben.
export-picture-decorative = Nur Schmuck: { $picture }
export-no-fit = Der Plan ist zu groß für dieses Papier. Wähle ein größeres.
export-no-preview = Dieses Format hat keine Seiten für eine Vorschau.
export-losses = Diese Datei kann nicht alles aufnehmen. Es fehlen:
export-formulas = { $count ->
    [one] { $count } Eintrag sieht wie eine Formel aus. Ein Tabellenprogramm könnte ihn ausführen. Importiere seine Spalte deshalb als Text:
   *[other] { $count } Einträge sehen wie Formeln aus. Ein Tabellenprogramm könnte sie ausführen. Importiere ihre Spalten deshalb als Text:
}
export-formulas-more = und { $count } weitere
export-loss-shapes = { $count ->
    [one] { $count } Stück, dessen Artikel auf diesem Computer fehlt
   *[other] { $count } Stücke, deren Artikel auf diesem Computer fehlen
}
export-loss-articles = { $count ->
    [one] Der Artikel von { $count } Stück; Hersteller und Nummer bleiben als Name
   *[other] Die Artikel von { $count } Stücken; Hersteller und Nummer bleiben als Name
}
export-loss-settings = Der Name und die Einstellungen des Projekts
export-loss-drawings = { $count ->
    [one] { $count } Zeichnung, Text oder Notiz
   *[other] { $count } Zeichnungen, Texte und Notizen
}
export-loss-attachments = { $count ->
    [one] { $count } angehängte Datei
   *[other] { $count } angehängte Dateien
}
export-loss-layers = Die Aufteilung in { $count } Ebenen

export-loss-heights = { $count ->
    [one] Der Hinweis, dass die Höhe von { $count } Ende unbekannt ist; andere Programme nehmen 0 an
   *[other] Der Hinweis, dass die Höhen von { $count } Enden unbekannt sind; andere Programme nehmen 0 an
}
export-loss-beds = { $count ->
    [one] Trassenbrett und verdeckte Schwellen von { $count } Stück
   *[other] Trassenbrett und verdeckte Schwellen von { $count } Stücken
}
export-loss-rails = { $count ->
    [one] Welche Schiene an { $count } Schienenstoß isoliert ist
   *[other] Welche Schiene an { $count } Schienenstößen isoliert ist
}
export-preview = Vorschau von Seite { $page } von { $pages }
export-shown-page = Seite in der Vorschau
export-page = { $page } von { $pages }
export-choose-file = Datei wählen …

## What can be exported

export-track-plan = Gleisplan
export-parts-list = Stückliste
export-listed-parts = Teile aus der Datei
export-parts-comparison = Vergleich von Plan und Datei

## The formats

export-csv-name = CSV für Tabellenprogramme
export-csv-description = Jedes Teil ist eine Zeile. Die Spalten haben englische Namen.
export-json-name = JSON für Programme
export-json-description = Das Handbuch verweist auf die Beschreibung dieses Formats.
export-svg-name = SVG für Zeichenprogramme
export-svg-description = Der Plan als Linien und Text, die sich bearbeiten lassen. Eine Einheit ist ein Millimeter auf dem Papier.
export-png-name = PNG für Webseiten und Nachrichten
export-png-description = Der Plan als Bild, das jedes Gerät zeigen kann.
export-omrif-name = OMRIF für andere Gleisprogramme
export-omrif-description = Das Gleis mit Verbindungen, Höhen und isolierten Abschnitten, ohne das, was daneben gezeichnet ist.
export-pdf-name = PDF zum Drucken und Weitergeben
export-pdf-description = Alle Seiten, mit einer Struktur, der Screenreader folgen.

## Types of files, as the platform's dialog lists them

file-type-csv = CSV-Tabelle
file-type-json = JSON-Datei
file-type-pdf = PDF-Dokument
file-type-png = PNG-Bild
file-type-svg = SVG-Zeichnung

## The end of an export. $file is the name of the file, without its folder

export-done = { $file } ist exportiert.
export-failed-title = Nicht exportiert
export-no-folder = Den Ordner für { $file } gibt es nicht. Exportiere in einen anderen Ordner.
export-denied = { $file } oder der Ordner ist geschützt. Exportiere in einen anderen Ordner oder unter einem anderen Namen.
export-no-space = Für { $file } ist kein Platz mehr. Schaffe Platz oder exportiere auf ein anderes Laufwerk.
export-open-project = { $file } enthält ein offenes Projekt und wird nicht ersetzt. Exportiere unter einem anderen Namen.
export-not-written = { $file } kann nicht geschrieben werden. Exportiere in einen anderen Ordner.
