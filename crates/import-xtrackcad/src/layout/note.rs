// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The notes of a layout file.

use glam::DVec2;
use spwk_shared_kernel::api::WebAddress;
use spwk_track::api::DrawingShape;
use spwk_track::api::Note;

use super::record::Record;
use crate::track_body;
use crate::words::Words;

/// What stands in place of a number in the note about the whole layout.
const ABOUT_THE_LAYOUT: &str = "MAIN";
/// The type of a note with a web address.
const WEB: u32 = 1;
/// The type of a note with the path of a document.
const DOCUMENT: u32 = 2;

/// A note of the file.
#[derive(Debug)]
pub(super) struct NoteRecord {
    /// The number of its layer in the file.
    pub(super) layer: u32,
    /// `None` if the note says nothing.
    pub(super) shape: Option<DrawingShape>,
    /// The name of the document that belongs to it.
    pub(super) document: Option<String>,
}

/// What a note says.
#[derive(Debug, Default)]
struct Content {
    text: String,
    link: Option<WebAddress>,
    document: Option<String>,
}

impl NoteRecord {
    /// Reads a record with a note; `None` if it is damaged. The note about the whole layout has no
    /// place, so it comes to the origin.
    pub(super) fn read(record: &Record<'_>) -> Option<Self> {
        let mut words = record.head;
        let number = words.word()?;
        let layer = words.index()?;
        let mut at = DVec2::ZERO;
        if number != ABOUT_THE_LAYOUT {
            number.parse::<u32>().ok()?;
            let _unused: [f64; 2] = words.numbers()?;
            at = track_body::point_of(&mut words, true)?;
        }
        let content = if let Some((kind, mut texts)) = quoted_texts(words) {
            Content::quoted(kind, &mut texts)?
        } else {
            Content {
                text: record.body.join("\n").trim().to_owned(),
                ..Content::default()
            }
        };
        let is_empty = content.text.is_empty() && content.link.is_none();
        let shape = DrawingShape::Note(Note {
            at,
            text: content.text,
            link: content.link,
            files: Vec::new(),
        });
        let is_whole = record.is_whole && shape.is_valid();
        is_whole.then_some(Self {
            layer,
            shape: (!is_empty).then_some(shape),
            document: content.document,
        })
    }
}

impl Content {
    /// Reads `"text" "title"` of a note of this kind.
    fn quoted(kind: u32, words: &mut Words<'_>) -> Option<Self> {
        let text = words.escaped_text()?;
        let title = words.escaped_text().unwrap_or_default();
        Some(match kind {
            WEB => match WebAddress::parse(&text) {
                Some(link) => Self {
                    text: title,
                    link: Some(link),
                    document: None,
                },
                None => Self {
                    text: lines(&title, &text),
                    ..Self::default()
                },
            },
            DOCUMENT => {
                let name = file_name(&text);
                Self {
                    text: lines(&title, name),
                    link: None,
                    document: (!name.is_empty()).then(|| name.to_owned()),
                }
            }
            _ => Self {
                text,
                ..Self::default()
            },
        })
    }
}

/// The type of the note and the quoted texts behind it, which older files do not have.
fn quoted_texts(mut words: Words<'_>) -> Option<(u32, Words<'_>)> {
    let mut kind = 0;
    while !words.is_at_text() {
        kind = words.word()?.parse().ok()?;
    }
    Some((kind, words))
}

/// The two texts on lines of their own, unless one says nothing new.
fn lines(title: &str, text: &str) -> String {
    let title = title.trim();
    if title.is_empty() || title == text {
        text.to_owned()
    } else {
        format!("{title}\n{text}")
    }
}

/// The last part of a path of any platform.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or_default().trim()
}
