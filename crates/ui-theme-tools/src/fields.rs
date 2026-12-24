// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fields that take text, numbers and keys.

use eframe::egui::Ui;
use spwk_l10n::api::Conventions;
use spwk_l10n::api::Number;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::NumberField;
use spwk_ui_kit::api::NumberMessages;
use spwk_ui_kit::api::NumberText;
use spwk_ui_kit::api::SearchField;
use spwk_ui_kit::api::SearchRequest;
use spwk_ui_kit::api::ShortcutField;
use spwk_ui_kit::api::TextExtent;
use spwk_ui_kit::api::TextField;

use crate::samples::Samples;
use crate::stage::Stage;

const DECIMALS: usize = 3;

/// A number without a unit in the notation of the language.
#[derive(Debug)]
struct PlainNumber<'a>(&'a Conventions);

impl NumberText for PlainNumber<'_> {
    fn write(&self, value: f64) -> String {
        self.0.format_shortest(Number {
            value,
            decimals: DECIMALS,
        })
    }

    fn read(&self, typed: &str) -> Option<f64> {
        self.0.read_number(typed)
    }

    fn unit(&self) -> &'static str {
        ""
    }
}

pub(crate) fn show(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    texts(ui, stage, samples);
    numbers(ui, stage, samples);
    let clear = stage.text(MessageId::new("gallery-clear"));
    let title = MessageId::new("gallery-search-field");
    stage.states(ui, title, |ui, kit, name| {
        let field = SearchField::new("search", name, &clear);
        if let Some(SearchRequest::Filter(text)) =
            field.show(ui, kit, samples.text.as_deref().unwrap_or_default(), "")
        {
            samples.text = Some(text);
        }
    });
    let keys = stage.text(MessageId::new("gallery-keys"));
    let prompt = stage.text(MessageId::new("shortcuts-press-keys"));
    let title = MessageId::new("gallery-shortcut-field");
    stage.states(ui, title, |ui, kit, name| {
        ShortcutField::new("shortcut", name, &prompt)
            .keys(Some(&keys))
            .show(ui, kit);
    });
}

fn texts(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    let sample = stage.text(MessageId::new("gallery-text-sample"));
    let hint = stage.text(MessageId::new("gallery-field-hint"));
    let error = stage.text(MessageId::new("gallery-field-error"));
    let mut field = |ui: &mut Ui, kit: &Kit, field: TextField<'_>| {
        if let Some(text) = field.show(ui, kit, samples.text.as_deref().unwrap_or(&sample)) {
            samples.text = Some(text);
        }
    };
    let title = MessageId::new("gallery-text-field");
    stage.states(ui, title, |ui, kit, name| {
        field(ui, kit, TextField::new("text", name).hint(&hint));
    });
    let title = MessageId::new("gallery-text-error");
    stage.states(ui, title, |ui, kit, name| {
        field(ui, kit, TextField::new("text", name).error(Some(&error)));
    });
    let title = MessageId::new("gallery-text-read-only");
    stage.states(ui, title, |ui, kit, name| {
        let read_only = TextField::new("text", name).access(FieldAccess::ReadOnly);
        field(ui, kit, read_only);
    });
    let title = MessageId::new("gallery-text-lines");
    stage.states(ui, title, |ui, kit, name| {
        field(
            ui,
            kit,
            TextField::new("text", name).extent(TextExtent::Lines),
        );
    });
}

fn numbers(ui: &mut Ui, stage: Stage<'_>, samples: &mut Samples) {
    let messages = NumberMessages {
        no_value: &stage.text(MessageId::new("value-not-set")),
        unreadable: &stage.text(MessageId::new("number-unreadable")),
        out_of_range: "",
    };
    let text = PlainNumber(stage.translator.conventions());
    let title = MessageId::new("gallery-number-field");
    stage.states(ui, title, |ui, kit, name| {
        let field = NumberField::new("number", name, &text, messages);
        samples.number = field.show(ui, kit, samples.number).or(samples.number);
    });
    let title = MessageId::new("gallery-number-empty");
    stage.states(ui, title, |ui, kit, name| {
        let field = NumberField::new("number", name, &text, messages);
        samples.number = field.show(ui, kit, None).or(samples.number);
    });
}
