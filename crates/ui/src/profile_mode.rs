// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The mode selected for one personal profile in the appearance settings.

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::ProfileChoice;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ProfileMode;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;

/// The common Flieder palette or the personal profile default.
pub(crate) const fn palette(choice: ProfileChoice) -> Option<ProfileMode> {
    match choice {
        ProfileChoice::AsProfile => None,
        ProfileChoice::Dark => Some(ProfileMode::Dark),
        ProfileChoice::Light => Some(ProfileMode::Light),
        ProfileChoice::DarkContrast => Some(ProfileMode::DarkContrast),
        ProfileChoice::LightContrast => Some(ProfileMode::LightContrast),
    }
}

/// Name used in the chooser and the report before installation.
pub(crate) const fn name(mode: Option<ProfileMode>) -> MessageId {
    match mode {
        None => MessageId::new("settings-mode-default"),
        Some(ProfileMode::Dark) => MessageId::new("settings-mode-dark"),
        Some(ProfileMode::Light) => MessageId::new("settings-mode-light"),
        Some(ProfileMode::DarkContrast) => MessageId::new("settings-mode-dark-contrast"),
        Some(ProfileMode::LightContrast) => MessageId::new("settings-mode-light-contrast"),
    }
}

/// Shows a mode field immediately after its profile.
pub(crate) fn field(
    ui: &mut Ui,
    kit: &Kit,
    translator: &Translator,
    label: MessageId,
    choice: ProfileChoice,
) -> Option<ProfileChoice> {
    let choices = [
        ProfileChoice::AsProfile,
        ProfileChoice::Dark,
        ProfileChoice::Light,
        ProfileChoice::DarkContrast,
        ProfileChoice::LightContrast,
    ];
    let current = choices.iter().position(|&one| one == choice)?;
    let names = choices.map(|one| translator.text(name(palette(one))));
    let options = names.each_ref().map(AsRef::as_ref);
    let title = translator.text(label);
    let list = DropDown::new(label.as_str(), &title, &options);
    let selected = list.show(ui, kit, current)?;
    choices.get(selected).copied()
}
