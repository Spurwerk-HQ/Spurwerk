// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How commands start and what they do.

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::MenuBar;

use super::OpenDialog;
use super::Workbench;
use crate::arrange_command::Arranged;
use crate::command::Command;
use crate::docking::full_screen::ScreenState;
use crate::docking::monitor::Monitor;
use crate::layout_views::LayoutViews;
use crate::menus;
use crate::plan_command::PlanCommand;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ProjectFlow;
use crate::settings_dialog::SettingsDialog;
use crate::situation::Situation;
use crate::track_command::TrackCommand;
use crate::workspace::Workspace;

impl Workbench {
    /// The command whose keys the user pressed.
    pub(super) fn pressed_command(&self, ui: &Ui) -> Option<Command> {
        self.key_map.take_command(ui, &self.kit)
    }

    /// Shows the menus; returns the command that the user chose.
    pub(super) fn menu_bar(&mut self, ui: &mut Ui) -> Option<Command> {
        let situation = situation(ui, self.shown, &mut self.project, &self.views);

        let platform = self.kit.platform();
        let menus = menus::describe(&self.translator, platform, &self.key_map, situation);
        let label = self.translator.text(MessageId::new("menu-bar"));
        let chosen = MenuBar::new("menu-bar", &label, &menus).show(ui, &self.kit)?;
        let mut commands = self.key_map.commands().iter().copied();
        commands.find(|command| command.id() == chosen)
    }

    pub(super) fn run(&mut self, ui: &Ui, command: Command, monitors: &dyn Fn() -> Vec<Monitor>) {
        let situation = situation(ui, self.shown, &mut self.project, &self.views);
        if !command.is_available(&situation) {
            return;
        }
        match command {
            Command::File(command) => self.project.run(ui, command, &self.translator),
            Command::Undo => self.project.ask(ui, ProjectRequest::Undo),
            Command::Redo => self.project.ask(ui, ProjectRequest::Redo),
            Command::Plan(command) => {
                let (edit, pieces) = (command.edit(&situation), command.selects(&situation));
                if let Some(pieces) = pieces {
                    self.views.select(self.project.state(), &pieces);
                }
                if let PlanCommand::Zoom(zoom) = command {
                    self.views.zoom(zoom);
                }
                if command == PlanCommand::SnapToGrid {
                    self.views.toggle_grid_snap();
                }
                if let Some(edit) = edit {
                    self.project.ask(ui, ProjectRequest::Edit(edit));
                }
                ui.request_repaint();
            }
            Command::Track(command) => {
                let edit = command.edit(&situation);
                self.run_on_track(ui, command, edit);
            }
            Command::Arrange(command) => match command.arranged(&situation) {
                Arranged::Edit(edit) => self.project.ask(ui, ProjectRequest::Edit(edit)),
                Arranged::NoCounterpart(articles) => {
                    self.project.tell_no_counterpart(ui, articles);
                }
                Arranged::Nothing => {}
            },
            Command::FullScreen => {
                let change = self.screen.toggle(ui, &monitors());
                self.note_screen(ui, change);
            }
            Command::Show(workspace) => {
                self.shown = workspace;
                ui.request_repaint();
            }
            Command::Settings => {
                self.dialog = Some(OpenDialog::Settings(SettingsDialog::default()));
            }
            Command::ProjectSettings => self.dialog = Some(OpenDialog::ProjectSettings),
            Command::Guide => self.open_guide(ui),
            Command::Quit => ui.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    /// Starts `command`, whose change of the Project is `edit`.
    fn run_on_track(&mut self, context: &Context, command: TrackCommand, edit: Option<Edit>) {
        match command {
            TrackCommand::Use(tool) => self.views.set_tool(tool),
            TrackCommand::Turn(side) => self.views.turn_in_hand(side),
            TrackCommand::AddStraight
            | TrackCommand::AddCurve(_)
            | TrackCommand::Join
            | TrackCommand::Separate
            | TrackCommand::Halve
            | TrackCommand::Merge => {}
        }
        if let Some(edit) = edit {
            if command.makes_pieces() {
                self.views.await_new(self.project.state());
            }
            self.project.ask(context, ProjectRequest::Edit(edit));
        }
        context.request_repaint();
    }
}

/// What the commands depend on, in a window with these views of `project`.
fn situation<'a>(
    context: &Context,
    shown: Workspace,
    project: &'a mut ProjectFlow,
    views: &'a LayoutViews,
) -> Situation<'a> {
    let export = project.export_state();
    let project = project.state();
    Situation {
        export,
        shown,
        screen: ScreenState::of(context),
        project,
        selection: views.selection(),
        way: views.way(),
        tool: views.tool(),
        hand: views.hand(),
        grid_snap: views.grid_snap(),
        layer: views.layer_of_new_track(&project.project),
    }
}
