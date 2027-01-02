// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What an edit is called when it can be undone.

use crate::command::Command;

/// What kind of edit a step of the history is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EditKind {
    /// The settings changed.
    Settings,
    /// Pieces were placed.
    Place,
    /// A drawing object was added.
    Annotate,
    /// A drawing object shows something else.
    Redraw,
    /// A drawing object stands for something else.
    SetPurpose,
    /// Groups became their figures.
    Ungroup,
    /// A file was added to a note.
    Attach,
    /// Objects were taken away.
    Remove,
    /// Pieces were moved or turned.
    Move,
    /// Pieces were lined up with each other.
    Arrange,
    /// Pieces were mirrored.
    Mirror,
    /// Two endpoints were joined.
    Connect,
    /// Two endpoints were parted.
    Disconnect,
    /// The insulation of a joint changed.
    Insulate,
    /// The height of an endpoint changed.
    SetHeight,
    /// Track lies on something else or is covered in another way.
    ChangeBed,
    /// A gap was closed.
    Bridge,
    /// A piece was cut.
    Split,
    /// Two pieces became one.
    Merge,
    /// A piece got another shape.
    Reshape,
    /// A part of a line was laid anew.
    Refit,
    /// An easement was added, changed or taken away.
    Ease,
    /// Pieces were locked.
    Lock,
    /// Pieces were released.
    Unlock,
    /// Pieces went to another layer.
    MoveToLayer,
    /// Articles were taken over in another version.
    UpdateArticles,
    /// A layer was added.
    AddLayer,
    /// A layer changed.
    ChangeLayer,
    /// A layer was taken away.
    RemoveLayer,
}

/// What an edit is called when it can be undone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditSummary {
    /// The kind of the edit.
    pub kind: EditKind,
    /// How many objects the user chose or placed; 0 where the edit is about something else.
    pub pieces: usize,
}

impl EditSummary {
    pub(crate) fn of(command: &Command) -> Self {
        let (kind, pieces) = match command {
            Command::ChangeSettings(_) => (EditKind::Settings, 0),
            Command::PlaceArticle { .. } | Command::PlaceFlex { .. } => (EditKind::Place, 1),
            Command::PlaceFree { curves, .. } => (EditKind::Place, curves.len()),
            Command::PlaceMany { pieces, .. } => (EditKind::Place, pieces.len()),
            Command::Paste { copied, .. } => (EditKind::Place, copied.track.count()),
            Command::Annotate { .. } => (EditKind::Annotate, 0),
            Command::Redraw { .. } => (EditKind::Redraw, 0),
            Command::SetPurpose { .. } => (EditKind::SetPurpose, 0),
            Command::Ungroup(_) => (EditKind::Ungroup, 0),
            Command::Attach { .. } => (EditKind::Attach, 0),
            Command::Remove(pieces) => (EditKind::Remove, pieces.len()),
            Command::Move { pieces, .. } => (EditKind::Move, pieces.len()),
            Command::Arrange(groups) => {
                let pieces = groups.iter().map(|(pieces, _)| pieces.len());
                (EditKind::Arrange, pieces.sum())
            }
            Command::Mirror { pieces, .. } => (EditKind::Mirror, pieces.len()),
            Command::Connect(..) => (EditKind::Connect, 0),
            Command::Disconnect(_) | Command::Separate(_) => (EditKind::Disconnect, 0),
            Command::Insulate(..) => (EditKind::Insulate, 0),
            Command::SetHeight(..) => (EditKind::SetHeight, 0),
            Command::ChangeBed { pieces, .. } => (EditKind::ChangeBed, pieces.len()),
            Command::Bridge { .. } => (EditKind::Bridge, 0),
            Command::Split { .. } => (EditKind::Split, 0),
            Command::Merge(_) => (EditKind::Merge, 0),
            Command::Reshape { .. } => (EditKind::Reshape, 0),
            Command::Refit(_) => (EditKind::Refit, 0),
            Command::Ease { .. } => (EditKind::Ease, 0),
            Command::SetLocked { pieces, is_locked } => {
                let kind = if *is_locked {
                    EditKind::Lock
                } else {
                    EditKind::Unlock
                };
                (kind, pieces.len())
            }
            Command::MoveToLayer { pieces, .. } => (EditKind::MoveToLayer, pieces.len()),
            Command::UpdateArticles(articles) => (EditKind::UpdateArticles, articles.len()),
            Command::AddLayer(_) => (EditKind::AddLayer, 0),
            Command::ChangeLayer(_) => (EditKind::ChangeLayer, 0),
            Command::RemoveLayer(_) => (EditKind::RemoveLayer, 0),
        };
        Self { kind, pieces }
    }
}
