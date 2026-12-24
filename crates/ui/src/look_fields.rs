// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fields for themes and motion in the settings (design system 03 §2, 06 §4).

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::ColourScheme;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformMotion;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::LIGHT;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::DropDown;

use crate::look::Following;
use crate::look::LookPreferences;
use crate::look::Motion;
use crate::settings_dialog::SettingsView;

/// Shows the fields and returns the preferences after a change.
pub(crate) fn show(ui: &mut Ui, view: &SettingsView<'_>) -> Option<LookPreferences> {
    let look = view.look;
    let mut changed = None;
    if let Some(following) = following_choice(ui, view) {
        changed = Some(LookPreferences {
            following,
            ..look.clone()
        });
    }
    let has_scheme = view.platform_look.scheme.is_some();
    if look.following == Following::On && has_scheme {
        let light = Slot {
            key: "light-theme",
            label: MessageId::new("settings-light-theme"),
            scheme: Some(ColourScheme::Light),
            chosen: look.light_theme.as_deref().unwrap_or(LIGHT),
        };
        if let Some(id) = theme_choice(ui, view, &light) {
            changed = Some(LookPreferences {
                light_theme: Some(id),
                ..look.clone()
            });
        }
        let dark = Slot {
            key: "dark-theme",
            label: MessageId::new("settings-dark-theme"),
            scheme: Some(ColourScheme::Dark),
            chosen: look.dark_theme.as_deref().unwrap_or_default(),
        };
        if let Some(id) = theme_choice(ui, view, &dark) {
            changed = Some(LookPreferences {
                dark_theme: Some(id),
                ..look.clone()
            });
        }
    } else {
        let always = Slot {
            key: "theme",
            label: MessageId::new("settings-theme"),
            scheme: None,
            chosen: look.theme.as_deref().unwrap_or_default(),
        };
        if let Some(id) = theme_choice(ui, view, &always) {
            changed = Some(LookPreferences {
                theme: Some(id),
                ..look.clone()
            });
        }
    }
    if let Some(motion) = motion_choice(ui, view) {
        changed = Some(LookPreferences {
            motion,
            ..look.clone()
        });
    }
    changed
}

/// Whether the look follows the platform, with what the platform reports.
fn following_choice(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Following> {
    let translator = view.translator;
    let label = translator.text(MessageId::new("settings-follow-system"));
    let look = view.platform_look;
    let hint = match (look.contrast, look.scheme) {
        (PlatformContrast::High | PlatformContrast::Colours(_), _) => {
            MessageId::new("settings-follow-system-contrast")
        }
        (PlatformContrast::Normal, Some(_)) => MessageId::new("settings-follow-system-hint"),
        (PlatformContrast::Normal, None) => MessageId::new("settings-follow-system-unknown"),
    };
    let hint = translator.text(hint);
    let field = CheckBox::new("follow-system", &label);
    let (field, marked) = match view.look.following {
        Following::On => (field.hint(&hint), Marked::Yes),
        Following::Off => (field, Marked::No),
    };
    let marked = field.show(ui, view.kit, marked)?;
    Some(match marked {
        Marked::Yes => Following::On,
        Marked::No => Following::Off,
    })
}

/// Whether things move as little as possible.
fn motion_choice(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Motion> {
    let translator = view.translator;
    let label = translator.text(MessageId::new("settings-reduce-motion"));
    let hint = match view.platform_look.motion {
        PlatformMotion::Full => None,
        PlatformMotion::Reduced => {
            Some(translator.text(MessageId::new("settings-reduce-motion-system")))
        }
    };
    let marked = match view.look.motion {
        Motion::Reduced => Marked::Yes,
        Motion::AsPlatform => Marked::No,
    };
    let mut field = CheckBox::new("reduce-motion", &label);
    if let Some(hint) = &hint {
        field = field.hint(hint);
    }
    let marked = field.show(ui, view.kit, marked)?;
    Some(match marked {
        Marked::Yes => Motion::Reduced,
        Marked::No => Motion::AsPlatform,
    })
}

/// A field for one theme.
struct Slot<'a> {
    key: &'static str,
    label: MessageId,
    /// Which themes are on offer; every one without a scheme.
    scheme: Option<ColourScheme>,
    /// The ID of the theme; the default theme where there is none with it.
    chosen: &'a str,
}

/// Lets the user pick a theme and returns its ID.
fn theme_choice(ui: &mut Ui, view: &SettingsView<'_>, slot: &Slot<'_>) -> Option<String> {
    let translator = view.translator;
    let is_offered = |theme: &&InstalledTheme| {
        let is_light = theme.theme().is_light();
        let fits = slot
            .scheme
            .is_none_or(|scheme| (scheme == ColourScheme::Light) == is_light);
        fits || theme.id() == slot.chosen
    };
    let themes: Vec<_> = view.themes.iter().filter(is_offered).collect();
    let names = themes.iter().map(|theme| theme.name(translator.tag()));
    let names: Vec<_> = names.collect();
    let current = themes.iter().position(|theme| theme.id() == slot.chosen);
    let current = current.unwrap_or_default();
    let shown = themes.get(current);
    let warning = shown.and_then(|theme| theme_warning(theme, translator));
    let label = translator.text(slot.label);
    let mut field = DropDown::new(slot.key, &label, &names);
    if let Some(warning) = &warning {
        field = field.hint(warning);
    }
    let chosen = field.show(ui, view.kit, current)?;
    Some(themes.get(chosen)?.id().to_owned())
}
/// Says which colours of a theme are hard to see, once some are.
fn theme_warning(theme: &InstalledTheme, translator: &Translator) -> Option<String> {
    let replaced: Vec<_> = theme.replaced().iter().map(|token| token.name()).collect();
    if !replaced.is_empty() {
        let tokens = replaced.join(", ");
        let arguments = Arguments::new().text("tokens", &tokens);
        let id = MessageId::new("settings-theme-safety-colours");
        return Some(translator.text_with(id, &arguments));
    }
    let count = u32::try_from(theme.contrast_problems().len()).unwrap_or(u32::MAX);
    let number = Number {
        value: count.into(),
        decimals: 0,
    };
    let arguments = Arguments::new().number("count", number);
    let id = MessageId::new("settings-theme-low-contrast");
    (count > 0).then(|| translator.text_with(id, &arguments))
}
