// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The commands for the plan of the layout.

use spwk_ports_platform::api::Key;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::Zoom;

use crate::project_desk::ProjectAccess;
use crate::situation::Situation;
use crate::workspace::Workspace;

/// Something the user can do with the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum PlanCommand {
    SelectAll,
    Delete,
    Lock,
    Unlock,
    Zoom(Zoom),
}

impl PlanCommand {
    /// The commands that change what is selected or the selected pieces.
    pub(crate) const EDITS: [Self; 4] = [Self::SelectAll, Self::Delete, Self::Lock, Self::Unlock];
    /// The commands that change what is seen.
    pub(crate) const VIEWS: [Self; 4] = [
        Self::Zoom(Zoom::In),
        Self::Zoom(Zoom::Out),
        Self::Zoom(Zoom::FullSize),
        Self::Zoom(Zoom::Fit),
    ];

    /// The name in the settings, which stays the same in every version.
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::SelectAll => "select-all",
            Self::Delete => "delete",
            Self::Lock => "lock",
            Self::Unlock => "unlock",
            Self::Zoom(Zoom::In) => "zoom-in",
            Self::Zoom(Zoom::Out) => "zoom-out",
            Self::Zoom(Zoom::FullSize) => "zoom-full-size",
            Self::Zoom(Zoom::Fit) => "zoom-fit",
        }
    }

    pub(crate) const fn label(self) -> MessageId {
        match self {
            Self::SelectAll => MessageId::new("command-select-all"),
            Self::Delete => MessageId::new("command-delete"),
            Self::Lock => MessageId::new("command-lock"),
            Self::Unlock => MessageId::new("command-unlock"),
            Self::Zoom(Zoom::In) => MessageId::new("command-zoom-in"),
            Self::Zoom(Zoom::Out) => MessageId::new("command-zoom-out"),
            Self::Zoom(Zoom::FullSize) => MessageId::new("command-zoom-full-size"),
            Self::Zoom(Zoom::Fit) => MessageId::new("command-zoom-fit"),
        }
    }

    /// The key that starts the command together with Ctrl or ⌘.
    pub(crate) const fn default_key(self) -> Option<Key> {
        match self {
            Self::SelectAll => Some(Key::A),
            Self::Zoom(Zoom::In) => Some(Key::Plus),
            Self::Zoom(Zoom::Out) => Some(Key::Minus),
            Self::Zoom(Zoom::FullSize) => Some(Key::Digit0),
            Self::Delete | Self::Lock | Self::Unlock | Self::Zoom(Zoom::Fit) => None,
        }
    }

    /// Whether the command does anything now.
    pub(crate) fn is_available(self, situation: &Situation<'_>) -> bool {
        let track = situation.project.project.track();
        let selected = situation.selection.objects().iter();
        let mut pieces = selected.filter_map(|id| track.piece(*id));
        let can_edit = situation.project.access == ProjectAccess::Editable;
        situation.shown == Workspace::Plan
            && match self {
                Self::Zoom(_) => true,
                Self::SelectAll => track.pieces().next().is_some(),
                Self::Delete => {
                    can_edit
                        && pieces.clone().next().is_some()
                        && pieces.all(|piece| track.is_editable(piece.id))
                }
                Self::Lock => can_edit && pieces.any(|piece| !piece.is_locked),
                Self::Unlock => can_edit && pieces.any(|piece| piece.is_locked),
            }
    }

    /// What the command does to the Project.
    pub(crate) fn edit(self, situation: &Situation<'_>) -> Option<Edit> {
        let pieces = situation.selection.objects().clone();
        match self {
            Self::SelectAll | Self::Zoom(_) => None,
            Self::Delete => Some(Edit::Remove(pieces)),
            Self::Lock | Self::Unlock => Some(Edit::SetLocked {
                pieces,
                is_locked: self == Self::Lock,
            }),
        }
    }
}
