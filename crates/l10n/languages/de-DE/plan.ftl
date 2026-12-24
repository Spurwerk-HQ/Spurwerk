# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The plan of the layout and the pieces of track on it

plan-canvas = Plan

piece-name = { $kind ->
    [straight] Gerade { $number }
    [curve] Bogen { $number }
    [turnout] Weiche { $number }
    [flex] Flexgleis { $number }
    [easement] Übergangsbogen { $number }
    [bent] Gebogenes Gleis { $number }
   *[other] Gleisstück { $number }
}
piece-name-with-article = { piece-name }, { $article }

piece-selected = Ausgewählt
piece-locked = Gesperrt
piece-selected-and-locked = Ausgewählt, gesperrt

plan-moved = Rechts { $right }, oben { $up }
plan-joining = Verbindet: Drehung { $angle }°, Lücke { $gap }
plan-drawn-straight = Gerade: { $length }
plan-drawn-curve = Bogen: { $length }, Radius { $radius }

## Commands for the plan, in the menus "Edit" and "View"

command-select-all = Alles auswählen
command-delete = Löschen
command-lock = Sperren
command-unlock = Entsperren
command-zoom-in = Vergrößern
command-zoom-out = Verkleinern
command-zoom-full-size = Auf 100 % zoomen
command-zoom-fit = Ganzen Plan zeigen

## The panel "Objects", a table of everything in the plan

objects-empty = Der Plan ist leer.
objects-name = Name
objects-layer = Ebene
layer-without-name = Ebene { $number }
objects-state = Zustand
objects-missing = Artikel fehlt
objects-missing-and-locked = Artikel fehlt, gesperrt

## The panel "Inspector", a form with the values of the selected objects

inspector-empty = Wähle etwas im Plan aus, um seine Werte zu sehen.
inspector-several = { $count ->
    [one] { $count } Objekt
   *[other] { $count } Objekte
}
inspector-track = Gleis
inspector-length = Länge
inspector-total-length = Gesamtlänge
inspector-radius = Radius
inspector-angle = Winkel
inspector-smallest-radius = Kleinster Radius
inspector-position = Lage
inspector-x = X
inspector-y = Y
inspector-direction = Richtung
inspector-joints = Schienenstöße
inspector-joint = Ende { $number }
joint-conducting = Leitend
joint-insulated-left = Links isoliert
joint-insulated-right = Rechts isoliert
joint-insulated-both = Beidseitig isoliert
inspector-arrangement = Einordnung
inspector-layer = Ebene
inspector-locked = Gesperrt

## The menu "Track"

command-tool-select = Auswählen und verschieben
command-tool-draw = Gleis zeichnen
command-tool-cut = Gleis schneiden
command-add-straight = Gerade anfügen
command-add-curve-left = Bogen nach links anfügen
command-add-curve-right = Bogen nach rechts anfügen
command-join-track = Verbinden
command-separate-track = Trennen
command-halve-track = In der Mitte schneiden
command-merge-track = Zu einem Stück machen

## What the checks of the plan find

severity-error = Fehler
severity-warning = Warnung
severity-note = Hinweis
finding-marker = { $severity }: { $text }, { $pieces }
finding-pieces = { $one } und { $other }
finding-radius = Radius { $radius } unter dem Mindestradius { $minimum }
finding-gap = Lücke von { $gap }
finding-loose-end = Freies Ende
check-minimum-radius-name = Mindestradius
check-minimum-radius-description = Findet Gleise, deren Radius unter dem Mindestradius des Projekts liegt.
check-loose-ends-name = Freie Enden und Lücken
check-loose-ends-description = Findet Gleisenden, mit denen nichts verbunden ist.

## The panel "Findings", a table of what the checks found

findings-empty = Die Prüfungen finden nichts.
findings-severity = Schwere
findings-text = Befund
findings-pieces = Wo
