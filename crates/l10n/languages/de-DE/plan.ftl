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

plan-movement = Rechts { $right } mm, oben { $up } mm
plan-joint = Verbindet: Drehung { $angle }°, Lücke { $gap } mm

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
inspector-arrangement = Einordnung
inspector-layer = Ebene
inspector-locked = Gesperrt
