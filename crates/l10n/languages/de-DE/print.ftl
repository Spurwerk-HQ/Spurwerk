# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## What stands on every printed or exported document

print-title = { $first } – { $second }
print-parts-list = Stückliste
print-listed-parts = Teile aus { $file }
print-parts-comparison = Plan verglichen mit { $file }
print-track-plan = Gleisplan
print-plan-empty = Der Plan zeigt kein Gleis.
print-plan-alternative = { $count ->
    [one] Gleisplan, { $width } mal { $height }, mit { $count } Gleisstück
   *[other] Gleisplan, { $width } mal { $height }, mit { $count } Gleisstücken
 }
print-plan-alternative-with-texts = { $count ->
    [one] Gleisplan, { $width } mal { $height }, mit { $count } Gleisstück. Texte im Plan: { $texts }
   *[other] Gleisplan, { $width } mal { $height }, mit { $count } Gleisstücken. Texte im Plan: { $texts }
 }
print-plan-overview = Übersicht der Teile, Maßstab 1:{ $ratio }
print-plan-part = Teil { $number } von { $parts }, Reihe { $row }, Spalte { $column }
print-plan-part-alternative = { $count ->
    [one] Teil { $number } von { $parts } des Gleisplans, mit { $count } Gleisstück
   *[other] Teil { $number } von { $parts } des Gleisplans, mit { $count } Gleisstücken
 }
print-plan-part-alternative-with-texts = { $count ->
    [one] Teil { $number } von { $parts } des Gleisplans, mit { $count } Gleisstück. Texte darauf: { $texts }
   *[other] Teil { $number } von { $parts } des Gleisplans, mit { $count } Gleisstücken. Texte darauf: { $texts }
 }
print-notes = Notizen
print-note-with-link = { $text } ({ $link })
print-picture = Bild zu Notiz { $number }
print-picture-with-title = Bild zu Notiz { $number }: { $title }
print-legend-track = Gleis
print-legend-joint = Stoß
print-legend-insulated-joint = Isolierter Stoß
print-legend-hidden-track = Verdecktes Gleis
print-legend-bridge = Gleis auf einer Brücke
print-legend-alignment = Klebemarke, nächster Teil
print-legend-placeholder = Fehlender Artikel
print-legend-note = Notiz mit ihrer Nummer
print-legend-marker = Objekt aus einem anderen Programm
print-legend-grid = Raster, { $spacing }
print-page = Seite { $page } von { $pages }
print-scale = Maßstab 1:{ $ratio }
print-date = { $date }
print-date-and-paper = { $first } · { $second }
