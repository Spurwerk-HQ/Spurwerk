# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The dialog that asks what is exported

export-title = Exportieren
export-what = Was exportieren
export-choose-file = Datei wählen …

## What can be exported

export-parts-csv-name = Stückliste für Tabellenprogramme (CSV)
export-parts-csv-description = Jedes Teil ist eine Zeile. Die Spalten haben englische Namen.
export-parts-json-name = Stückliste für Programme (JSON)
export-parts-json-description = Das Handbuch verweist auf die Beschreibung dieses Formats.

## Types of files, as the platform's dialog lists them

file-type-csv = CSV-Tabelle
file-type-json = JSON-Datei

## Exports that fail. $file is the name of the file, without its folder

export-failed-title = Nicht exportiert
export-no-folder = Den Ordner für { $file } gibt es nicht. Exportiere in einen anderen Ordner.
export-denied = { $file } oder der Ordner ist geschützt. Exportiere in einen anderen Ordner oder unter einem anderen Namen.
export-no-space = Für { $file } ist kein Platz mehr. Schaffe Platz oder exportiere auf ein anderes Laufwerk.
export-own-file = { $file } enthält das Projekt selbst und wird nicht ersetzt. Exportiere unter einem anderen Namen.
export-not-written = { $file } kann nicht geschrieben werden. Exportiere in einen anderen Ordner.
