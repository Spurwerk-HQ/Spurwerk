// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The monitors of the desktop and how one is recognised again (ADR-0040 rule 4).

/// How far the lengths of a monitor may differ from the ones before, in points.
const SIZE_TOLERANCE: f32 = 0.5;
/// How far the refresh rate may differ, in hertz; `XWayland` reports it slightly off.
const RATE_TOLERANCE: f32 = 0.5;

/// A monitor of the desktop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Monitor {
    /// The corner at the top left in pixels.
    pub(crate) position: [f32; 2],
    /// The width and height in pixels.
    pub(crate) size: [f32; 2],
    /// The pixels of a point.
    pub(crate) scale: f32,
    /// The refresh rate in hertz, where the platform reports it.
    pub(crate) refresh_rate: Option<f32>,
}

/// The monitor that a window fills, with what tells it from others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChosenMonitor {
    /// The place in the list of the platform, from 0.
    pub index: u16,
    /// The width and height in points of the monitor's own scale.
    pub size: [f32; 2],
    /// The refresh rate in hertz, where the platform reports it.
    pub refresh_rate: Option<f32>,
}

impl Monitor {
    /// Whether `point`, in pixels of the desktop, is on the monitor.
    pub(crate) fn contains(&self, point: [f32; 2]) -> bool {
        let [x, y] = point;
        let [left, top] = self.position;
        let [width, height] = self.size;
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    }
}

impl ChosenMonitor {
    /// Chooses the monitor at `index` of the platform's list.
    pub(crate) fn new(index: u16, monitor: &Monitor) -> Self {
        Self {
            index,
            size: monitor.size.map(|length| length / monitor.scale),
            refresh_rate: monitor.refresh_rate,
        }
    }

    /// Whether the monitor is still at its place in `monitors`, the list of the platform.
    pub(crate) fn is_in(&self, monitors: &[Monitor]) -> bool {
        let Some(monitor) = monitors.get(usize::from(self.index)) else {
            return false;
        };
        let present = Self::new(self.index, monitor);
        let mut lengths = self.size.iter().zip(present.size);
        let has_size = lengths.all(|(one, other)| (one - other).abs() <= SIZE_TOLERANCE);
        let has_rate = match (self.refresh_rate, present.refresh_rate) {
            (Some(one), Some(other)) => (one - other).abs() <= RATE_TOLERANCE,
            (one, other) => one == other,
        };
        has_size && has_rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITOR: Monitor = Monitor {
        position: [0.0, 0.0],
        size: [2560.0, 1440.0],
        scale: 1.5,
        refresh_rate: Some(59.95),
    };

    #[test]
    fn a_monitor_is_known_by_its_place_size_and_rate() {
        let other = Monitor {
            size: [1920.0, 1080.0],
            ..MONITOR
        };
        let chosen = ChosenMonitor::new(1, &MONITOR);
        for (monitors, expected) in [
            (vec![other, MONITOR], true),
            (vec![MONITOR, other], false),
            (vec![MONITOR], false),
            (vec![], false),
        ] {
            assert_eq!(chosen.is_in(&monitors), expected, "{monitors:?}");
        }
        for (rate, expected) in [(Some(60.18), true), (Some(75.0), false), (None, false)] {
            let monitor = Monitor {
                refresh_rate: rate,
                ..MONITOR
            };
            assert_eq!(chosen.is_in(&[other, monitor]), expected, "{rate:?}");
        }
    }

    #[test]
    fn another_scale_makes_another_size() {
        let chosen = ChosenMonitor::new(0, &MONITOR);
        let monitor = Monitor {
            scale: 1.0,
            ..MONITOR
        };
        assert!(!chosen.is_in(&[monitor]));
    }

    #[test]
    fn a_monitor_ends_where_the_next_begins() {
        assert!(MONITOR.contains([0.0, 1439.0]));
        assert!(!MONITOR.contains([2560.0, 0.0]));
        assert!(!MONITOR.contains([10.0, -1.0]));
    }
}
