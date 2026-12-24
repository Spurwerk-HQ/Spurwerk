// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How commands start and what they do.

use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_catalogue::api::Article;
use spwk_geometry::api::Placement;
use spwk_l10n::api::Arguments;
use spwk_project::api::Command as Edit;
use spwk_project::api::CommandError;
use spwk_project::api::CopyError;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_kit::api::MenuBar;

use super::OpenDialog;
use super::Workbench;
use crate::arrange_command::Arranged;
use crate::browser::Page;
use crate::clipboard::Clipboard;
use crate::clipboard::Pasting;
use crate::clipboard::ScaleCheck;
use crate::command::Command;
use crate::docking::full_screen::ScreenState;
use crate::docking::monitor::Monitor;
use crate::drawing_command::DrawingAction;
use crate::easement_dialog::EasementDialog;
use crate::joining;
use crate::joining::Joining;
use crate::layout_views::LayoutViews;
use crate::menus;
use crate::parallel_dialog::ParallelDialog;
use crate::paste_dialog::PasteDialog;
use crate::plan_command::PlanCommand;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ArticleObstacle;
use crate::project_flow::ProjectFlow;
use crate::refit_dialog;
use crate::refit_dialog::RefitDialog;
use crate::refusal_text;
use crate::settings_dialog::SettingsDialog;
use crate::situation::Situation;
use crate::track_command::TrackCommand;
use crate::update_dialog::UpdateDialog;
use crate::workspace::Workspace;

impl Workbench {
    /// The command whose keys the user pressed.
    pub(super) fn pressed_command(&self, ui: &Ui) -> Option<Command> {
        self.key_map.take_command(ui, &self.kit)
    }

    /// Shows the menus; returns the command that the user chose.
    pub(super) fn menu_bar(&mut self, ui: &mut Ui) -> Option<Command> {
        let situation = situation(
            ui,
            self.shown,
            &mut self.project,
            (&self.views, &self.clipboard),
        );

        let platform = self.kit.platform();
        let menus = menus::describe(&self.translator, platform, &self.key_map, situation);
        let label = self.translator.text(MessageId::new("menu-bar"));
        let chosen = MenuBar::new("menu-bar", &label, &menus).show(ui, &self.kit)?;
        let mut commands = self.key_map.commands().iter().copied();
        commands.find(|command| command.id() == chosen)
    }

    pub(super) fn run(&mut self, ui: &Ui, command: Command, monitors: &dyn Fn() -> Vec<Monitor>) {
        let situation = situation(
            ui,
            self.shown,
            &mut self.project,
            (&self.views, &self.clipboard),
        );
        if !command.is_available(&situation) {
            return;
        }
        match command {
            Command::File(command) => self.project.run(ui, command, &self.translator),
            Command::Undo => self.project.ask(ui, ProjectRequest::Undo),
            Command::Redo => self.project.ask(ui, ProjectRequest::Redo),
            Command::Plan(command) => {
                let (edit, pieces) = (command.edit(&situation), command.selects(&situation));
                self.run_on_plan(ui, command, edit, pieces);
            }
            Command::Track(command) => {
                let edit = command.edit(&situation);
                let shape = command.shape_dialog(&situation).map(OpenDialog::Shape);
                let cut = command.cut_dialog(&situation).map(OpenDialog::Cut);
                let joining = command.joining(&situation);
                self.run_on_track(ui, command, edit);
                if let Some(dialog) = shape.or(cut) {
                    self.dialog = Some(dialog);
                }
                if let Some(joining) = joining {
                    self.join(ui, joining);
                }
            }
            Command::Use(tool) => {
                self.views.set_tool(tool);
                ui.request_repaint();
            }
            Command::Drawing(command) => match command.action(&situation) {
                Some(DrawingAction::Ask(dialog)) => {
                    self.dialog = Some(OpenDialog::Drawing(dialog));
                }
                Some(DrawingAction::OpenLink(page)) => self.pages.open(ui, Page::Web(page)),
                Some(DrawingAction::Attachments(note)) => {
                    self.project.show_attachments(ui, note);
                }
                None => {}
            },
            Command::Arrange(command) => match command.arranged(&situation) {
                Arranged::Edit(edit) => self.project.ask(ui, ProjectRequest::Edit(edit)),
                Arranged::NoCounterpart(articles) => {
                    let obstacle = ArticleObstacle::NoCounterpart;
                    self.project.tell_obstacle(ui, obstacle, articles);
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
            Command::Packs => self.packs.open(ui),
            Command::UpdateArticles => {
                let state = self.project.state();
                let updates = state.project.article_updates(&state.catalogue);
                self.dialog = Some(OpenDialog::Update(UpdateDialog::new(updates)));
            }
            Command::ProjectSettings => self.dialog = Some(OpenDialog::ProjectSettings),
            Command::Guide => self.open_guide(ui),
            Command::Quit => ui.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    /// Starts `command`, whose change of the Project is `edit` and which selects `pieces`.
    fn run_on_plan(
        &mut self,
        context: &Context,
        command: PlanCommand,
        edit: Option<Edit>,
        pieces: Option<BTreeSet<ObjectId>>,
    ) {
        match command {
            PlanCommand::Zoom(zoom) => self.views.zoom(zoom),
            PlanCommand::SnapToGrid => self.views.grid_mut().toggle_snap(),
            PlanCommand::ShowGrid => self.views.grid_mut().toggle_dots(),
            PlanCommand::Copy => {
                self.copy(context);
            }
            PlanCommand::Cut => self.cut(context),
            PlanCommand::Paste => self.paste(context, ScaleCheck::Needed),
            PlanCommand::SelectAll
            | PlanCommand::SelectConnected
            | PlanCommand::SelectRun
            | PlanCommand::SelectWay
            | PlanCommand::SelectSame
            | PlanCommand::Delete
            | PlanCommand::Lock
            | PlanCommand::Unlock => {}
        }
        if let Some(pieces) = pieces {
            self.views.select(self.project.state(), &pieces);
        }
        if let Some(edit) = edit {
            self.project.ask(context, ProjectRequest::Edit(edit));
        }
        context.request_repaint();
    }

    /// Copies the selected pieces, or tells the user why not; returns whether they were copied.
    fn copy(&mut self, context: &Context) -> bool {
        let pieces = self.views.selection().objects();
        let state = self.project.state();
        match self.clipboard.copy(state, pieces, &self.translator) {
            Ok(names) => {
                context.copy_text(names);
                true
            }
            Err(CopyError::UnknownArticles(articles)) => {
                let obstacle = ArticleObstacle::NotCopied;
                self.project.tell_obstacle(context, obstacle, articles);
                false
            }
            Err(_) => false,
        }
    }

    /// Takes the selected pieces away once they are copied.
    fn cut(&mut self, context: &Context) {
        if self.copy(context) {
            let pieces = self.views.selection().objects().clone();
            let edit = Edit::Remove(pieces);
            self.project.ask(context, ProjectRequest::Edit(edit));
        }
    }

    /// Places copies of what was copied last, shows them and selects them.
    pub(super) fn paste(&mut self, context: &Context, check: ScaleCheck) {
        let state = self.project.state();
        let Some(layer) = self.views.layer_of_new_track(&state.project) else {
            return;
        };
        match self.clipboard.paste(state, layer, check) {
            Pasting::Edit { edit, middle } => {
                self.views.await_new(state);
                self.views.reveal(middle);
                self.project.ask(context, ProjectRequest::Edit(edit));
            }
            Pasting::OtherScale(scales) => {
                self.dialog = Some(OpenDialog::Paste(PasteDialog { scales }));
            }
            Pasting::OtherVersion(articles) => {
                let obstacle = ArticleObstacle::OtherVersion;
                self.project.tell_obstacle(context, obstacle, articles);
            }
            Pasting::Nothing => {}
        }
    }

    /// Starts `command`, whose change of the Project is `edit`.
    fn run_on_track(&mut self, context: &Context, command: TrackCommand, edit: Option<Edit>) {
        match command {
            TrackCommand::Turn(side) => self.views.turn_in_hand(side),
            TrackCommand::Parallel => {
                let pieces = self.views.selection().objects();
                let dialog = ParallelDialog::new(self.project.state(), pieces, &self.translator);
                self.dialog = Some(OpenDialog::Parallel(dialog));
            }
            TrackCommand::Ease => {
                let project = &self.project.state().project;
                let joint = project
                    .track()
                    .eased_joint(self.views.selection().objects());
                let dialog = joint.map(|joint| EasementDialog::new(&joint, project.settings()));
                self.dialog = dialog.map(OpenDialog::Easement);
            }
            TrackCommand::Lengthen => {
                let pieces = self.views.selection().objects();
                let dialog = RefitDialog::of_run(self.project.state(), pieces);
                self.dialog = dialog.map(OpenDialog::Refit);
            }
            TrackCommand::Slide => {
                if let Some(turnout) = self.views.selection().objects().first() {
                    let dialog = RefitDialog::of_turnout(self.project.state(), *turnout);
                    self.dialog = Some(OpenDialog::Refit(dialog));
                }
            }
            TrackCommand::AddStraight
            | TrackCommand::AddCurve(_)
            | TrackCommand::NewShape
            | TrackCommand::ChangeShape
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

impl Workbench {
    /// Fits a turnout into the line of a straight piece and says which gap remains, or why it does
    /// not fit.
    pub(super) fn fit_in(
        &mut self,
        context: &Context,
        article: &Arc<Article>,
        held: Placement,
        line: ObjectId,
    ) {
        let state = self.project.state();
        let project = &state.project;
        let mut articles = refit_dialog::articles_of(state, &[line].into());
        articles.push(Arc::clone(article));
        let straights = project.straights_like(&articles, &state.catalogue);
        let gap = project.settings().tolerance().gap;
        let track = project.track();
        match track.fit_in(article, held, line, &straights, gap) {
            Ok(refit) => {
                if refit.remaining() > gap {
                    let unit = self.preferences.lengths;
                    let rest = self.translator.length_with_unit(refit.remaining(), unit);
                    let values = Arguments::new().text("length", &rest);
                    let id = MessageId::new("fitted-with-gap");
                    self.toasts.push(self.translator.text_with(id, &values));
                }
                self.project
                    .ask(context, ProjectRequest::Edit(Edit::Refit(refit)));
            }
            Err(refusal) => {
                let reason = CommandError::Track(refusal);
                self.toasts
                    .push(refusal_text::refused(reason, &self.translator));
            }
        }
        context.request_repaint();
    }

    /// Brings two free ends together, asks how, or tells the user why they stay apart.
    fn join(&mut self, context: &Context, joining: Joining) {
        match joining {
            Joining::Edit(edit) => self.project.ask(context, ProjectRequest::Edit(edit)),
            Joining::Move(closing) => {
                let unit = self.preferences.lengths;
                self.toasts
                    .push(joining::moved(&closing, unit, &self.translator));
                let edit = Edit::Move {
                    pieces: closing.pieces,
                    movement: closing.movement,
                };
                self.project.ask(context, ProjectRequest::Edit(edit));
            }
            Joining::Choose(dialog) => self.dialog = Some(OpenDialog::Join(dialog)),
            Joining::Refused(refusal) => {
                let reason = CommandError::Track(refusal);
                self.toasts
                    .push(refusal_text::refused(reason, &self.translator));
            }
        }
        context.request_repaint();
    }
}

/// What the commands depend on, in a window with these views of `project` and with what the user
/// copied.
fn situation<'a>(
    context: &Context,
    shown: Workspace,
    project: &'a mut ProjectFlow,
    (views, clipboard): (&'a LayoutViews, &'a Clipboard),
) -> Situation<'a> {
    let abilities = project.abilities();
    let project = project.state();
    Situation {
        abilities,
        shown,
        screen: ScreenState::of(context),
        project,
        selection: views.selection(),
        way: views.way(),
        tool: views.tool(),
        hand: views.hand(),
        grid: views.grid(),
        clipboard,
        layer: views.layer_of_new_track(&project.project),
    }
}
