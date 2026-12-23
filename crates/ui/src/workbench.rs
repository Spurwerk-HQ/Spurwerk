// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The content of the main window (design system 12 §1).

use std::sync::Arc;

use eframe::App;
use eframe::Frame;
use eframe::egui::CentralPanel;
use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_l10n::api::LanguageError;
use spwk_l10n::api::Pack;
use spwk_l10n::api::SOURCE_LANGUAGE;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::Theme;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::MenuBar;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Platform;
use spwk_ui_kit::api::Tabs;

use crate::command::Command;
use crate::key_map::KeyMap;
use crate::menus;
use crate::preferences::PreferenceStore;
use crate::preferences::Preferences;
use crate::settings_dialog::Change;
use crate::settings_dialog::SettingsDialog;
use crate::settings_dialog::SettingsView;
use crate::workspace::Workspace;

/// The title of the main window, which is also its name for assistive technology.
pub(crate) const TITLE: &str = "Spurwerk";

/// What the main window is given at the start.
#[derive(Debug)]
pub struct Setup {
    /// The languages that can be chosen; English is among them.
    pub languages: Vec<Arc<Pack>>,
    /// The default theme and the others that can be chosen.
    pub themes: (InstalledTheme, Vec<InstalledTheme>),
    /// The first workspace and the others of this build.
    pub workspaces: (Workspace, Vec<Workspace>),
    /// What the user chose.
    pub preferences: Preferences,
    /// What the program runs without, in sentences for the user.
    pub notices: Vec<String>,
    /// Keeps what the user changes.
    pub store: Box<dyn PreferenceStore>,
}

/// The workspaces with their menus and the dialogs over them.
pub(crate) struct Workbench {
    languages: Vec<Arc<Pack>>,
    themes: Vec<InstalledTheme>,
    workspaces: Vec<Workspace>,
    preferences: Preferences,
    store: Box<dyn PreferenceStore>,
    translator: Translator,
    kit: Kit,
    key_map: KeyMap,
    shown: Workspace,
    notices: Vec<String>,
    settings: Option<SettingsDialog>,
}

impl Workbench {
    /// Prepares the window's content with the conventions of `platform`.
    pub(crate) fn new(setup: Setup, platform: Platform) -> Result<Self, LanguageError> {
        let (shown, others) = setup.workspaces;
        let workspaces: Vec<_> = [shown].into_iter().chain(others).collect();
        let (default, others) = setup.themes;
        let theme = default.theme().clone();
        let themes = [default].into_iter().chain(others).collect();
        let preferences = setup.preferences;
        let translator = preferences
            .language
            .as_deref()
            .and_then(|tag| Translator::new(&setup.languages, tag).ok());
        let translator = match translator {
            Some(translator) => translator,
            None => Translator::new(&setup.languages, SOURCE_LANGUAGE)?,
        };
        let commands = Command::all(&workspaces);
        let key_map = KeyMap::new(platform, commands, preferences.shortcuts.clone());
        let mut workbench = Self {
            languages: setup.languages,
            themes,
            workspaces,
            preferences,
            store: setup.store,
            translator,
            kit: Kit::new(theme, platform),
            key_map,
            shown,
            notices: setup.notices,
            settings: None,
        };
        if let Some(theme) = workbench.chosen_theme() {
            workbench.kit = Kit::new(theme.clone(), platform);
        }
        Ok(workbench)
    }

    /// Gives `context` the look and the scale that the user chose.
    pub(crate) fn install(&self, context: &Context) {
        self.kit.install(context);
        context.options_mut(|options| options.zoom_with_keyboard = false);
        context.set_zoom_factor(self.preferences.scale.factor());
    }

    /// Draws the window's content and follows what the user does with it.
    pub(crate) fn show(&mut self, ui: &mut Ui) {
        spwk_ui_kit::api::name_window(ui, TITLE);
        let mut command = None;
        if self.settings.is_none() && self.notices.is_empty() {
            let key_map = &self.key_map;
            command = spwk_ui_kit::api::take_shortcut(ui, &self.kit, |keys| key_map.command(keys));
        }
        if self.kit.platform() != Platform::MacOs {
            command = self.menu_bar(ui).or(command);
        }
        self.workspace_tabs(ui);
        if let Some(command) = command {
            self.run(ui, command);
        }

        if !self.notices.is_empty() {
            self.notice_dialog(ui);
        } else if let Some(dialog) = self.settings.take() {
            self.settings = self.settings_dialog(ui, dialog);
        }
    }

    fn chosen_theme(&self) -> Option<&Theme> {
        let id = self.preferences.theme.as_deref()?;
        let theme = self.themes.iter().find(|theme| theme.id() == id)?;
        Some(theme.theme())
    }

    fn menu_bar(&self, ui: &mut Ui) -> Option<Command> {
        let platform = self.kit.platform();
        let menus = menus::describe(&self.translator, platform, &self.key_map, self.shown);
        let label = self.translator.text(MessageId::new("menu-bar"));
        let chosen = MenuBar::new("menu-bar", &label, &menus).show(ui, &self.kit)?;
        let mut commands = self.key_map.commands().iter().copied();
        commands.find(|command| command.id() == chosen)
    }

    /// The workspaces as tabs; an empty one says what belongs there.
    fn workspace_tabs(&mut self, ui: &mut Ui) {
        let translator = &self.translator;
        let names: Vec<_> = self
            .workspaces
            .iter()
            .map(|workspace| translator.text(workspace.descriptor().name))
            .collect();
        let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
        let shown = self.workspaces.iter().position(|one| *one == self.shown);
        let label = translator.text(MessageId::new("workspaces"));
        let chosen = Tabs::new("workspaces", &label, &names).show(
            ui,
            &self.kit,
            shown.unwrap_or_default(),
            |ui, index| {
                if let Some(workspace) = self.workspaces.get(index) {
                    let text = translator.text(workspace.descriptor().description);
                    Paragraph::new("empty", &text).show(ui, &self.kit);
                }
            },
        );
        if let Some(workspace) = chosen.and_then(|index| self.workspaces.get(index)) {
            self.shown = *workspace;
        }
    }

    fn run(&mut self, ui: &Ui, command: Command) {
        match command {
            Command::Show(workspace) => {
                self.shown = workspace;
                ui.request_repaint();
            }
            Command::Settings => self.settings = Some(SettingsDialog::default()),
            Command::Quit => ui.send_viewport_cmd(ViewportCommand::Close),
        }
    }

    fn notice_dialog(&mut self, ui: &Ui) {
        let title = self.translator.text(MessageId::new("notices-title"));
        let close = self.translator.text(MessageId::new("dialog-close"));
        let dialog = Dialog::<()>::new("notices", &title, &close);
        let outcome = dialog.show(ui, &self.kit, |ui| {
            for (index, notice) in self.notices.iter().enumerate() {
                Paragraph::new(index, notice).show(ui, &self.kit);
            }
        });
        if outcome != DialogOutcome::Open {
            self.notices.clear();
        }
    }

    /// Shows the settings and puts a change into effect at once; `None` once they are closed.
    fn settings_dialog(&mut self, ui: &Ui, mut dialog: SettingsDialog) -> Option<SettingsDialog> {
        let view = SettingsView {
            kit: &self.kit,
            translator: &self.translator,
            languages: &self.languages,
            themes: &self.themes,
            theme: self.preferences.theme.as_deref(),
            scale: self.preferences.scale,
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
            }
            Change::Theme(id) => {
                self.preferences.theme = Some(id);
                if let Some(theme) = self.chosen_theme() {
                    self.kit = Kit::new(theme.clone(), self.kit.platform());
                    self.kit.install(ui);
                }
            }
            Change::Scale(scale) => {
                self.preferences.scale = scale;
                ui.set_zoom_factor(scale.factor());
            }
            Change::Shortcut(command, keys) => self.key_map.set(command, keys),
            Change::RestoreShortcuts => self.key_map.restore(),
        }
        self.preferences
            .shortcuts
            .clone_from(self.key_map.changes());
        self.store.save(&self.preferences);
        ui.request_repaint();
    }
}

impl App for Workbench {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| self.show(ui));
    }
}

#[cfg(test)]
mod tests;
