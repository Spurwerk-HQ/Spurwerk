// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The content of the main window (design system 12 §1).

use std::time::Duration;

use eframe::App;
use eframe::Frame;
use eframe::egui::CentralPanel;
use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_l10n::api::LanguageError;
use spwk_l10n::api::Languages;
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
use crate::docking::arrangement::WindowPlace;
use crate::docking::desktop;
use crate::docking::docks::DockContext;
use crate::docking::docks::DockEvents;
use crate::docking::docks::DockKeys;
use crate::docking::docks::Docks;
use crate::docking::full_screen::FullScreen;
use crate::docking::full_screen::ScreenChange;
use crate::docking::full_screen::ScreenState;
use crate::docking::monitor::Monitor;
use crate::docking::open_window::PlaceWatch;
use crate::floating_notice::NoticeState;
use crate::help::GuideTopic;
use crate::help::Help;
use crate::key_map::KeyMap;
use crate::menus;
#[cfg(target_os = "linux")]
use crate::preferences::DisplayPath;
use crate::preferences::FloatingNotice;
use crate::preferences::PreferenceStore;
use crate::preferences::Preferences;
use crate::settings_dialog::Change;
use crate::settings_dialog::SettingsDialog;
use crate::settings_dialog::SettingsView;
use crate::setup::Setup;
use crate::workspace::Workspace;

/// The title of the main window, which is also its name for assistive technology.
pub(crate) const TITLE: &str = "Spurwerk";

/// How long nothing changes before the arrangement of the windows is saved.
const SAVE_PAUSE: Duration = Duration::from_millis(500);

/// The workspaces with their menus and the dialogs over them.
pub(crate) struct Workbench {
    languages: Languages,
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
    help: Help,
    docks: Docks,
    /// Follows the place of the main window.
    place: PlaceWatch,
    screen: FullScreen,
    /// Whether the notice about floating windows is open.
    floating_notice: NoticeState,
    /// When the user last changed something that is not saved yet.
    changed_at: Option<f64>,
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
        let docks = Docks::new(shown, preferences.arrangements.get(&shown));
        let screen = FullScreen::new(preferences.full_screen);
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
            help: Help::new(setup.guide),
            docks,
            place: PlaceWatch::new(0.0),
            screen,
            floating_notice: NoticeState::Closed,
            changed_at: None,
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
        context.set_zoom_factor(self.zoom());
    }

    /// Where the main window was last.
    pub(crate) const fn window_place(&self) -> Option<&WindowPlace> {
        self.preferences.window.as_ref()
    }

    /// How the user wants the program to reach the desktop.
    #[cfg(target_os = "linux")]
    pub(crate) const fn display_path(&self) -> DisplayPath {
        self.preferences.display
    }

    /// Tells the user that the program runs through Wayland although X11 is chosen.
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn note_missing_x11(&mut self) {
        let text = self.translator.text(MessageId::new("display-no-x11"));
        self.notices.push(text.into_owned());
    }

    /// The factor by which everything in the windows is larger than normal.
    pub(crate) fn zoom(&self) -> f32 {
        self.preferences.scale.factor()
    }

    /// Draws the window's content and follows what the user does with it.
    ///
    /// `monitors` lists the monitors of the desktop, as far as it tells them.
    pub(crate) fn show(&mut self, ui: &mut Ui, monitors: &dyn Fn() -> Vec<Monitor>) {
        spwk_ui_kit::api::name_window(ui, TITLE);
        let mut command = None;
        let is_modal = self.has_dialog() || self.docks.has_dialog();
        if !is_modal {
            let key_map = &self.key_map;
            command = spwk_ui_kit::api::take_shortcut(ui, &self.kit, |keys| key_map.command(keys));
        }
        if self.kit.platform() != Platform::MacOs {
            command = self.menu_bar(ui).or(command);
        }
        let answer = self.floating_notice.show(ui, &self.kit, &self.translator);
        if answer == Some(FloatingNotice::Unwanted) {
            self.preferences.floating_notice = FloatingNotice::Unwanted;
            self.note_change(ui);
        }
        let started = self.workspace_tabs(ui, monitors);
        if let Some(command) = command.or(started) {
            self.run(ui, command, monitors);
        }

        if !self.notices.is_empty() {
            self.notice_dialog(ui);
        } else if let Some(dialog) = self.settings.take() {
            self.settings = self.settings_dialog(ui, dialog);
        }

        if is_modal {
            self.help_in_dialog(ui);
        }

        let change = self.screen.show(ui, &self.kit, &self.translator, monitors);
        self.note_screen(ui, change);
        self.help.show(ui, &self.kit, &self.translator);
        if let Some(place) = self.place.follow_window(ui) {
            self.preferences.window = Some(place);
            self.note_change(ui);
        }
        self.save_when_quiet(ui);
    }

    /// Whether a dialog of the workbench itself is open.
    const fn has_dialog(&self) -> bool {
        self.settings.is_some()
            || !self.notices.is_empty()
            || self.screen.has_dialog()
            || self.help.has_dialog()
    }

    /// Opens the guide from an open dialog, unless the dialog used the keys itself.
    fn help_in_dialog(&mut self, ui: &Ui) {
        let key_map = &self.key_map;
        let is_help = |keys| key_map.command(keys).filter(|one| *one == Command::Guide);
        if spwk_ui_kit::api::take_shortcut(ui, &self.kit, is_help).is_some() {
            self.open_guide(ui);
        }
    }

    /// Opens the guide at the chapter for what is on the screen.
    fn open_guide(&mut self, context: &Context) {
        let topic = if !self.notices.is_empty() {
            GuideTopic::Data
        } else if self.settings.is_some() {
            GuideTopic::Settings
        } else {
            GuideTopic::Workbench
        };
        self.help.open(context, topic, &self.translator);
    }

    fn note_screen(&mut self, context: &Context, change: Option<ScreenChange>) {
        if let Some(change) = change {
            self.preferences.full_screen = change.monitor();
            self.note_change(context);
        }
    }

    fn chosen_theme(&self) -> Option<&Theme> {
        let id = self.preferences.theme.as_deref()?;
        let theme = self.themes.iter().find(|theme| theme.id() == id)?;
        Some(theme.theme())
    }

    fn menu_bar(&self, ui: &mut Ui) -> Option<Command> {
        let platform = self.kit.platform();
        let menus = menus::describe(
            &self.translator,
            platform,
            &self.key_map,
            self.shown,
            ScreenState::of(ui),
        );
        let label = self.translator.text(MessageId::new("menu-bar"));
        let chosen = MenuBar::new("menu-bar", &label, &menus).show(ui, &self.kit)?;
        let mut commands = self.key_map.commands().iter().copied();
        commands.find(|command| command.id() == chosen)
    }

    /// The workspaces as tabs with the panels of the one that is shown; returns the command that
    /// the user started in a floating window.
    fn workspace_tabs(
        &mut self,
        ui: &mut Ui,
        monitors: &dyn Fn() -> Vec<Monitor>,
    ) -> Option<Command> {
        if self.docks.workspace() != self.shown {
            let arranged = self.preferences.arrangements.get(&self.shown);
            self.docks = Docks::new(self.shown, arranged);
        }
        let translator = &self.translator;
        let names: Vec<_> = self
            .workspaces
            .iter()
            .map(|workspace| translator.text(workspace.descriptor().name))
            .collect();
        let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
        let shown = self.workspaces.iter().position(|one| *one == self.shown);
        let label = translator.text(MessageId::new("workspaces"));
        let is_modal = self.has_dialog();
        let context = DockContext {
            kit: &self.kit,
            translator,
            keys: if is_modal {
                DockKeys::Held
            } else {
                DockKeys::Commands(&self.key_map)
            },
            notice: self.floating_notice,
            monitors,
        };
        let docks = &mut self.docks;
        let mut events = DockEvents::default();
        let chosen = Tabs::new("workspaces", &label, &names).show(
            ui,
            &self.kit,
            shown.unwrap_or_default(),
            |ui, _| events = docks.show(ui, context),
        );
        if let Some(workspace) = chosen.and_then(|index| self.workspaces.get(index)) {
            self.shown = *workspace;
        }
        self.follow_docks(ui, events);
        events.command
    }

    fn follow_docks(&mut self, ui: &Ui, events: DockEvents) {
        if events.is_changed {
            let arrangement = self.docks.arrangement().clone();
            let arrangements = &mut self.preferences.arrangements;
            arrangements.insert(self.docks.workspace(), arrangement);
            self.note_change(ui);
        }
        if events.has_floated
            && self.preferences.floating_notice == FloatingNotice::Wanted
            && spwk_ui_kit::api::has_assistive_technology(ui)
        {
            self.floating_notice = NoticeState::Open;
            ui.request_repaint();
        }
        if events.awaits_notice {
            self.floating_notice = NoticeState::Awaited;
            ui.request_repaint();
        }
    }

    fn note_change(&mut self, context: &Context) {
        self.changed_at = Some(context.input(|input| input.time));
    }

    /// Saves once nothing has changed for a moment, or when the window closes.
    fn save_when_quiet(&mut self, context: &Context) {
        let Some(changed_at) = self.changed_at else {
            return;
        };
        let (now, is_closing) =
            context.input(|input| (input.time, input.viewport().close_requested()));
        if is_closing || now - changed_at >= SAVE_PAUSE.as_secs_f64() {
            self.save();
        } else {
            context.request_repaint_after(SAVE_PAUSE);
        }
    }

    fn save(&mut self) {
        self.changed_at = None;
        self.store.save(&self.preferences);
    }

    fn run(&mut self, ui: &Ui, command: Command, monitors: &dyn Fn() -> Vec<Monitor>) {
        match command {
            Command::FullScreen => {
                let change = self.screen.toggle(ui, &monitors());
                self.note_screen(ui, change);
            }
            Command::Show(workspace) => {
                self.shown = workspace;
                ui.request_repaint();
            }
            Command::Settings => self.settings = Some(SettingsDialog::default()),
            Command::Guide => self.open_guide(ui),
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
            display: self.preferences.display,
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
            Change::Display(path) => self.preferences.display = path,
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

impl App for Workbench {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        let window = frame.winit_window();
        let monitors = || window.map_or_else(Vec::new, |window| desktop::monitors(window));
        CentralPanel::default().show(ui, |ui| self.show(ui, &monitors));
    }

    fn on_exit(&mut self) {
        if self.changed_at.is_some() {
            self.save();
        }
    }
}

#[cfg(test)]
mod tests;
