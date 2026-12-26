// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The bundled fonts as egui's font families, one family per face and weight.

use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::FontData;
use eframe::egui::FontDefinitions;
use eframe::egui::FontFamily;
use eframe::egui::FontId;
use spwk_theme::api::PrintText;
use spwk_theme::api::TextStyle;
use spwk_theme::api::Typeface;
use spwk_theme::api::Weight;
use spwk_theme::api::font_file;

const SANS_SEMI_BOLD: &str = "sans-semi-bold";
const MONO_SEMI_BOLD: &str = "mono-semi-bold";

/// Lets `context` draw text, with the bundled fonts only.
pub(crate) fn install_fonts(context: &Context) {
    let mut definitions = FontDefinitions::empty();
    for face in Typeface::ALL {
        for weight in Weight::ALL {
            let family = family(face, weight);
            let name = family.to_string();
            let file = FontData::from_static(font_file(face, weight));
            definitions.font_data.insert(name.clone(), Arc::new(file));
            definitions.families.insert(family, vec![name]);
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

    use super::*;

    const SIZE: f32 = 32.0;

    fn context() -> Context {
        let context = Context::default();
        install_fonts(&context);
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
