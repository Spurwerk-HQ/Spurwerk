// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Full screen on a chosen monitor (R-UI-30, ADR-0040 rule 4): what the layout file keeps per
//! window, and the check after a restore that compares the monitor found with the saved one.

use serde::{Deserialize, Serialize};

use crate::chrome::Geometry;

/// Largest difference of a monitor side, in points, that still counts as the same size.
const SIZE_TOLERANCE_PT: f32 = 0.5;

/// Largest difference of refresh rates, in Hz, that still counts as the same rate.
const REFRESH_TOLERANCE_HZ: f32 = 0.5;

/// The monitor a window was full screen on.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct FullScreenFile {
    /// Position of the monitor in winit's `available_monitors()` order.
    pub index: usize,
    /// The monitor's size, in points.
    pub size: [f32; 2],
    /// The monitor's refresh rate, in Hz, where the platform reports it.
    pub refresh_hz: Option<f32>,
}

impl FullScreenFile {
    /// The record of a window that is full screen after it asked for the monitor at `index`.
    pub fn of(index: usize, geometry: &Geometry) -> Option<Self> {
        if geometry.fullscreen != Some(true) {
            return None;
        }
        Some(Self {
            index,
            size: geometry.monitor?.into(),
            refresh_hz: geometry.refresh_hz,
        })
    }

    fn index_and_size(&self) -> String {
        format!("{} ({} x {} pt)", self.index, self.size[0], self.size[1])
    }
}

/// Compares a restored window with its saved monitor.
///
/// # Errors
///
/// The window is not full screen, or its monitor differs in size or refresh rate.
pub fn check(saved: &FullScreenFile, geometry: &Geometry) -> Result<String, String> {
    let then = format!(
        "saved monitor {} at {:?} Hz",
        saved.index_and_size(),
        saved.refresh_hz
    );
    if geometry.fullscreen != Some(true) {
        return Err(format!(
            "not full screen (fullscreen {:?}); {then}",
            geometry.fullscreen
        ));
    }
    let size_matches = geometry.monitor.is_some_and(|m| {
        (m.x - saved.size[0]).abs() <= SIZE_TOLERANCE_PT
            && (m.y - saved.size[1]).abs() <= SIZE_TOLERANCE_PT
    });
    let refresh_matches = match (saved.refresh_hz, geometry.refresh_hz) {
        (Some(a), Some(b)) => (a - b).abs() <= REFRESH_TOLERANCE_HZ,
        (None, None) => true,
        _ => false,
    };
    let now = format!(
        "monitor {:?} pt at {:?} Hz",
        geometry.monitor.map(|m| [m.x, m.y]),
        geometry.refresh_hz
    );
    if size_matches && refresh_matches {
        Ok(format!("{now} matches the {then}"))
    } else {
        Err(format!("{now} differs from the {then}"))
    }
}
