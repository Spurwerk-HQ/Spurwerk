// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How wide words are, and how they break into lines.

use skrifa::FontRef;
use skrifa::GlyphId;
use skrifa::MetadataProvider as _;
use skrifa::charmap::Charmap;
use skrifa::instance::LocationRef;
use skrifa::instance::Size;
use skrifa::metrics::GlyphMetrics;
use spwk_theme::api::PrintText;
use spwk_theme::api::Typeface;
use spwk_theme::api::Weight;

use crate::layout::LayoutError;

pub(crate) const MILLIMETRES_PER_POINT: f64 = 25.4 / 72.0;

/// What stands for a character that the bundled fonts do not have.
const REPLACEMENT: char = '\u{fffd}';

/// The fonts of the print style.
pub(crate) struct Fonts {
    sans: Font,
    strong: Font,
    mono: Font,
}

struct Font {
    characters: Charmap<'static>,
    glyphs: GlyphMetrics<'static>,
    units_per_em: f64,
}

impl Font {
    fn new(face: Typeface, weight: Weight) -> Result<Self, LayoutError> {
        let file = spwk_theme::api::font_file(face, weight);
        let font = FontRef::new(file).map_err(|_unreadable| LayoutError::Font)?;
        let metrics = font.metrics(Size::unscaled(), LocationRef::default());
        Ok(Self {
            characters: font.charmap(),
            glyphs: font.glyph_metrics(Size::unscaled(), LocationRef::default()),
            units_per_em: f64::from(metrics.units_per_em),
        })
    }

    fn glyph(&self, character: char) -> Option<GlyphId> {
        self.characters.map(character)
    }

    /// The width of `character` as a share of the size of the font.
    fn width(&self, character: char) -> f64 {
        let width = self.glyph(character);
        let width = width.and_then(|glyph| self.glyphs.advance_width(glyph));
        f64::from(width.unwrap_or_default()) / self.units_per_em
    }
}

impl Fonts {
    pub(crate) fn bundled() -> Result<Self, LayoutError> {
        Ok(Self {
            sans: Font::new(Typeface::Sans, Weight::Regular)?,
            strong: Font::new(Typeface::Sans, Weight::SemiBold)?,
            mono: Font::new(Typeface::Mono, Weight::Regular)?,
        })
    }

    const fn font(&self, style: PrintText) -> &Font {
        match style.font() {
            (Typeface::Sans, Weight::Regular) => &self.sans,
            (Typeface::Sans, Weight::SemiBold) => &self.strong,
            (Typeface::Mono, _) => &self.mono,
        }
    }

    /// `text` on one line with only characters that the font has.
    pub(crate) fn drawable(&self, text: &str, style: PrintText) -> String {
        let font = self.font(style);
        let characters = text.chars().map(|character| {
            if character.is_whitespace() && character != '\u{a0}' {
                ' '
            } else if font
                .glyph(character)
                .is_some_and(|glyph| glyph != GlyphId::NOTDEF)
            {
                character
            } else {
                REPLACEMENT
            }
        });
        characters.collect()
    }

    /// The width of `text` in millimetres.
    pub(crate) fn width(&self, text: &str, style: PrintText) -> f64 {
        let font = self.font(style);
        let shares: f64 = text.chars().map(|character| font.width(character)).sum();
        shares * size(style)
    }

    /// Breaks `text` into drawable lines no wider than `width` millimetres, at spaces where it can.
    /// Such a space stays at the end of its line, so that who reads the lines finds both words.
    pub(crate) fn lines(&self, text: &str, style: PrintText, width: f64) -> Vec<String> {
        let text = self.drawable(text, style);
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in text.split(' ').filter(|word| !word.is_empty()) {
            let is_first = line.is_empty();
            let space = if is_first { "" } else { " " };
            let longer = format!("{line}{space}{word}");
            if self.width(&longer, style) <= width {
                line = longer;
                continue;
            }
            if !is_first {
                line.push(' ');
                lines.push(std::mem::take(&mut line));
            }
            line = self.break_word(word, style, width, &mut lines);
        }
        if !line.is_empty() || lines.is_empty() {
            lines.push(line);
        }
        lines
    }

    /// Adds full lines of a word that is too long for one; returns the rest.
    fn break_word(
        &self,
        word: &str,
        style: PrintText,
        width: f64,
        lines: &mut Vec<String>,
    ) -> String {
        let mut line = String::new();
        let mut used = 0.0;
        for character in word.chars() {
            let own = self.font(style).width(character) * size(style);
            if used + own > width && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
                used = 0.0;
            }
            line.push(character);
            used += own;
        }
        line
    }

    /// `text` on one line of at most `width` millimetres, cut with "…" where it is longer.
    pub(crate) fn cut(&self, text: &str, style: PrintText, width: f64) -> String {
        let mut text = self.drawable(text, style);
        if self.width(&text, style) <= width {
            return text;
        }
        while text.pop().is_some() {
            let cut = format!("{}…", text.trim_end());
            if self.width(&cut, style) <= width {
                return cut;
            }
        }
        text
    }
}

/// The size of the font in millimetres.
pub(crate) const fn size(style: PrintText) -> f64 {
    style.points() * MILLIMETRES_PER_POINT
}

/// The distance between two baselines in millimetres.
pub(crate) const fn line_height(style: PrintText) -> f64 {
    size(style) * style.line_height()
}

/// How far the baseline lies below the top of its line in millimetres.
pub(crate) const fn baseline(style: PrintText) -> f64 {
    size(style) * 1.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_keep_to_their_width_and_lose_no_word() {
        let fonts = Fonts::bundled().unwrap();
        let text = "Straight track\tand Donaudampfschifffahrtsgesellschaftskapitän of it";
        let style = PrintText::Body;
        for width in [15.0, 30.0, 60.0] {
            let lines = fonts.lines(text, style, width);
            for line in &lines {
                assert!(fonts.width(line.trim_end(), style) <= width, "{line}");
            }
            assert_eq!(lines.concat(), text.replace('\t', " "));
        }
        assert_eq!(fonts.lines("", style, 10.0), [""]);
    }

    #[test]
    fn a_character_without_a_glyph_is_replaced() {
        let fonts = Fonts::bundled().unwrap();
        assert_eq!(
            fonts.drawable("Ä\u{1f682}\n1", PrintText::Body),
            "Ä\u{fffd} 1"
        );
        for style in [PrintText::Body, PrintText::Heading, PrintText::Number] {
            assert!(fonts.font(style).glyph(REPLACEMENT).is_some());
        }
    }

    #[test]
    fn a_long_line_is_cut_with_a_mark() {
        let fonts = Fonts::bundled().unwrap();
        let style = PrintText::Label;
        assert_eq!(fonts.cut("Harbour", style, 50.0), "Harbour");
        let cut = fonts.cut("The harbour of the old town", style, 20.0);
        assert!(
            cut.ends_with('…') && fonts.width(&cut, style) <= 20.0,
            "{cut}"
        );
    }
}
