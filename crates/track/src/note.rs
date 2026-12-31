// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Notes and the files that belong to them (R-TRK-12).

use std::collections::BTreeSet;

use glam::DVec2;
use spwk_geometry::api::is_place;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::WebAddress;
use spwk_shared_kernel::api::is_plain_line;
use spwk_shared_kernel::api::is_storable_text;

use crate::annotating::redrawn;
use crate::drawing_object::DrawingObject;
use crate::drawing_object::DrawingShape;
use crate::edit::Edit;
use crate::plan::TrackPlan;

/// The most characters of the title of a file.
const LONGEST_TITLE: usize = 200;

/// A note.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// The point.
    pub at: DVec2,
    /// The text.
    pub text: String,
    /// The page that the note leads to.
    pub link: Option<WebAddress>,
    /// The files that belong to the note.
    pub files: Vec<NoteFile>,
}

/// A file that belongs to a note. The Project holds its content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteFile {
    /// The content.
    pub content: ContentHash,
    /// What the user calls it; may be empty.
    pub title: String,
    /// What an image shows, for whoever cannot see it.
    pub alternative: Alternative,
}

/// What stands for an image where it cannot be seen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Alternative {
    /// The user has not said yet.
    #[default]
    Missing,
    /// Nothing, because the image says nothing that the text does not.
    Decorative,
    /// This text, which is not blank.
    Text(String),
}

impl NoteFile {
    /// A file of which only the content is known.
    #[must_use]
    pub const fn new(content: ContentHash) -> Self {
        Self {
            content,
            title: String::new(),
            alternative: Alternative::Missing,
        }
    }

    fn is_valid(&self) -> bool {
        let is_described = match &self.alternative {
            Alternative::Missing | Alternative::Decorative => true,
            Alternative::Text(text) => !text.trim().is_empty() && is_storable_text(text),
        };
        is_described && is_plain_line(&self.title, LONGEST_TITLE)
    }
}

impl Note {
    /// The most files of one note.
    pub const MOST_FILES: usize = 100;

    pub(crate) fn is_valid(&self) -> bool {
        is_place(self.at)
            && is_storable_text(&self.text)
            && self.files.len() <= Self::MOST_FILES
            && self.files.iter().all(NoteFile::is_valid)
    }
}

impl DrawingShape {
    /// The files that belong to the shape, which only a note has.
    #[must_use]
    pub fn files(&self) -> &[NoteFile] {
        match self {
            Self::Note(note) => &note.files,
            Self::Line(_)
            | Self::Dimension(_)
            | Self::Rectangle(_)
            | Self::Ellipse(_)
            | Self::Path(_)
            | Self::Text(_)
            | Self::Marker(_)
            | Self::Group(_) => &[],
        }
    }
}

impl TrackPlan {
    /// The contents of all files that belong to notes. One that several use comes several times.
    pub fn files(&self) -> impl Iterator<Item = ContentHash> {
        let files = self.drawings().flat_map(|drawing| drawing.shape.files());
        files.map(|file| file.content)
    }

    /// The plan with notes that no longer name these files.
    #[must_use]
    pub fn without_files(&self, lost: &BTreeSet<ContentHash>) -> Self {
        let mut edit = Edit::default();
        for drawing in self.drawings() {
            let DrawingShape::Note(note) = &drawing.shape else {
                continue;
            };
            let files = note.files.iter();
            let files: Vec<_> = files
                .filter(|file| !lost.contains(&file.content))
                .cloned()
                .collect();
            if files.len() < note.files.len() {
                let shape = DrawingShape::Note(Note {
                    files,
                    ..note.clone()
                });
                let after = DrawingObject {
                    shape,
                    ..DrawingObject::clone(drawing)
                };
                edit.push(redrawn(drawing, after));
            }
        }
        let mut plan = self.clone();
        plan.apply(&edit);
        plan
    }

    /// The note with one more file, or `None` if there is no such note.
    #[must_use]
    pub fn note_with_file(&self, note: ObjectId, file: NoteFile) -> Option<DrawingShape> {
        let DrawingShape::Note(note) = &self.drawing(note)?.shape else {
            return None;
        };
        let mut note = note.clone();
        note.files.push(file);
        Some(DrawingShape::Note(note))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_a_short_title_and_no_blank_description() {
        let file = NoteFile::new(ContentHash::of(b"signal"));
        let with = |title: &str, alternative| NoteFile {
            title: title.to_owned(),
            alternative,
            ..file.clone()
        };
        let note = |files| {
            DrawingShape::Note(Note {
                at: DVec2::ZERO,
                text: String::new(),
                link: None,
                files,
            })
        };
        assert!(note(vec![file.clone(); Note::MOST_FILES]).is_valid());
        assert!(
            note(vec![with(
                "Signal",
                Alternative::Text("A signal".to_owned())
            )])
            .is_valid()
        );
        for files in [
            vec![file.clone(); Note::MOST_FILES + 1],
            vec![with(
                &"a".repeat(LONGEST_TITLE + 1),
                Alternative::Decorative,
            )],
            vec![with("", Alternative::Text(" ".to_owned()))],
            vec![with("two\nlines", Alternative::Decorative)],
            vec![with("gnp.\u{202e}", Alternative::Decorative)],
        ] {
            assert!(!note(files).is_valid());
        }
    }
}
