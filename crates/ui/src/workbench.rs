// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The content of the main window (design system 12 §1).

use std::time::Duration;

use eframe::App;
use eframe::Frame;
use eframe::egui::CentralPanel;
use eframe::egui::Context;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use eframe::egui::vec2;
use spwk_l10n::api::LanguageError;
use spwk_l10n::api::Languages;
use spwk_l10n::api::SOURCE_LANGUAGE;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::Menu;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::LengthToken;
use spwk_theme::api::Theme;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::MenuBar;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Platform;
use spwk_ui_kit::api::Tabs;
use spwk_ui_kit::api::Toast;

use crate::accessories::Accessories;
use crate::command::Command;
use crate::docking::arrangement::WindowPlace;
use crate::docking::desktop;
use crate::docking::docks::DockContext;
use crate::docking::docks::DockEvents;
use crate::docking::docks::DockKeys;
use crate::docking::docks::Docks;
use crate::docking::focus_cycle::Stop;
use crate::docking::full_screen::FullScreen;
use crate::docking::full_screen::ScreenChange;
use crate::docking::full_screen::ScreenState;
use crate::docking::monitor::Monitor;
use crate::docking::open_window::PlaceWatch;
use crate::docking::panel::Panel;
use crate::feedback::Feedback;
use crate::file_request::FileRequest;
use crate::floating_notice::NoticeState;
use crate::help::GuideTopic;
use crate::help::Help;
use crate::key_map::KeyMap;
use crate::menus;
use crate::menus::MenuReach;
use crate::menus::MenuState;
use crate::operation_view::OperationView;
use crate::platform_menus::PlatformMenus;
#[cfg(target_os = "linux")]
use crate::preferences::DisplayPath;
use crate::preferences::FloatingNotice;
use crate::preferences::PreferenceStore;
use crate::preferences::Preferences;
use crate::project_desk::ProjectRequest;
use crate::project_flow::ProjectFlow;
use crate::project_text;
use crate::protocol_monitor::ProtocolMonitor;
use crate::quit_flow::QuitChoice;
use crate::quit_flow::QuitFlow;
use crate::safety::Safety;
use crate::safety::SafetyView;
use crate::settings_dialog::SettingsDialog;
use crate::setup::Setup;
use crate::supervision::Supervision;
use crate::supervision::WindowWaker;
use crate::throttles::Throttles;
use crate::workspace::Workspace;

/// The name of the program, and the title of the main window until its first frame.
pub(crate) const TITLE: &str = "Spurwerk";

/// How long nothing changes before the arrangement of the windows is saved.
const SAVE_PAUSE: Duration = Duration::from_millis(500);

/// The least height of a panel with a table, in heights of a row.
const TABLE_PANEL_ROWS: f32 = 10.0;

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
            supervision: setup.supervision,
            title: TITLE.to_owned(),
            docks,
            place: PlaceWatch::new(0.0),
            screen,
            floating_notice: NoticeState::Closed,
            toast: None,
            changed_at: None,
        };
        if let Some(theme) = workbench.chosen_theme() {
            workbench.kit = Kit::new(theme.clone(), platform);
        }
        Ok(workbench)
    }

    /// Gives `context` the look and the scale that the user chose.
    pub(crate) fn install(&mut self, context: &Context) {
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

    /// The factor by which everything in the windows is larger than normal.
    pub(crate) fn zoom(&self) -> f32 {
        self.preferences.scale.factor()
    }

    /// Draws the window's content and follows what the user does with it.
    ///
    /// `monitors` lists the monitors of the desktop, as far as it tells them.
    pub(crate) fn show(&mut self, ui: &mut Ui, monitors: &dyn Fn() -> Vec<Monitor>) {
        self.update_title(ui);
        let closing = self.project.guard_closing(ui);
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
            command = self.menu_bar(ui).or(command);
        }
        let safety = self.safety.follow(ui);
        self.quit.guard(ui, closing, &safety);
        let dialogs = self.safety.platform_dialogs();
        self.project.files().set_platform_dialogs(dialogs);
        let action = safety.show(ui, &self.kit, &self.translator);
        let answer = self.floating_notice.show(ui, &self.kit, &self.translator);
        if answer == Some(FloatingNotice::Unwanted) {
            self.preferences.floating_notice = FloatingNotice::Unwanted;
            self.note_change(ui);
        }
        self.safety.show_status(ui, &self.kit, &self.translator);
        let events = self.workspace_tabs(ui, monitors, &safety);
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
        } else if self.project.is_modal() {
            GuideTopic::Project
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

    fn menu_bar(&mut self, ui: &mut Ui) -> Option<Command> {
        let menus = self.menus(ui, MenuReach::Everything);
        let label = self.translator.text(MessageId::new("menu-bar"));
        let chosen = MenuBar::new("menu-bar", &label, &menus).show(ui, &self.kit)?;
        self.command(chosen)
    }

    /// Shows the present menus in the menu bar of the platform and returns what the user chose
    /// there; when the platform refuses them, the window gets its own menu bar.
    fn follow_platform_menus(&mut self, context: &Context, reach: MenuReach) -> Option<Command> {
        let menus = self.menus(context, reach);
        let platform_menus = self.platform_menus.as_mut()?;
        if platform_menus.show(&menus).is_err() {
            self.platform_menus = None;
            let text = self.translator.text(MessageId::new("menu-bar-refused"));
            self.notices.push(text.into_owned());
            return None;
        }
        let chosen = platform_menus.take_chosen()?;
        self.command(chosen)
            .filter(|command| reach.allows(*command))
    }

    fn menus(&mut self, context: &Context, reach: MenuReach) -> Vec<Menu> {
        let state = MenuState {
            shown: self.shown,
            screen: ScreenState::of(context),
            project: self.project.state(),
            reach,
        };
        menus::describe(&self.translator, self.kit.platform(), &self.key_map, state)
    }

    fn command(&self, id: CommandId) -> Option<Command> {
        let mut commands = self.key_map.commands().iter().copied();
        commands.find(|command| command.id() == id)
    }

    /// The workspaces as tabs with the panels of the one that is shown; returns what the user did
    /// in them and in the floating windows.
    fn workspace_tabs(
        &mut self,
        ui: &mut Ui,
        monitors: &dyn Fn() -> Vec<Monitor>,
        safety: &SafetyView,
    ) -> DockEvents {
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
        let has_notice = self.floating_notice != NoticeState::Closed;
        let notice = has_notice.then_some(Stop::NoticeBand);
        let toast = self.toast.is_some().then_some(Stop::Toast);
        let others: Vec<_> = notice.into_iter().chain(toast).collect();
        let context = DockContext {
            kit: &self.kit,
            translator,
            keys: if is_modal {
                DockKeys::Held
            } else if self.platform_menus.is_some() {
                DockKeys::Platform
            } else {
                DockKeys::Commands(&self.key_map)
            },
            others: &others,
            safety,
            monitors,
        };
        let throttles = &mut self.throttles;
        let accessories = &mut self.accessories;
        let feedback = &mut self.feedback;
        let monitor = &mut self.monitor;
        let operation = OperationView {
            snapshot: self.safety.snapshot(),
            is_stopped: safety.has_band(),
        };
        let kit = &self.kit;
        let mut fill = |ui: &mut Ui, panel: Panel| match panel {
            Panel::Throttles => {
                scrolled(ui, |ui| throttles.show(ui, kit, translator, operation));
            }
            Panel::Accessories => {
                scrolled(ui, |ui| accessories.show(ui, kit, translator, operation));
            }
            Panel::Feedback => with_table(ui, kit, |ui| {
                feedback.show(ui, kit, translator, operation);
            }),
            Panel::ProtocolMonitor => with_table(ui, kit, |ui| {
                monitor.show(ui, kit, translator, operation);
            }),
            Panel::TrackPlan
            | Panel::Objects
            | Panel::Inspector
            | Panel::ControlPanel
            | Panel::Parts
            | Panel::Documents
            | Panel::RollingStock
            | Panel::Decoders => scrolled(ui, |ui| {
                let text = translator.text(panel.description());
                Paragraph::new("empty", &text).show(ui, kit);
            }),
        };
        let docks = &mut self.docks;
        let mut events = DockEvents::default();
        let chosen = Tabs::new("workspaces", &label, &names).show(
            ui,
            &self.kit,
            shown.unwrap_or_default(),
            |ui, _| events = docks.show(ui, context, &mut fill),
        );
        if let Some(workspace) = chosen.and_then(|index| self.workspaces.get(index)) {
            self.shown = *workspace;
        }
        self.follow_docks(ui, events);
        events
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
        if let Some((stop, window)) = events.awaited {
            match stop {
                Stop::Emergency => self.safety.await_band(window),
                Stop::NoticeBand => self.floating_notice = NoticeState::Awaited,
                Stop::Toast => {
                    if let Some(toast) = &mut self.toast {
                        toast.await_focus();
                    }
                }
                Stop::Panel(_) => {}
            }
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
        if !command.is_available(self.project.state()) {
            return;
        }
        match command {
            Command::File(command) => self.project.run(ui, command, &self.translator),
            Command::Undo => self.project.ask(ui, ProjectRequest::Undo),
            Command::Redo => self.project.ask(ui, ProjectRequest::Redo),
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
}

/// Draws `content` into `ui` with a scroll bar where it is higher.
fn scrolled(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    ScrollArea::vertical().show(ui, content);
}

/// Fills a panel with `content`, whose table scrolls by itself; the panel scrolls only where it is
/// too low for the table.
fn with_table(ui: &mut Ui, kit: &Kit, content: impl FnOnce(&mut Ui)) {
    let least = TABLE_PANEL_ROWS * kit.length(LengthToken::SizeRowDense);
    let size = vec2(ui.available_width(), ui.available_height().max(least));
    scrolled(ui, |ui| {
        ui.allocate_ui(size, content);
    });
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

    fn on_exit(&mut self) {
        if self.changed_at.is_some() {
            self.save();
        }
    }
}

mod operation;
mod settings;

#[cfg(test)]
mod tests;
