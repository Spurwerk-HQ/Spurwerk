// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Running text (design system 04 §3, 13 §10).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use spwk_theme::api::ColourToken;
use spwk_theme::api::TextToken;

use crate::field;
use crate::kit::Kit;
use crate::text;

/// What a paragraph is there for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ParagraphKind {
    /// Something to read.
    #[default]
    Body,
    /// Help with the elements around it.
    Hint,
    /// What went wrong, announced when it appears.
    Error,
}

/// A text that wraps.
#[derive(Clone, Copy, Debug)]
#[must_use = "a paragraph does nothing until it is shown"]
pub struct Paragraph<'a> {
    key: IdSalt,
    text: &'a str,
    kind: ParagraphKind,
}

impl<'a> Paragraph<'a> {
    /// A text with a key that is unique among the elements beside it and the same in every frame.
    pub fn new(key: impl AsIdSalt, text: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            text,
            kind: ParagraphKind::Body,
        }
    }

    /// Sets what the paragraph is there for.
    pub const fn kind(mut self, kind: ParagraphKind) -> Self {
        self.kind = kind;
        self
    }

    /// Adds the paragraph to `ui`.
    pub fn show(self, ui: &mut Ui, kit: &Kit) {
        let id = ui.make_persistent_id(self.key);
        let style = match self.kind {
            ParagraphKind::Body => (TextToken::Body, ColourToken::TextPrimary),
            ParagraphKind::Hint => (TextToken::Caption, ColourToken::TextSecondary),
            ParagraphKind::Error => return field::error(ui, kit, id, self.text),
        };
        text::paragraph(ui, kit, id, self.text, style);
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::accesskit::Live;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit::harness;

    #[test]
    fn only_an_error_is_announced() {
        let kinds = [
            ParagraphKind::Body,
            ParagraphKind::Hint,
            ParagraphKind::Error,
        ];
        for kind in kinds {
            let harness = harness(Platform::Windows, (), move |ui, kit, ()| {
                Paragraph::new("text", "Read me").kind(kind).show(ui, kit);
            });
            let node = harness.get_by_value("Read me");
            let is_announced = node.accesskit_node().live() == Live::Polite;
            assert_eq!(is_announced, kind == ParagraphKind::Error, "{kind:?}");
        }
    }
}
