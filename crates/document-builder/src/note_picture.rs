// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The user's images that belong to notes (ADR-0013 rule 10).

use glam::DVec2;
use spwk_attachment::api::Attachment;
use spwk_document::api::Alternative;
use spwk_document::api::Argument;
use spwk_document::api::Figure;
use spwk_document::api::FigureContent;
use spwk_document::api::PageFormat;
use spwk_document::api::Picture;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Alternative as Said;
use spwk_track::api::NoteFile;

use crate::plan_document::PlanNotes;
use crate::shown_plan::ShownPlan;

/// The share of the height of a page that an image takes at most, so that two find room.
const LARGEST_SHARE: f64 = 0.4;

/// An image that belongs to a note on a plan with [`PlanNotes::WithPictures`].
#[derive(Clone, Debug, PartialEq)]
pub struct NotePicture<'a> {
    /// The note.
    pub note: ObjectId,
    /// The number of the note on the plan.
    pub number: usize,
    /// The place of the image among the files of the note.
    pub place: usize,
    /// The place of the image among the figures of the document.
    pub figure: usize,
    /// What the user says about it.
    pub file: &'a NoteFile,
    attachment: &'a Attachment,
}

/// The images on a plan of `project`, in the order in which it shows them.
#[must_use]
pub fn note_pictures(project: &Project) -> Vec<NotePicture<'_>> {
    let shown = ShownPlan::of(project, PlanNotes::WithPictures);
    shown.map_or_else(Vec::new, |shown| NotePicture::of(project, &shown).collect())
}

impl<'a> NotePicture<'a> {
    pub(crate) fn of(project: &'a Project, shown: &ShownPlan<'a>) -> impl Iterator<Item = Self> {
        let notes = (1..).zip(&shown.notes);
        let files = notes.flat_map(|(number, (note, content))| {
            let files = content.files.iter().enumerate();
            files.map(move |(place, file)| (number, *note, place, file))
        });
        let images = files.filter_map(|(number, note, place, file)| {
            let attachment = project.attachment(file.content)?;
            attachment.image()?;
            Some((number, note, place, file, attachment))
        });
        // The plan itself is the first figure.
        (1..).zip(images).map(|(figure, image)| {
            let (number, note, place, file, attachment) = image;
            Self {
                note,
                number,
                place,
                figure,
                file,
                attachment,
            }
        })
    }

    /// What stands above the image.
    #[must_use]
    pub fn caption(&self) -> Text {
        let mut arguments = vec![("number", Argument::Count(self.number))];
        if self.file.title.is_empty() {
            return Text::Message(MessageId::new("print-picture"), arguments);
        }
        arguments.push(("title", Argument::Text(self.file.title.clone())));
        Text::Message(MessageId::new("print-picture-with-title"), arguments)
    }

    pub(crate) fn figure(&self, page: PageFormat) -> Option<Figure> {
        let page = page.content_size();
        let room = DVec2 {
            y: page.y * LARGEST_SHARE,
            ..page
        };
        let picture = Picture::fitting(self.attachment.clone(), room)?;
        let alternative = match &self.file.alternative {
            Said::Missing => Alternative::Missing,
            Said::Decorative => Alternative::Decorative,
            Said::Text(text) => Alternative::Text(Text::Plain(text.clone())),
        };
        Some(Figure {
            content: FigureContent::Picture(picture),
            caption: Some(self.caption()),
            alternative,
        })
    }
}
