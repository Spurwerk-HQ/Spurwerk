// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Messages in the language the user chose.

use std::borrow::Cow;
use std::sync::Arc;

use spwk_shared_kernel::api::MessageId;

use crate::convention::Conventions;
use crate::error::LanguageError;
use crate::number_mark;
use crate::pack::Pack;
use crate::value::Arguments;

/// The language that holds every message.
const SOURCE_LANGUAGE: &str = "en-GB";

/// Stands for a message that no language has, which `cargo xtask check` rules out.
const NO_MESSAGE: &str = "\u{2026}";

/// Gives texts in one language and fills its gaps from its fallback languages.
#[derive(Clone, Debug)]
pub struct Translator {
    selected: Arc<Pack>,
    fallbacks: Vec<Arc<Pack>>,
}

impl Translator {
    /// Chooses the language `tag` among `packs`.
    ///
    /// # Errors
    ///
    /// Returns [`LanguageError::UnknownLanguage`] when no pack has the tag. A fallback language
    /// without a pack is skipped.
    pub fn new(packs: &[Arc<Pack>], tag: &str) -> Result<Self, LanguageError> {
        let find = |tag: &str| packs.iter().find(|pack| pack.manifest().tag == tag);
        let Some(selected) = find(tag) else {
            return Err(LanguageError::UnknownLanguage(tag.to_owned()));
        };
        let chain = selected.manifest().fallback.iter().map(String::as_str);
        let mut fallbacks: Vec<Arc<Pack>> = Vec::new();
        for tag in chain.chain([SOURCE_LANGUAGE]) {
            if let Some(pack) = find(tag) {
                fallbacks.push(Arc::clone(pack));
            }
        }
        Ok(Self {
            selected: Arc::clone(selected),
            fallbacks,
        })
    }

    /// The BCP 47 tag of the chosen language.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.selected.manifest().tag
    }

    /// How the chosen language writes numbers and dates outside messages.
    #[must_use]
    pub fn conventions(&self) -> &Conventions {
        &self.selected.manifest().formats
    }

    /// The text of a message without variables.
    #[must_use]
    pub fn text(&self, id: MessageId) -> Cow<'_, str> {
        self.packs()
            .find_map(|pack| format(pack, id, None))
            .unwrap_or(Cow::Borrowed(NO_MESSAGE))
    }

    /// The text of a message with its variables filled in.
    #[must_use]
    pub fn text_with(&self, id: MessageId, arguments: &Arguments<'_>) -> String {
        self.packs()
            .find_map(|pack| format(pack, id, Some(arguments)))
            .map_or_else(|| NO_MESSAGE.to_owned(), Cow::into_owned)
    }

    fn packs(&self) -> impl Iterator<Item = &Pack> {
        let fallbacks = self.fallbacks.iter().map(Arc::as_ref);
        std::iter::once(self.selected.as_ref()).chain(fallbacks)
    }
}

/// The message in the language of `pack`, or `None` when it is missing or needs another variable.
fn format<'a>(
    pack: &'a Pack,
    id: MessageId,
    arguments: Option<&Arguments<'_>>,
) -> Option<Cow<'a, str>> {
    let bundle = pack.bundle();
    let pattern = bundle.get_message(id.as_str())?.value()?;
    let conventions = &pack.manifest().formats;
    let arguments = arguments.map(|arguments| arguments.to_fluent(conventions));
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, arguments.as_ref(), &mut errors);
    if !errors.is_empty() {
        return None;
    }
    if arguments.is_some() {
        Some(Cow::Owned(number_mark::resolve(&text, conventions)))
    } else {
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::CatalogueFile;
    use crate::pack::PackSource;
    use crate::value::Date;
    use crate::value::Number;

    const TRACKS: MessageId = MessageId::new("tracks");
    const LENGTH: MessageId = MessageId::new("length");
    const ONLY_ENGLISH: MessageId = MessageId::new("only-english");
    const CHANGED: MessageId = MessageId::new("changed");

    fn pack(tag: &str, fallback: &str, separators: [&str; 2], catalogue: &str) -> Arc<Pack> {
        let [decimal, group] = separators;
        let manifest = format!(
            "tag = \"{tag}\"\nnative-name = \"n\"\nenglish-name = \"e\"\nversion = \"1.0.0\"\n\
             licence = \"MIT\"\nfallback = [{fallback}]\n[formats]\n\
             decimal-separator = \"{decimal}\"\ngroup-separator = \"{group}\"\n\
             date = \"dd{decimal}MM{decimal}yyyy\"\n"
        );
        let source = PackSource {
            manifest: &manifest,
            catalogue: &[CatalogueFile {
                name: "a.ftl",
                text: catalogue,
            }],
        };
        Arc::new(Pack::parse(&source).unwrap())
    }

    fn packs() -> Vec<Arc<Pack>> {
        let english = "tracks = { $count ->\n    [one] { $count } track\n   *[other] { $count } \
                       tracks\n }\nlength = { $value } mm\nonly-english = Yard\n\
                       changed = Changed { $date }\n";
        let german = "tracks = { $count ->\n    [one] { $count } Gleis\n   *[other] { $count } \
                      Gleise\n }\nlength = { $value } mm\nchanged = Geändert { $date }\n";
        vec![
            pack("en-GB", "", [".", ","], english),
            pack("de-DE", "", [",", "."], german),
            pack(
                "de-AT",
                "\"de-DE\"",
                [",", " "],
                "length = { $value } Millimeter\n",
            ),
        ]
    }

    #[test]
    fn selects_plural_forms_and_writes_numbers_as_the_language_does() {
        let count = |value| Arguments::new().number("count", Number { value, decimals: 0 });
        let packs = packs();
        let english = Translator::new(&packs, "en-GB").unwrap();
        let german = Translator::new(&packs, "de-DE").unwrap();
        assert_eq!(english.text_with(TRACKS, &count(1.0)), "1 track");
        assert_eq!(english.text_with(TRACKS, &count(1200.0)), "1,200 tracks");
        assert_eq!(german.text_with(TRACKS, &count(1200.0)), "1.200 Gleise");
        let length = Number {
            value: 16.5,
            decimals: 1,
        };
        let length = Arguments::new().number("value", length);
        assert_eq!(english.text_with(LENGTH, &length), "16.5 mm");
        assert_eq!(german.text_with(LENGTH, &length), "16,5 mm");
    }

    #[test]
    fn writes_dates_as_the_language_does() {
        let date = Date {
            year: 2026,
            month: 12,
            day: 5,
        };
        let german = Translator::new(&packs(), "de-DE").unwrap();
        let text = german.text_with(CHANGED, &Arguments::new().date("date", date));
        assert_eq!(text, "Geändert 05,12,2026");
    }

    #[test]
    fn fills_gaps_from_the_fallback_languages() {
        let austrian = Translator::new(&packs(), "de-AT").unwrap();
        let one = Number {
            value: 1.0,
            decimals: 0,
        };
        let count = Arguments::new().number("count", one);
        assert_eq!(austrian.text_with(TRACKS, &count), "1 Gleis");
        assert_eq!(austrian.text(ONLY_ENGLISH), "Yard");
    }

    #[test]
    fn never_shows_an_id() {
        let english = Translator::new(&packs(), "en-GB").unwrap();
        assert_eq!(english.text(MessageId::new("no-such-message")), NO_MESSAGE);
        assert_eq!(english.text(LENGTH), NO_MESSAGE, "its variable is missing");
    }

    #[test]
    fn refuses_a_language_without_a_pack() {
        let result = Translator::new(&packs(), "fr-FR");
        assert_eq!(
            result.err(),
            Some(LanguageError::UnknownLanguage("fr-FR".to_owned()))
        );
    }
}
