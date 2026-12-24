# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## What stands on every printed or exported document

print-title = { $first } – { $second }
print-parts-list = Teileliste
print-track-plan = Gleisplan
print-plan-empty = Der Plan zeigt kein Gleis.
print-plan-alternative = { $count ->
    [one] Gleisplan, { $width } mal { $height }, mit { $count } Gleisstück
   *[other] Gleisplan, { $width } mal { $height }, mit { $count } Gleisstücken
 }
print-legend-track = Gleis
print-legend-joint = Stoß
print-legend-insulated-joint = Isolierter Stoß, dicke Linie an der getrennten Schiene
print-legend-grid = Raster, { $spacing }
print-page = Seite { $page } von { $pages }
print-scale = Maßstab 1:{ $ratio }
print-date = { $date }
print-date-and-paper = { $first } · { $second }
