// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The languages that the user can choose, with the packs behind each of them.

use std::sync::Arc;

use crate::bundled;
use crate::bundled::SOURCE_LANGUAGE;
use crate::error::LanguageError;
use crate::manifest::FontChoice;
use crate::pack::Pack;

const ALL_PERCENT: usize = 100;

/// A language that the user can choose.
#[derive(Clone, Debug)]
pub struct Language {
    /// The pack that names the language and says how it writes numbers.
    first: Arc<Pack>,
    /// The packs with the same tag that `first` overrides.
    overridden: Vec<Arc<Pack>>,
    completeness: u8,
}

impl Language {
    /// The BCP 47 tag.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.first.manifest().tag
    }

    /// The language's name in itself.
    #[must_use]
    pub fn native_name(&self) -> &str {
        &self.first.manifest().native_name
    }

    /// The tags of the languages that give the messages this one lacks, first the nearest.
    #[must_use]
    pub fn fallback(&self) -> &[String] {
        &self.first.manifest().fallback
    }

    /// The font that the language brings or names.
    #[must_use]
    pub fn font(&self) -> Option<&FontChoice> {
        self.first.manifest().font.as_ref()
    }

    /// How many percent of the messages do not come from the source language, rounded down.
    #[must_use]
    pub const fn completeness(&self) -> u8 {
        self.completeness
    }

    pub(crate) const fn first(&self) -> &Arc<Pack> {
        &self.first
    }

    /// Whether one of the packs of this language itself has a text for the message `id`.
    pub(crate) fn has_text(&self, id: &str) -> bool {
        self.packs().any(|pack| pack.has_text(id))
    }

    /// The packs of this language, the one that overrides the others first.
    fn packs(&self) -> impl Iterator<Item = &Arc<Pack>> {
        std::iter::once(&self.first).chain(&self.overridden)
    }
}

/// Every language of the program: the bundled ones and those of the user.
#[derive(Clone, Debug)]
pub struct Languages(Vec<Language>);

impl Languages {
    /// The languages that ship with the program: English and German.
    ///
    /// # Errors
    ///
    /// Returns [`LanguageError`] when a bundled file is wrong, which the tests of this crate rule
    /// out.
    pub fn bundled() -> Result<Self, LanguageError> {
        Self::with_user_packs(Vec::new())
    }

    /// The languages that ship with the program and those of `user_packs`. A pack with the tag of
    /// a bundled language overrides its messages one by one.
    ///
    /// # Errors
    ///
    /// Returns [`LanguageError`] when a bundled file is wrong, which the tests of this crate rule
    /// out.
    pub fn with_user_packs(user_packs: Vec<Pack>) -> Result<Self, LanguageError> {
        Ok(Self::new(bundled::packs()?.into_iter().chain(user_packs)))
    }

    /// Orders `packs` by language; a later pack overrides an earlier one with the same tag.
    pub(crate) fn new(packs: impl IntoIterator<Item = Pack>) -> Self {
        let mut languages: Vec<Language> = Vec::new();
        for pack in packs {
            let first = Arc::new(pack);
            let tag = &first.manifest().tag;
            if let Some(language) = languages.iter_mut().find(|one| one.tag() == tag) {
                let overridden = std::mem::replace(&mut language.first, first);
                language.overridden.insert(0, overridden);
            } else {
                languages.push(Language {
                    first,
                    overridden: Vec::new(),
                    completeness: 0,
                });
            }
        }
        let mut languages = Self(languages);
        let completeness: Vec<_> = languages
            .iter()
            .map(|language| languages.completeness(language))
            .collect();
        for (language, completeness) in languages.0.iter_mut().zip(completeness) {
            language.completeness = completeness;
        }
        languages
    }

    /// The languages in the order in which they are offered.
    pub fn iter(&self) -> impl Iterator<Item = &Language> + Clone {
        self.0.iter()
    }

    pub(crate) fn find(&self, tag: &str) -> Option<&Language> {
        self.iter().find(|language| language.tag() == tag)
    }

    /// The packs in which `language` looks for a message, one after the other.
    pub(crate) fn chain<'a>(
        &'a self,
        language: &'a Language,
    ) -> impl Iterator<Item = &'a Arc<Pack>> {
        self.own_chain(language).chain(
            self.find(SOURCE_LANGUAGE)
                .into_iter()
                .flat_map(Language::packs),
        )
    }

    /// The packs of `language` and of its fallback languages, without the source language that
    /// ends every chain.
    fn own_chain<'a>(&'a self, language: &'a Language) -> impl Iterator<Item = &'a Arc<Pack>> {
        let tags = language.first.manifest().fallback.iter();
        let fallbacks = tags
            .filter(|tag| *tag != SOURCE_LANGUAGE)
            .filter_map(|tag| self.find(tag));
        language.packs().chain(fallbacks.flat_map(Language::packs))
    }

    fn completeness(&self, language: &Language) -> u8 {
        let source = self.find(SOURCE_LANGUAGE);
        let source = source.and_then(|source| source.packs().last());
        let all = source.map_or(&[][..], |pack| pack.ids());
        let has_text = |id: &&String| self.own_chain(language).any(|pack| pack.has_text(id));
        let own = all.iter().filter(has_text).count();
        let percent = (own * ALL_PERCENT).checked_div(all.len());
        percent
            .and_then(|percent| u8::try_from(percent).ok())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_pack::pack;

    fn offered(packs: Vec<Pack>) -> Vec<(String, u8)> {
        let languages = Languages::new(packs);
        let languages = languages.iter();
        languages
            .map(|one| (one.tag().to_owned(), one.completeness()))
            .collect()
    }

    #[test]
    fn tells_how_complete_each_language_is() {
        let english = pack("en-GB", &[], "a = A\nb = B\nc = C\n-term = T\n");
        let german = pack("de-DE", &[], "a = Ä\nb = Bé\nobsolete = X\n");
        let austrian = pack("de-AT", &["de-DE"], "c = Z\n");
        let dutch = pack("nl-NL", &["en-GB"], "a =\n    .title = T\n");
        let expected = [("en-GB", 100), ("de-DE", 66), ("de-AT", 100), ("nl-NL", 0)];
        let expected = expected.map(|(tag, percent)| (tag.to_owned(), percent));
        assert_eq!(offered(vec![english, german, austrian, dutch]), expected);
    }

    #[test]
    fn a_pack_joins_the_language_with_its_tag() {
        let english = pack("en-GB", &[], "a = A\nb = B\n");
        let own = pack("en-GB", &[], "a = Mine\n");
        assert_eq!(offered(vec![english, own]), [("en-GB".to_owned(), 100)]);
    }

    #[test]
    fn the_bundled_languages_are_complete() {
        let languages = Languages::bundled().unwrap();
        for language in languages.iter() {
            assert_eq!(language.completeness(), 100, "{}", language.tag());
        }
    }
}
