// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The content of the main window (design system 12 §1).

use std::cell::Cell;
use std::rc::Rc;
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
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Platform;
use spwk_ui_theme_tools::api::Gallery;

use crate::api::Ending;
use crate::article_dialog::ArticleDialog;
use crate::backup_flow::BackupFlow;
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
use crate::language_fonts::LanguageFonts;
use crate::layout_views::LayoutViews;
use crate::look::Look;
use crate::menu_reach::MenuReach;
use crate::pack_flow::PackFlow;
use crate::parallel_dialog::ParallelDialog;
use crate::paste_dialog::PasteDialog;
use crate::platform_menus::PlatformMenus;
#[cfg(target_os = "linux")]
use crate::preferences::DisplayPath;
use crate::preferences::FloatingNotice;
use crate::preferences::PreReleaseQuestion;
use crate::preferences::PreferenceStore;
use crate::preferences::Preferences;
use crate::project_flow::Components;
use crate::project_flow::ProjectFlow;
use crate::project_text;
use crate::refit_dialog::RefitDialog;
use crate::removal_dialog::RemovalPurpose;
use crate::removal_flow::RemovalFlow;
use crate::settings_dialog::SettingsDialog;
use crate::setup::Setup;
use crate::shape_dialog::ShapeDialog;
use crate::toast_queue::ToastQueue;
use crate::update_dialog::UpdateDialog;
use crate::vehicle_form::VehicleForm;
use crate::workspace::Workspace;
use gallery::LookTrial;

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
    /// A new vehicle of the Collection or the chosen one.
    Vehicle(Box<VehicleForm>),
    /// The question before pieces of another scale are pasted.
    Paste(PasteDialog),
    /// An example of every element.
    Gallery(Box<Gallery>),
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
            | Self::Vehicle(_)
            | Self::Paste(_)
            | Self::Gallery(_) => &[],
        }
    }
}

/// The workspaces with their menus and the dialogs over them.
pub(crate) struct Workbench {
    languages: Languages,
    themes: Vec<InstalledTheme>,
    fonts: LanguageFonts,
    workspaces: Vec<Workspace>,
    preferences: Preferences,
    store: Box<dyn PreferenceStore>,
    translator: Translator,
    look: Look,
    trial: LookTrial,
    kit: Kit,
    key_map: KeyMap,
    /// The menu bar of the platform; without it the window has one.
    platform_menus: Option<PlatformMenus>,
    /// Whether the user types text in a floating window.
    types_beside: bool,
    shown: Workspace,
    notices: Vec<String>,
    /// The dialog that the user opened from the menus.
    dialog: Option<OpenDialog>,
    pages: PageFlow,
    packs: PackFlow,
    backups: BackupFlow,
    removal: RemovalFlow,
    /// Tells whoever opened the window what comes after it.
    ending: Rc<Cell<Ending>>,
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
        let preferences = setup.preferences;
        let look = Look::new(setup.looks);
        let kit = look.kit(&default, &others, &preferences.look, platform);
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
        let packs = PackFlow::new(setup.packs, &setup.languages);
        let mut removal = RemovalFlow::new(setup.removal);
        if preferences.pre_release_question == PreReleaseQuestion::Wanted {
            removal.begin(RemovalPurpose::PreReleases);
        }
        Ok(Self {
            languages: setup.languages,
            themes,
            fonts: LanguageFonts::default(),
            workspaces,
            preferences,
            store: setup.store,
            translator,
            look,
            trial: LookTrial::default(),
            kit,
            key_map,
            platform_menus: setup.menu_bar.map(PlatformMenus::new),
            types_beside: false,
            shown,
            notices: setup.notices,
            dialog: None,
            pages: PageFlow::new(setup.browser),
            packs,
            backups: BackupFlow::new(setup.backups, setup.today),
            removal,
            ending: Rc::default(),
            project: ProjectFlow::new(
                setup.desk,
                FileRequest::new(setup.chooser, setup.places),
                Components {
                    exporters: setup.exporters,
                    importers: setup.importers,
                    layout_importers: setup.layout_importers,
                    vehicle_importers: setup.vehicle_importers,
                    list_importers: setup.list_importers,
                },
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
        })
    }

    /// Gives `context` the look and the scale that the user chose.
    pub(crate) fn install(&mut self, context: &Context) {
        self.look.wake(context);
        context.options_mut(|options| options.zoom_with_keyboard = false);
        self.apply_look(context);
    }

    /// Draws everything with the present look and scale from the next frame on.
    fn apply_look(&mut self, context: &Context) {
        if let [default, others @ ..] = self.themes.as_slice() {
            let platform = self.kit.platform();
            let preferences = self.trial.look(&self.preferences.look);
            self.kit = self.look.kit(default, others, &preferences, platform);
        }
        let fonts = self.fonts.in_order(&self.languages, self.translator.tag());
        self.kit.install(context, &fonts);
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

    /// Tells what the user wants, once the window is closed.
    pub(crate) fn ending(&self) -> Rc<Cell<Ending>> {
        Rc::clone(&self.ending)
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

    /// Keeps the text scale of the platform, which X11 puts into the scale of the display, to the
    /// text alone.
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn take_text_out_of_display(&mut self) {
        self.look.take_text_out_of_display();
    }

    /// The factor by which everything in the windows is larger than the display makes it.
    pub(crate) fn zoom(&self) -> f32 {
        let scale = self.trial.scale.unwrap_or(self.preferences.scale);
        scale.factor() * self.look.zoom()
    }

    /// Draws the window's content and follows what the user does with it.
    ///
    /// `monitors` lists the monitors of the desktop, as far as it tells them.
    pub(crate) fn show(&mut self, ui: &mut Ui, monitors: &dyn Fn() -> Vec<Monitor>) {
        if self.look.follow(ui) {
            self.apply_look(ui);
        }
        self.update_title(ui);
        self.project.guard_closing(ui);
        self.views.follow(self.project.state());
        let mut command = None;
        let is_modal = self.has_dialog() || self.docks.has_dialog();
        if self.platform_menus.is_some() {
            let reach = if is_modal {
                MenuReach::BehindDialog
            } else if self.types_beside || ui.text_edit_focused() {
                MenuReach::BesideText
            } else {
                MenuReach::Everything
            };
            command = self.follow_platform_menus(ui, reach);
        } else {
            if !is_modal {
                command = self.pressed_command(ui);
            }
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
        self.follow_new_list(ui);
        for text in self.project.take_done(&self.translator) {
            self.toasts.push(text);
        }
        self.show_packs(ui);
        self.show_removal(ui);
        self.show_backups(ui);
        self.toasts.show(ui, &self.kit, &self.translator);
        self.pages.show(ui, &self.kit, &self.translator);
        if let Some(place) = self.place.follow_window(ui) {
            self.preferences.window = Some(place);
            self.note_change(ui);
        }
        self.follow_recent_projects(ui);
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
            || self.packs.has_dialog()
            || self.backups.has_dialog()
            || self.removal.has_dialog()
            || self.project.is_modal()
    }

    fn note_screen(&mut self, context: &Context, change: Option<ScreenChange>) {
        if let Some(change) = change {
            self.preferences.full_screen = change.monitor();
            self.note_change(context);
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
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        let window = frame.winit_window();
        let monitors = || window.map_or_else(Vec::new, |window| desktop::monitors(window));
        CentralPanel::default().show(ui, |ui| self.show(ui, &monitors));
    }

    fn on_exit(&mut self) {
        self.ending.set(self.project.ending());
        if self.changed_at.is_some() {
            self.save();
        }
    }
}

mod backups;
mod commands;
mod gallery;
mod help;
mod menus;
mod packs;
mod panels;
mod settings;

#[cfg(test)]
mod tests;
