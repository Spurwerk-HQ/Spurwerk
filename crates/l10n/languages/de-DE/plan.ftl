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
