// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fonts from others, which have to be sound before the program draws with them.

use std::time::Duration;
use std::time::Instant;

use skrifa::FontRef;
use skrifa::GlyphId;
use skrifa::MetadataProvider;
use skrifa::instance::LocationRef;
use skrifa::instance::Size;
use skrifa::outline::DrawSettings;
use skrifa::outline::OutlinePen;

/// The largest distance of an outline from the origin of its glyph, in font sizes. Whoever draws
/// a glyph needs memory for its whole area.
const MAX_REACH: f32 = 16.0;

/// The longest time to look through a font. A glyph can have many steps that draw nothing, so their
/// number is no measure. The largest fonts for Chinese take a fraction of a second.
const MOST_TIME: Duration = Duration::from_secs(5);

/// A font whose glyphs can be drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackFont {
    /// The file.
    pub content: Vec<u8>,
    /// Which of the fonts in the file it is.
    pub index: u32,
}

/// The distance of the farthest point of an outline from the origin.
#[derive(Default)]
struct Reach(f32);

impl Reach {
    fn see(&mut self, x: f32, y: f32) {
        // A coordinate that is no number counts as endless.
        let distance = x.abs().max(y.abs());
        self.0 = if distance.is_finite() && !x.is_nan() && !y.is_nan() {
            self.0.max(distance)
        } else {
            f32::INFINITY
        };
    }
}

impl OutlinePen for Reach {
    fn move_to(&mut self, x: f32, y: f32) {
        self.see(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.see(x, y);
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.see(cx0, cy0);
        self.see(x, y);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.see(cx0, cy0);
        self.see(cx1, cy1);
        self.see(x, y);
    }

    fn close(&mut self) {}
}

/// Takes the font number `index` of the file `content` if the program can draw with it.
#[must_use]
pub fn check_font(content: Vec<u8>, index: u32) -> Option<PackFont> {
    let is_sound =
        FontRef::from_index(&content, index).is_ok_and(|font| can_draw(&font, MOST_TIME));
    is_sound.then_some(PackFont { content, index })
}

/// Whether the font has characters and every outline is of a reasonable size, as far as `time` allows
/// to look at them all.
fn can_draw(font: &FontRef<'_>, time: Duration) -> bool {
    let start = Instant::now();
    let metrics = font.metrics(Size::new(1.0), LocationRef::default());
    let lengths = [metrics.ascent, metrics.descent, metrics.leading];
    let is_measured = metrics.units_per_em > 0
        && lengths
            .iter()
            .all(|length| length.is_finite() && length.abs() <= MAX_REACH);
    let has_characters = font.charmap().mappings().next().is_some();
    let outlines = font.outline_glyphs();
    let is_small = |glyph| {
        let Some(outline) = outlines.get(GlyphId::new(glyph)) else {
            return true;
        };
        let mut reach = Reach::default();
        let settings = DrawSettings::unhinted(Size::new(1.0), LocationRef::default());
        // A glyph that cannot be drawn stays empty.
        outline.draw(settings, &mut reach).is_err() || reach.0 <= MAX_REACH
    };
    let mut glyphs = 0..metrics.glyph_count;
    is_measured && has_characters && glyphs.all(|glyph| start.elapsed() < time && is_small(glyph))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONT: &[u8] = include_bytes!("../../theme/fonts/NotoSansMono-Regular.ttf");

    /// The place of the table `tag` in the font.
    fn table(font: &[u8], tag: [u8; 4]) -> usize {
        let directory = font[12..].chunks(16);
        let entry = directory.into_iter().find(|entry| entry[..4] == tag);
        let offset = entry.unwrap()[8..12].try_into().unwrap();
        usize::try_from(u32::from_be_bytes(offset)).unwrap()
    }

    #[test]
    fn a_sound_font_is_taken() {
        let font = check_font(FONT.to_vec(), 0).unwrap();
        assert!(font.content == FONT);
        assert_eq!(check_font(FONT.to_vec(), 1), None);
    }

    #[test]
    fn a_font_with_endless_glyphs_is_refused() {
        let mut font = FONT.to_vec();
        // The units per font size stand 18 bytes behind the start of `head`. With the smallest
        // number of them, every glyph grows beyond all bounds.
        let units = table(&font, *b"head") + 18;
        font[units..units + 2].copy_from_slice(&16_u16.to_be_bytes());
        assert_eq!(check_font(font, 0), None);
    }

    #[test]
    fn a_font_that_takes_too_long_is_refused() {
        let font = FontRef::from_index(FONT, 0).unwrap();
        assert!(can_draw(&font, MOST_TIME));
        assert!(!can_draw(&font, Duration::ZERO));
    }

    #[test]
    fn something_else_is_no_font() {
        assert_eq!(check_font(Vec::new(), 0), None);
        assert_eq!(check_font(FONT[..1000].to_vec(), 0), None);
    }
}
