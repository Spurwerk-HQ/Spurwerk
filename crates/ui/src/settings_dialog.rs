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
use spwk_ports_platform::api::PlatformLook;
use spwk_ports_platform::api::Shortcut;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::InstalledTheme;
use spwk_ui_canvas::api::Wheel;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::PageList;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::Platform;
use spwk_ui_kit::api::SizePicker;
use spwk_ui_kit::api::Switch;

use crate::autosave::Autosave;
use crate::autosave_page;
use crate::command;
use crate::command::Command;
use crate::key_map::KeyMap;
use crate::look::LookPreferences;
use crate::look_fields;
use crate::preferences::DisplayPath;
use crate::preferences::PreReleaseQuestion;
use crate::preferences::SaveFailure;
use crate::preferences::SaveState;
use crate::preferences::UiScale;
use crate::shortcut_page::ShortcutPage;
use crate::shortcut_text;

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
    Appearance,
    Saving,
    Shortcuts,
}

impl Page {
    const ALL: [Self; 4] = [
        Self::General,
        Self::Appearance,
        Self::Saving,
        Self::Shortcuts,
    ];

    const fn title(self) -> MessageId {
        match self {
            Self::General => MessageId::new("settings-general"),
            Self::Appearance => MessageId::new("settings-appearance"),
            Self::Saving => MessageId::new("settings-saving"),
            Self::Shortcuts => MessageId::new("settings-shortcuts"),
        }
    }
}

/// What the settings dialog shows.
pub(crate) struct SettingsView<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) languages: &'a Languages,
    /// The default theme comes first.
    pub(crate) themes: &'a [InstalledTheme],
    pub(crate) look: &'a LookPreferences,
    pub(crate) platform_look: PlatformLook,
    /// The safety colours that the platform's colours would make too hard to see.
    pub(crate) replaced: Vec<ColourToken>,
    pub(crate) scale: UiScale,
    pub(crate) display: DisplayPath,
    pub(crate) wheel: Wheel,
    pub(crate) lengths: LengthUnit,
    pub(crate) pre_release_question: PreReleaseQuestion,
    pub(crate) autosave: Autosave,
    pub(crate) key_map: &'a KeyMap,
    pub(crate) save: SaveState,
}

/// One setting that the user changed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// The BCP 47 tag of another language.
    Language(String),
    /// Another look.
    Look(LookPreferences),
    /// Another size.
    Scale(UiScale),
    /// Another way to the desktop from the next start.
    Display(DisplayPath),
    /// Another effect of the mouse wheel.
    Wheel(Wheel),
    /// Another unit for lengths.
    Lengths(LengthUnit),
    /// Another start where other pre-releases have data.
    PreReleases(PreReleaseQuestion),
    /// Another way to keep earlier versions.
    Autosave(Autosave),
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
        let dialog = Dialog::new("settings", &title, &close).kind(DialogKind::Pages);
        let outcome = dialog.show(ui, view.kit, |ui| {
            show_save_state(ui, view);
            let label = translator.text(MessageId::new("settings-pages"));
            let names = Page::ALL.map(|page| translator.text(page.title()));
            let names = names.each_ref().map(AsRef::as_ref);
            let mut pages = Page::ALL.iter();
            let selected = pages.position(|page| *page == self.page);
            let list = PageList::new("pages", &label, &names);
            let page = self.page;
            let chosen = list.show(ui, view.kit, selected.unwrap_or_default(), |ui| {
                change = match page {
                    Page::General => general_page(ui, view),
                    Page::Appearance => appearance_page(ui, view),
                    Page::Saving => autosave_page::show(ui, view.kit, translator, view.autosave)
                        .map(Change::Autosave),
                    Page::Shortcuts => self.shortcuts.show(ui, view),
                };
            });
            if let Some(page) = chosen.and_then(|index| Page::ALL.get(index)) {
                self.page = *page;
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

/// Language, lengths, the mouse wheel and the question at the start, and on Linux the way to the desktop.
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

    let lengths = length_choice(ui, view);
    let wheel = wheel_choice(ui, view);
    let question = pre_release_choice(ui, view);
    let mut display = None;
    if view.kit.platform() == Platform::Linux {
        display = display_choice(ui, view);
    }

    language
        .map(|one| Change::Language(one.tag().to_owned()))
        .or(lengths)
        .or(wheel)
        .or(question)
        .or(display)
}

/// Theme, motion and scale.
fn appearance_page(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
    let translator = view.translator;
    let look = look_fields::show(ui, view);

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
    let size = choose_size(ui, view, view.look.control_size);

    look.map(Change::Look)
        .or_else(|| scale.map(|one| Change::Scale(*one)))
        .or_else(|| {
            size.map(|control_size| {
                Change::Look(LookPreferences {
                    control_size,
                    ..view.look.clone()
                })
            })
        })
}

/// The unit in which the user reads lengths.
fn length_choice(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
    let units = [
        (
            LengthUnit::Millimetres,
            MessageId::new("settings-lengths-millimetres"),
        ),
        (
            LengthUnit::Centimetres,
            MessageId::new("settings-lengths-centimetres"),
        ),
        (
            LengthUnit::Inches,
            MessageId::new("settings-lengths-inches"),
        ),
        (
            LengthUnit::InchFractions,
            MessageId::new("settings-lengths-fractions"),
        ),
    ];
    let translator = view.translator;
    let label = translator.text(MessageId::new("settings-lengths"));
    let names = units.map(|(_, name)| translator.text(name));
    let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
    let shown = units.iter().position(|(unit, _)| *unit == view.lengths);
    let field = DropDown::new("lengths", &label, &names);
    let chosen = field.show(ui, view.kit, shown.unwrap_or_default())?;
    units.get(chosen).map(|(unit, _)| Change::Lengths(*unit))
}

/// Whether the mouse wheel zooms plans instead of scrolling them.
fn wheel_choice(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
    let label = view.translator.text(MessageId::new("settings-wheel"));
    let platform = view.kit.platform();
    let key = shortcut_text::primary_name(platform, view.translator);
    let arguments = Arguments::new().text("key", &key);
    let hint = MessageId::new("settings-wheel-hint");
    let hint = view.translator.text_with(hint, &arguments);
    let marked = match view.wheel {
        Wheel::Scrolls => Marked::No,
        Wheel::Zooms => Marked::Yes,
    };
    let field = Switch::new("wheel", &label).hint(&hint);
    let wheel = match field.show(ui, view.kit, marked)? {
        Marked::Yes => Wheel::Zooms,
        Marked::No => Wheel::Scrolls,
    };
    Some(Change::Wheel(wheel))
}

/// Whether a start offers to delete the data of other pre-releases.
fn pre_release_choice(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Change> {
    let label = view
        .translator
        .text(MessageId::new("settings-pre-releases"));
    let marked = match view.pre_release_question {
        PreReleaseQuestion::Wanted => Marked::Yes,
        PreReleaseQuestion::Unwanted => Marked::No,
    };
    let hint = view
        .translator
        .text(MessageId::new("settings-pre-releases-hint"));
    let field = Switch::new("pre-releases", &label).hint(&hint);
    let question = match field.show(ui, view.kit, marked)? {
        Marked::Yes => PreReleaseQuestion::Wanted,
        Marked::No => PreReleaseQuestion::Unwanted,
    };
    Some(Change::PreReleases(question))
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
    let field = Switch::new("xwayland", &label).hint(&hint);
    let path = match field.show(ui, view.kit, marked)? {
        Marked::Yes => DisplayPath::XWayland,
        Marked::No => DisplayPath::Native,
    };
    Some(Change::Display(path))
}

/// The scales on offer, with `current` among them.
pub(crate) fn scales(current: UiScale) -> Vec<UiScale> {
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

const fn percent(value: f64) -> Number {
    Number { value, decimals: 0 }
}

pub(crate) fn scale_text(scale: UiScale, translator: &Translator) -> String {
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
