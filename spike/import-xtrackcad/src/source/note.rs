// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::error::RecordError;
use crate::text::Fields;

use super::shape::InchPoint;

/// The index of the note about the whole layout.
const MAIN_NOTE: &str = "MAIN";

/// What a note leads to.
#[derive(Clone, Debug, PartialEq)]
pub enum NoteTarget {
    /// Nothing; it is only a text.
    None,
    /// A web page, by its address.
    Web(String),
    /// A file, by its path on the computer of its author.
    Document(String),
}

/// A note.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// Where it lies; `None` for the note about the whole layout.
    pub position: Option<InchPoint>,
    /// The text, or the title of what the note leads to.
    pub text: String,
    /// What it leads to.
    pub target: NoteTarget,
}

impl Note {
    /// Reads `index layer 0 0 x y length` and returns the note with its index and layer.
    ///
    /// The text follows on lines of its own, given as `prose`, up to version 11. From version 12 on
    /// the type of the note and two quoted texts follow instead.
    pub(super) fn read(mut fields: Fields, prose: String) -> Result<(u32, u32, Self), RecordError> {
        let fields = &mut fields;
        let name = fields.text("index")?;
        let layer = fields.index("layer")?;
        fields.skip(2);
        let position = InchPoint::read(fields)?;
        fields.skip(1);
        let (text, target) =
            if fields.remaining() > 1 { quoted(fields)? } else { (prose, NoteTarget::None) };
        let position = (name != MAIN_NOTE).then_some(position);
        Ok((name.parse().unwrap_or(0), layer, Self { position, text, target }))
    }
}

/// Reads `type "text" "title"`.
fn quoted(fields: &mut Fields) -> Result<(String, NoteTarget), RecordError> {
    const WEB_LINK: u32 = 1;
    const DOCUMENT: u32 = 2;
    let kind = fields.index("note type")?;
    let text = fields.text("text")?;
    let title = if fields.remaining() > 0 { fields.text("title")? } else { String::new() };
    Ok(match kind {
        WEB_LINK => (title, NoteTarget::Web(text)),
        DOCUMENT => (title, NoteTarget::Document(text)),
        _ => (text, NoteTarget::None),
    })
}
