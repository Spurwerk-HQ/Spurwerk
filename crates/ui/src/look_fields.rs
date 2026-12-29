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
use spwk_ports_platform::api::PlatformLook;
use spwk_ports_platform::api::PlatformMotion;
use spwk_ports_platform::api::PlatformScheme;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::LIGHT;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Switch;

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
    let has_scheme = view.platform_look.scheme.preferred().is_some();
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
    let label = view
        .translator
        .text(MessageId::new("settings-follow-system"));
    let notes = platform_notes(view.look.following, view.platform_look);
    let notes = notes.into_iter().flatten();
    let mut hints: Vec<_> = notes
        .map(|note| view.translator.text(note).into_owned())
        .collect();
    if !view.replaced.is_empty() {
        let tokens = token_names(&view.replaced);
        let arguments = Arguments::new().text("tokens", &tokens);
        let id = MessageId::new("settings-system-safety-colours");
        hints.push(view.translator.text_with(id, &arguments));
    }
    let hint = hints.join("\n");
    let mut field = Switch::new("follow-system", &label);
    if !hint.is_empty() {
        field = field.hint(&hint);
    }
    let marked = match view.look.following {
        Following::On => Marked::Yes,
        Following::Off => Marked::No,
    };
    let marked = field.show(ui, view.kit, marked)?;
    Some(match marked {
        Marked::Yes => Following::On,
        Marked::No => Following::Off,
    })
}

/// What the user has to know about light or dark and about high contrast. What the platform does
/// not report is said also while the look does not follow it.
fn platform_notes(following: Following, look: PlatformLook) -> [Option<MessageId>; 2] {
    let is_high = matches!(
        look.contrast,
        PlatformContrast::High | PlatformContrast::Colours(_)
    );
    let scheme = match (following, look.scheme) {
        (Following::On, _) if is_high => Some(MessageId::new("settings-follow-system-contrast")),
        (_, PlatformScheme::Unreported) => Some(MessageId::new("settings-follow-system-no-scheme")),
        (Following::On, PlatformScheme::NoPreference) => {
            Some(MessageId::new("settings-follow-system-unknown"))
        }
        (Following::On, PlatformScheme::Prefers(_)) => Some(match look.contrast {
            PlatformContrast::Unreported => MessageId::new("settings-follow-system-scheme"),
            PlatformContrast::Normal | PlatformContrast::High | PlatformContrast::Colours(_) => {
                MessageId::new("settings-follow-system-hint")
            }
        }),
        (Following::Off, PlatformScheme::NoPreference | PlatformScheme::Prefers(_)) => None,
    };
    let contrast = (look.contrast == PlatformContrast::Unreported)
        .then(|| MessageId::new("settings-follow-system-no-contrast"));
    [scheme, contrast]
}

/// Whether things move as little as possible.
fn motion_choice(ui: &mut Ui, view: &SettingsView<'_>) -> Option<Motion> {
    let translator = view.translator;
    let label = translator.text(MessageId::new("settings-reduce-motion"));
    let hint = match view.platform_look.motion {
        PlatformMotion::Full => None,
        PlatformMotion::Unreported => {
            Some(translator.text(MessageId::new("settings-reduce-motion-unreported")))
        }
        PlatformMotion::Reduced => {
            Some(translator.text(MessageId::new("settings-reduce-motion-system")))
        }
    };
    let marked = match view.look.motion {
        Motion::Reduced => Marked::Yes,
        Motion::AsPlatform => Marked::No,
    };
    let mut field = Switch::new("reduce-motion", &label);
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
/// The technical names of `tokens` as a list.
fn token_names(tokens: &[ColourToken]) -> String {
    let names: Vec<_> = tokens.iter().map(|token| token.name()).collect();
    names.join(", ")
}

/// Says which colours of a theme are hard to see, once some are.
fn theme_warning(theme: &InstalledTheme, translator: &Translator) -> Option<String> {
    let count = theme.contrast_problems().len();
    if theme.replaced().is_empty() {
        let id = MessageId::new("settings-theme-low-contrast");
        return (count > 0).then(|| {
            translator.text_with(id, &Arguments::new().number("count", Number::whole(count)))
        });
    }
    let tokens = token_names(theme.replaced());
    let arguments = Arguments::new().text("tokens", &tokens);
    if count == 0 {
        let id = MessageId::new("settings-theme-safety-colours");
        return Some(translator.text_with(id, &arguments));
    }
    let id = MessageId::new("settings-theme-combined-warning");
    Some(translator.text_with(id, &arguments.number("count", Number::whole(count))))
}
