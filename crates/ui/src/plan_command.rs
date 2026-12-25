// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The commands for the plan of the layout.

use std::collections::BTreeSet;

use spwk_ports_platform::api::Key;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Object;
use spwk_ui_canvas::api::Zoom;

use crate::overlay::Overlay;
use crate::project_desk::ProjectAccess;
use crate::situation::Situation;
use crate::workspace::Workspace;

/// Something the user can do with the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum PlanCommand {
    SelectAll,
    /// Selects all track that is joined to the selection.
    SelectConnected,
    /// Selects the track around the selection up to the next turnouts.
    SelectRun,
    /// Selects the shortest way between the two selected pieces.
    SelectWay,
    /// Selects every piece of the articles in the selection.
    SelectSame,
    Cut,
    Copy,
    Paste,
    Delete,
    Lock,
    Unlock,
    /// Shows the dots of the grid, or hides them.
    ShowGrid,
    /// Lets the dots of the grid draw pieces to them, or no longer.
    SnapToGrid,
    /// Shows something over the track, or hides it.
    Show(Overlay),
    Zoom(Zoom),
}

impl PlanCommand {
    /// The commands that change what is selected.
    pub(crate) const SELECTIONS: [Self; 5] = [
        Self::SelectAll,
        Self::SelectConnected,
        Self::SelectRun,
        Self::SelectWay,
        Self::SelectSame,
    ];
    /// The commands that change or copy the selected objects.
    pub(crate) const EDITS: [Self; 6] = [
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::Delete,
        Self::Lock,
        Self::Unlock,
    ];
    /// The commands for what is drawn below and over the track.
    pub(crate) const MARKS: [Self; 3] = [
        Self::ShowGrid,
        Self::SnapToGrid,
        Self::Show(Overlay::Heights),
    ];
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
            Self::SelectConnected => "select-connected",
            Self::SelectRun => "select-run",
            Self::SelectWay => "select-way",
            Self::SelectSame => "select-same",
            Self::Cut => "cut",
            Self::Copy => "copy",
            Self::Paste => "paste",
            Self::Delete => "delete",
            Self::Lock => "lock",
            Self::Unlock => "unlock",
            Self::ShowGrid => "show-grid",
            Self::SnapToGrid => "snap-to-grid",
            Self::Show(Overlay::Heights) => "show-heights",
            Self::Zoom(Zoom::In) => "zoom-in",
            Self::Zoom(Zoom::Out) => "zoom-out",
            Self::Zoom(Zoom::FullSize) => "zoom-full-size",
            Self::Zoom(Zoom::Fit) => "zoom-fit",
        }
    }

    pub(crate) const fn label(self) -> MessageId {
        match self {
            Self::SelectAll => MessageId::new("command-select-all"),
            Self::SelectConnected => MessageId::new("command-select-connected"),
            Self::SelectRun => MessageId::new("command-select-run"),
            Self::SelectWay => MessageId::new("command-select-way"),
            Self::SelectSame => MessageId::new("command-select-same"),
            Self::Cut => MessageId::new("command-cut"),
            Self::Copy => MessageId::new("command-copy"),
            Self::Paste => MessageId::new("command-paste"),
            Self::Delete => MessageId::new("command-delete"),
            Self::Lock => MessageId::new("command-lock"),
            Self::Unlock => MessageId::new("command-unlock"),
            Self::ShowGrid => MessageId::new("command-show-grid"),
            Self::SnapToGrid => MessageId::new("command-snap-to-grid"),
            Self::Show(Overlay::Heights) => MessageId::new("command-show-heights"),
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
            Self::Cut => Some(Key::X),
            Self::Copy => Some(Key::C),
            Self::Paste => Some(Key::V),
            Self::Zoom(Zoom::In) => Some(Key::Plus),
            Self::Zoom(Zoom::Out) => Some(Key::Minus),
            Self::Zoom(Zoom::FullSize) => Some(Key::Digit0),
            Self::SelectConnected
            | Self::SelectRun
            | Self::SelectWay
            | Self::SelectSame
            | Self::Delete
            | Self::Lock
            | Self::Unlock
            | Self::ShowGrid
            | Self::SnapToGrid
            | Self::Show(_)
            | Self::Zoom(Zoom::Fit) => None,
        }
    }

    /// Whether the command does anything now.
    pub(crate) fn is_available(self, situation: &Situation<'_>) -> bool {
        let track = situation.project.project.track();
        let selected = situation.selection.objects();
        let mut pieces = selected.iter().filter_map(|id| track.piece(*id));
        let mut objects = selected.iter().filter_map(|id| track.object(*id));
        let can_edit = situation.project.access == ProjectAccess::Editable;
        situation.shown == Workspace::Plan
            && match self {
                Self::ShowGrid | Self::SnapToGrid | Self::Show(_) | Self::Zoom(_) => true,
                Self::SelectAll => track.objects().next().is_some(),
                Self::SelectConnected | Self::SelectRun => pieces.next().is_some(),
                Self::SelectWay => situation.way.is_some(),
                Self::SelectSame => pieces.any(|piece| piece.source.article().is_some()),
                Self::Copy => !selected.is_empty() && objects.all(Object::has_shape),
                Self::Cut => {
                    can_edit
                        && situation.selection.is_editable(track)
                        && objects.all(Object::has_shape)
                }
                Self::Paste => {
                    can_edit && situation.layer.is_some() && !situation.clipboard.is_empty()
                }
                Self::Delete => can_edit && situation.selection.is_editable(track),
                Self::Lock => can_edit && objects.any(|object| !object.is_locked()),
                Self::Unlock => can_edit && objects.any(Object::is_locked),
            }
    }

    /// The objects that the command selects, those out of reach on closed layers among them.
    pub(crate) fn selects(self, situation: &Situation<'_>) -> Option<BTreeSet<ObjectId>> {
        let track = situation.project.project.track();
        let selected = situation.selection.objects().iter().copied();
        match self {
            Self::SelectAll => Some(track.objects().map(Object::id).collect()),
            Self::SelectConnected => Some(track.connected_track(selected)),
            Self::SelectRun => Some(track.run(selected)),
            Self::SelectWay => Some(situation.way?.pieces.iter().copied().collect()),
            Self::SelectSame => {
                let pieces = selected.filter_map(|id| track.piece(id));
                let articles: BTreeSet<_> =
                    pieces.filter_map(|piece| piece.source.article()).collect();
                Some(track.pieces_of(&articles))
            }
            Self::Cut
            | Self::Copy
            | Self::Paste
            | Self::Delete
            | Self::Lock
            | Self::Unlock
            | Self::ShowGrid
            | Self::SnapToGrid
            | Self::Show(_)
            | Self::Zoom(_) => None,
        }
    }

    /// What the command does to the Project, apart from those that need the clipboard.
    pub(crate) fn edit(self, situation: &Situation<'_>) -> Option<Edit> {
        let pieces = situation.selection.objects().clone();
        match self {
            Self::SelectAll
            | Self::SelectConnected
            | Self::SelectRun
            | Self::SelectWay
            | Self::SelectSame
            | Self::Cut
            | Self::Copy
            | Self::Paste
            | Self::ShowGrid
            | Self::SnapToGrid
            | Self::Show(_)
            | Self::Zoom(_) => None,
            Self::Delete => Some(Edit::Remove(pieces)),
            Self::Lock | Self::Unlock => Some(Edit::SetLocked {
                pieces,
                is_locked: self == Self::Lock,
            }),
        }
    }
}
