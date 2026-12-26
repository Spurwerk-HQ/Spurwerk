// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The monitor that a window fills, in the file (R-UI-30).

use toml::Table;
use toml::Value;

use crate::docking::pair;
use crate::docking::positive;

/// The key under which a window keeps its monitor.
pub(crate) const FULL_SCREEN: &str = "full-screen";
const INDEX: &str = "index";
const SIZE: &str = "size";
const REFRESH_RATE: &str = "refresh-rate";

/// The monitor that a window fills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoredMonitor {
    /// The place in the list of the platform, from 0.
    pub index: u16,
    /// The width and height in points of the monitor's own scale.
    pub size: [f32; 2],
    /// The refresh rate in hertz, where the platform reports it.
    pub refresh_rate: Option<f32>,
}

impl StoredMonitor {
    /// The monitor in `value`, or `None` when any part of it cannot be used.
    pub(crate) fn read(value: &Value) -> Option<Self> {
        let refresh_rate = match value.get(REFRESH_RATE) {
            Some(rate) => Some(positive(rate)?),
            None => None,
        };
        Some(Self {
            index: u16::try_from(value.get(INDEX)?.as_integer()?).ok()?,
            size: pair(value.get(SIZE)?, positive)?,
            refresh_rate,
        })
    }

    pub(crate) fn write(self) -> Value {
        let size = self.size.map(|length| Value::Float(length.into()));
        let mut table = Table::new();
        table.insert(INDEX.to_owned(), Value::Integer(self.index.into()));
        table.insert(SIZE.to_owned(), Value::Array(size.into()));
        if let Some(rate) = self.refresh_rate {
            table.insert(REFRESH_RATE.to_owned(), Value::Float(rate.into()));
        }
        Value::Table(table)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<StoredMonitor> {
        StoredMonitor::read(&Value::Table(text.parse().unwrap()))
    }

    #[test]
    fn a_monitor_is_written_as_it_is_read() {
        for text in [
            "index = 1\nsize = [2560, 1440]\nrefresh-rate = 59.95",
            "index = 0\nsize = [1706.5, 960]",
        ] {
            let monitor = read(text).unwrap();
            assert_eq!(StoredMonitor::read(&monitor.write()), Some(monitor));
        }
    }

    #[test]
    fn a_monitor_needs_its_place_and_its_size() {
        for text in [
            "size = [2560, 1440]",
            "index = 1",
            "index = -1\nsize = [2560, 1440]",
            "index = 1\nsize = [0, 1440]",
            "index = 1\nsize = [2560, 1440]\nrefresh-rate = \"60\"",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }
}
