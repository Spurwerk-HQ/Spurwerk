// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Screenshots of the window through `Context::request_screenshot`, saved as PNG.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, ColorImage};

type Shot = (PathBuf, Arc<ColorImage>);

/// One screenshot in flight at a time; the image arrives through a channel.
pub struct Capture {
    tx: Sender<Shot>,
    rx: Receiver<Shot>,
    pending: bool,
}

impl Capture {
    /// Creates an idle capture.
    pub fn new() -> Self {
        let (tx, rx) = channel();
        Self {
            tx,
            rx,
            pending: false,
        }
    }

    /// Whether a screenshot was requested and has not arrived yet.
    pub fn pending(&self) -> bool {
        self.pending
    }

    /// Requests a screenshot of the next frame, to be saved at `path`.
    pub fn request(&mut self, ctx: &egui::Context, path: PathBuf) {
        let tx = self.tx.clone();
        let repaint = ctx.clone();
        ctx.request_screenshot(move |image| {
            let _ = tx.send((path, image));
            repaint.request_repaint();
        });
        self.pending = true;
    }

    /// Saves an arrived screenshot and returns where, or why it failed.
    pub fn poll(&mut self) -> Option<Result<PathBuf, String>> {
        let (path, image) = self.rx.try_recv().ok()?;
        self.pending = false;
        Some(save(&path, &image).map(|()| path))
    }
}

fn save(path: &Path, image: &ColorImage) -> Result<(), String> {
    // The window is opaque; alpha is dropped so that viewers show the pixels as rendered.
    let bytes: Vec<u8> = image
        .pixels()
        .iter()
        .flat_map(|p| [p.r(), p.g(), p.b()])
        .collect();
    let w = u32::try_from(image.width()).map_err(|e| e.to_string())?;
    let h = u32::try_from(image.height()).map_err(|e| e.to_string())?;
    image::save_buffer(path, &bytes, w, h, image::ColorType::Rgb8).map_err(|e| e.to_string())
}
