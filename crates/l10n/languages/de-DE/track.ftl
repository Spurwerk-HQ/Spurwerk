# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Zubehör

accessory-address = Zubehöradresse
accessory-address-hint = { $first } bis { $last }
accessory-address-error = Gib eine ganze Zahl von { $first } bis { $last } ein.
accessory-address-taken = Zubehör { $address } ist schon im Panel.
accessory-take = Hinzufügen
accessory-no-station = Keine verbundene Zentrale kann Zubehör schalten.
accessory-none = Gib die Adresse einer Weiche ein, um sie zu stellen.
accessory-name = Zubehör { $address }
accessory-straight = Gerade
accessory-diverging = Abzweig
accessory-state = { $position ->
    [straight] Gemeldet: gerade
    [diverging] Gemeldet: Abzweig
   *[unknown] Stellung unbekannt
}
accessory-switching = { $position ->
    [straight] { $target ->
        [straight] Gemeldet: gerade, erneut befohlen: gerade
       *[diverging] Gemeldet: gerade, befohlen: Abzweig
    }
    [diverging] { $target ->
        [straight] Gemeldet: Abzweig, befohlen: gerade
       *[diverging] Gemeldet: Abzweig, erneut befohlen: Abzweig
    }
   *[unknown] { $target ->
        [straight] Stellung unbekannt, befohlen: gerade
       *[diverging] Stellung unbekannt, befohlen: Abzweig
    }
}
accessory-remove = Entfernen
accessory-lost = Verbindung verloren. Spurwerk kann kein Zubehör schalten und kennt seine Stellung nicht.
accessory-stopped = Der Nothalt ist aktiv. Hebe ihn auf, um wieder Zubehör zu schalten.
accessory-no-power = Die Gleisspannung ist aus. Zubehör, das aus dem Gleis versorgt wird, bewegt sich nicht.

## Rückmeldungen

feedback-no-station = Keine verbundene Zentrale liefert Rückmeldungen.
feedback-search = Rückmeldungen filtern
feedback-search-clear = Filter löschen
feedback-results = { $shown } von { $count } angezeigt
feedback-no-match = Nichts passt zum Filter.
feedback-source = Quelle
feedback-state = Zustand
feedback-ascending = { $column }, aufsteigend sortiert
feedback-descending = { $column }, absteigend sortiert
feedback-selected = Ausgewählt
feedback-input = Eingang { $module }.{ $contact }
feedback-locomotive = Lokomotive { $address }
feedback-occupied = Besetzt
feedback-free = Frei
feedback-unknown = Unbekannt
feedback-railcom = Erkannt
feedback-railcom-at = An Eingang { $module }.{ $contact }
