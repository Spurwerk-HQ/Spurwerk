// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user calls a layer.

use std::borrow::Cow;

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Layer;

/// What the user calls `layer`; a layer without a name goes by its number.
pub(crate) fn layer_name<'a>(layer: &'a Layer, translator: &Translator) -> Cow<'a, str> {
    if !layer.name.is_empty() {
        return layer.name.as_str().into();
    }
    let number = layer.id.number().to_string();
    let arguments = Arguments::new().text("number", &number);
    translator
        .text_with(MessageId::new("layer-without-name"), &arguments)
        .into()
}
