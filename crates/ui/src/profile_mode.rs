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

/// Shows a mode field immediately after its profile.
pub(crate) fn field(
    ui: &mut Ui,
    kit: &Kit,
    translator: &Translator,
    label: MessageId,
    choice: ProfileChoice,
) -> Option<ProfileChoice> {
    let choices = [
        (
            ProfileChoice::AsProfile,
            MessageId::new("settings-mode-default"),
        ),
        (ProfileChoice::Dark, MessageId::new("settings-mode-dark")),
        (ProfileChoice::Light, MessageId::new("settings-mode-light")),
        (
            ProfileChoice::DarkContrast,
            MessageId::new("settings-mode-dark-contrast"),
        ),
        (
            ProfileChoice::LightContrast,
            MessageId::new("settings-mode-light-contrast"),
        ),
    ];
    let current = choices.iter().position(|(one, _)| *one == choice)?;
    let names = choices.each_ref().map(|(_, id)| translator.text(*id));
    let options = names.each_ref().map(AsRef::as_ref);
    let title = translator.text(label);
    let list = DropDown::new(label.as_str(), &title, &options);
    let selected = list.show(ui, kit, current)?;
    choices.get(selected).map(|(choice, _)| *choice)
}
