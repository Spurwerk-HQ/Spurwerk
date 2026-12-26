// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The bundled fonts as egui's font families, one family per face and weight.

use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::FontData;
use eframe::egui::FontDefinitions;
use eframe::egui::FontFamily;
use eframe::egui::FontId;
use eframe::egui::FontTweak;
use spwk_theme::api::PrintText;
use spwk_theme::api::TextStyle;
use spwk_theme::api::Typeface;
use spwk_theme::api::Weight;
use spwk_theme::api::font_file;

const SANS_SEMI_BOLD: &str = "sans-semi-bold";
const MONO_SEMI_BOLD: &str = "mono-semi-bold";

/// A font for characters that the bundled ones lack.
#[derive(Clone, Debug)]
pub struct FallbackFont(Arc<FontData>);

impl FallbackFont {
    /// The font number `index` in the file `content`.
    ///
    /// egui panics when it cannot read a font or an outline is too large, so whoever hands one over
    /// has checked its outlines. The programs that change outlines for small sizes do not run.
    #[must_use]
    pub fn new(content: Vec<u8>, index: u32) -> Self {
        let tweak = FontTweak {
            hinting: Some(false),
            ..FontTweak::default()
        };
        Self(Arc::new(FontData {
            index,
            ..FontData::from_owned(content).tweak(tweak)
        }))
    }
}

/// Lets `context` draw text with the bundled fonts and, for what they lack, with the first of
/// `fallbacks` that has the character.
pub(crate) fn install_fonts(context: &Context, fallbacks: &[FallbackFont]) {
    let mut definitions = FontDefinitions::empty();
    let mut names = Vec::new();
    for (number, FallbackFont(font)) in fallbacks.iter().enumerate() {
        let name = format!("fallback-{number}");
        definitions.font_data.insert(name.clone(), Arc::clone(font));
        names.push(name);
    }
    for face in Typeface::ALL {
        for weight in Weight::ALL {
            let family = family(face, weight);
            let name = family.to_string();
            let file = FontData::from_static(font_file(face, weight));
            definitions.font_data.insert(name.clone(), Arc::new(file));
            let fonts = std::iter::once(name).chain(names.iter().cloned());
            definitions.families.insert(family, fonts.collect());
        }
    }
    context.set_fonts(definitions);
}

/// The font of a text style.
#[must_use]
pub(crate) fn font_id(style: TextStyle) -> FontId {
    FontId::new(style.size.get(), family(style.face, style.weight))
}

/// The font of a text on paper, whose size on the screen is `size` points.
#[must_use]
pub fn print_font(style: PrintText, size: f32) -> FontId {
    let (face, weight) = style.font();
    FontId::new(size, family(face, weight))
}

fn family(face: Typeface, weight: Weight) -> FontFamily {
    match (face, weight) {
        (Typeface::Sans, Weight::Regular) => FontFamily::Proportional,
        (Typeface::Mono, Weight::Regular) => FontFamily::Monospace,
        (Typeface::Sans, Weight::SemiBold) => FontFamily::Name(SANS_SEMI_BOLD.into()),
        (Typeface::Mono, Weight::SemiBold) => FontFamily::Name(MONO_SEMI_BOLD.into()),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use eframe::egui::Color32;
    use spwk_testkit::api::GROWING_LETTER;
    use spwk_testkit::api::growing_font;

    use super::*;

    const SIZE: f32 = 32.0;

    fn context() -> Context {
        let context = Context::default();
        install_fonts(&context, &[]);
        context
    }

    /// The width, the height and the opacity of every pixel of `character` as drawn.
    fn drawing(context: &Context, family: FontFamily, character: char) -> (usize, usize, Vec<u8>) {
        context.fonts_mut(|fonts| {
            let font = FontId::new(SIZE, family);
            let galley = fonts.layout_no_wrap(character.to_string(), font, Color32::WHITE);
            let place = galley.rows[0].glyphs[0].uv_rect;
            let [left, top] = place.min.map(usize::from);
            let [right, bottom] = place.max.map(usize::from);
            let image = fonts.image();
            let pixels = (top..bottom)
                .flat_map(|y| (left..right).map(move |x| (x, y)))
                .map(|(x, y)| image[(x, y)].a())
                .collect();
            (right - left, bottom - top, pixels)
        })
    }

    #[test]
    fn every_face_and_weight_draws_both_languages() {
        let context = context();
        for face in Typeface::ALL {
            for weight in Weight::ALL {
                let font = FontId::new(SIZE, family(face, weight));
                let drawn =
                    context.fonts_mut(|fonts| fonts.has_glyphs(&font, "Aa0ÄÖÜäöüßẞ„“–…°×€"));
                assert!(drawn, "{face:?} {weight:?}");
            }
        }
    }

    #[test]
    fn a_fallback_draws_only_what_the_bundled_fonts_lack() {
        let mono = include_bytes!("../../theme/fonts/NotoSansMono-Regular.ttf");
        let bundled = context();
        let with_fallback = Context::default();
        install_fonts(&with_fallback, &[FallbackFont::new(mono.to_vec(), 0)]);
        // Box drawings are in the monospaced font only.
        let letter = '┼';
        let sans = FontId::new(SIZE, FontFamily::Proportional);
        let has_letter =
            |context: &Context| context.fonts_mut(|fonts| fonts.has_glyph(&sans, letter));
        assert!(!has_letter(&bundled));
        assert!(has_letter(&with_fallback));
        let look = |context| drawing(context, FontFamily::Proportional, 'a');
        assert_eq!(look(&bundled), look(&with_fallback));
    }

    /// A program for small sizes can move the points of a glyph as far as it likes.
    #[test]
    fn a_fallback_runs_no_program_of_its_glyphs() {
        let context = Context::default();
        install_fonts(&context, &[FallbackFont::new(growing_font(), 0)]);
        let (width, height, _) = drawing(&context, FontFamily::Proportional, GROWING_LETTER);
        // The square is half as large as the font.
        let drawn = 1..32;
        assert!(drawn.contains(&width) && drawn.contains(&height));
    }

    #[test]
    fn the_weights_of_a_face_look_different() {
        let context = context();
        for face in Typeface::ALL {
            let [regular, semi_bold] =
                Weight::ALL.map(|weight| drawing(&context, family(face, weight), 'H'));
            assert!(regular != semi_bold, "{face:?}");
        }
    }

    #[test]
    fn similar_characters_in_numbers_look_different() {
        let context = context();
        for weight in Weight::ALL {
            let look = |character| drawing(&context, family(Typeface::Mono, weight), character);
            for (one, other) in [('0', 'O'), ('1', 'l'), ('1', 'I'), ('l', 'I')] {
                assert!(look(one) != look(other), "{weight:?}: {one} and {other}");
            }
        }
    }

    #[test]
    fn every_digit_of_a_number_is_equally_wide() {
        let context = context();
        for weight in Weight::ALL {
            let font = FontId::new(SIZE, family(Typeface::Mono, weight));
            let widths: Vec<_> = context.fonts_mut(|fonts| {
                ('0'..='9')
                    .map(|digit| fonts.glyph_width(&font, digit))
                    .collect()
            });
            let distinct: BTreeSet<_> = widths.iter().map(|width: &f32| width.to_bits()).collect();
            assert_eq!(distinct.len(), 1, "{widths:?}");
        }
    }
}
