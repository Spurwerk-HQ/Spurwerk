// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Taking the themes and languages of the user into use while the program runs (R-UI-15, R-L10N-6).

use eframe::egui::Ui;
use spwk_l10n::api::Language;
use spwk_l10n::api::Languages;
use spwk_l10n::api::SOURCE_LANGUAGE;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::ProfileChoice;

use super::OpenDialog;
use super::Workbench;
use crate::language_fonts::LanguageFonts;
use crate::pack_desk::LoadedPacks;
use crate::pack_flow::PackOrder;
use crate::project_desk::ProjectRequest;

impl Workbench {
    /// Shows the dialogs about packs and follows what the user changes in them.
    pub(super) fn show_packs(&mut self, ui: &Ui) {
        if let Some(fonts) = self.packs.take_first_fonts(ui) {
            self.fonts = LanguageFonts::new(fonts);
            self.apply_look(ui);
        }
        let files = self.project.files();
        let order = self.packs.show(ui, &self.kit, &self.translator, files);
        let news = match order {
            None => return,
            Some(PackOrder::OpenGallery) => {
                self.dialog = Some(OpenDialog::Gallery(Box::default()));
                return;
            }
            Some(PackOrder::Follow(news)) => *news,
        };
        if let Some(loaded) = news.loaded {
            self.take_packs(ui, loaded);
        }
        if let Some(text) = news.text {
            self.toasts.push(text);
        }
    }

    fn take_packs(&mut self, ui: &Ui, loaded: LoadedPacks) {
        let (default, others) = loaded.themes;
        self.themes = std::iter::once(default).chain(others).collect();
        let look = &mut self.preferences.look;
        for (chosen, mode) in [
            (&mut look.theme, &mut look.theme_mode),
            (&mut look.light_theme, &mut look.light_theme_mode),
            (&mut look.dark_theme, &mut look.dark_theme_mode),
        ] {
            let themes = &self.themes;
            if chosen
                .take_if(|id| !themes.iter().any(|theme| theme.id() == id))
                .is_some()
            {
                *mode = ProfileChoice::AsProfile;
            }
        }

        if let Some(translator) = self.next_translator(&loaded.languages) {
            let chosen = &mut self.preferences.language;
            if chosen.as_deref().is_some_and(|tag| tag != translator.tag()) {
                *chosen = Some(translator.tag().to_owned());
            }
            self.translator = translator;
        }
        let languages = loaded.languages.clone();
        self.project.ask(ui, ProjectRequest::Languages(languages));
        self.languages = loaded.languages;
        self.fonts = LanguageFonts::new(loaded.fonts);
        self.apply_look(ui);
        self.save();
    }

    /// The present language with its new texts or, once it is removed, the first of its fallback
    /// languages.
    fn next_translator(&self, languages: &Languages) -> Option<Translator> {
        let present = self.translator.tag();
        let mut known = self.languages.iter();
        let known = known.find(|language| language.tag() == present);
        let fallback = known.into_iter().flat_map(Language::fallback);
        let tags = [present].into_iter().chain(fallback.map(String::as_str));
        let mut tags = tags.chain([SOURCE_LANGUAGE]);
        tags.find_map(|tag| Translator::new(languages, tag).ok())
    }
}
