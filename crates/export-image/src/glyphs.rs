// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The outlines of words in the bundled fonts.

use kurbo::Affine;
use kurbo::BezPath;
use skrifa::FontRef;
use skrifa::MetadataProvider as _;
use skrifa::instance::LocationRef;
use skrifa::instance::Size;
use skrifa::outline::DrawSettings;
use skrifa::outline::OutlinePen;
use spwk_document_layout::api::TextRun;

/// A bundled font has no outline for a character of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MissingGlyph;

/// The outline of the words of `run` in millimetres on the page.
pub(crate) fn outline(run: &TextRun) -> Result<BezPath, MissingGlyph> {
    let (face, weight) = run.style.font();
    let file = spwk_theme::api::font_file(face, weight);
    let font = FontRef::new(file).map_err(|_unreadable| MissingGlyph)?;
    let location = LocationRef::default();
    let units_per_em = font.metrics(Size::unscaled(), location).units_per_em;
    let scale = run.size / f64::from(units_per_em);
    let characters = font.charmap();
    let widths = font.glyph_metrics(Size::unscaled(), location);
    let outlines = font.outline_glyphs();

    let mut words = BezPath::new();
    let mut pen_position = 0.0;
    for character in run.text.chars() {
        let glyph = characters.map(character).ok_or(MissingGlyph)?;
        let mut pen = Pen(BezPath::new());
        let settings = DrawSettings::unhinted(Size::unscaled(), location);
        let outline = outlines.get(glyph).ok_or(MissingGlyph)?;
        let drawn = outline.draw(settings, &mut pen);
        drawn.map_err(|_broken| MissingGlyph)?;
        words.extend(Affine::translate((pen_position, 0.0)) * pen.0);
        pen_position += f64::from(widths.advance_width(glyph).ok_or(MissingGlyph)?);
    }
    // A font counts upwards, a page downwards.
    let turn = Affine::rotate(-run.turn.radians());
    let place = Affine::translate((run.at.x, run.at.y)) * turn;
    Ok(place * Affine::scale_non_uniform(scale, -scale) * words)
}

/// Takes an outline over from the font.
struct Pen(BezPath);

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((f64::from(x), f64::from(y)));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((f64::from(x), f64::from(y)));
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        let control = (f64::from(cx0), f64::from(cy0));
        self.0.quad_to(control, (f64::from(x), f64::from(y)));
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let first = (f64::from(cx0), f64::from(cy0));
        let second = (f64::from(cx1), f64::from(cy1));
        self.0.curve_to(first, second, (f64::from(x), f64::from(y)));
    }

    fn close(&mut self) {
        self.0.close_path();
    }
}

#[cfg(test)]
mod tests {
    use glam::DVec2;
    use kurbo::Shape as _;
    use spwk_shared_kernel::api::Angle;
    use spwk_theme::api::Colour;
    use spwk_theme::api::PrintText;

    use super::*;

    #[test]
    fn turned_words_run_upwards_from_their_place() {
        let run = |turn| TextRun {
            at: DVec2::new(50.0, 50.0),
            text: "Siding".to_owned(),
            style: PrintText::Label,
            size: 10.0,
            turn,
            colour: Colour::opaque(0, 0, 0),
        };
        let bounds = |turn| outline(&run(turn)).unwrap().bounding_box();
        let level = bounds(Angle::ZERO);
        let upwards = bounds(Angle::QUARTER_TURN);
        assert!((level.width() - upwards.height()).abs() < 1e-6);
        assert!(level.x0 > 50.0 && level.width() > 20.0, "{level:?}");
        assert!(upwards.y1 < 50.0 && upwards.x0 < 50.0, "{upwards:?}");
    }
}
