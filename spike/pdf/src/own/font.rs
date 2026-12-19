// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A TrueType font embedded whole as a Type 0 font with a CIDFontType2 descendant.
//!
//! Text is encoded with `Identity-H`, so each code is the glyph ID as two big-endian bytes, and
//! `CIDToGIDMap` is `Identity` (ISO 32000-2 §9.7.4.2, §9.7.5.2).

use std::collections::BTreeMap;

use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap};
use pdf_writer::{Finish, Name, Pdf, Rect, Ref, Str};

/// Glyph space units per text space unit in PDF font metrics.
const PDF_UNITS_PER_EM: f32 = 1000.0;

/// Object numbers of the font's five objects.
pub struct FontRefs {
    pub type0: Ref,
    pub cid: Ref,
    pub descriptor: Ref,
    pub file: Ref,
    pub cmap: Ref,
}

/// A font being used on a page: it records every glyph it encoded for widths and `ToUnicode`.
pub struct EmbeddedFont<'a> {
    data: &'a [u8],
    face: ttf_parser::Face<'a>,
    used: BTreeMap<u16, char>,
}

impl<'a> EmbeddedFont<'a> {
    /// Parses the font.
    ///
    /// # Errors
    ///
    /// Returns a message when the font cannot be parsed or forbids embedding.
    pub fn new(data: &'a [u8]) -> Result<Self, String> {
        let face = ttf_parser::Face::parse(data, 0).map_err(|e| e.to_string())?;
        if face.permissions() == Some(ttf_parser::Permissions::Restricted) {
            return Err("the font's fsType forbids embedding".to_owned());
        }
        Ok(Self { data, face, used: BTreeMap::new() })
    }

    /// Encodes `text` as two-byte glyph IDs.
    ///
    /// # Errors
    ///
    /// Returns a message for a character the font has no glyph for; `.notdef` is never written.
    pub fn encode(&mut self, text: &str) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::with_capacity(text.len() * 2);
        for ch in text.chars() {
            let gid = self.face.glyph_index(ch).ok_or(format!("no glyph for {ch:?}"))?.0;
            self.used.insert(gid, ch);
            bytes.extend_from_slice(&gid.to_be_bytes());
        }
        Ok(bytes)
    }

    /// Writes the font's objects.
    pub fn write(&self, pdf: &mut Pdf, refs: &FontRefs) {
        let scale = PDF_UNITS_PER_EM / f32::from(self.face.units_per_em());
        let base_name = self.postscript_name();
        let name = Name(base_name.as_bytes());
        let system_info =
            SystemInfo { registry: Str(b"Adobe"), ordering: Str(b"Identity"), supplement: 0 };

        pdf.type0_font(refs.type0)
            .base_font(name)
            .encoding_predefined(Name(b"Identity-H"))
            .descendant_font(refs.cid)
            .to_unicode(refs.cmap);

        let mut cid = pdf.cid_font(refs.cid);
        cid.subtype(CidFontType::Type2)
            .base_font(name)
            .system_info(system_info)
            .font_descriptor(refs.descriptor)
            .cid_to_gid_map_predefined(Name(b"Identity"));
        let mut widths = cid.widths();
        for &gid in self.used.keys() {
            let advance = self.face.glyph_hor_advance(ttf_parser::GlyphId(gid)).unwrap_or(0);
            widths.consecutive(gid, [f32::from(advance) * scale]);
        }
        widths.finish();
        cid.finish();

        let bbox = self.face.global_bounding_box();
        pdf.font_descriptor(refs.descriptor)
            .name(name)
            .flags(FontFlags::NON_SYMBOLIC)
            .bbox(Rect::new(
                f32::from(bbox.x_min) * scale,
                f32::from(bbox.y_min) * scale,
                f32::from(bbox.x_max) * scale,
                f32::from(bbox.y_max) * scale,
            ))
            .italic_angle(self.face.italic_angle())
            .ascent(f32::from(self.face.ascender()) * scale)
            .descent(f32::from(self.face.descender()) * scale)
            .cap_height(f32::from(self.face.capital_height().unwrap_or(0)) * scale)
            .stem_v(stem_v(self.face.weight().to_number()))
            .font_file2(refs.file);

        let length = i32::try_from(self.data.len()).unwrap_or(i32::MAX);
        pdf.stream(refs.file, self.data).pair(Name(b"Length1"), length);

        let mut cmap = UnicodeCmap::new(Name(b"Custom"), system_info);
        for (&gid, &ch) in &self.used {
            cmap.pair(gid, ch);
        }
        pdf.cmap(refs.cmap, &cmap.finish());
    }

    fn postscript_name(&self) -> String {
        self.face
            .names()
            .into_iter()
            .find(|n| n.name_id == ttf_parser::name_id::POST_SCRIPT_NAME)
            .and_then(|n| n.to_string())
            .unwrap_or_else(|| "Unnamed".to_owned())
    }
}

/// Estimates the dominant vertical stem width from the OS/2 weight class, as PDF writers commonly do.
fn stem_v(weight: u16) -> f32 {
    10.0 + 220.0 * (f32::from(weight) - 50.0) / 900.0
}
