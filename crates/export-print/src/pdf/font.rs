// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The bundled fonts, embedded with only the glyphs that a document uses.
//!
//! Every character has a code of its own, so that text copied from the file is the text of the
//! document even where two characters look the same. A map leads from the codes to the glyphs
//! (ISO 32000-2 §9.7.4.2).

use std::collections::BTreeMap;

use pdf_writer::Filter;
use pdf_writer::Finish as _;
use pdf_writer::Name;
use pdf_writer::Pdf;
use pdf_writer::Rect;
use pdf_writer::Ref;
use pdf_writer::Str;
use pdf_writer::types::CidFontType;
use pdf_writer::types::FontFlags;
use pdf_writer::types::SystemInfo;
use pdf_writer::types::UnicodeCmap;
use skrifa::FontRef;
use skrifa::GlyphId;
use skrifa::MetadataProvider as _;
use skrifa::instance::LocationRef;
use skrifa::instance::Size;
use skrifa::string::StringId;
use spwk_theme::api::PrintText;
use spwk_theme::api::Typeface;
use spwk_theme::api::Weight;
use subsetter::GlyphRemapper;

use super::PdfError;
use super::compressed;
use super::fingerprint;

/// PDF counts the widths of glyphs in thousandths of the size.
const UNITS_PER_EM: f32 = 1_000.0;
const IDENTITY: SystemInfo<'static> = SystemInfo {
    registry: Str(b"Adobe"),
    ordering: Str(b"Identity"),
    supplement: 0,
};
/// How many letters mark the name of a font of which a file holds a part (ISO 32000-2 §9.9.2).
const TAG_LETTERS: usize = 6;

/// The name by which a page calls the font at `index`.
pub(super) fn resource_name(index: usize) -> String {
    format!("F{index}")
}

/// The fonts of a document in the order in which it first uses them.
#[derive(Default)]
pub(super) struct FontSet(Vec<UsedFont>);

struct UsedFont {
    face: (Typeface, Weight),
    file: &'static [u8],
    font: FontRef<'static>,
    /// The codes of the characters, from 1; 0 is the missing glyph.
    codes: BTreeMap<char, u16>,
    /// The characters in the order of their codes.
    characters: Vec<char>,
}

impl FontSet {
    /// The font for `style` and the codes of `text` in it.
    pub(super) fn encode(
        &mut self,
        style: PrintText,
        text: &str,
    ) -> Result<(usize, Vec<u8>), PdfError> {
        let face = style.font();
        let known = self.0.iter().position(|font| font.face == face);
        let index = known.unwrap_or(self.0.len());
        if known.is_none() {
            self.0.push(UsedFont::new(face)?);
        }
        let font = self.0.get_mut(index).ok_or(PdfError::Font)?;
        let mut codes = Vec::with_capacity(text.len() * size_of::<u16>());
        for character in text.chars() {
            codes.extend(font.code(character)?.to_be_bytes());
        }
        Ok((index, codes))
    }

    /// Writes every font and returns the objects by which pages refer to them.
    pub(super) fn write(&self, pdf: &mut Pdf, next: &mut Ref) -> Result<Vec<Ref>, PdfError> {
        self.0.iter().map(|font| font.write(pdf, next)).collect()
    }
}

impl UsedFont {
    fn new(face: (Typeface, Weight)) -> Result<Self, PdfError> {
        let file = spwk_theme::api::font_file(face.0, face.1);
        Ok(Self {
            face,
            file,
            font: FontRef::new(file).map_err(|_unreadable| PdfError::Font)?,
            codes: BTreeMap::new(),
            characters: Vec::new(),
        })
    }

    fn code(&mut self, character: char) -> Result<u16, PdfError> {
        if let Some(code) = self.codes.get(&character) {
            return Ok(*code);
        }
        self.characters.push(character);
        let code = u16::try_from(self.characters.len()).map_err(|_too_many| PdfError::TooLarge)?;
        self.codes.insert(character, code);
        Ok(code)
    }

    fn write(&self, pdf: &mut Pdf, next: &mut Ref) -> Result<Ref, PdfError> {
        let mut remapper = GlyphRemapper::new();
        let glyph_metrics = self
            .font
            .glyph_metrics(Size::new(UNITS_PER_EM), LocationRef::default());
        let characters = self.font.charmap();
        // Code 0 leads to glyph 0.
        let mut glyph_map = vec![0; size_of::<u16>()];
        let mut widths = Vec::with_capacity(self.characters.len());
        let mut unicode = UnicodeCmap::new(Name(b"Spurwerk"), IDENTITY);
        for (character, code) in self.characters.iter().zip(1_u16..) {
            let glyph = characters.map(*character).ok_or(PdfError::Font)?;
            widths.push(glyph_metrics.advance_width(glyph).ok_or(PdfError::Font)?);
            glyph_map.extend(remapper.remap(number(glyph)?).to_be_bytes());
            unicode.pair(code, *character);
        }
        let program = subsetter::subset(self.file, 0, &remapper);
        let program = program.map_err(|_unreadable| PdfError::Font)?;
        let name = self.name(&program)?;
        let name = Name(name.as_bytes());

        let font = next.bump();
        let descendant = next.bump();
        let descriptor = next.bump();
        let glyphs = next.bump();
        let to_unicode = next.bump();
        let file = next.bump();
        pdf.type0_font(font)
            .base_font(name)
            .encoding_predefined(Name(b"Identity-H"))
            .descendant_font(descendant)
            .to_unicode(to_unicode);
        let mut writer = pdf.cid_font(descendant);
        writer
            .subtype(CidFontType::Type2)
            .base_font(name)
            .system_info(IDENTITY)
            .font_descriptor(descriptor)
            .cid_to_gid_map_stream(glyphs);
        writer.widths().consecutive(1, widths);
        writer.finish();
        self.write_descriptor(pdf, descriptor, name, file)?;
        pdf.stream(glyphs, &compressed(&glyph_map)?)
            .filter(Filter::FlateDecode);
        pdf.cmap(to_unicode, &compressed(&unicode.finish())?)
            .filter(Filter::FlateDecode);
        let length = i32::try_from(program.len()).map_err(|_too_long| PdfError::TooLarge)?;
        pdf.stream(file, &compressed(&program)?)
            .filter(Filter::FlateDecode)
            .pair(Name(b"Length1"), length);
        Ok(font)
    }

    /// The name of the font with letters in front that differ from those of another part of it.
    fn name(&self, program: &[u8]) -> Result<String, PdfError> {
        let names = self.font.localized_strings(StringId::POSTSCRIPT_NAME);
        let name = names.english_or_first().ok_or(PdfError::Font)?;
        let bytes = fingerprint(std::iter::once(program)).into_iter();
        let letters = bytes.map(|byte| char::from(b'A' + byte % 26));
        let tag: String = letters.take(TAG_LETTERS).collect();
        Ok(format!("{tag}+{name}"))
    }

    fn write_descriptor(
        &self,
        pdf: &mut Pdf,
        id: Ref,
        name: Name<'_>,
        file: Ref,
    ) -> Result<(), PdfError> {
        let metrics = self
            .font
            .metrics(Size::new(UNITS_PER_EM), LocationRef::default());
        let bounds = metrics.bounds.ok_or(PdfError::Font)?;
        let mut flags = FontFlags::NON_SYMBOLIC;
        if metrics.is_monospace {
            flags |= FontFlags::FIXED_PITCH;
        }
        let area = Rect::new(bounds.x_min, bounds.y_min, bounds.x_max, bounds.y_max);
        pdf.font_descriptor(id)
            .name(name)
            .flags(flags)
            .bbox(area)
            .italic_angle(metrics.italic_angle)
            .ascent(metrics.ascent)
            .descent(metrics.descent)
            .cap_height(metrics.cap_height.unwrap_or(metrics.ascent))
            .stem_v(stem_width(self.font.attributes().weight.value()))
            .font_file2(file);
        Ok(())
    }
}

/// The width of upright stems, which font files do not state, estimated from the weight.
fn stem_width(weight: f32) -> f32 {
    10.0 + 220.0 * (weight - 50.0) / 900.0
}

fn number(glyph: GlyphId) -> Result<u16, PdfError> {
    u16::try_from(glyph.to_u32()).map_err(|_large_font| PdfError::Font)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters_that_look_the_same_keep_their_own_codes() {
        let mut fonts = FontSet::default();
        let (font, codes) = fonts.encode(PrintText::Body, "a \u{a0}a").unwrap();
        assert_eq!((font, codes), (0, vec![0, 1, 0, 2, 0, 3, 0, 1]));
        let (other, codes) = fonts.encode(PrintText::Number, "a").unwrap();
        assert_eq!((other, codes), (1, vec![0, 1]));
        let (again, _) = fonts.encode(PrintText::Label, "b").unwrap();
        assert_eq!(again, 0);
    }
}
