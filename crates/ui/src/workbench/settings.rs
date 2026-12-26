// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs over the workbench and what the user's choices in them do.

use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Catalogue;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::FieldAccess;

use super::OpenDialog;
use super::Workbench;
use crate::article_facts::FactContext;
use crate::collection_desk::CollectionAccess;
use crate::collection_desk::CollectionRequest;
use crate::measure_text::MeasureForm;
use crate::parallel_dialog::Given;
use crate::parallel_dialog::ParallelDialog;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectRequest;
use crate::project_settings_dialog;
use crate::settings_dialog::Change;
use crate::settings_dialog::SettingsDialog;
use crate::settings_dialog::SettingsView;
use crate::vehicle_form::VehicleForm;

impl Workbench {
    /// Shows a dialog that the user opened; `None` once it is closed.
    pub(super) fn show_dialog(&mut self, ui: &Ui, dialog: OpenDialog) -> Option<OpenDialog> {
        match dialog {
            OpenDialog::Settings(dialog) => {
                let dialog = self.settings_dialog(ui, dialog);
                dialog.map(OpenDialog::Settings)
            }
            OpenDialog::ProjectSettings => {
                let outcome = self.project_settings_dialog(ui);
                (outcome == DialogOutcome::Open).then_some(OpenDialog::ProjectSettings)
            }
            OpenDialog::Parallel(mut dialog) => {
                let outcome = self.parallel_dialog(ui, &mut dialog);
                let is_open = self.is_undecided(ui, outcome);
                is_open.then_some(OpenDialog::Parallel(dialog))
            }
            OpenDialog::Shape(mut dialog) => {
                let (_, access) = self.open_project();
                let outcome = dialog.show(ui, self.form(access));
                let is_open = self.is_undecided(ui, outcome);
                is_open.then_some(OpenDialog::Shape(dialog))
            }
            OpenDialog::Drawing(mut dialog) => {
                let (_, access) = self.open_project();
                let outcome = dialog.show(ui, self.form(access));
                let is_open = self.is_undecided(ui, outcome);
                is_open.then_some(OpenDialog::Drawing(dialog))
            }
            OpenDialog::Article(mut dialog) => {
                let catalogue = Arc::clone(&self.project.state().catalogue);
                let context = self.facts(&catalogue);
                let is_open = dialog.show(ui, context) == DialogOutcome::Open;
                is_open.then_some(OpenDialog::Article(dialog))
            }
            OpenDialog::Update(mut dialog) => {
                let (project, _) = self.open_project();
                let catalogue = Arc::clone(&self.project.state().catalogue);
                let outcome = dialog.show(ui, self.facts(&catalogue), &project);
                let is_open = self.is_undecided(ui, outcome);
                is_open.then_some(OpenDialog::Update(dialog))
            }
            OpenDialog::Join(mut dialog) => {
                let (project, access) = self.open_project();
                let outcome = dialog.show(ui, self.form(access), &project);
                let is_open = self.is_undecided(ui, outcome);
                is_open.then_some(OpenDialog::Join(dialog))
            }
            OpenDialog::Refit(mut dialog) => {
                let (project, access) = self.open_project();
                let outcome = dialog.show(ui, self.form(access), &project);
                let is_open = self.is_undecided(ui, outcome);
                is_open.then_some(OpenDialog::Refit(dialog))
            }
            OpenDialog::Cut(dialog) => {
                let (project, _) = self.open_project();
                let outcome = dialog.show(ui, &self.kit, &self.translator, &project);
                let is_open = self.is_undecided(ui, outcome);
                is_open.then_some(OpenDialog::Cut(dialog))
            }
            OpenDialog::Paste(dialog) => match dialog.show(ui, &self.kit, &self.translator) {
                DialogOutcome::Open => Some(OpenDialog::Paste(dialog)),
                DialogOutcome::Cancelled => None,
                DialogOutcome::Chosen(check) => {
                    self.paste(ui, check);
                    self.dialog.take()
                }
            },
            OpenDialog::Gallery(gallery) => self.gallery(ui, gallery).map(OpenDialog::Gallery),
            OpenDialog::Vehicle(form) => self.vehicle_form(ui, form).map(OpenDialog::Vehicle),
            OpenDialog::Easement(mut dialog) => {
                let (project, access) = self.open_project();
                let pieces = self.views.selection().objects();
                let outcome = dialog.show(ui, self.form(access), &project, pieces);
                let is_open = self.is_undecided(ui, outcome);
                is_open.then_some(OpenDialog::Easement(dialog))
            }
        }
    }

    /// Shows the data of a vehicle; `None` once the user has decided.
    fn vehicle_form(&mut self, ui: &Ui, mut form: Box<VehicleForm>) -> Option<Box<VehicleForm>> {
        let access = match self.project.state().collection.access {
            CollectionAccess::Editable => FieldAccess::Editable,
            CollectionAccess::ReadOnly(_) => FieldAccess::ReadOnly,
        };
        match form.show(ui, self.form(access)) {
            DialogOutcome::Open => Some(form),
            DialogOutcome::Cancelled => None,
            DialogOutcome::Chosen(edit) => {
                let request = CollectionRequest::Execute(edit);
                self.project.ask(ui, ProjectRequest::Collection(request));
                None
            }
        }
    }

    fn parallel_dialog(&mut self, ui: &Ui, dialog: &mut ParallelDialog) -> DialogOutcome<Edit> {
        let (project, access) = self.open_project();
        let selection = self.views.selection();
        let pieces = selection.objects();
        let focused = selection.focused().filter(|piece| pieces.contains(piece));
        let lead = focused.or_else(|| pieces.first().copied());
        let layer = self.views.layer_of_new_track(&project);
        let Some((lead, layer)) = lead.zip(layer) else {
            return DialogOutcome::Cancelled;
        };
        let given = Given {
            project: &project,
            pieces,
            lead,
            layer,
        };
        dialog.show(ui, self.form(access), given)
    }

    /// Carries out the edit that the user chose in a dialog; returns whether they have yet to
    /// decide.
    fn is_undecided(&mut self, ui: &Ui, outcome: DialogOutcome<Edit>) -> bool {
        match outcome {
            DialogOutcome::Open => true,
            DialogOutcome::Cancelled => false,
            DialogOutcome::Chosen(edit) => {
                if matches!(edit, Edit::PlaceFree { .. } | Edit::Annotate { .. }) {
                    self.views.await_new(self.project.state());
                }
                self.project.ask(ui, ProjectRequest::Edit(edit));
                false
            }
        }
    }

    /// The open Project and what fields may change of it.
    fn open_project(&mut self) -> (Arc<Project>, FieldAccess) {
        let state = self.project.state();
        let access = match state.access {
            ProjectAccess::Editable => FieldAccess::Editable,
            ProjectAccess::ReadOnly(_) => FieldAccess::ReadOnly,
        };
        (Arc::clone(&state.project), access)
    }

    /// How the articles of `catalogue` are described.
    fn facts<'a>(&'a self, catalogue: &'a Catalogue) -> FactContext<'a> {
        FactContext {
            kit: &self.kit,
            translator: &self.translator,
            unit: self.preferences.lengths,
            catalogue,
        }
    }

    /// How fields show the measures of a Project.
    fn form(&self, access: FieldAccess) -> MeasureForm<'_> {
        MeasureForm {
            kit: &self.kit,
            translator: &self.translator,
            unit: self.preferences.lengths,
            access,
            no_value: MessageId::new("value-not-set"),
        }
    }

    /// Shows the settings of the Project, each change of which is an edit of its own.
    fn project_settings_dialog(&mut self, ui: &Ui) -> DialogOutcome<()> {
        let (project, access) = self.open_project();
        let form = self.form(access);
        let (outcome, changed) = project_settings_dialog::show(ui, form, project.settings());
        if let Some(settings) = changed {
            let edit = Edit::ChangeSettings(settings);
            self.project.ask(ui, ProjectRequest::Edit(edit));
        }
        outcome
    }

    /// Shows the settings and puts a change into effect at once; `None` once they are closed.
    fn settings_dialog(&mut self, ui: &Ui, mut dialog: SettingsDialog) -> Option<SettingsDialog> {
        let replaced = match self.themes.as_slice() {
            [default, others @ ..] => self.look.replaced(default, others, &self.preferences.look),
            [] => Vec::new(),
        };
        let view = SettingsView {
            kit: &self.kit,
            translator: &self.translator,
            languages: &self.languages,
            themes: &self.themes,
            look: &self.preferences.look,
            platform_look: self.look.platform(),
            replaced,
            scale: self.preferences.scale,
            display: self.preferences.display,
            wheel: self.preferences.wheel,
            lengths: self.preferences.lengths,
            pre_release_question: self.preferences.pre_release_question,
            autosave: self.preferences.autosave,
            key_map: &self.key_map,
            save: self.store.state(),
        };
        let (outcome, change) = dialog.show(ui, &view);
        if let Some(change) = change {
            self.apply(ui, change);
        }
        (outcome == DialogOutcome::Open).then_some(dialog)
    }

    fn apply(&mut self, ui: &Ui, change: Change) {
        match change {
            Change::Language(tag) => {
                let Ok(translator) = Translator::new(&self.languages, &tag) else {
                    return;
                };
                self.translator = translator;
                self.preferences.language = Some(tag);
                self.apply_look(ui);
            }
            Change::Look(look) => {
                self.preferences.look = look;
                self.apply_look(ui);
            }
            Change::Scale(scale) => {
                self.preferences.scale = scale;
                ui.set_zoom_factor(self.zoom());
            }
            Change::Display(path) => self.preferences.display = path,
            Change::Wheel(wheel) => self.preferences.wheel = wheel,
            Change::Lengths(unit) => self.preferences.lengths = unit,
            Change::PreReleases(question) => self.preferences.pre_release_question = question,
            Change::Autosave(autosave) => {
                self.preferences.autosave = autosave;
                self.project.ask(ui, ProjectRequest::Autosave(autosave));
            }
            Change::Shortcut(command, keys) => self.key_map.set(command, keys),
            Change::RestoreShortcuts => self.key_map.restore(),
        }
        self.preferences
            .shortcuts
            .clone_from(self.key_map.changes());
        self.save();
        ui.request_repaint();
    }
}
