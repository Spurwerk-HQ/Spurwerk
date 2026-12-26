// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The page of the settings about keeping earlier versions.

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Marked;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;

use crate::autosave::Autosave;
use crate::autosave::AutosaveInterval;
use crate::autosave::AutosaveSwitch;
use crate::autosave::VersionCount;

/// Shows the page and returns what the user made of `autosave`.
pub(crate) fn show(
    ui: &mut Ui,
    kit: &Kit,
    translator: &Translator,
    autosave: Autosave,
) -> Option<Autosave> {
    let (marked, hint) = match autosave.switch {
        AutosaveSwitch::On => (Marked::Yes, MessageId::new("settings-autosave-on")),
        AutosaveSwitch::Off => (Marked::No, MessageId::new("settings-autosave-off")),
    };
    let label = translator.text(MessageId::new("settings-autosave"));
    let hint = translator.text(hint);
    let switch = CheckBox::new("autosave", &label)
        .hint(&hint)
        .show(ui, kit, marked);
    let switch = switch.map(|marked| match marked {
        Marked::Yes => AutosaveSwitch::On,
        Marked::No => AutosaveSwitch::Off,
    });
    if autosave.switch == AutosaveSwitch::Off {
        return switch.map(|switch| Autosave { switch, ..autosave });
    }

    let label = translator.text(MessageId::new("settings-autosave-interval"));
    let count = |interval: &AutosaveInterval| interval.minutes();
    let name = MessageId::new("settings-autosave-minutes");
    let texts = Texts {
        translator,
        label: &label,
        name,
    };
    let steps = &AutosaveInterval::STEPS;
    let interval = choice(ui, kit, &texts, (steps, autosave.interval), count);

    let label = translator.text(MessageId::new("settings-autosave-versions"));
    let name = MessageId::new("settings-autosave-count");
    let texts = Texts {
        translator,
        label: &label,
        name,
    };
    let steps = &VersionCount::STEPS;
    let versions = choice(ui, kit, &texts, (steps, autosave.versions), |count| {
        count.get()
    });

    (switch.is_some() || interval.is_some() || versions.is_some()).then(|| Autosave {
        switch: switch.unwrap_or(autosave.switch),
        interval: interval.unwrap_or(autosave.interval),
        versions: versions.unwrap_or(autosave.versions),
    })
}

/// What a choice of numbers is called.
struct Texts<'a> {
    translator: &'a Translator,
    label: &'a str,
    /// Names one number, which it gets as `$count`.
    name: MessageId,
}

/// Lets the user choose one of `steps`, with `current` among them.
fn choice<T: Copy + Ord>(
    ui: &mut Ui,
    kit: &Kit,
    texts: &Texts<'_>,
    (steps, current): (&[T], T),
    count: impl Fn(&T) -> u8,
) -> Option<T> {
    let mut steps = steps.to_vec();
    if let Err(place) = steps.binary_search(&current) {
        steps.insert(place, current);
    }
    let names = steps.iter().map(|step| {
        let arguments = Arguments::new().number("count", Number::whole(count(step).into()));
        texts.translator.text_with(texts.name, &arguments)
    });
    let names: Vec<_> = names.collect();
    let names: Vec<_> = names.iter().map(String::as_str).collect();
    let shown = steps.binary_search(&current).unwrap_or_default();
    let field = DropDown::new(texts.name.as_str(), texts.label, &names);
    let chosen = field.show(ui, kit, shown)?;
    steps.get(chosen).copied()
}
