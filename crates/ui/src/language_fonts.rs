// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fonts for characters that the bundled ones lack (04 §7.6).

use spwk_l10n::api::Language;
use spwk_l10n::api::Languages;
use spwk_ui_kit::api::FallbackFont;

use crate::pack_desk::LanguageFont;

/// The fonts that languages of the user bring or name, each with the tag of its language.
#[derive(Debug, Default)]
pub(crate) struct LanguageFonts(Vec<(String, FallbackFont)>);

impl LanguageFonts {
    pub(crate) fn new(fonts: Vec<LanguageFont>) -> Self {
        let fonts = fonts.into_iter().map(|font| {
            let LanguageFont {
                language,
                content,
                index,
            } = font;
            (language, FallbackFont::new(content, index))
        });
        Self(fonts.collect())
    }

    /// The fonts for texts in the language `tag`: first its own, then those of its fallback
    /// languages, then the others, whose names stand in the settings.
    pub(crate) fn in_order(&self, languages: &Languages, tag: &str) -> Vec<FallbackFont> {
        let fonts = self.sorted(languages, tag).into_iter();
        fonts.map(|(_, font)| font.clone()).collect()
    }

    /// The languages in the order of their fonts.
    #[cfg(test)]
    pub(crate) fn tags(&self, languages: &Languages, tag: &str) -> Vec<&str> {
        let fonts = self.sorted(languages, tag).into_iter();
        fonts.map(|(language, _)| language.as_str()).collect()
    }

    fn sorted(&self, languages: &Languages, tag: &str) -> Vec<&(String, FallbackFont)> {
        let present = languages.iter().find(|language| language.tag() == tag);
        let fallback = present.map_or(&[][..], Language::fallback).iter();
        let first: Vec<_> = [tag]
            .into_iter()
            .chain(fallback.map(String::as_str))
            .collect();
        let mut fonts: Vec<_> = self.0.iter().collect();
        fonts.sort_by_key(|(language, _)| {
            let place = first.iter().position(|tag| tag == language);
            place.unwrap_or(first.len())
        });
        fonts
    }
}
