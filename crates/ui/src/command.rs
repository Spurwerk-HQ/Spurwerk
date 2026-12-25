// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The commands of the workbench.

use spwk_geometry::api::Side;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Key;
use spwk_ports_platform::api::Modifiers;
use spwk_ports_platform::api::Shortcut;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_canvas::api::Tool;
use spwk_ui_kit::api::Platform;

use crate::arrange_command::ArrangeCommand;
use crate::backup_flow::BackupCommand;
use crate::collection_desk::CollectionAccess;
use crate::docking::full_screen::ScreenState;
use crate::drawing_command::DrawingCommand;
use crate::plan_command::PlanCommand;
use crate::project_desk::ProjectAccess;
use crate::project_flow::FileCommand;
use crate::project_text;
use crate::situation::Ability;
use crate::situation::Situation;
use crate::tool_command;
use crate::tool_command::DRAWING_TOOLS;
use crate::tool_command::MEASURING_TOOLS;
use crate::track_command::TrackCommand;
use crate::workspace::Workspace;

/// Something the user can tell the workbench to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Command {
    /// Begins, opens or saves a Project.
    File(FileCommand),
    /// Opens the settings of the Project.
    ProjectSettings,
    /// Shows what the Catalogue offers in another version than the Project uses.
    UpdateArticles,
    /// Undoes the last edit of the Project, or of the Collection in its workspace.
    Undo,
    /// Does the last undone edit again.
    Redo,
    /// Changes the plan, or what is seen of it.
    Plan(PlanCommand),
    /// Takes up a tool of the plan.
    Use(Tool),
    /// Makes track or changes how it is joined.
    Track(TrackCommand),
    /// Makes or changes a drawing object.
    Drawing(DrawingCommand),
    /// Mirrors pieces or lines them up.
    Arrange(ArrangeCommand),
    /// Shows a workspace.
    Show(Workspace),
    /// Lets the window fill a monitor, or ends that.
    FullScreen,
    /// Opens the settings.
    Settings,
    /// Lists the themes and languages of the user.
    Packs,
    Backup(BackupCommand),
    /// Opens the user guide.
    Guide,
    /// Ends the program.
    Quit,
}

const PRIMARY: Modifiers = Modifiers {
    primary: true,
    shift: false,
    alt: false,
};
const PRIMARY_SHIFT: Modifiers = Modifiers {
    primary: true,
    shift: true,
    alt: false,
};
const ALT: Modifiers = Modifiers {
    primary: false,
    shift: false,
    alt: true,
};

impl Command {
    /// Every command of a workbench with these workspaces.
    pub(crate) fn all(workspaces: &[Workspace]) -> Vec<Self> {
        let shown = workspaces.iter().copied().map(Self::Show);
        let project = [
            Self::File(FileCommand::New),
            Self::File(FileCommand::Open),
            Self::File(FileCommand::Versions),
            Self::File(FileCommand::Save),
            Self::File(FileCommand::SaveAs),
            Self::File(FileCommand::Export),
            Self::File(FileCommand::ImportLayout),
            Self::File(FileCommand::ImportVehicles),
            Self::File(FileCommand::DataSets),
            Self::File(FileCommand::ImportParts),
            Self::File(FileCommand::Prices),
            Self::File(FileCommand::SaveCollection),
            Self::File(FileCommand::CollectionVersions),
            Self::File(FileCommand::Projects),
            Self::File(FileCommand::Close),
            Self::UpdateArticles,
            Self::ProjectSettings,
            Self::Undo,
            Self::Redo,
        ];
        let plan = PlanCommand::SELECTIONS
            .into_iter()
            .chain(PlanCommand::EDITS)
            .chain(PlanCommand::VIEWS)
            .chain(PlanCommand::MARKS);
        let program = [
            Self::FullScreen,
            Self::Settings,
            Self::Packs,
            Self::Backup(BackupCommand::Save),
            Self::Backup(BackupCommand::Restore),
            Self::File(FileCommand::RemoveData),
            Self::Guide,
            Self::Quit,
        ];
        let tools = Tool::TRACK.into_iter().chain(DRAWING_TOOLS);
        let tools = tools.chain(MEASURING_TOOLS);
        let track = TrackCommand::ADDITIONS
            .into_iter()
            .chain(TrackCommand::TURNS)
            .chain(TrackCommand::JOINTS);
        let commands = project.into_iter().chain(plan.map(Self::Plan));
        let commands = commands.chain(tools.map(Self::Use));
        let commands = commands.chain(track.map(Self::Track));
        let commands = commands.chain(DrawingCommand::ALL.map(Self::Drawing));
        let commands = commands.chain(ArrangeCommand::ALL.map(Self::Arrange));
        commands.chain(shown).chain(program).collect()
    }

    /// The ID under which menus and settings know the command.
    pub(crate) const fn id(self) -> CommandId {
        CommandId::new(match self {
            Self::File(FileCommand::New) => "new",
            Self::File(FileCommand::Open) => "open",
            Self::File(FileCommand::Versions) => "versions",
            Self::File(FileCommand::Save) => "save",
            Self::File(FileCommand::SaveAs) => "save-as",
            Self::File(FileCommand::Export) => "export",
            Self::File(FileCommand::ImportLayout) => "import-layout",
            Self::File(FileCommand::ImportVehicles) => "import-vehicles",
            Self::File(FileCommand::DataSets) => "data-sets",
            Self::File(FileCommand::ImportParts) => "import-parts",
            Self::File(FileCommand::Prices) => "prices",
            Self::File(FileCommand::SaveCollection) => "save-collection",
            Self::File(FileCommand::CollectionVersions) => "collection-versions",
            Self::File(FileCommand::Projects) => "projects",
            Self::File(FileCommand::Close) => "close",
            Self::File(FileCommand::RemoveData) => "remove-data",
            Self::UpdateArticles => "update-articles",
            Self::ProjectSettings => "project-settings",
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::Plan(command) => command.id(),
            Self::Use(tool) => tool_command::id(tool),
            Self::Track(command) => command.id(),
            Self::Drawing(command) => command.id(),
            Self::Arrange(command) => command.id(),
            Self::Show(Workspace::Plan) => "workspace-plan",
            Self::Show(Workspace::Simulate) => "workspace-simulate",
            Self::Show(Workspace::Build) => "workspace-build",
            Self::Show(Workspace::Manage) => "workspace-manage",
            Self::Show(Workspace::Operate) => "workspace-operate",
            Self::FullScreen => "full-screen",
            Self::Settings => "settings",
            Self::Packs => "packs",
            Self::Backup(BackupCommand::Save) => "back-up",
            Self::Backup(BackupCommand::Restore) => "restore",
            Self::Guide => "guide",
            Self::Quit => "quit",
        })
    }

    /// The name of the command in menus and in the list of shortcuts.
    pub(crate) fn label(self, translator: &Translator, platform: Platform) -> String {
        let id = match self {
            Self::File(FileCommand::New) => MessageId::new("command-new"),
            Self::File(FileCommand::Open) => MessageId::new("command-open"),
            Self::File(FileCommand::Versions) => MessageId::new("command-versions"),
            Self::File(FileCommand::Save) => MessageId::new("command-save"),
            Self::File(FileCommand::SaveAs) => MessageId::new("command-save-as"),
            Self::File(FileCommand::Export) => MessageId::new("command-export"),
            Self::File(FileCommand::ImportLayout) => MessageId::new("command-import-layout"),
            Self::File(FileCommand::ImportVehicles) => MessageId::new("command-import-vehicles"),
            Self::File(FileCommand::DataSets) => MessageId::new("command-data-sets"),
            Self::File(FileCommand::ImportParts) => MessageId::new("command-import-parts"),
            Self::File(FileCommand::Prices) => MessageId::new("command-prices"),
            Self::File(FileCommand::SaveCollection) => MessageId::new("command-save-collection"),
            Self::File(FileCommand::CollectionVersions) => {
                MessageId::new("command-collection-versions")
            }
            Self::File(FileCommand::Projects) => MessageId::new("command-projects"),
            Self::File(FileCommand::Close) => MessageId::new("command-close"),
            Self::File(FileCommand::RemoveData) => MessageId::new("command-remove-data"),
            Self::UpdateArticles => MessageId::new("command-update-articles"),
            Self::ProjectSettings => MessageId::new("command-project-settings"),
            Self::Undo => return project_text::undo_label(None, translator),
            Self::Redo => return project_text::redo_label(None, translator),
            Self::Plan(command) => command.label(),
            Self::Use(tool) => tool_command::label(tool),
            Self::Track(command) => command.label(),
            Self::Drawing(command) => command.label(),
            Self::Arrange(command) => command.label(),
            Self::Show(workspace) => workspace.descriptor().name,
            Self::FullScreen => return ScreenState::Normal.command_label(translator),
            Self::Settings => {
                let platform = Arguments::new().text("platform", platform_name(platform));
                return translator.text_with(MessageId::new("command-settings"), &platform);
            }
            Self::Packs => MessageId::new("command-packs"),
            Self::Backup(BackupCommand::Save) => MessageId::new("command-back-up"),
            Self::Backup(BackupCommand::Restore) => MessageId::new("command-restore"),
            Self::Guide => MessageId::new("command-guide"),
            Self::Quit => MessageId::new("command-quit"),
        };
        translator.text(id).into_owned()
    }

    /// Whether the command can start now.
    pub(crate) fn is_available(self, situation: &Situation<'_>) -> bool {
        let state = situation.project;
        match self {
            Self::Plan(command) => command.is_available(situation),
            Self::Use(tool) => tool_command::is_available(tool, situation),
            Self::Track(command) => command.is_available(situation),
            Self::Drawing(command) => command.action(situation).is_some(),
            Self::Arrange(command) => command.is_available(situation),
            Self::UpdateArticles | Self::File(FileCommand::Save) => {
                state.access == ProjectAccess::Editable
            }
            Self::File(FileCommand::SaveAs) => state.access.allows_copy(),
            Self::File(FileCommand::Projects) => state.open.len() > 1,
            Self::File(FileCommand::SaveCollection | FileCommand::CollectionVersions) => {
                state.collection.access == CollectionAccess::Editable
            }
            Self::Undo if situation.edits_collection() => state.collection.undo.is_some(),
            Self::Redo if situation.edits_collection() => state.collection.redo.is_some(),
            Self::Undo => state.undo.is_some(),
            Self::Redo => state.redo.is_some(),
            Self::File(FileCommand::Export) => {
                situation.abilities.export == Ability::Given
                    && state.access == ProjectAccess::Editable
            }
            Self::File(FileCommand::ImportLayout) => {
                situation.abilities.layout_import == Ability::Given
            }
            Self::File(FileCommand::ImportVehicles) => {
                situation.abilities.vehicle_import == Ability::Given
                    && state.collection.access == CollectionAccess::Editable
            }
            Self::File(FileCommand::ImportParts) => {
                situation.abilities.list_import == Ability::Given
            }
            Self::File(
                FileCommand::New
                | FileCommand::Open
                | FileCommand::Versions
                | FileCommand::DataSets
                | FileCommand::Prices
                | FileCommand::Close
                | FileCommand::RemoveData,
            )
            | Self::ProjectSettings
            | Self::Show(_)
            | Self::FullScreen
            | Self::Settings
            | Self::Packs
            | Self::Backup(_)
            | Self::Guide
            | Self::Quit => true,
        }
    }

    /// The keys that start the command unless the user changes them (design system 13 §2).
    pub(crate) fn default_shortcut(self, platform: Platform) -> Option<Shortcut> {
        let (modifiers, key) = match (self, platform) {
            (Self::Plan(command), _) => (PRIMARY, command.default_key()?),
            (Self::File(FileCommand::New), _) => (PRIMARY, Key::N),
            (Self::File(FileCommand::Open), _) => (PRIMARY, Key::O),
            (Self::File(FileCommand::Save), _) => (PRIMARY, Key::S),
            (Self::File(FileCommand::SaveAs), _) => (PRIMARY_SHIFT, Key::S),
            (Self::File(FileCommand::Projects), _) => (PRIMARY_SHIFT, Key::O),
            (Self::File(FileCommand::Close), _) => (PRIMARY, Key::W),
            (Self::Track(TrackCommand::Turn(Side::Right)), _) => (PRIMARY, Key::R),
            (Self::Track(TrackCommand::Turn(Side::Left)), _) => (PRIMARY_SHIFT, Key::R),
            (Self::Undo, _) => (PRIMARY, Key::Z),
            (Self::Redo, Platform::Windows) => (PRIMARY, Key::Y),
            (Self::Redo, Platform::MacOs | Platform::Linux) => (PRIMARY_SHIFT, Key::Z),
            (Self::Show(workspace), _) => (PRIMARY, digit(workspace)),
            (Self::FullScreen, Platform::Windows | Platform::Linux) => {
                (Modifiers::default(), Key::F11)
            }
            (Self::Guide, Platform::Windows | Platform::Linux) => (Modifiers::default(), Key::F1),
            (
                Self::Use(_)
                | Self::Track(_)
                | Self::Drawing(_)
                | Self::Arrange(_)
                | Self::File(
                    FileCommand::Versions
                    | FileCommand::Export
                    | FileCommand::ImportLayout
                    | FileCommand::ImportVehicles
                    | FileCommand::DataSets
                    | FileCommand::ImportParts
                    | FileCommand::RemoveData
                    | FileCommand::Prices
                    | FileCommand::SaveCollection
                    | FileCommand::CollectionVersions,
                )
                | Self::UpdateArticles
                | Self::ProjectSettings
                | Self::Packs
                | Self::Backup(_),
                _,
            )
            | (Self::FullScreen | Self::Guide, Platform::MacOs)
            | (Self::Settings, Platform::Windows) => {
                return None;
            }
            (Self::Settings, Platform::MacOs | Platform::Linux) => (PRIMARY, Key::Comma),
            (Self::Quit, Platform::Windows) => (ALT, Key::F4),
            (Self::Quit, Platform::MacOs | Platform::Linux) => (PRIMARY, Key::Q),
        };
        Shortcut::new(modifiers, key).ok()
    }

    /// Further keys of the platform for the command, which count while no command has them and the
    /// user has not changed those of this one.
    pub(crate) fn second_shortcut(self, platform: Platform) -> Option<Shortcut> {
        (self == Self::Redo && platform == Platform::Windows)
            .then(|| Shortcut::new(PRIMARY_SHIFT, Key::Z).ok())
            .flatten()
    }
}

/// The digit that stands for the place of a workspace in the full program.
const fn digit(workspace: Workspace) -> Key {
    match workspace {
        Workspace::Plan => Key::Digit1,
        Workspace::Simulate => Key::Digit2,
        Workspace::Build => Key::Digit3,
        Workspace::Manage => Key::Digit4,
        Workspace::Operate => Key::Digit5,
    }
}

/// The platform as messages select by it.
pub(crate) const fn platform_name(platform: Platform) -> &'static str {
    match platform {
        Platform::Windows => "windows",
        Platform::MacOs => "macos",
        Platform::Linux => "linux",
    }
}
