// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Why a command cannot start now (design system 13 §22).

use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Object;
use spwk_ui_canvas::api::Tool;

use crate::arrange_command::ArrangeCommand;
use crate::command::Command;
use crate::drawing_command::DrawingCommand;
use crate::plan_command::PlanCommand;
use crate::project_desk::ProjectAccess;
use crate::project_flow::FileCommand;
use crate::situation::Ability;
use crate::situation::Situation;
use crate::track_command::TrackCommand;
use crate::track_command::has_track;
use crate::workspace::Workspace;

/// What a command does with the objects that are selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectionUse {
    None,
    Read,
    Change,
}

/// Why `command` cannot start now, or `None` if it can.
pub(crate) fn obstacle(command: Command, situation: &Situation<'_>) -> Option<MessageId> {
    if command.is_available(situation) {
        return None;
    }
    let given = |ability| ability == Ability::Given;
    match command {
        Command::Undo => Some(MessageId::new("obstacle-nothing-to-undo")),
        Command::Redo => Some(MessageId::new("obstacle-nothing-to-redo")),
        Command::File(FileCommand::Projects) => Some(MessageId::new("obstacle-one-project")),
        Command::File(FileCommand::SaveAs) => Some(MessageId::new("obstacle-newer-parts")),
        Command::File(FileCommand::ImportLayout | FileCommand::ImportParts) => {
            Some(MessageId::new("obstacle-not-in-build"))
        }
        Command::File(FileCommand::ImportVehicles)
            if !given(situation.abilities.vehicle_import) =>
        {
            Some(MessageId::new("obstacle-not-in-build"))
        }
        Command::File(
            FileCommand::ImportVehicles
            | FileCommand::SaveCollection
            | FileCommand::CollectionVersions,
        ) => Some(MessageId::new("obstacle-collection-read-only")),
        Command::File(FileCommand::Export) if !given(situation.abilities.export) => {
            Some(MessageId::new("obstacle-not-in-build"))
        }
        Command::File(_) | Command::UpdateArticles => Some(MessageId::new("obstacle-read-only")),
        Command::Plan(_)
        | Command::Use(_)
        | Command::Track(_)
        | Command::Drawing(_)
        | Command::Arrange(_) => Some(on_plan(command, situation)),
        Command::ProjectSettings
        | Command::Show(_)
        | Command::FullScreen
        | Command::Settings
        | Command::Packs
        | Command::Backup(_)
        | Command::Guide
        | Command::Quit => None,
    }
}

/// The same for a command that works on the plan: the most general reason first, at last what the
/// command needs.
fn on_plan(command: Command, situation: &Situation<'_>) -> MessageId {
    if situation.shown != Workspace::Plan {
        return MessageId::new("obstacle-other-workspace");
    }
    if changes_project(command) && situation.project.access != ProjectAccess::Editable {
        return MessageId::new("obstacle-read-only");
    }
    if command == Command::Plan(PlanCommand::Paste) && situation.clipboard.is_empty() {
        return MessageId::new("obstacle-nothing-copied");
    }
    if adds_objects(command, situation) && situation.layer.is_none() {
        return MessageId::new("obstacle-no-layer");
    }
    let selection = situation.selection;
    let track = situation.project.project.track();
    let using = selection_use(command);
    if using != SelectionUse::None && selection.objects().is_empty() {
        return MessageId::new("obstacle-nothing-selected");
    }
    if using == SelectionUse::Change && !selection.is_editable(track) {
        return MessageId::new("obstacle-selection-locked");
    }
    let mut objects = selection
        .objects()
        .iter()
        .filter_map(|id| track.object(*id));
    if needs_shapes(command) && !objects.all(Object::has_shape) {
        return MessageId::new("obstacle-article-missing");
    }
    need(command)
}

const fn changes_project(command: Command) -> bool {
    match command {
        Command::Track(_) | Command::Arrange(_) => true,
        Command::Use(tool) => !matches!(tool, Tool::Select | Tool::Measure(_)),
        Command::Drawing(command) => {
            matches!(command, DrawingCommand::New | DrawingCommand::Change)
        }
        Command::Plan(command) => matches!(
            command,
            PlanCommand::Cut
                | PlanCommand::Paste
                | PlanCommand::Delete
                | PlanCommand::Lock
                | PlanCommand::Unlock
        ),
        Command::File(_)
        | Command::ProjectSettings
        | Command::UpdateArticles
        | Command::Undo
        | Command::Redo
        | Command::Show(_)
        | Command::FullScreen
        | Command::Settings
        | Command::Packs
        | Command::Backup(_)
        | Command::Guide
        | Command::Quit => false,
    }
}

fn adds_objects(command: Command, situation: &Situation<'_>) -> bool {
    match command {
        Command::Plan(PlanCommand::Paste)
        | Command::Drawing(DrawingCommand::New)
        | Command::Track(TrackCommand::NewShape | TrackCommand::Parallel) => true,
        Command::Track(TrackCommand::AddStraight | TrackCommand::AddCurve(_)) => {
            !has_track(situation)
        }
        Command::File(_)
        | Command::ProjectSettings
        | Command::UpdateArticles
        | Command::Undo
        | Command::Redo
        | Command::Show(_)
        | Command::FullScreen
        | Command::Settings
        | Command::Packs
        | Command::Backup(_)
        | Command::Guide
        | Command::Quit
        | Command::Plan(_)
        | Command::Use(_)
        | Command::Track(_)
        | Command::Drawing(_)
        | Command::Arrange(_) => false,
    }
}

const fn selection_use(command: Command) -> SelectionUse {
    match command {
        Command::Plan(
            PlanCommand::SelectConnected
            | PlanCommand::SelectRun
            | PlanCommand::SelectWay
            | PlanCommand::SelectSame
            | PlanCommand::Copy
            | PlanCommand::Lock
            | PlanCommand::Unlock,
        )
        | Command::Track(TrackCommand::Parallel)
        | Command::Drawing(DrawingCommand::OpenLink | DrawingCommand::Attachments) => {
            SelectionUse::Read
        }
        Command::Plan(PlanCommand::Cut | PlanCommand::Delete)
        | Command::Drawing(DrawingCommand::Change)
        | Command::Arrange(_) => SelectionUse::Change,
        Command::Track(command) if !matches!(command, TrackCommand::NewShape) => {
            SelectionUse::Change
        }
        Command::File(_)
        | Command::ProjectSettings
        | Command::UpdateArticles
        | Command::Undo
        | Command::Redo
        | Command::Show(_)
        | Command::FullScreen
        | Command::Settings
        | Command::Packs
        | Command::Backup(_)
        | Command::Guide
        | Command::Quit
        | Command::Plan(_)
        | Command::Use(_)
        | Command::Track(_)
        | Command::Drawing(_) => SelectionUse::None,
    }
}

const fn needs_shapes(command: Command) -> bool {
    matches!(
        command,
        Command::Plan(PlanCommand::Cut | PlanCommand::Copy) | Command::Arrange(_)
    )
}

/// What `command` needs of the selection.
fn need(command: Command) -> MessageId {
    match command {
        Command::Plan(command) => need_of_plan(command),
        Command::Track(command) => need_of_track(command),
        Command::Drawing(DrawingCommand::OpenLink) => MessageId::new("obstacle-needs-link"),
        Command::Drawing(DrawingCommand::Attachments) => MessageId::new("obstacle-needs-files"),
        Command::Drawing(_) => MessageId::new("obstacle-needs-drawing"),
        Command::Arrange(ArrangeCommand::Align(_)) => MessageId::new("obstacle-needs-two"),
        Command::File(_)
        | Command::ProjectSettings
        | Command::UpdateArticles
        | Command::Undo
        | Command::Redo
        | Command::Show(_)
        | Command::FullScreen
        | Command::Settings
        | Command::Packs
        | Command::Backup(_)
        | Command::Guide
        | Command::Quit
        | Command::Use(_)
        | Command::Arrange(_) => MessageId::new("obstacle-other-selection"),
    }
}

const fn need_of_plan(command: PlanCommand) -> MessageId {
    match command {
        PlanCommand::SelectAll => MessageId::new("obstacle-empty-plan"),
        PlanCommand::SelectConnected | PlanCommand::SelectRun => {
            MessageId::new("obstacle-needs-track")
        }
        PlanCommand::SelectWay => MessageId::new("obstacle-needs-way"),
        PlanCommand::SelectSame => MessageId::new("obstacle-needs-article"),
        PlanCommand::Lock => MessageId::new("obstacle-all-locked"),
        PlanCommand::Unlock => MessageId::new("obstacle-none-locked"),
        PlanCommand::Cut
        | PlanCommand::Copy
        | PlanCommand::Paste
        | PlanCommand::Delete
        | PlanCommand::ShowGrid
        | PlanCommand::SnapToGrid
        | PlanCommand::Show(_)
        | PlanCommand::Zoom(_) => MessageId::new("obstacle-other-selection"),
    }
}

const fn need_of_track(command: TrackCommand) -> MessageId {
    match command {
        TrackCommand::AddStraight | TrackCommand::AddCurve(_) => {
            MessageId::new("obstacle-needs-free-end")
        }
        TrackCommand::ChangeShape => MessageId::new("obstacle-needs-free-track"),
        TrackCommand::Lengthen => MessageId::new("obstacle-needs-straights"),
        TrackCommand::Slide => MessageId::new("obstacle-needs-turnout"),
        TrackCommand::Separate => MessageId::new("obstacle-joined-to-nothing"),
        TrackCommand::Parallel => MessageId::new("obstacle-needs-plain-track"),
        TrackCommand::Ease => MessageId::new("obstacle-needs-arc"),
        TrackCommand::Join => MessageId::new("obstacle-needs-two-free-ends"),
        TrackCommand::Halve => MessageId::new("obstacle-needs-one-way"),
        TrackCommand::Merge => MessageId::new("obstacle-needs-joined-track"),
        TrackCommand::Turn(_) | TrackCommand::NewShape => {
            MessageId::new("obstacle-other-selection")
        }
    }
}
