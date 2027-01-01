// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The track plan to scale (R-IO-5, R-IO-12).

use spwk_document::api::Alternative;
use spwk_document::api::Argument;
use spwk_document::api::Block;
use spwk_document::api::Document;
use spwk_document::api::Figure;
use spwk_document::api::FigureContent;
use spwk_document::api::Ink;
use spwk_document::api::List;
use spwk_document::api::ListKind;
use spwk_document::api::PageFormat;
use spwk_document::api::Section;
use spwk_document::api::Text;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Colour;
use spwk_track::api::Layer;
use spwk_track::api::Note;

use crate::note_picture::NotePicture;
use crate::plan_drawing;
use crate::plan_parts;
use crate::plan_scale::Sheets;
use crate::plan_scale::sheets;
use crate::request::DocumentRequest;
use crate::room::NoRoom;
use crate::room::Room;
use crate::shown_plan::ShownPlan;

/// How a plan is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanOptions {
    /// The scale of the plan.
    pub scale: Scale,
    /// What it shows and how.
    pub style: PlanStyle,
}

/// What a plan shows and how, whatever its scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PlanStyle {
    /// Whether layers have their colours.
    pub colours: PlanColours,
    /// Whether the notes are listed.
    pub notes: PlanNotes,
}

/// Whether a plan has the notes of the user.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlanNotes {
    /// Each has a number on the plan and its text in a list below, which may need more pages. The
    /// images that belong to the notes follow the list.
    #[default]
    WithPictures,
    /// Each has its number and its text, but no image.
    Listed,
    /// None, for a file that holds one page.
    LeftOut,
}

/// Whether the track of a layer has the colour that the user gave it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlanColours {
    /// Each layer in its colour.
    #[default]
    Layers,
    /// All in black, for a printer without colour.
    Black,
}

impl PlanColours {
    /// The ink for what has this colour of its own.
    pub(crate) const fn own(self, colour: Colour) -> Ink {
        match self {
            Self::Layers => Ink::Own(colour.0),
            Self::Black => Ink::Primary,
        }
    }

    pub(crate) fn ink(self, layer: &Layer) -> Ink {
        match (self, layer.colour) {
            (Self::Layers, Some(colour)) => Ink::Layer(colour.0),
            (Self::Layers, None) | (Self::Black, _) => Ink::Primary,
        }
    }
}

/// The visible track and drawing objects of `project` to scale, with their dimensions, a grid, a
/// legend and the notes. A plan that is larger than its page is split into the parts that
/// [`plan_scales`](crate::plan_scale::plan_scales) counts, after an overview of them. `None` if it
/// takes more parts than that offers, or more lines than a document holds.
#[must_use]
pub fn track_plan(
    project: &Project,
    request: &DocumentRequest,
    options: PlanOptions,
) -> Option<Document> {
    let kind = MessageId::new("print-track-plan").into();
    let Some(shown) = ShownPlan::of(project, options.style.notes) else {
        let empty = Block::Paragraph(MessageId::new("print-plan-empty").into());
        return Some(request.document(project, kind, None, vec![empty]));
    };
    let blocks = match sheets(project, &shown, request.page, options)? {
        Sheets::Parts(tiles) => plan_parts::blocks(project, &shown, request.page, options, &tiles),
        Sheets::One => whole(project, &shown, request.page, options),
    };
    let mut blocks = blocks.ok()?;
    if !shown.notes.is_empty() {
        let texts = shown.notes.iter().map(|shown| note_text(shown.note));
        let mut content = vec![Block::List(List {
            kind: ListKind::Numbered,
            items: texts.collect(),
        })];
        if options.style.notes == PlanNotes::WithPictures {
            let pictures = NotePicture::of(project, &shown);
            let figures = pictures.filter_map(|picture| picture.figure(request.page));
            content.extend(figures.map(Block::Figure));
        }
        blocks.push(Block::Section(Section {
            heading: MessageId::new("print-notes").into(),
            blocks: content,
        }));
    }
    Some(request.document(project, kind, Some(options.scale), blocks))
}

/// The plan on one page with its legend.
fn whole(
    project: &Project,
    shown: &ShownPlan<'_>,
    page: PageFormat,
    options: PlanOptions,
) -> Result<Vec<Block>, NoRoom> {
    let room = &mut Room::for_plan();
    let (drawing, _) = plan_drawing::draw(project, shown, page, options, room)?;
    let figure = Figure {
        content: FigureContent::Drawing(drawing),
        caption: None,
        alternative: Alternative::Text(alternative(shown, options.scale)),
    };
    let legend = shown.legend(project, options);
    Ok(vec![Block::Figure(figure), Block::Legend(legend)])
}

/// What stands for the drawing, with the words that are written on it.
pub(crate) fn alternative(shown: &ShownPlan<'_>, scale: Scale) -> Text {
    let size = shown.bounds(scale).size();
    let mut arguments = vec![
        ("count", Argument::Count(shown.piece_count())),
        ("width", length(size.x)),
        ("height", length(size.y)),
    ];
    let words = shown.words();
    if words.is_empty() {
        return Text::Message(MessageId::new("print-plan-alternative"), arguments);
    }
    arguments.push(("texts", Argument::Text(words.join("; "))));
    Text::Message(
        MessageId::new("print-plan-alternative-with-texts"),
        arguments,
    )
}

fn note_text(note: &Note) -> Text {
    let Some(link) = &note.link else {
        return Text::Plain(note.text.clone());
    };
    if note.text.trim().is_empty() {
        return Text::Plain(link.as_str().to_owned());
    }
    let arguments = vec![
        ("text", Argument::Text(note.text.clone())),
        ("link", Argument::Text(link.as_str().to_owned())),
    ];
    Text::Message(MessageId::new("print-note-with-link"), arguments)
}

const fn length(millimetres: f64) -> Argument {
    Argument::Length(Length::from_millimetres(millimetres))
}

#[cfg(test)]
mod tests;
