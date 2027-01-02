// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog in which the user adapts the program (design system 13 §2).

use std::time::Duration;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Language;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::ControlSize;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::ProfileChoice;
use spwk_ports_platform::api::Shortcut;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::InstalledTheme;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::Platform;
use spwk_ui_kit::api::SizePicker;
use spwk_ui_kit::api::Tabs;

use crate::command;
use crate::command::Command;
use crate::key_map::KeyMap;
use crate::preferences::DisplayPath;
use crate::preferences::SaveFailure;
use crate::preferences::SaveState;
use crate::preferences::UiScale;
use crate::profile_mode;
use crate::shortcut_page::ShortcutPage;

/// How often the dialog asks whether the disk is done.
const SAVE_POLL: Duration = Duration::from_millis(100);

/// What the settings dialog remembers while it is open.
#[derive(Debug, Default)]
pub(crate) struct SettingsDialog {
    page: Page,
    shortcuts: ShortcutPage,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    General,
    Shortcuts,
}

/// What the settings dialog shows.
pub(crate) struct SettingsView<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) languages: &'a Languages,
    /// The default theme comes first.
    pub(crate) themes: &'a [InstalledTheme],
    /// The ID of the theme that the user chose.
    pub(crate) theme: Option<&'a str>,
    pub(crate) theme_mode: ProfileChoice,
    pub(crate) control_size: ControlSize,
    pub(crate) scale: UiScale,
    pub(crate) display: DisplayPath,
    pub(crate) key_map: &'a KeyMap,
    pub(crate) save: SaveState,
}

/// One setting that the user changed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// The BCP 47 tag of another language.
    Language(String),
    /// A fixed theme or the desktop preference.
    Theme(Option<String>),
    /// The mode of the current personal profile.
    ThemeMode(ProfileChoice),
    /// The size of controls.
    ControlSize(ControlSize),
    /// Another size.
    Scale(UiScale),
    /// Another way to the desktop from the next start.
    Display(DisplayPath),
    /// Other keys for a command, or none.
    Shortcut(Command, Option<Shortcut>),
    /// The default keys for every command.
    RestoreShortcuts,
}

impl SettingsDialog {
    /// Shows the dialog and returns whether it stays open, and what the user changed.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        view: &SettingsView<'_>,
    ) -> (DialogOutcome<()>, Option<Change>) {
        let translator = view.translator;
        let platform = command::platform_name(view.kit.platform());
        let platform = Arguments::new().text("platform", platform);
        let title = translator.text_with(MessageId::new("settings-title"), &platform);
        let close = translator.text(MessageId::new("dialog-close"));
        let mut change = None;
        let dialog = Dialog::new("settings", &title, &close);
        let outcome = dialog.show(ui, view.kit, |ui| {
            show_save_state(ui, view);
            let label = translator.text(MessageId::new("settings-pages"));
            let general = translator.text(MessageId::new("settings-general"));
            let shortcuts = translator.text(MessageId::new("settings-shortcuts"));
            let names = [general.as_ref(), shortcuts.as_ref()];
            let selected = match self.page {
                Page::General => 0,
                Page::Shortcuts => 1,
            };
            let tabs = Tabs::new("pages", &label, &names);
            let chosen = tabs.show(ui, view.kit, selected, |ui, index| {
                change = if index == 0 {
                    general_page(ui, view)
                } else {
                    self.shortcuts.show(ui, view)
                };
            });
            match chosen {
                Some(0) => self.page = Page::General,
                Some(_) => self.page = Page::Shortcuts,
                None => {}
            }
        });
        (outcome, change)
    }
}

fn choose_size(ui: &mut Ui, view: &SettingsView<'_>, saved: ControlSize) -> Option<ControlSize> {
    let translator = view.translator;
    SizePicker {
        label: &translator.text(MessageId::new("settings-control-size")),
        automatic: &translator.text(MessageId::new("settings-control-size-automatic")),
        comfortable: &translator.text(MessageId::new("settings-control-size-comfortable")),
        compact: &translator.text(MessageId::new("settings-control-size-compact")),
        touch: &translator.text(MessageId::new("settings-control-size-touch")),
        override_notice: &translator.text(MessageId::new("settings-control-size-touch-only")),
    }
    .show(ui, view.kit, saved)
}

/// Says that changes are not kept, once that is so.
fn show_save_state(ui: &mut Ui, view: &SettingsView<'_>) {
    let id = match view.save {
        SaveState::Saved => return,
        SaveState::Saving => return ui.request_repaint_after(SAVE_POLL),
        SaveState::Failed(SaveFailure::Protected) => MessageId::new("settings-protected"),
        SaveState::Failed(SaveFailure::NotWritten) => MessageId::new("settings-not-saved"),
    };
    let text = view.translator.text(id);
    let problem = Paragraph::new("not-saved", &text).kind(ParagraphKind::Error);
    problem.show(ui, view.kit);
}

/// Language, theme and scale, and on Linux the way to the desktop.
fn general_page(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
    let translator = view.translator;

    let label = translator.text(MessageId::new("settings-language"));
    let languages = view.languages.iter();
    let names: Vec<_> = languages
        .clone()
        .map(|one| language_text(one, translator))
        .collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let current = languages
        .clone()
        .position(|one| one.tag() == translator.tag());
    let field = DropDown::new("language", &label, &names);
    let language = field.show(ui, view.kit, current.unwrap_or_default());
    let language = language.and_then(|index| languages.clone().nth(index));

    let theme = theme_choice(ui, view);

    let label = translator.text(MessageId::new("settings-scale"));
    let scales = scales(view.scale);
    let names: Vec<_> = scales
        .iter()
        .map(|one| scale_text(*one, translator))
        .collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let current = scales.iter().position(|scale| *scale == view.scale);
    let field = DropDown::new("scale", &label, &names);
    let scale = field.show(ui, view.kit, current.unwrap_or_default());
    let scale = scale.and_then(|index| scales.get(index));
    let size = choose_size(ui, view, view.control_size);

    let mut display = None;
    if view.kit.platform() == Platform::Linux {
        display = display_choice(ui, view);
    }

    language
        .map(|one| Change::Language(one.tag().to_owned()))
        .or(theme)
        .or_else(|| scale.map(|one| Change::Scale(*one)))
        .or_else(|| size.map(Change::ControlSize))
        .or(display)
}

/// Keep the missing ID distinct from both System and the fallback theme.
fn theme_choice(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
    let translator = view.translator;
    let label = translator.text(MessageId::new("settings-theme"));
    let system = translator.text(MessageId::new("settings-theme-system"));
    let mut names: Vec<_> = std::iter::once(system.as_ref())
        .chain(view.themes.iter().map(|theme| theme.name(translator.tag())))
        .collect();
    let current = view
        .themes
        .iter()
        .position(|theme| Some(theme.id()) == view.theme);
    let shown = current.and_then(|index| view.themes.get(index));
    let missing;
    let selected = match (view.theme, current) {
        (None, _) => 0,
        (Some(_), Some(index)) => index + 1,
        (Some(name), None) => {
            let arguments = Arguments::new().text("name", name);
            missing = translator.text_with(MessageId::new("settings-theme-missing"), &arguments);
            let index = names.len();
            names.push(&missing);
            index
        }
    };
    let warning = shown.and_then(|theme| theme_warning(theme, view.theme_mode, translator));
    let mut field = DropDown::new("theme", &label, &names);
    if let Some(warning) = &warning {
        field = field.hint(warning);
    }
    if let Some(index) = field.show(ui, view.kit, selected) {
        return match index.checked_sub(1) {
            None => Some(Change::Theme(None)),
            Some(i) => view
                .themes
                .get(i)
                .map(|theme| Change::Theme(Some(theme.id().to_owned()))),
        };
    }
    shown.filter(|theme| !theme.is_bundled())?;
    let label = MessageId::new("settings-theme-mode");
    profile_mode::field(ui, view.kit, translator, label, view.theme_mode).map(Change::ThemeMode)
}

/// Whether the program runs through `XWayland` in a Wayland session.
fn display_choice(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
    let label = view.translator.text(MessageId::new("settings-xwayland"));
    let hint = view
        .translator
        .text(MessageId::new("settings-xwayland-hint"));
    let marked = match view.display {
        DisplayPath::Native => Marked::No,
        DisplayPath::XWayland => Marked::Yes,
    };
    let field = CheckBox::new("xwayland", &label).hint(&hint);
    let path = match field.show(ui, view.kit, marked)? {
        Marked::Yes => DisplayPath::XWayland,
        Marked::No => DisplayPath::Native,
    };
    Some(Change::Display(path))
}

/// The scales on offer, with `current` among them.
fn scales(current: UiScale) -> Vec<UiScale> {
    let mut scales = UiScale::STEPS.to_vec();
    if let Err(place) = scales.binary_search(&current) {
        scales.insert(place, current);
    }
    scales
}

/// The name of a language in itself, with how much of the texts it has.
fn language_text(language: &Language, translator: &Translator) -> String {
    let arguments = Arguments::new()
        .text("name", language.native_name())
        .number("percent", percent(language.completeness().into()));
    translator.text_with(MessageId::new("settings-language-choice"), &arguments)
}

/// Says which values of a theme are replaced for safety and how many colours are hard to see.
fn theme_warning(
    theme: &InstalledTheme,
    choice: ProfileChoice,
    translator: &Translator,
) -> Option<String> {
    let mode = profile_mode::palette(choice);
    let count = theme.contrast_problems_for(mode).len();
    let replaced = theme.replaced_for(mode);
    if replaced.is_empty() {
        let id = MessageId::new("settings-theme-low-contrast");
        return (count > 0).then(|| {
            translator.text_with(id, &Arguments::new().number("count", Number::whole(count)))
        });
    }
    let replaced: Vec<_> = replaced.iter().map(|token| token.name()).collect();
    let tokens = replaced.join(", ");
    let arguments = Arguments::new().text("tokens", &tokens);
    if count == 0 {
        let id = MessageId::new("settings-theme-safety-values");
        return Some(translator.text_with(id, &arguments));
    }
    let id = MessageId::new("settings-theme-values-and-contrast");
    Some(translator.text_with(id, &arguments.number("count", Number::whole(count))))
}

const fn percent(value: f64) -> Number {
    Number { value, decimals: 0 }
}

fn scale_text(scale: UiScale, translator: &Translator) -> String {
    let arguments = Arguments::new().number("percent", percent(scale.percent().into()));
    translator.text_with(MessageId::new("settings-scale-percent"), &arguments)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_from_the_file_is_on_offer_too() {
        let between = UiScale::from_percent(133).unwrap();
        let scales = scales(between);
        assert_eq!(scales.len(), UiScale::STEPS.len() + 1);
        assert!(scales.is_sorted());
        assert!(scales.contains(&between));
    }
}
