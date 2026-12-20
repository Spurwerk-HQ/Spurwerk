// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The layout file: every window's position, size and docking layout, kept between starts.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::CrateKind;
use crate::fullscreen::FullScreenFile;

/// Inner size of the main window at the first start, in points.
pub const MAIN_SIZE: [f32; 2] = [1280.0, 800.0];

/// Inner size of a new floating window, in points.
pub const FLOAT_SIZE: [f32; 2] = [420.0, 320.0];

/// One window of the layout.
#[derive(Clone, Serialize, Deserialize)]
pub struct WindowFile {
    pub key: u64,
    /// Top-left corner of the window frame on the desktop, in points; `None` where the platform
    /// does not report it (Wayland).
    pub outer_pos: Option<[f32; 2]>,
    /// Size of the window's content, in points.
    pub inner_size: [f32; 2],
    /// Pixels per point when the layout was saved.
    pub pixels_per_point: f32,
    /// The docking layout in the crate's own serde form.
    pub dock: serde_json::Value,
    /// The monitor the window was full screen on when the layout was saved.
    #[serde(default)]
    pub fullscreen: Option<FullScreenFile>,
}

/// The whole layout.
#[derive(Clone, Serialize, Deserialize)]
pub struct LayoutFile {
    /// The crate that wrote it; a layout is read back only by the same crate.
    pub crate_name: String,
    pub main: WindowFile,
    pub floats: Vec<WindowFile>,
}

/// Reads the layout file; `None` when there is none yet.
///
/// # Errors
///
/// The file cannot be read or parsed, or another crate wrote it.
pub fn read(path: &Path, kind: CrateKind) -> Result<Option<LayoutFile>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let file: LayoutFile =
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if file.crate_name != kind.name() {
        return Err(format!(
            "{} was written by {}, not {}",
            path.display(),
            file.crate_name,
            kind.name()
        ));
    }
    Ok(Some(file))
}

/// Writes the layout file.
///
/// # Errors
///
/// The layout cannot be serialised or the file cannot be written.
pub fn write(path: &Path, file: &LayoutFile) -> Result<(), String> {
    let text = serde_json::to_string_pretty(file).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}
