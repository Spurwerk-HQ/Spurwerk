// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Translates the arrangements of the panels between the settings file and the window.

use spwk_store_settings::api::StoredArea;
use spwk_store_settings::api::StoredArrangement;
use spwk_store_settings::api::StoredMonitor;
use spwk_store_settings::api::StoredPart;
use spwk_store_settings::api::StoredPlace;
use spwk_store_settings::api::StoredWindow;
use spwk_ui::api::Area;
use spwk_ui::api::Arrangement;
use spwk_ui::api::ChosenMonitor;
use spwk_ui::api::Direction;
use spwk_ui::api::FloatingWindow;
use spwk_ui::api::Panel;
use spwk_ui::api::Part;
use spwk_ui::api::WindowKey;
use spwk_ui::api::WindowPlace;

/// The arrangement in the settings without the panels that this program does not know.
pub(crate) fn to_arrangement(stored: &StoredArrangement) -> Arrangement {
    let floating = stored.floating.iter().filter_map(|window| {
        let area = to_area(&window.area)?;
        Some((area, window))
    });
    let floating = (0..)
        .zip(floating)
        .map(|(key, (area, window))| FloatingWindow {
            key: WindowKey(key),
            area,
            place: to_place(window.place),
            full_screen: window.full_screen.map(to_monitor),
        });
    Arrangement {
        main: stored.main.as_ref().and_then(to_area),
        floating: floating.collect(),
    }
}

/// The form in which the settings keep `arrangement`.
pub(crate) fn from_arrangement(arrangement: &Arrangement) -> StoredArrangement {
    let floating = arrangement.floating.iter().map(|window| StoredWindow {
        area: from_area(&window.area),
        place: from_place(window.place),
        full_screen: window.full_screen.map(from_monitor),
    });
    StoredArrangement {
        main: arrangement.main.as_ref().map(from_area),
        floating: floating.collect(),
    }
}

pub(crate) const fn to_place(stored: StoredPlace) -> WindowPlace {
    WindowPlace {
        position: stored.position,
        size: stored.size,
        scale: stored.scale,
    }
}

pub(crate) const fn from_place(place: WindowPlace) -> StoredPlace {
    StoredPlace {
        position: place.position,
        size: place.size,
        scale: place.scale,
    }
}

pub(crate) const fn to_monitor(stored: StoredMonitor) -> ChosenMonitor {
    ChosenMonitor {
        index: stored.index,
        size: stored.size,
        refresh_rate: stored.refresh_rate,
    }
}

pub(crate) const fn from_monitor(monitor: ChosenMonitor) -> StoredMonitor {
    StoredMonitor {
        index: monitor.index,
        size: monitor.size,
        refresh_rate: monitor.refresh_rate,
    }
}

fn to_area(stored: &StoredArea) -> Option<Area> {
    let split = |direction, parts: &[StoredPart]| {
        let parts = parts.iter().filter_map(|part| {
            Some(Part {
                share: part.share,
                area: to_area(&part.area)?,
            })
        });
        Area::split(direction, parts.collect())
    };
    match stored {
        StoredArea::Group { panels, active } => {
            let panels: Vec<_> = panels.iter().filter_map(|id| Panel::from_id(id)).collect();
            let active = active.as_deref().and_then(Panel::from_id);
            let active = panels.iter().position(|panel| Some(*panel) == active);
            Area::group(panels, active.unwrap_or_default())
        }
        StoredArea::Row(parts) => split(Direction::Row, parts),
        StoredArea::Column(parts) => split(Direction::Column, parts),
    }
}

fn from_area(area: &Area) -> StoredArea {
    match area {
        Area::Group(group) => {
            let panels = group.panels();
            let active = panels.get(group.active_index());
            let id = |panel: &Panel| panel.id().to_owned();
            StoredArea::Group {
                panels: panels.iter().map(id).collect(),
                active: active.map(id),
            }
        }
        Area::Split(split) => {
            let parts = split.parts().iter().map(|part| StoredPart {
                share: part.share,
                area: from_area(&part.area),
            });
            let parts = parts.collect();
            match split.direction() {
                Direction::Row => StoredArea::Row(parts),
                Direction::Column => StoredArea::Column(parts),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: StoredPlace = StoredPlace {
        position: Some([-1200.0, 40.0]),
        size: [640.0, 480.0],
        scale: 1.5,
    };

    fn group(panels: &[&str], active: &str) -> StoredArea {
        StoredArea::Group {
            panels: panels.iter().map(|panel| (*panel).to_owned()).collect(),
            active: Some(active.to_owned()),
        }
    }

    #[test]
    fn an_arrangement_survives_the_way_through_the_window() {
        let part = |share, area| StoredPart { share, area };
        let tools = StoredArea::Column(vec![
            part(1.0, group(&["objects"], "objects")),
            part(2.0, group(&["parts", "documents"], "documents")),
        ]);
        let stored = StoredArrangement {
            main: Some(StoredArea::Row(vec![
                part(3.0, group(&["track-plan"], "track-plan")),
                part(1.0, tools),
            ])),
            floating: vec![StoredWindow {
                area: group(&["inspector"], "inspector"),
                place: PLACE,
                full_screen: Some(StoredMonitor {
                    index: 1,
                    size: [1920.0, 1080.0],
                    refresh_rate: Some(60.0),
                }),
            }],
        };
        assert_eq!(from_arrangement(&to_arrangement(&stored)), stored);
    }

    #[test]
    fn unknown_panels_are_left_out() {
        let stored = StoredArrangement {
            main: Some(group(&["future", "objects"], "future")),
            floating: vec![StoredWindow {
                area: group(&["future"], "future"),
                place: PLACE,
                full_screen: None,
            }],
        };
        let arrangement = to_arrangement(&stored);
        assert_eq!(arrangement.main, Area::group(vec![Panel::Objects], 0));
        assert_eq!(arrangement.floating, []);
    }
}
