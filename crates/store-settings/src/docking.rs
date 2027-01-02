// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The arrangements of the panels and the places of the windows in the file.

use std::ops::RangeInclusive;

use toml::Table;
use toml::Value;

use crate::full_screen::FULL_SCREEN;
use crate::full_screen::StoredMonitor;

const MAIN: &str = "main";
const FLOATING: &str = "floating";
const PANELS: &str = "panels";
const ACTIVE: &str = "active";
const ROW: &str = "row";
const COLUMN: &str = "column";
const SHARE: &str = "share";
const POSITION: &str = "position";
const SIZE: &str = "size";
const SCALE: &str = "scale";

/// The corner of a window from the origin of the desktop, in points.
const POSITIONS: RangeInclusive<f32> = -100_000.0..=100_000.0;
/// The width and the height of a window in points.
const SIZES: RangeInclusive<f32> = 1.0..=16_384.0;
/// The pixels of a point.
const SCALES: RangeInclusive<f32> = 0.25..=16.0;
/// How deep splits may lie in one another.
const DEPTH_LIMIT: usize = 16;

/// The panels of a workspace.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredArrangement {
    /// The panels in the main window.
    pub main: Option<StoredArea>,
    /// The panels in windows of their own.
    pub floating: Vec<StoredWindow>,
}

/// A window with panels.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredWindow {
    /// The panels.
    pub area: StoredArea,
    /// Where the window is while it does not fill a monitor.
    pub place: StoredPlace,
    /// The monitor that the window fills.
    pub full_screen: Option<StoredMonitor>,
}

/// How panels share a window.
#[derive(Clone, Debug, PartialEq)]
pub enum StoredArea {
    /// Panels in one place.
    Group {
        /// The IDs of the panels.
        panels: Vec<String>,
        /// The ID of the panel in front.
        active: Option<String>,
    },
    /// Parts from left to right.
    Row(Vec<StoredPart>),
    /// Parts from top to bottom.
    Column(Vec<StoredPart>),
}

/// One part of a row or a column.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredPart {
    /// The size in relation to the other parts.
    pub share: f32,
    /// What the part holds.
    pub area: StoredArea,
}

/// Where a window is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoredPlace {
    /// The outer corner at the top left in points.
    pub position: Option<[f32; 2]>,
    /// The width and height of the content in points.
    pub size: [f32; 2],
    /// The pixels of a point.
    pub scale: f32,
}

impl StoredArrangement {
    /// The arrangement in `value`, or `None` when any part of it cannot be used.
    pub(crate) fn read(value: &Value) -> Option<Self> {
        let table = value.as_table()?;
        let main = table.get(MAIN).map(|main| StoredArea::read(main, 0));
        let floating = table.get(FLOATING).map(Value::as_array);
        let floating = match floating {
            Some(windows) => windows?.iter().map(StoredWindow::read).collect(),
            None => Some(Vec::new()),
        };
        Some(Self {
            main: match main {
                Some(main) => Some(main?),
                None => None,
            },
            floating: floating?,
        })
    }

    pub(crate) fn write(&self) -> Value {
        let mut table = Table::new();
        if let Some(main) = &self.main {
            table.insert(MAIN.to_owned(), Value::Table(main.write()));
        }
        if !self.floating.is_empty() {
            let windows = self.floating.iter().map(|window| {
                let mut table = window.area.write();
                table.extend(window.place.write());
                if let Some(monitor) = window.full_screen {
                    table.insert(FULL_SCREEN.to_owned(), monitor.write());
                }
                Value::Table(table)
            });
            table.insert(FLOATING.to_owned(), Value::Array(windows.collect()));
        }
        Value::Table(table)
    }
}

impl StoredWindow {
    fn read(value: &Value) -> Option<Self> {
        let full_screen = match value.get(FULL_SCREEN) {
            Some(monitor) => Some(StoredMonitor::read(monitor)?),
            None => None,
        };
        Some(Self {
            area: StoredArea::read(value, 0)?,
            place: StoredPlace::read(value)?,
            full_screen,
        })
    }
}

impl StoredArea {
    fn read(value: &Value, depth: usize) -> Option<Self> {
        if depth > DEPTH_LIMIT {
            return None;
        }
        let table = value.as_table()?;
        let parts = |parts: &Value| -> Option<Vec<StoredPart>> {
            let parts = parts.as_array()?.iter();
            parts
                .map(|part| StoredPart::read(part, depth + 1))
                .collect()
        };
        match (table.get(PANELS), table.get(ROW), table.get(COLUMN)) {
            (Some(panels), None, None) => {
                let panels = panels.as_array()?.iter();
                let panels = panels.map(|panel| panel.as_str().map(str::to_owned));
                let active = match table.get(ACTIVE) {
                    Some(active) => Some(active.as_str()?.to_owned()),
                    None => None,
                };
                Some(Self::Group {
                    panels: panels.collect::<Option<_>>()?,
                    active,
                })
            }
            (None, Some(row), None) => Some(Self::Row(parts(row)?)),
            (None, None, Some(column)) => Some(Self::Column(parts(column)?)),
            _ => None,
        }
    }

    fn write(&self) -> Table {
        let mut table = Table::new();
        let parts = |parts: &[StoredPart]| {
            let parts = parts.iter().map(|part| Value::Table(part.write()));
            Value::Array(parts.collect())
        };
        match self {
            Self::Group { panels, active } => {
                let panels = panels.iter().cloned().map(Value::String);
                table.insert(PANELS.to_owned(), Value::Array(panels.collect()));
                if let Some(active) = active {
                    table.insert(ACTIVE.to_owned(), Value::String(active.clone()));
                }
            }
            Self::Row(row) => {
                table.insert(ROW.to_owned(), parts(row));
            }
            Self::Column(column) => {
                table.insert(COLUMN.to_owned(), parts(column));
            }
        }
        table
    }
}

impl StoredPart {
    fn read(value: &Value, depth: usize) -> Option<Self> {
        Some(Self {
            share: positive(value.get(SHARE)?)?,
            area: StoredArea::read(value, depth)?,
        })
    }

    fn write(&self) -> Table {
        let mut table = self.area.write();
        table.insert(SHARE.to_owned(), Value::Float(self.share.into()));
        table
    }
}

impl StoredPlace {
    /// The place in `value`, or `None` when any part of it cannot be used.
    pub(crate) fn read(value: &Value) -> Option<Self> {
        let position = match value.get(POSITION) {
            Some(position) => Some(pair(position, |value| within(value, &POSITIONS))?),
            None => None,
        };
        Some(Self {
            position,
            size: pair(value.get(SIZE)?, |value| within(value, &SIZES))?,
            scale: within(value.get(SCALE)?, &SCALES)?,
        })
    }

    pub(crate) fn write(&self) -> Table {
        let pair = |pair: [f32; 2]| Value::Array(pair.map(|one| Value::Float(one.into())).into());
        let mut table = Table::new();
        if let Some(position) = self.position {
            table.insert(POSITION.to_owned(), pair(position));
        }
        table.insert(SIZE.to_owned(), pair(self.size));
        table.insert(SCALE.to_owned(), Value::Float(self.scale.into()));
        table
    }
}

pub(crate) fn pair(value: &Value, read: impl Fn(&Value) -> Option<f32>) -> Option<[f32; 2]> {
    match value.as_array()?.as_slice() {
        [first, second] => Some([read(first)?, read(second)?]),
        _ => None,
    }
}

/// A finite number, with or without a decimal point.
fn number(value: &Value) -> Option<f32> {
    let number = if let Value::Integer(number) = value {
        i32::try_from(*number).ok()?.into()
    } else {
        value.as_float()?
    };
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a number out of range becomes infinite and is refused"
    )]
    let number = number as f32;
    number.is_finite().then_some(number)
}

fn within(value: &Value, range: &RangeInclusive<f32>) -> Option<f32> {
    number(value).filter(|number| range.contains(number))
}

pub(crate) fn positive(value: &Value) -> Option<f32> {
    number(value).filter(|number| *number > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: &str = "size = [640, 480.5]\nscale = 1.5\n";

    fn value(text: &str) -> Value {
        Value::Table(text.parse().unwrap())
    }

    #[test]
    fn an_arrangement_is_written_as_it_is_read() {
        let text = r#"
            main = { row = [
                { share = 3, panels = ["track-plan"], active = "track-plan" },
                { share = 1.0, column = [
                    { share = 1, panels = ["objects"] },
                    { share = 2, panels = ["inspector"] },
                ] },
            ] }
            floating = [
                { panels = ["parts"], position = [-10, 20], size = [640, 480], scale = 2,
                  full-screen = { index = 1, size = [1920, 1080] } },
            ]
        "#;
        let arrangement = StoredArrangement::read(&value(text)).unwrap();
        let Some(StoredArea::Row(parts)) = &arrangement.main else {
            panic!("{arrangement:?}");
        };
        assert_eq!(parts.len(), 2);
        let [window] = &arrangement.floating[..] else {
            panic!("{arrangement:?}");
        };
        assert_eq!(window.place.position, Some([-10.0, 20.0]));
        assert_eq!(window.full_screen.map(|monitor| monitor.index), Some(1));
        let again = StoredArrangement::read(&arrangement.write());
        assert_eq!(again, Some(arrangement));
    }

    #[test]
    fn a_wrong_part_makes_the_arrangement_unusable() {
        for text in [
            "main = 1",
            "main = {}",
            "main = { panels = [1] }",
            "main = { panels = [\"a\"], active = 1 }",
            "main = { panels = [\"a\"], row = [] }",
            "main = { row = [{ panels = [\"a\"] }] }",
            "main = { row = [{ share = 0, panels = [\"a\"] }] }",
            "main = { row = [{ share = nan, panels = [\"a\"] }] }",
            "floating = 1",
            "floating = [{ panels = [\"a\"] }]",
            "floating = [{ panels = [\"a\"], size = [9, 9], scale = 1, full-screen = 1 }]",
        ] {
            assert_eq!(StoredArrangement::read(&value(text)), None, "{text}");
        }
    }

    #[test]
    fn splits_have_a_deepest_level() {
        let nested = |depth: usize| {
            let mut area = StoredArea::Group {
                panels: vec!["a".to_owned()],
                active: None,
            };
            for _ in 0..depth {
                area = StoredArea::Row(vec![StoredPart { share: 1.0, area }]);
            }
            StoredArrangement {
                main: Some(area),
                floating: Vec::new(),
            }
        };
        let deepest = nested(DEPTH_LIMIT);
        assert_eq!(
            StoredArrangement::read(&deepest.write()),
            Some(deepest.clone())
        );
        let too_deep = nested(DEPTH_LIMIT + 1).write();
        assert_eq!(StoredArrangement::read(&too_deep), None);
    }

    #[test]
    fn a_place_needs_a_size_and_a_scale() {
        let place = StoredPlace::read(&value(PLACE)).unwrap();
        assert_eq!(place.size, [640.0, 480.5]);
        assert_eq!(place.position, None);
        for text in [
            "size = [640, 480]",
            "scale = 1",
            "size = [640]\nscale = 1",
            "size = [640, -1]\nscale = 1",
            "size = [640, 1e60]\nscale = 1",
            "size = [640, 480]\nscale = 1\nposition = [inf, 0]",
        ] {
            assert_eq!(StoredPlace::read(&value(text)), None, "{text}");
        }
    }

    #[test]
    fn a_place_has_a_range() {
        let read = |[width, scale, x]: [f32; 3]| {
            let place = StoredPlace {
                position: Some([x, 0.0]),
                size: [width, 480.0],
                scale,
            };
            StoredPlace::read(&Value::Table(place.write())) == Some(place)
        };
        for within in [
            [1.0, 0.25, -100_000.0],
            [16_384.0, 16.0, 100_000.0],
            [640.0, 1.5, 0.0],
        ] {
            assert!(read(within), "{within:?}");
        }
        for beyond in [
            [0.9, 1.0, 0.0],
            [16_385.0, 1.0, 0.0],
            [640.0, 1e-30, 0.0],
            [640.0, 17.0, 0.0],
            [640.0, 1.0, 1e30],
            [640.0, 1.0, -100_001.0],
        ] {
            assert!(!read(beyond), "{beyond:?}");
        }
    }
}
