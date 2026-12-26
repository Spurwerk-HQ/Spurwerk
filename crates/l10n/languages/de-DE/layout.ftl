# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Opening a layout of another program as a Project

import-xtrackcad-layout-name = XTrackCAD-Anlagen
import-xtrackcad-layout-description = Öffnet Anlagen aus XTrackCAD als Projekte.
file-type-xtc = XTrackCAD-Anlage
file-type-xtce = XTrackCAD-Anlage mit Anhängen
file-type-xti = XTrackCAD-Teilanlage
file-type-xtc-backup = XTrackCAD-Sicherung einer Anlage
import-wintrack-name = WinTrack-Pläne
import-wintrack-description = Öffnet Pläne aus WinTrack als Projekte.
file-type-tra = WinTrack-Plan

import-anyrail-layout-name = AnyRail-Pläne
import-anyrail-layout-description = Öffnet Pläne aus AnyRail als Projekte.
file-type-any = AnyRail-Plan

import-omrif-name = OMRIF-Pläne
import-omrif-description = Öffnet Pläne als Projekte, die andere Programme als OMRIF exportiert haben.
file-type-omrif = OMRIF-Plan

command-import-layout = Anlage importieren …
layout-title = Anlage importieren
layout-file-kind = Anlagen anderer Programme

## What the file holds, before anything becomes a Project

layout-found = { $count ->
    [one] { $name } enthält { $count } Gleisstück.
   *[other] { $name } enthält { $count } Gleisstücke.
}
layout-empty = { $name } enthält nichts, das importiert werden kann.
layout-only-drawings = { $name } enthält kein Gleis, aber Zeichnungen oder Notizen.
layout-all-articles = Alle verweisen auf Artikel des Katalogs.
layout-some-articles = { $count ->
    [one] { $count } Stück verweist auf einen Artikel des Katalogs. Alle anderen werden freies Gleis derselben Form.
   *[other] { $count } Stücke verweisen auf Artikel des Katalogs. Alle anderen werden freies Gleis derselben Form.
}
layout-no-articles = Keines verweist auf einen Artikel des Katalogs. Sie werden freies Gleis derselben Form.
layout-suggestions = { $count ->
    [one] Die Datei nennt keine Artikel von Herstellern. Bei { $count } Stück lässt die Nummer einen vermuten. Die Liste nennt ihn.
   *[other] Die Datei nennt keine Artikel von Herstellern. Bei { $count } Stücken lassen die Nummern einen vermuten. Die Liste nennt sie.
}
layout-confirm = Vermutete Artikel verwenden
layout-confirm-hint = Prüfe vorher einige davon. Ein Stück wird nur dann der Artikel, wenn der Katalog ihn in derselben Form hat.
layout-advice = Damit mehr Artikel erkannt werden, brich ab, importiere sie mit Datei > Importierte Artikel und importiere die Anlage noch einmal.
layout-problems = { $count ->
    [one] { $count } Stelle der Datei braucht deine Aufmerksamkeit. Sie steht am Anfang der Liste.
   *[other] { $count } Stellen der Datei brauchen deine Aufmerksamkeit. Sie stehen am Anfang der Liste.
}
layout-only-vehicles = { $name } enthält keine Anlage, aber Fahrzeuge. Du kannst sie in deinen Bestand aufnehmen.
layout-list = Inhalt der Datei
layout-entry = In der Datei
layout-count = Anzahl
layout-result = Ergebnis
layout-open = Als Projekt öffnen
layout-choose-vehicles = Fahrzeuge wählen …

## The first column of that list

layout-line = Zeile { $line }
layout-object = Objekt { $number }
layout-whole-file = Ganze Datei
layout-piece = { $number } – { $name }
layout-suggested = { $piece }, vermutlich { $brand } { $number }
layout-nameless = Gleis ohne Namen
layout-vehicles = Fahrzeuge
layout-heights = Höhen neben dem Gleis
layout-vehicle-values = Preise, Zustand und Daten von Fahrzeugen
layout-controls = Signale und Steuerung
layout-drawings = Zeichnungen und Texte
layout-notes = Notizen
layout-markers = Markierungen für Gebäude und andere Objekte
layout-unseen-drawings = Zeichnungen ohne Sichtbares
layout-timber = Maße von Unterbauteilen
layout-text-frames = Rahmen von Texten
layout-text-look = Schrift und Größe von Texten
layout-transparency = Durchsichtigkeit von Linien und Flächen
layout-track-look = Aussehen von Gleisen
layout-layer-settings = Einstellungen von Ebenen
layout-attachments = Bilder und Dokumente in der Datei
layout-room = Größe des Raums
layout-view = Ansicht des Plans
layout-other = Anderer Inhalt

## The last column of that list

layout-recognised = Artikel des Katalogs
layout-other-shape = Freies Gleis; der Artikel hat eine andere Form
layout-unknown = Freies Gleis; der Artikel fehlt im Katalog
layout-free = Freies Gleis
layout-derived = Freies Gleis, zwischen den Enden gezeichnet
layout-taken-over = Wird übernommen
layout-left-out = Wird ausgelassen
layout-vehicles-offered = Du wählst sie danach für den Bestand aus
layout-vehicles-left-out = Werden ausgelassen; der Bestand lässt sich nicht ändern
layout-unshaped = Kein Gleis passt zu den Enden; das Stück wird ausgelassen
layout-missing-document = Das Dokument { $name } fehlt in der Datei; hänge es an die Notiz an
layout-cut-off = Die Datei endet zu früh; der Rest fehlt
layout-unknown-scale = Der Maßstab { $scale } ist unbekannt; stelle ihn in den Projekteinstellungen ein
layout-no-scale = Maßstab und Spurweite fehlen; stelle sie im Projekt ein
layout-no-gauge = Die Spurweite in der Datei ergibt keinen Sinn; stelle sie in den Projekteinstellungen ein
layout-cut-text = Ein Text ist zu lang; alles nach 10.000 Zeichen fehlt
layout-long-label = Die Bezeichnung des Artikels ist zu lang und wird ausgelassen
layout-missing-ends = { $count ->
    [one] Die Lage von { $count } Ende ist unbekannt; es fehlt dem Stück
   *[other] Die Lage von { $count } Enden ist unbekannt; sie fehlen dem Stück
}
layout-damaged = Nicht lesbar; der Eintrag wird ausgelassen
layout-unknown-kind = Einträge der Art { $kind } sind unbekannt; er wird ausgelassen
layout-loose-end = Das Ende ist mit nichts verbunden; es bleibt offen
layout-gap = Zwei verbundene Enden liegen { $gap } auseinander; sie bleiben verbunden
layout-broken-ways = Das Gleis verfehlt seine Enden; es wird zwischen ihnen neu gezeichnet

## A layout that cannot be opened

layout-foreign-file = { $file } ist keine Anlage, die Spurwerk importieren kann. Es liest Anlagen aus XTrackCAD, Pläne aus WinTrack und AnyRail sowie OMRIF-Pläne.
