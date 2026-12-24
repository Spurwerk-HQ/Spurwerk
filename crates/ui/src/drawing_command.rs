// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The commands for drawing objects (R-TRK-12).

use glam::DVec2;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Object;
use spwk_ui_canvas::api::Figure;

use crate::drawing_dialog::DrawingDialog;
use crate::drawing_dialog::DrawingUse;
use crate::project_desk::ProjectAccess;
use crate::situation::Situation;
use crate::track_command::clear_place;
use crate::workspace::Workspace;

/// How long the line is that the dialog for a new object suggests.
const USUAL_LENGTH: Length = Length::from_millimetres(100.0);

/// Something the user can do with drawing objects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum DrawingCommand {
    /// Opens the dialog for a new one.
    New,
    /// Opens the dialog for the selected one.
    Change,
}

impl DrawingCommand {
    pub(crate) const ALL: [Self; 2] = [Self::New, Self::Change];

    /// The name in the settings, which stays the same in every version.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::New => "new-drawing",
            Self::Change => "change-drawing",
        }
    }

    pub(crate) const fn label(self) -> MessageId {
        match self {
            Self::New => MessageId::new("command-new-drawing"),
            Self::Change => MessageId::new("command-change-drawing"),
        }
    }

    /// Whether the command does anything now.
    pub(crate) fn is_available(self, situation: &Situation<'_>) -> bool {
        self.dialog(situation).is_some()
    }

    /// The dialog that the command opens.
    pub(crate) fn dialog(self, situation: &Situation<'_>) -> Option<DrawingDialog> {
        let is_editable = situation.project.access == ProjectAccess::Editable;
        if situation.shown != Workspace::Plan || !is_editable {
            return None;
        }
        let track = situation.project.project.track();
        match self {
            Self::New => {
                let place = clear_place(track).position;
                let end = place + DVec2::X * USUAL_LENGTH.millimetres();
                let shape = Figure::Line.shape(place, end);
                Some(DrawingDialog::new(DrawingUse::New(situation.layer?), shape))
            }
            Self::Change => {
                let mut objects = situation.selection.objects().iter();
                let (Some(id), None) = (objects.next(), objects.next()) else {
                    return None;
                };
                let Object::Drawing(drawing) = track.object(*id)? else {
                    return None;
                };
                let shape = drawing.shape.clone();
                let dialog = DrawingDialog::new(DrawingUse::Change(drawing.id), shape);
                track.is_editable(drawing.id).then_some(dialog)
            }
        }
    }
}
