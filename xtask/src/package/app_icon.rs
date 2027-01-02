// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The app icon as images, drawn from its master in `branding/` (O-77).

use std::fs;
use std::io;
use std::path::Path;

use png::BitDepth;
use png::ColorType;
use png::Encoder;
use png::EncodingError;
use resvg::render;
use resvg::tiny_skia::Pixmap;
use resvg::tiny_skia::PremultipliedColorU8;
use resvg::tiny_skia::Transform;
use resvg::usvg;
use resvg::usvg::Options;
use resvg::usvg::Resolvers;

use crate::repository::Repository;

/// The master, a square.
pub(super) const MASTER: &str = "branding/spurwerk-app-icon.svg";

/// Why the icon could not be drawn.
#[derive(Debug, thiserror::Error)]
pub(crate) enum IconError {
    #[error("the app icon could not be read: {0}")]
    File(#[from] io::Error),
    #[error("the app icon is no usable SVG: {0}")]
    Source(#[from] usvg::Error),
    #[error("the app icon cannot have a side of {0} pixels")]
    Size(u16),
    #[error("the app icon could not be written as PNG: {0}")]
    Png(#[from] EncodingError),
}

/// The master of the app icon, ready to be drawn in any size.
#[derive(Debug)]
pub(super) struct AppIcon(usvg::Tree);

impl AppIcon {
    pub(super) fn load(repository: &Repository) -> Result<Self, IconError> {
        Self::read(&repository.root().join(MASTER))
    }

    fn read(path: &Path) -> Result<Self, IconError> {
        let source = fs::read(path)?;
        Ok(Self(usvg::Tree::from_data(
            &source,
            &Options::default(),
            &Resolvers::default(),
        )?))
    }

    /// Draws the icon as a PNG with a side of `side` pixels.
    pub(super) fn png(&self, side: u16) -> Result<Vec<u8>, IconError> {
        let mut image =
            Pixmap::new(u32::from(side), u32::from(side)).ok_or(IconError::Size(side))?;
        let master = self.0.size();
        let scale = Transform::from_scale(
            f32::from(side) / master.width(),
            f32::from(side) / master.height(),
        );
        render(&self.0, scale, &mut image.as_mut());
        // PNG stores colours that are not multiplied by their opacity.
        let pixels: Vec<u8> = image
            .pixels()
            .iter()
            .map(PremultipliedColorU8::demultiply)
            .flat_map(|colour| [colour.red(), colour.green(), colour.blue(), colour.alpha()])
            .collect();
        encode(side, &pixels)
    }
}

fn encode(side: u16, pixels: &[u8]) -> Result<Vec<u8>, IconError> {
    let mut content = Vec::new();
    let mut encoder = Encoder::new(&mut content, u32::from(side), u32::from(side));
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    writer.finish()?;
    Ok(content)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use png::Decoder;

    use super::*;

    #[test]
    fn the_icon_fills_the_image_but_not_its_corners() {
        let side = 64;
        let content = AppIcon::load(&Repository::of_this_crate())
            .unwrap()
            .png(side)
            .unwrap();
        let mut reader = Decoder::new(Cursor::new(content)).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!((info.width, info.height), (64, 64));
        let opacity = |x: usize, y: usize| pixels[(y * 64 + x) * 4 + 3];
        assert_eq!(opacity(0, 0), 0);
        assert_eq!(opacity(32, 0), u8::MAX);
        assert_eq!(opacity(32, 32), u8::MAX);
    }
}
