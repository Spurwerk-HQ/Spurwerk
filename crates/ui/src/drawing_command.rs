// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The commands for drawing objects (R-TRK-12).

use std::collections::BTreeSet;

use glam::DVec2;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::WebAddress;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingShape;
use spwk_ui_canvas::api::Figure;

use crate::attachment_dialog;
use crate::attachment_dialog::AttachmentAccess;
use crate::drawing_dialog::DrawingDialog;
use crate::drawing_dialog::DrawingUse;
use crate::project_desk::ProjectAccess;
use crate::situation::Situation;
use crate::track_command::clear_place;
use crate::workspace::Workspace;

/// How long the line is that the dialog for a new object suggests.
const USUAL_LENGTH: Length = Length::from_millimetres(100.0);

/// Up to which distance two ends count as one place, in millimetres.
const TOGETHER: f64 = 1.0;

/// Something the user can do with drawing objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum DrawingCommand {
    /// Opens the dialog for a new one.
    New,
    /// Opens the dialog for the selected one.
    Change,
    /// Puts the figures of the selected groups in the place of the groups.
    Ungroup,
    /// Opens the link of the selected note in the browser.
    OpenLink,
    /// Lists the files that belong to the selected note.
    Attachments,
}

impl DrawingCommand {
    pub(crate) const ALL: [Self; 5] = [
        Self::New,
        Self::Change,
        Self::Ungroup,
        Self::OpenLink,
        Self::Attachments,
    ];

    /// The name in the settings, which stays the same in every version.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::New => "new-drawing",
            Self::Change => "change-drawing",
            Self::Ungroup => "ungroup",
            Self::OpenLink => "open-link",
            Self::Attachments => "attachments",
        }
    }

    pub(crate) const fn label(self) -> MessageId {
        match self {
            Self::New => MessageId::new("command-new-drawing"),
            Self::Change => MessageId::new("command-change-drawing"),
            Self::Ungroup => MessageId::new("command-ungroup"),
            Self::OpenLink => MessageId::new("command-open-link"),
            Self::Attachments => MessageId::new("command-attachments"),
        }
    }

    /// What the command does now, or `None` while it does nothing.
    pub(crate) fn action(self, situation: &Situation<'_>) -> Option<DrawingAction> {
        if situation.shown != Workspace::Plan {
            return None;
        }
        let track = situation.project.project.track();
        let is_editable = situation.project.access == ProjectAccess::Editable;
        let (purpose, shape) = match self {
            Self::New => {
                let layer = situation.layer.filter(|_| is_editable)?;
                let shape = measured_ends(situation).map_or_else(
                    || {
                        let place = clear_place(track).position;
                        let end = place + DVec2::X * USUAL_LENGTH.millimetres();
                        Figure::Line.shape(place, end)
                    },
                    |[from, to]| Figure::Dimension.shape(from, to),
                );
                (DrawingUse::New(layer), shape)
            }
            Self::Change => {
                let drawing = selected(situation)?;
                if !is_editable || !track.is_editable(drawing.id) {
                    return None;
                }
                (DrawingUse::Change(drawing.id), drawing.shape.clone())
            }
            Self::Ungroup => {
                let objects = situation.selection.objects();
                let drawings = objects.iter().filter_map(|id| track.drawing(*id));
                let groups = drawings.filter(|one| matches!(one.shape, DrawingShape::Group(_)));
                let groups: BTreeSet<_> = groups.map(|group| group.id).collect();
                let is_open = groups.iter().all(|id| track.is_editable(*id));
                let can_ungroup = is_editable && is_open && !groups.is_empty();
                return can_ungroup.then_some(DrawingAction::Edit(Edit::Ungroup(groups)));
            }
            Self::OpenLink => {
                let DrawingShape::Note(note) = &selected(situation)?.shape else {
                    return None;
                };
                return note.link.clone().map(DrawingAction::OpenLink);
            }
            Self::Attachments => {
                let drawing = selected(situation)?;
                let DrawingShape::Note(note) = &drawing.shape else {
                    return None;
                };
                let access = attachment_dialog::access(situation.project, drawing.id);
                let has_use = access == AttachmentAccess::Editable || !note.files.is_empty();
                return has_use.then_some(DrawingAction::Attachments(drawing.id));
            }
        };
        Some(DrawingAction::Ask(DrawingDialog::new(purpose, shape)))
    }
}

/// What a command for drawing objects does.
#[derive(Debug)]
pub(crate) enum DrawingAction {
    /// Asks for the measures and the words.
    Ask(DrawingDialog),
    /// Changes the Project at once.
    Edit(Edit),
    /// Opens a page of the web.
    OpenLink(WebAddress),
    /// Lists the files of this note.
    Attachments(ObjectId),
}

/// What a dimension line measures on the selected track: one piece from end to end, or two pieces
/// between their nearest ends that lie apart.
fn measured_ends(situation: &Situation<'_>) -> Option<[DVec2; 2]> {
    let track = situation.project.project.track();
    let mut objects = situation.selection.objects().iter();
    let ends = |id: &ObjectId| -> Option<Vec<DVec2>> {
        let ends = track.piece(*id)?.endpoints();
        Some(ends.map(|(_, end)| end.position).collect())
    };
    let first = ends(objects.next()?)?;
    let second = objects.next();
    if objects.next().is_some() {
        return None;
    }
    let Some(second) = second else {
        return Some([*first.first()?, *first.get(1)?]);
    };
    let second = ends(second)?;
    let pairs = first
        .iter()
        .flat_map(|one| second.iter().map(|other| [*one, *other]));
    let apart = pairs.filter(|[one, other]| one.distance(*other) > TOGETHER);
    apart.min_by(|[a, b], [c, d]| a.distance(*b).total_cmp(&c.distance(*d)))
}

/// The drawing object that alone is selected.
fn selected<'a>(situation: &Situation<'a>) -> Option<&'a DrawingObject> {
    let mut objects = situation.selection.objects().iter();
    let (Some(id), None) = (objects.next(), objects.next()) else {
        return None;
    };
    let track = situation.project.project.track();
    track.drawing(*id).map(AsRef::as_ref)
}
