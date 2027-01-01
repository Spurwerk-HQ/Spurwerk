# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The plan of the layout and the pieces of track on it

plan-canvas = Plan
plan-canvas-on-layer = Plan, Ebene { $layer }

piece-name = { $kind ->
    [straight] Gerade { $number }
    [curve] Bogen { $number }
    [turnout] Weiche { $number }
    [curved-turnout] Bogenweiche { $number }
    [crossing] Kreuzung { $number }
    [slip] Kreuzungsweiche { $number }
    [turntable] Drehscheibe { $number }
    [transfer-table] Schiebebühne { $number }
    [flex] Flexgleis { $number }
    [easement] Übergangsbogen { $number }
    [bent] Gebogenes Gleis { $number }
    [placeholder] Platzhalter { $number }
   *[other] Gleisstück { $number }
}
piece-name-with-article = { piece-name }, { $article }
drawing-name = { $kind ->
    [line] Linie { $number }
    [dimension] Maßlinie { $number }
    [rectangle] Rechteck { $number }
    [ellipse] Ellipse { $number }
    [path] Zeichnung { $number }
    [marker] Markierung { $number }
    [group] Gruppe { $number }
    [table-edge] Anlagenkante { $number }
    [benchwork] Unterbau { $number }
    [building] Gebäude { $number }
    [text] Text { $number }
   *[note] Notiz { $number }
}
drawing-name-with-text = { drawing-name }: { $text }

piece-selected = Ausgewählt
piece-locked = Gesperrt
piece-selected-and-locked = Ausgewählt, gesperrt

plan-moved = Rechts { $right }, oben { $up }
plan-joining = Verbindet: Drehung { $angle }°, Lücke { $gap }
plan-hand-free = { $article }: gedreht um { $angle }°
plan-hand-joining = { $article } an { $piece }: gedreht um { $angle }°, Lücke { $gap }
plan-hand-in-line = { $article } passt in { $piece }: gedreht um { $angle }°
plan-hand-beside = { $article } neben { $piece }: gedreht um { $angle }°, Abstand { $distance }
plan-free-end = Freies Ende von { $piece }, { $angle }°
plan-drawn-line = Gerade: { $length }, { $angle }°
plan-drawn-bend = Bogen: { $length }, Radius { $radius }, { $angle }°
plan-drawn-no-way = Dorthin führt kein Bogen ohne Knick
plan-drawn-too-tight = Zu eng: Der Mindestradius beträgt { $radius }

## The ruler and the protractor

plan-measured-point = X { $x }, Y { $y }
plan-measured-way = { $distance } bei { $angle }°: rechts { $right }, oben { $up }
plan-measured-angle = Winkel: { $angle }°
plan-measured-track = { $distance } entlang des Gleises
plan-measured-no-track = Kein Weg entlang des Gleises

plan-drawn-frame = { $width } × { $height }

## Commands for the plan, in the menus "Edit" and "View"

command-select-all = Alles auswählen
command-select-connected = Verbundene Gleise auswählen
command-select-run = Bis zu den Weichen auswählen
command-select-way = Kürzesten Weg auswählen
command-select-same = Gleiche Artikel auswählen
command-cut = Ausschneiden
command-copy = Kopieren
command-paste = Einfügen
command-delete = Löschen
command-lock = Sperren
command-unlock = Entsperren
command-zoom-in = Vergrößern
command-zoom-out = Verkleinern
command-zoom-full-size = Auf 100 % zoomen
command-zoom-fit = Ganzen Plan zeigen
command-show-grid = Raster anzeigen
command-snap-to-grid = Am Raster fangen
command-show-heights = Höhen und Steigungen

## The line below the plan, which names the tool in use, and the empty plan

tool-place = Stück setzen
tool-place-hint = Klicke dorthin, wo das Stück liegen soll. Ein Ring markiert das Gleis, an das es passt.
tool-end = Fertig
tool-select-hint = Klicken wählt aus. Ziehen verschiebt die Auswahl oder wählt mehrere Objekte aus.
tool-select-only-hint = Klicken wählt aus. Ziehen wählt mehrere Objekte aus.
tool-draw-hint = Zieh von einem Punkt zum anderen. Von einem freien Ende geht das Gleis ohne Knick weiter.
tool-cut-hint = Klicke auf das Gleis, wo du es trennen willst.
tool-line-hint = Zieh von einem Ende zum anderen.
tool-area-hint = Zieh von einer Ecke zur gegenüberliegenden.
tool-text-hint = Klicke dorthin, wo der Text beginnt.
tool-note-hint = Klicke auf die Stelle, um die es in der Notiz geht.
tool-ruler-hint = Klicke zwei Punkte an, oder zieh vom einen zum anderen.
tool-protractor-hint = Klicke den Punkt zwischen den beiden Seiten an, dann einen Punkt auf jeder Seite.
tool-track-way-hint = Klicke zwei Punkte auf Gleis an.
plan-empty = Hier entsteht deine Anlage. Nimm Gleise aus dem Katalog, oder zeichne sie mit den Werkzeugen im Menü Gleis.
plan-empty-catalogue = Zum Katalog

## The panel "Objects", a table of everything in the plan

objects-empty = Der Plan ist leer.
objects-all-hidden = Alle Objekte liegen auf ausgeblendeten Ebenen.
objects-none-on-layer = Auf dieser Ebene liegen keine Objekte.
objects-layers-shown = Alle sichtbaren
objects-layer-hidden = { $name } (ausgeblendet)
objects-name = Name
objects-layer = Ebene
layer-without-name = Ebene { $number }
objects-state = Zustand
objects-insulation = Isolierung
objects-insulated-several = Mehrere Stöße isoliert
objects-missing = Artikel fehlt
objects-missing-and-locked = Artikel fehlt, gesperrt

## The panel "Layers", a table of the layers of the plan with a form for the active one

layers-name = Ebene
layers-objects = Objekte
layers-state = Zustand
layers-active = aktiv
layers-hidden = Ausgeblendet
layers-locked = Gesperrt
layers-hidden-and-locked = Ausgeblendet, gesperrt
layer-name = Name
layer-visible = Sichtbar
layer-locked = Gesperrt
layer-module = Modul
layer-module-hint = Ein Teil der Anlage, der sich allein verwenden lässt.
layer-objects-colour = Farbe der Objekte
layer-colour-hint = Zum Beispiel #C62828. Leer gilt die Farbe des Themes.
layer-colour-wrong = Gib # und sechs Zeichen von 0 bis 9 und A bis F ein, zum Beispiel #C62828.
layer-colour-faint = Diese Farbe ist auf dem Plan schlecht zu sehen.
layer-add = Ebene hinzufügen
layer-remove = Ebene löschen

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
inspector-way-between = Weg dazwischen
inspector-smallest-radius = Kleinster Radius
inspector-imported = Importiert aus
inspector-imported-format = Format
inspector-imported-brand = Marke
inspector-imported-number = Nummer
inspector-imported-name = Name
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
inspector-heights = Höhen und Steigungen
inspector-height = Höhe { $number }
inspector-height-worked-out = { $height } (berechnet)
inspector-height-unknown = Nicht gesetzt
inspector-grade = Steigung { $from } bis { $to }
grade-in-words = { $way ->
    [up] { $percent } % steigend
    [down] { $percent } % fallend
   *[level] Eben
}
grade-signed = { $way ->
    [up] +{ $percent } %
    [down] −{ $percent } %
   *[level] 0 %
}
inspector-bed = Gleisunterbau
inspector-support = Liegt auf
support-ground = Platte oder Gelände
support-roadbed = Trassenbrett
support-bridge = Brücke
inspector-hidden = Nicht sichtbar
inspector-sleepers-covered = Schwellen verdeckt
inspector-purpose = Bedeutung
inspector-stands-for = Steht für
purpose-sketch = Nichts
purpose-table-edge = Anlagenkante
purpose-benchwork = Unterbau
purpose-building = Gebäude
inspector-profile = Profil
profile-rectangular = Rechteckig
profile-l-girder = L-Träger
profile-t-girder = T-Träger
inspector-timber-width = Breite
inspector-timber-height = Höhe
inspector-laid = Lage
laid-on-edge = Hochkant
laid-flat = Flach
inspector-arrangement = Einordnung
inspector-turn-by = Drehen
inspector-layer = Ebene
inspector-locked = Gesperrt

## The menu "Track"

command-tool-select = Auswählen und verschieben
command-tool-draw = Gleis zeichnen
command-tool-cut = Gleis schneiden
command-tool-ruler = Lineal
command-tool-protractor = Winkelmesser
command-tool-track-way = Strecke entlang des Gleises
command-add-straight = Gerade anfügen
command-add-curve-left = Bogen nach links anfügen
command-add-curve-right = Bogen nach rechts anfügen
command-new-shape = Neues Gleis nach Maß …
command-parallel-track = Parallelgleis …
command-turn-left = Nach links drehen
command-turn-right = Nach rechts drehen
command-mirror-left-to-right = Links und rechts spiegeln
command-mirror-top-to-bottom = Oben und unten spiegeln
command-align-row = In einer Reihe ausrichten
command-align-column = Untereinander ausrichten
command-align-direction = Richtungen angleichen
command-join-track = Verbinden
command-separate-track = Trennen
command-halve-track = In der Mitte schneiden
command-merge-track = Zu einem Stück machen
command-ease-track = Übergangsbogen …
command-change-shape = Form ändern …
command-lengthen-track = Länge ändern …
command-slide-turnout = Weiche verschieben …

## What the checks of the plan find

severity-error = Fehler
severity-warning = Warnung
severity-note = Hinweis
finding-marker = { $severity }: { $text }, { $pieces }
finding-pieces = { $one } und { $other }
finding-radius = Radius { $radius } unter dem Mindestradius { $minimum }
finding-gap = Lücke von { $gap }
finding-loose-end = Freies Ende
finding-overlap = Liegt auf anderem Gleis
finding-overlap-layers = Liegt auf dem Gleis einer anderen Ebene
finding-stranded = Nicht mit dem Rest verbunden, { $length } lang
finding-more = Diese Prüfung hat mehr gefunden, als angezeigt wird
finding-incomplete = Diese Prüfung hat aufgehört, bevor sie das ganze Gleis angesehen hatte
check-minimum-radius-name = Mindestradius
check-minimum-radius-description = Findet Gleise, deren Radius unter dem Mindestradius des Projekts liegt.
check-loose-ends-name = Freie Enden und Lücken
check-loose-ends-description = Findet Gleisenden, mit denen nichts verbunden ist.
check-overlaps-name = Gleis auf anderem Gleis
check-overlaps-description = Findet Gleis, das auf anderem Gleis liegt oder es ohne Kreuzung kreuzt.
check-stranded-track-name = Getrenntes Gleis
check-stranded-track-description = Findet Teile des Gleises, die nicht mit dem längsten verbunden sind.

## The panel "Findings", a table of what the checks found

findings-empty = Die Prüfungen finden nichts.
findings-severity = Schwere
findings-text = Befund
findings-pieces = Wo

## The dialog "Parallel track", which lays track beside the selected track

parallel-title = Parallelgleis
parallel-lay = Gleis verlegen
parallel-side = Seite
parallel-left = Links
parallel-right = Rechts
parallel-side-hint = Entlang des Stücks mit dem Fokus gesehen, von seinem ersten Endpunkt aus.
parallel-count = Anzahl der Gleise
parallel-place = Normabstand
parallel-open-line = Freie Strecke (NEM 112)
parallel-station = Bahnhof (NEM 112)
parallel-since-1969 = Seit 1969 (NMRA RP-7.1)
parallel-since-1920 = 1920 bis 1969 (NMRA RP-7.1)
parallel-before-1920 = Vor 1920, Schmalspur (NMRA RP-7.1)
parallel-system = { $name } (Gleissystem)
parallel-own-distance = Anderer Abstand
parallel-distance = Abstand
parallel-distance-hint = Von Gleismitte zu Gleismitte. In Bögen brauchen lange Fahrzeuge mehr Abstand als auf geradem Gleis.
parallel-too-far = Auf dieser Seite ist ein Bogen für diesen Abstand zu eng. Wähle einen kleineren Abstand, weniger Gleise oder die andere Seite.

## Joining two free ends and cutting track

join-title = Gleis verbinden
join-apply = Verbinden
join-kind = Gleis zwischen den Enden
join-plain = Eine Gerade oder ein Bogen
join-straight-and-arc = Gerade und Bogen
join-bent = Gleitende Kurve
join-result = Kleinster Radius { $radius }, Länge { $length }.
join-moved = { $count ->
    [one] Verbunden: Ein Stück um { $gap } verschoben und um { $angle }° gedreht.
   *[other] Verbunden: { $count } Stücke um { $gap } verschoben und um { $angle }° gedreht.
}
cut-title = Diesen Artikel schneiden?
cut-text = { $name } wird zu zwei Teilen, die sich nicht wieder zu einem Stück machen lassen. Die Teileliste zählt weiter den ganzen Artikel. Du kannst den Schnitt rückgängig machen.
cut-apply = Schneiden

## The dialogs "Change length" and "Slide turnout", which lay straight track anew

lengthen-title = Länge ändern
lengthen-apply = Ändern
lengthen-wish = Länge
lengthen-offers = Mögliche Länge
lengthen-hint = Die Längen nahe der gewünschten, die sich aus Geraden des Gleissystems ergeben. Die kleinere Seite des Gleises daneben wandert mit.
slide-title = Weiche verschieben
slide-apply = Verschieben
slide-wish = Weg
slide-offers = Möglicher Weg
slide-hint = Die Wege nahe dem gewünschten, bei denen Geraden des Gleissystems beide Seiten füllen. Ein negativer Weg führt in die andere Richtung. Gleis am Abzweig wandert mit.
refit-nothing = Geraden dieses Gleissystems ergeben hier keine andere Länge. Importiere weitere Artikel oder schließe eine Lücke mit freiem Gleis.
fitted-with-gap = Keine Gerade dieses Gleissystems füllt die letzten { $length }. Die Lücke bleibt offen.

## The dialog "Easement", which eases the way from one piece of track into a tighter one

easement-title = Übergangsbogen
easement-apply = Anwenden
easement-kind = Übergangsbogen
easement-kind-origin = Normal hat die Verschiebung nach { $standard } für die Spurweite des Projekts (Ausgabe { $edition }, gelesen am { $date }).
easement-no-gauge = Kurz, normal und lang brauchen in den Projekteinstellungen eine Spurweite, für die NEM 113 einen Wert nennt.
easement-none = Keiner
easement-sharp = Kurz
easement-normal = Normal
easement-broad = Lang
easement-clothoid = Klothoide eigener Länge
easement-length = Länge
easement-result = Länge { $length }, Verschiebung { $offset }. Der Radius des Bogens wird { $radius }.
easement-too-long = Die Stücke sind für diesen Übergangsbogen zu kurz. Wähle einen kürzeren oder verlängere die Stücke.

## The dialogs "New track by measures" and "Shape", which take the measures of a piece of track

shape-new-title = Neues Gleis nach Maß
shape-lay = Gleis verlegen
shape-change-title = Form des Gleises
shape-apply = Anwenden
shape-kind = Form
shape-straight = Gerade
shape-arc = Bogen ab seinem Anfang
shape-arc-around = Bogen um einen Mittelpunkt
shape-arc-on-chord = Bogen zwischen zwei Enden
shape-circle = Kreis
shape-clothoid = Klothoide
shape-bezier = Bézierkurve
shape-start-x = Anfang X
shape-start-y = Anfang Y
shape-end-x = Ende X
shape-end-y = Ende Y
shape-centre-x = Mitte X
shape-centre-y = Mitte Y
shape-first-handle-x = Griff 1 X
shape-first-handle-y = Griff 1 Y
shape-second-handle-x = Griff 2 X
shape-second-handle-y = Griff 2 Y
shape-direction = Richtung
shape-from = Beginnt bei
shape-length = Länge
shape-radius = Radius
shape-angle = Winkel
shape-side = Biegt ab nach
shape-left = Links
shape-right = Rechts
shape-start-radius = Radius Anfang
shape-end-radius = Radius Ende
shape-radii-hint = 0 ist gerade. Ein Radius unter 0 biegt nach rechts ab.
shape-result-straight = Länge { $length }.
shape-result-curve = Länge { $length }, kleinster Radius { $radius }.
shape-deviation = Größte Abweichung vom bisherigen Verlauf: { $distance }.
shape-deviates = Das Gleis verläuft anders als bisher, um bis zu { $distance }. Was es nicht mehr trifft, wird getrennt.
shape-no-such-way = Diese Form kann dem Stück nicht folgen: Sie verliefe anders, um bis zu { $distance }. Um es so zu verlegen, ändere ein Maß.
shape-radius-too-small = Die Enden liegen weiter auseinander, als ein Kreis mit diesem Radius breit ist.
shape-impossible = Diese Maße ergeben kein Gleis.

## The menu "Drawing" and the dialogs for a drawing object: a line, a dimension line, a rectangle, an ellipse, a text or a note on the plan

command-new-drawing = Neues Zeichenobjekt nach Maß …
command-change-drawing = Zeichenobjekt ändern …
command-ungroup = Gruppierung aufheben
command-open-link = Link öffnen
link-not-opened = Kein Programm hat den Link geöffnet. Öffne diese Adresse in einem Webbrowser: { $address }
drawing-new-title = Neues Zeichenobjekt
drawing-change-title = Zeichenobjekt ändern
drawing-add = Hinzufügen
drawing-kind = Art
drawing-line = Linie
drawing-dimension = Maßlinie
drawing-rectangle = Rechteck
drawing-ellipse = Ellipse
drawing-label = Text
drawing-note = Notiz
drawing-text = Text
drawing-link = Link
drawing-link-wrong = Ein Link beginnt mit https:// oder http://.
drawing-offset = Abstand
drawing-text-size = Schriftgröße
drawing-width = Breite
drawing-height = Höhe
drawing-place-x = Ort X
drawing-place-y = Ort Y
drawing-text-missing = Gib den Text ein, den der Plan zeigt.
drawing-text-too-long = Der Text ist zu lang.
drawing-impossible = Diese Maße ergeben nichts Sichtbares.

## Why the Project did not take an edit. Each appears in a toast at the corner of the window.

refused = Nichts wurde geändert: Der Plan lässt das nicht zu.
refused-gone = Nichts wurde geändert: Das, worum es geht, liegt nicht mehr auf dem Plan.
refused-shape-missing = Nichts wurde geändert: Der Artikel eines Gleisstücks fehlt. Importiere ihn zuerst.
refused-locked = Nichts wurde geändert: Etwas in der Auswahl oder seine Ebene ist gesperrt. Entsperre es zuerst.
refused-connected = Nichts wurde geändert: Das Ende ist schon mit anderem Gleis verbunden. Trenne es zuerst.
refused-apart = Nichts wurde geändert: Die Enden treffen sich nicht. Schiebe sie zusammen oder schließe die Lücke mit Gleis.
refused-fixed-article = Nichts wurde geändert: Ein Artikel behält seine Form. Er lässt sich nicht biegen oder mit anderem Gleis zu einem Stück machen, und Gleis mit mehreren Wegen lässt sich nicht schneiden.
refused-not-straight = Nichts wurde geändert: Hier liegt kein gerades Gleis, das sich neu legen lässt.
refused-no-room = Nichts wurde geändert: Das gerade Gleis ist hier zu kurz.
refused-closed-loop = Nichts wurde geändert: Das Gleis gehört zu einem Kreis, der sich öffnen würde.
refused-too-tight = Nichts wurde geändert: Gleis zwischen diesen Enden wäre enger als der kleinste Radius des Projekts. Rücke die Enden weiter auseinander.
refused-no-counterpart = Nichts wurde geändert: Der Katalog hat für ein Gleisstück keinen gespiegelten Artikel.
refused-layer-in-use = Nichts wurde geändert: Die Ebene enthält noch Objekte, oder sie ist die einzige.
refused-curve = Nichts wurde geändert: Kein Gleis hat diese Form.
refused-out-of-range = Nichts wurde geändert: Ein Wert liegt außerhalb des Bereichs.
refused-full = Nichts wurde geändert: Der Plan fasst keine weiteren Objekte.
refused-too-many-files = Nichts wurde geändert: Das Projekt fasst höchstens 900 angehängte Dateien mit zusammen 200 MiB.
refused-other-version = Nichts wurde geändert: Das Projekt nutzt den Artikel in einer anderen Version.
