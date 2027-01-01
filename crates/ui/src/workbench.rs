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
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Platform;
use spwk_ui_kit::api::Toast;

use crate::accessories::Accessories;
use crate::command::Command;
use crate::docking::arrangement::WindowPlace;
use crate::docking::desktop;
use crate::docking::docks::Docks;
use crate::docking::full_screen::FullScreen;
use crate::docking::full_screen::ScreenChange;
use crate::docking::monitor::Monitor;
use crate::docking::open_window::PlaceWatch;
use crate::feedback::Feedback;
use crate::file_request::FileRequest;
use crate::floating_notice::NoticeState;
use crate::help::Help;
use crate::key_map::KeyMap;
use crate::look::Look;
use crate::look::TouchStart;
use crate::menus::MenuReach;
use crate::platform_menus::PlatformMenus;
#[cfg(target_os = "linux")]
use crate::preferences::DisplayPath;
use crate::preferences::FloatingNotice;
use crate::preferences::PreferenceStore;
use crate::preferences::Preferences;
use crate::project_flow::ProjectFlow;
use crate::project_text;
use crate::protocol_monitor::ProtocolMonitor;
use crate::quit_flow::QuitChoice;
use crate::quit_flow::QuitFlow;
use crate::safety::Safety;
use crate::settings_dialog::SettingsDialog;
use crate::setup::Setup;
use crate::stop_desk::LastStop;
use crate::supervision::Supervision;
use crate::supervision::WindowWaker;
use crate::throttles::Throttles;
use crate::workspace::Workspace;

/// The name of the program, and the title of the main window until its first frame.
pub(crate) const TITLE: &str = "Spurwerk";

/// How long nothing changes before the arrangement of the windows is saved.
const SAVE_PAUSE: Duration = Duration::from_millis(500);

/// The workspaces with their menus and the dialogs over them.
pub(crate) struct Workbench {
    languages: Languages,
    themes: Vec<InstalledTheme>,
    look: Look,
    workspaces: Vec<Workspace>,
    preferences: Preferences,
    store: Box<dyn PreferenceStore>,
    translator: Translator,
    kit: Kit,
    key_map: KeyMap,
    /// The menu bar of the platform; without it the window has one.
    platform_menus: Option<PlatformMenus>,
    shown: Workspace,
    notices: Vec<String>,
    settings: Option<SettingsDialog>,
    help: Help,
    project: ProjectFlow,
    quit: QuitFlow,
    safety: Safety,
    throttles: Throttles,
    accessories: Accessories,
    feedback: Feedback,
    monitor: ProtocolMonitor,
    last_stop: Box<dyn LastStop>,
    supervision: Box<dyn Supervision>,
    /// The title that the main window has.
    title: String,
    docks: Docks,
    /// Follows the place of the main window.
    place: PlaceWatch,
    screen: FullScreen,
    /// Whether the notice about floating windows is open.
    floating_notice: NoticeState,
    toast: Option<Toast>,
    /// When the user last changed something that is not saved yet.
    changed_at: Option<f64>,
}

impl Workbench {
    /// Prepares the window's content with the conventions of `platform`.
    pub(crate) fn new(setup: Setup, platform: Platform) -> Result<Self, LanguageError> {
        let (shown, others) = setup.workspaces;
        let workspaces: Vec<_> = [shown].into_iter().chain(others).collect();
        let (default, others) = setup.themes;
        let preferences = setup.preferences;
        let look = Look::new(setup.looks);
        let kit = look.kit(&default, &others, &preferences, platform);
        let themes = [default].into_iter().chain(others).collect();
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
        Ok(Self {
            languages: setup.languages,
            themes,
            workspaces,
            preferences,
            store: setup.store,
            translator,
            kit,
            look,
            key_map,
            platform_menus: setup.menu_bar.map(PlatformMenus::new),
            shown,
            notices: setup.notices,
            settings: None,
            help: Help::new(setup.guide),
            project: ProjectFlow::new(setup.desk, FileRequest::new(setup.chooser, setup.places)),
            quit: QuitFlow::default(),
            safety: Safety::new(setup.operation, setup.stop, setup.stop_trigger),
            throttles: Throttles::default(),
            accessories: Accessories::default(),
            feedback: Feedback::default(),
            monitor: ProtocolMonitor::new(setup.messages, setup.records),
            last_stop: setup.last_stop,
            supervision: setup.supervision,
            title: TITLE.to_owned(),
            docks,
            place: PlaceWatch::new(0.0),
            screen,
            floating_notice: NoticeState::Closed,
            toast: None,
            changed_at: None,
        })
    }

    /// Gives `context` the look and the scale that the user chose.
    pub(crate) fn install(&mut self, context: &Context) {
        self.look.wake(context);
        self.kit.install(context);
        context.add_plugin(self.safety.stop_keys());
        self.supervision
            .keep_awake(WindowWaker::new(context.clone()));
        context.options_mut(|options| options.zoom_with_keyboard = false);
        context.set_zoom_factor(self.zoom());
        if let Some(menus) = &mut self.platform_menus {
            let commands = self.key_map.commands().iter();
            menus.install(commands.map(|command| command.id()).collect(), context);
            self.follow_platform_menus(context, MenuReach::Everything);
        }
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

    /// Leaves the text scale on text alone when X11 includes it in the display scale.
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn take_text_out_of_display(&mut self) {
        self.look.take_text_out_of_display();
    }

    /// The scale relative to the display.
    pub(crate) fn zoom(&self) -> f32 {
        self.look.zoom(self.preferences.scale.factor())
    }

    /// Draws the window's content and follows what the user does with it.
    ///
    /// `monitors` lists the monitors of the desktop, as far as it tells them.
    pub(crate) fn show(&mut self, ui: &mut Ui, monitors: &dyn Fn() -> Vec<Monitor>) {
        self.quit.hear(ui, &self.safety);
        let touch = TouchStart::in_viewport(ui);
        let await_input = touch.is_some() || !self.docks.arrangement().floating.is_empty();
        if !await_input && self.look.follow(ui, None) {
            self.apply_theme(ui);
        }
        self.update_title(ui);
        let confined = panels::needs_tool_scroll(ui, &self.kit);
        let mut command = None;
        let is_modal = self.has_dialog() || self.docks.has_dialog();
        if self.platform_menus.is_some() {
            let reach = if is_modal {
                MenuReach::BehindDialog
            } else {
                MenuReach::Everything
            };
            command = self.follow_platform_menus(ui, reach);
        } else {
            if !is_modal {
                let key_map = &self.key_map;
                let wanted = |keys| key_map.command(keys);
                command = spwk_ui_kit::api::take_shortcut(ui, &self.kit, wanted);
            }
            if !confined {
                command = self.menu_bar(ui).or(command);
            }
        }
        let safety = self.safety.follow(ui);
        self.quit.guard(ui, &mut self.project, &safety);
        let dialogs = self.safety.platform_dialogs();
        self.project.files().set_platform_dialogs(dialogs);
        let action = safety.show(ui, &self.kit, &self.translator);
        let answer = self.floating_notice.show(ui, &self.kit, &self.translator);
        if answer == Some(FloatingNotice::Unwanted) {
            self.preferences.floating_notice = FloatingNotice::Unwanted;
            self.note_change(ui);
        }
        let events = if confined {
            self.scrolled_tools(ui, monitors, &safety, &mut command)
        } else {
            self.safety.show_status(ui, &self.kit, &self.translator);
            self.workspace_tabs(ui, monitors, &safety)
        };
        if let Some(action) = action.or(events.safety) {
            self.act(action);
        }
        self.drive();
        self.tell_release(ui, &safety);
        if let Some(command) = command.or(events.command) {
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
        self.project.show(ui, &self.kit, &self.translator);
        self.follow_monitor(ui);
        let quit = self.quit.show(ui, &self.kit, &self.translator, &safety);
        if quit == QuitChoice::Stay {
            self.project.stay();
        }
        self.help.show(ui, &self.kit, &self.translator);
        if let Some(place) = self.place.follow_window(ui) {
            self.preferences.window = Some(place);
            self.note_change(ui);
        }
        self.save_when_quiet(ui);
        if await_input && self.look.follow(ui, touch.or(events.touch)) {
            self.apply_theme(ui);
        }
    }

    /// Gives the window the name of the Project, also for assistive technology.
    fn update_title(&mut self, ui: &Ui) {
        let platform = self.kit.platform();
        let title = project_text::window_title(self.project.state(), &self.translator, platform);
        spwk_ui_kit::api::name_window(ui, &title);
        if title != self.title {
            ui.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// Whether a dialog of the workbench itself is open.
    fn has_dialog(&self) -> bool {
        self.settings.is_some()
            || !self.notices.is_empty()
            || self.screen.has_dialog()
            || self.help.has_dialog()
            || self.project.is_modal()
            || self.quit.is_modal()
            || self.monitor.is_modal()
    }

    fn note_screen(&mut self, context: &Context, change: Option<ScreenChange>) {
        if let Some(change) = change {
            self.preferences.full_screen = change.monitor();
            self.note_change(context);
        }
    }

    fn apply_theme(&mut self, context: &Context) {
        if let [default, others @ ..] = self.themes.as_slice() {
            self.kit = self
                .look
                .kit(default, others, &self.preferences, self.kit.platform());
            self.kit.install(context);
            context.set_zoom_factor(self.zoom());
            context.request_repaint();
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
}

impl App for Workbench {
    /// Runs also while the window is hidden, and then without a frame.
    fn logic(&mut self, _context: &Context, _frame: &mut Frame) {
        self.supervision.beat();
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        let window = frame.winit_window();
        let monitors = || window.map_or_else(Vec::new, |window| desktop::monitors(window));
        CentralPanel::default().show(ui, |ui| self.show(ui, &monitors));
    }

    /// May be the last thing that the program does.
    fn on_exit(&mut self) {
        self.last_stop.stop_layout();
        if self.changed_at.is_some() {
            self.save();
        }
    }
}

mod commands;
mod help;
mod menus;
mod operation;
mod panels;
mod settings;

#[cfg(test)]
mod tests;
