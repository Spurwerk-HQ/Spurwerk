// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The gallery over the workbench, with the look that the user tries in it (design system 13 §20).

use std::borrow::Cow;

use eframe::egui::Ui;
use spwk_ports_platform::api::ProfileChoice;
use spwk_ui_theme_tools::api::Choices;
use spwk_ui_theme_tools::api::Gallery;
use spwk_ui_theme_tools::api::GalleryAnswer;
use spwk_ui_theme_tools::api::GalleryView;

use super::Workbench;
use crate::look::Following;
use crate::look::LookPreferences;
use crate::preferences::UiScale;
use crate::settings_dialog;

/// A look that counts instead of the preferences until the gallery closes.
#[derive(Clone, Debug, Default)]
pub(super) struct LookTrial {
    /// The ID of the theme.
    pub(super) theme: Option<String>,
    pub(super) scale: Option<UiScale>,
}

impl LookTrial {
    /// The preferences with the theme on trial.
    pub(super) fn look<'a>(&self, preferences: &'a LookPreferences) -> Cow<'a, LookPreferences> {
        match &self.theme {
            None => Cow::Borrowed(preferences),
            Some(theme) => Cow::Owned(LookPreferences {
                following: Following::Off,
                theme: Some(theme.clone()),
                theme_mode: ProfileChoice::AsProfile,
                ..preferences.clone()
            }),
        }
    }
}

impl Workbench {
    /// Shows the gallery; `None` once it is closed, after which the list of packs stands there
    /// again in the look of the preferences.
    pub(super) fn gallery(&mut self, ui: &Ui, mut gallery: Box<Gallery>) -> Option<Box<Gallery>> {
        let names = self.themes.iter();
        let names: Vec<_> = names
            .map(|theme| theme.name(self.translator.tag()))
            .collect();
        let scale = self.trial.scale.unwrap_or(self.preferences.scale);
        let scales = settings_dialog::scales(scale);
        let scale_names = scales.iter();
        let scale_names: Vec<_> = scale_names
            .map(|one| settings_dialog::scale_text(*one, &self.translator))
            .collect();
        let scale_names: Vec<_> = scale_names.iter().map(String::as_str).collect();
        let view = GalleryView {
            kit: &self.kit,
            translator: &self.translator,
            themes: Choices {
                names: &names,
                selected: self.theme_in_use(),
            },
            scales: Choices {
                names: &scale_names,
                selected: scales.iter().position(|one| *one == scale),
            },
            lengths: self.preferences.lengths,
        };
        let answer = gallery.show(ui, &view);
        match answer {
            GalleryAnswer::Open => return Some(gallery),
            GalleryAnswer::Theme(place) => {
                self.trial.theme = self.themes.get(place).map(|theme| theme.id().to_owned());
            }
            GalleryAnswer::Scale(place) => self.trial.scale = scales.get(place).copied(),
            GalleryAnswer::Closed => self.trial = LookTrial::default(),
        }
        self.apply_look(ui);
        ui.request_repaint();
        if answer == GalleryAnswer::Closed {
            self.packs.list();
            return None;
        }
        Some(gallery)
    }

    /// The place of the theme that everything is drawn in, unless it is that of the system.
    fn theme_in_use(&self) -> Option<usize> {
        let (default, others) = self.themes.split_first()?;
        let preferences = self.trial.look(&self.preferences.look);
        let id = self.look.theme_id(default, others, &preferences)?;
        self.themes.iter().position(|theme| theme.id() == id)
    }
}
