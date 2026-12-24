// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the inspector shows of a piece from an imported layout that has no article.

use eframe::egui::Ui;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::ImportedAs;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::LabelPlace;
use spwk_ui_kit::api::TextField;

use crate::layout_views::ViewContext;

/// Shows what the file says about the piece; what it leaves out has no field.
pub(super) fn show(ui: &mut Ui, context: ViewContext<'_>, own: &ImportedAs) {
    let fields = [
        (MessageId::new("inspector-imported-format"), &own.tool),
        (MessageId::new("inspector-imported-brand"), &own.brand),
        (MessageId::new("inspector-imported-number"), &own.number),
        (MessageId::new("inspector-imported-name"), &own.name),
    ];
    for (label, value) in fields.into_iter().filter(|(_, value)| !value.is_empty()) {
        let text = context.translator.text(label);
        let field = TextField::new(label.as_str(), &text)
            .label_place(LabelPlace::Beside)
            .access(FieldAccess::ReadOnly);
        let _unchanged = field.show(ui, context.kit, value);
    }
}
