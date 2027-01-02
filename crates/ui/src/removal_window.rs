// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The window that asks which data of the program is deleted, before an uninstall or on its own.

use eframe::App;
use eframe::Frame;
use eframe::egui::CentralPanel;
use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_document::api::Date;
use spwk_l10n::api::LanguageError;
use spwk_l10n::api::Languages;
use spwk_l10n::api::SOURCE_LANGUAGE;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::InstalledTheme;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Platform;

use crate::backup_desk::BackupDesk;
use crate::backup_flow::BackupFlow;
use crate::file_request::FileRequest;
use crate::look::Look;
use crate::look::PlatformLooks;
use crate::look::TouchStart;
use crate::path_dialog::Places;
use crate::preferences::Preferences;
use crate::removal_desk::RemovalDesk;
use crate::removal_dialog::RemovalPurpose;
use crate::removal_flow::BackupTools;
use crate::removal_flow::RemovalFlow;

/// What the window about deleting data is given.
#[derive(Debug)]
pub struct RemovalSetup {
    /// The languages of the texts; English is among them.
    pub languages: Languages,
    /// The default theme and the others.
    pub themes: (InstalledTheme, Vec<InstalledTheme>),
    /// What the user chose, as far as it could be read.
    pub preferences: Preferences,
    /// Finds and deletes the data.
    pub removal: Box<dyn RemovalDesk>,
    /// Backs the data up.
    pub backups: Box<dyn BackupDesk>,
    /// Asks the user for files.
    pub chooser: Box<dyn FileChooser>,
    /// Tells what is on the disk, for the dialog that takes the place of the platform's.
    pub places: Box<dyn Places>,
    /// The day that documents name.
    pub today: fn() -> Option<Date>,
    /// Tells how the platform wants programs to look.
    pub looks: Box<dyn PlatformLooks>,
}

/// The dialogs about deleting data, over an empty window.
pub(crate) struct RemovalWindow {
    themes: (InstalledTheme, Vec<InstalledTheme>),
    preferences: Preferences,
    translator: Translator,
    look: Look,
    kit: Kit,
    files: FileRequest,
    backups: BackupFlow,
    removal: RemovalFlow,
}

impl RemovalWindow {
    pub(crate) fn new(setup: RemovalSetup, platform: Platform) -> Result<Self, LanguageError> {
        let preferences = setup.preferences;
        let chosen = preferences.language.as_deref();
        let chosen = chosen.and_then(|tag| Translator::new(&setup.languages, tag).ok());
        let translator = match chosen {
            Some(translator) => translator,
            None => Translator::new(&setup.languages, SOURCE_LANGUAGE)?,
        };
        let look = Look::new(setup.looks);
        let (default, others) = &setup.themes;
        let kit = look.kit(default, others, &preferences.look, platform);
        let mut removal = RemovalFlow::new(setup.removal);
        removal.begin(RemovalPurpose::Everything);
        Ok(Self {
            themes: setup.themes,
            preferences,
            translator,
            look,
            kit,
            files: FileRequest::new(setup.chooser, setup.places),
            backups: BackupFlow::new(setup.backups, setup.today),
            removal,
        })
    }

    pub(crate) fn title(&self) -> String {
        let title = self.translator.text(MessageId::new("removal-title"));
        title.into_owned()
    }

    /// Gives `context` the look and the scale that the user chose.
    pub(crate) fn install(&mut self, context: &Context) {
        self.look.wake(context);
        context.options_mut(|options| options.zoom_with_keyboard = false);
        self.apply_look(context);
    }

    fn apply_look(&mut self, context: &Context) {
        let (default, others) = &self.themes;
        let platform = self.kit.platform();
        let wishes = &self.preferences.look;
        self.kit = self.look.kit(default, others, wishes, platform);
        self.kit.install(context, &[]);
        context.set_zoom_factor(self.look.zoom(self.preferences.scale.factor()));
    }

    /// Draws the window; it closes once nothing is left to decide or to read.
    pub(crate) fn show(&mut self, ui: &mut Ui) {
        let touch = TouchStart::in_viewport(ui);
        if touch.is_none() && self.look.follow(ui, None) {
            self.apply_look(ui);
        }
        spwk_ui_kit::api::name_window(ui, &self.title());
        let text = self.translator.text(MessageId::new("removal-working"));
        Paragraph::new("working", &text).show(ui, &self.kit);
        let projects: &[FileLocation] = self.preferences.recent_projects.files();
        let tools = BackupTools {
            backups: &mut self.backups,
            files: &mut self.files,
            projects,
        };
        let _next_start = self.removal.show(ui, &self.kit, &self.translator, tools);
        if touch.is_some() && self.look.follow(ui, touch) {
            self.apply_look(ui);
        }
        if self.removal.is_idle() {
            ui.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

impl App for RemovalWindow {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| self.show(ui));
    }
}

#[cfg(test)]
impl RemovalWindow {
    /// What draws the window, for a test that has its own frame.
    pub(crate) const fn kit(&self) -> &Kit {
        &self.kit
    }
}
