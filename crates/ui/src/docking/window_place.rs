// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where a window opens, so that the user can see and move it (R-UI-2).

use crate::docking::arrangement::WindowPlace;
use crate::docking::monitor::Monitor;

/// The height of the strip at the top of a window that the pointer can move it by, in points.
const TITLE_HEIGHT: f32 = 24.0;
/// How much of that strip has to be on a monitor, in points.
const VISIBLE_WIDTH: f32 = 96.0;
const VISIBLE_HEIGHT: f32 = 12.0;
/// The least part of a monitor's scale that a window on it can have, because Wayland reports the
/// scale of a monitor rounded up to a whole number.
const LEAST_SCALE: f32 = 0.5;

impl WindowPlace {
    /// The outer corner at the top left, in pixels of the desktop.
    pub(crate) fn corner(&self) -> Option<[f32; 2]> {
        Some(self.position?.map(|value| value * self.scale))
    }

    /// The corner in pixels when the title bar can be reached there on one of `monitors`.
    ///
    /// Without any known monitor the corner counts as visible.
    pub(crate) fn visible_corner(&self, monitors: &[Monitor]) -> Option<[f32; 2]> {
        let corner = self.corner()?;
        let is_visible =
            monitors.is_empty() || monitors.iter().any(|one| self.reach(one).is_some());
        is_visible.then_some(corner)
    }

    /// The width of the title bar on `monitor` in pixels, when the user can reach it there.
    fn reach(&self, monitor: &Monitor) -> Option<f32> {
        let [left, top] = self.corner()?;
        let overlap = |start: f32, length: f32, from: f32, extent: f32| {
            (start + length).min(from + extent) - start.max(from)
        };
        let [x, y] = monitor.position;
        let [width, height] = monitor.size;
        let across = overlap(left, self.size[0] * self.scale, x, width);
        let down = overlap(top, TITLE_HEIGHT * self.scale, y, height);
        let is_reached =
            across >= VISIBLE_WIDTH * self.scale && down >= VISIBLE_HEIGHT * self.scale;
        is_reached.then_some(across)
    }

    /// The size in points, no larger than the monitor that holds most of the window.
    ///
    /// `zoom` is the size of everything in the window, 1 for the normal size.
    pub(crate) fn fitting_size(&self, monitors: &[Monitor], zoom: f32) -> [f32; 2] {
        let reached = monitors.iter();
        let reached = reached.filter_map(|one| Some((self.reach(one)?, one)));
        let most = reached.max_by(|(one, _), (other, _)| one.total_cmp(other));
        let Some(monitor) = most.map(|(_, one)| one).or(monitors.first()) else {
            return self.size;
        };
        let [width, height] = self.size;
        let scale = self.scale.max(monitor.scale * zoom * LEAST_SCALE);
        let [widest, highest] = monitor.size.map(|length| length / scale);
        [width.min(widest), height.min(highest)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Monitor = Monitor {
        position: [-1920.0, 0.0],
        size: [1920.0, 1080.0],
        scale: 1.0,
        refresh_rate: None,
    };
    const MAIN: Monitor = Monitor {
        position: [0.0, 0.0],
        size: [3840.0, 2160.0],
        scale: 1.0,
        refresh_rate: None,
    };

    fn at(x: f32, y: f32, scale: f32) -> WindowPlace {
        WindowPlace {
            position: Some([x, y]),
            size: [800.0, 600.0],
            scale,
        }
    }

    #[test]
    fn a_window_returns_to_a_monitor_that_is_there() {
        for (place, corner) in [
            (at(-1000.0, 100.0, 1.0), [-1000.0, 100.0]),
            (at(500.0, 100.0, 2.0), [1000.0, 200.0]),
            (at(-600.0, 0.0, 1.0), [-600.0, 0.0]),
        ] {
            assert_eq!(place.visible_corner(&[MAIN, LEFT]), Some(corner));
        }
    }

    #[test]
    fn a_window_out_of_reach_has_no_corner() {
        for place in [
            at(-1000.0, 100.0, 1.0),
            at(3800.0, 100.0, 1.0),
            at(100.0, 2155.0, 1.0),
            at(100.0, -20.0, 1.0),
        ] {
            assert_eq!(place.visible_corner(&[MAIN]), None, "{place:?}");
        }
        let unknown = WindowPlace {
            position: None,
            ..at(0.0, 0.0, 1.0)
        };
        assert_eq!(unknown.visible_corner(&[MAIN]), None);
    }

    #[test]
    fn a_corner_counts_while_no_monitor_is_known() {
        let place = at(-1000.0, 100.0, 1.0);
        assert_eq!(place.visible_corner(&[]), Some([-1000.0, 100.0]));
    }

    #[test]
    fn a_window_is_no_larger_than_its_monitor() {
        let mut place = at(-1900.0, 100.0, 1.0);
        place.size = [2500.0, 900.0];
        assert_eq!(place.fitting_size(&[MAIN, LEFT], 1.0), [1920.0, 900.0]);
        assert_eq!(place.fitting_size(&[MAIN], 2.0), [2500.0, 900.0]);
        assert_eq!(place.fitting_size(&[], 1.0), place.size);
    }

    #[test]
    fn the_scale_of_the_monitor_limits_a_window_with_another_scale() {
        let mut place = at(0.0, 0.0, 0.25);
        place.size = [16_000.0, 16_000.0];
        for (scale, zoom, size) in [
            (1.0, 1.0, [7680.0, 4320.0]),
            (2.0, 1.0, [3840.0, 2160.0]),
            (2.0, 2.0, [1920.0, 1080.0]),
        ] {
            let monitor = Monitor { scale, ..MAIN };
            assert_eq!(place.fitting_size(&[monitor], zoom), size, "{scale} {zoom}");
        }
    }
}
