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
use spwk_geometry::api::Curve;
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
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Platform;

use crate::article_dialog::ArticleDialog;
use crate::browser::GuideTopic;
use crate::browser::Page;
use crate::browser::PageFlow;
use crate::clipboard::Clipboard;
use crate::command::Command;
use crate::cut_dialog::CutDialog;
use crate::docking::arrangement::WindowPlace;
use crate::docking::desktop;
use crate::docking::docks::Docks;
use crate::docking::full_screen::FullScreen;
use crate::docking::full_screen::ScreenChange;
use crate::docking::monitor::Monitor;
use crate::docking::open_window::PlaceWatch;
use crate::drawing_dialog::DrawingDialog;
use crate::easement_dialog::EasementDialog;
use crate::file_request::FileRequest;
use crate::floating_notice::NoticeState;
use crate::join_dialog::JoinDialog;
use crate::key_map::KeyMap;
use crate::layout_views::LayoutViews;
use crate::parallel_dialog::ParallelDialog;
use crate::paste_dialog::PasteDialog;
#[cfg(target_os = "linux")]
use crate::preferences::DisplayPath;
use crate::preferences::FloatingNotice;
use crate::preferences::PreferenceStore;
use crate::preferences::Preferences;
use crate::project_flow::ProjectFlow;
use crate::project_text;
use crate::refit_dialog::RefitDialog;
use crate::settings_dialog::SettingsDialog;
use crate::setup::Setup;
use crate::shape_dialog::ShapeDialog;
use crate::toast_queue::ToastQueue;
use crate::update_dialog::UpdateDialog;
use crate::workspace::Workspace;

/// The name of the program, and the title of the main window until its first frame.
pub(crate) const TITLE: &str = "Spurwerk";

/// How long nothing changes before the arrangement of the windows is saved.
const SAVE_PAUSE: Duration = Duration::from_millis(500);

/// A dialog that stays open until the user closes it.
#[derive(Debug)]
enum OpenDialog {
    /// The settings of the program.
    Settings(SettingsDialog),
    /// The settings of the Project.
    ProjectSettings,
    /// Track beside the selection.
    Parallel(ParallelDialog),
    /// The shape of new track or of the selected piece.
    Shape(ShapeDialog),
    /// The easement between the selected pieces.
    Easement(EasementDialog),
    /// A new drawing object or the selected one.
    Drawing(DrawingDialog),
    /// The details of an article.
    Article(ArticleDialog),
    /// Other versions of articles in use.
    Update(UpdateDialog),
    /// The track between two ends.
    Join(JoinDialog),
    /// The length of a run or the place of a turnout.
    Refit(RefitDialog),
    /// The question before an article is cut.
    Cut(CutDialog),
    /// The question before pieces of another scale are pasted.
    Paste(PasteDialog),
}

impl OpenDialog {
    /// The track that the dialog would lay now.
    fn preview(&self) -> &[Curve] {
        match self {
            Self::Parallel(dialog) => dialog.curves(),
            Self::Shape(dialog) => dialog.curves(),
            Self::Join(dialog) => dialog.curves(),
            Self::Refit(dialog) => dialog.curves(),
            Self::Settings(_)
            | Self::ProjectSettings
            | Self::Easement(_)
            | Self::Drawing(_)
            | Self::Article(_)
            | Self::Update(_)
            | Self::Cut(_)
            | Self::Paste(_) => &[],
        }
    }
}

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
    /// The dialog that the user opened from the menus.
    dialog: Option<OpenDialog>,
    pages: PageFlow,
    project: ProjectFlow,
    /// The title that the main window has.
    title: String,
    docks: Docks,
    views: LayoutViews,
    clipboard: Clipboard,
    /// Follows the place of the main window.
    place: PlaceWatch,
    screen: FullScreen,
    /// Whether the notice about floating windows is open.
    floating_notice: NoticeState,
    toasts: ToastQueue,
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
            dialog: None,
            pages: PageFlow::new(setup.browser),
            project: ProjectFlow::new(
                setup.desk,
                FileRequest::new(setup.chooser, setup.places),
                (setup.exporters, setup.importers),
                setup.today,
            ),
            title: TITLE.to_owned(),
            docks,
            views: LayoutViews::default(),
            clipboard: Clipboard::default(),
            place: PlaceWatch::new(0.0),
            screen,
            floating_notice: NoticeState::Closed,
            toasts: ToastQueue::default(),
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
        self.update_title(ui);
        self.project.guard_closing(ui);
        self.views.follow(self.project.state());
        let mut command = None;
        let is_modal = self.has_dialog() || self.docks.has_dialog();
        if !is_modal {
            command = self.pressed_command(ui);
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
        } else if let Some(dialog) = self.dialog.take() {
            self.dialog = self.show_dialog(ui, dialog);
        }
        let preview = self.dialog.as_ref().map_or(&[][..], OpenDialog::preview);
        if self.views.preview(preview) {
            ui.request_repaint();
        }

        if is_modal {
            self.help_in_dialog(ui);
        }

        let change = self.screen.show(ui, &self.kit, &self.translator, monitors);
        self.note_screen(ui, change);
        let lengths = self.preferences.lengths;
        let (kit, translator) = (&self.kit, &self.translator);
        self.project
            .show(ui, kit, translator, lengths, &self.languages);
        for text in self.project.take_done(&self.translator) {
            self.toasts.push(text);
        }
        self.toasts.show(ui, &self.kit, &self.translator);
        self.pages.show(ui, &self.kit, &self.translator);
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
        self.dialog.is_some()
            || !self.notices.is_empty()
            || self.screen.has_dialog()
            || self.pages.has_dialog()
            || self.project.is_modal()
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
        } else if let Some(dialog) = &self.dialog {
            match dialog {
                OpenDialog::Settings(_) => GuideTopic::Settings,
                OpenDialog::ProjectSettings => GuideTopic::ProjectSettings,
                OpenDialog::Update(_) => GuideTopic::Project,
                OpenDialog::Article(_)
                | OpenDialog::Join(_)
                | OpenDialog::Refit(_)
                | OpenDialog::Cut(_)
                | OpenDialog::Paste(_)
                | OpenDialog::Parallel(_)
                | OpenDialog::Easement(_)
                | OpenDialog::Shape(_)
                | OpenDialog::Drawing(_) => GuideTopic::Plan,
            }
        } else if self.views.has_plan_focus(context) {
            GuideTopic::Plan
        } else {
            GuideTopic::Workbench
        };
        let language = self.translator.tag().to_owned();
        self.pages.open(context, Page::Guide { topic, language });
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

mod commands;
mod panels;
mod settings;

#[cfg(test)]
mod tests;
