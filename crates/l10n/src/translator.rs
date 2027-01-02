// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Messages in the language the user chose.

use std::borrow::Cow;
use std::sync::Arc;

use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::is_blank;

use crate::convention::Conventions;
use crate::error::LanguageError;
use crate::languages::Languages;
use crate::limit::MAX_TEXT_BYTES;
use crate::number_mark;
use crate::pack::Pack;
use crate::value::Arguments;

/// Stands for a message that no language has, which `cargo xtask check` rules out.
const NO_MESSAGE: &str = "\u{2026}";

/// Gives texts in one language and fills its gaps from its fallback languages.
#[derive(Clone, Debug)]
pub struct Translator {
    selected: Arc<Pack>,
    fallbacks: Vec<Arc<Pack>>,
}

impl Translator {
    /// Chooses the language `tag` among `languages`.
    ///
    /// # Errors
    ///
    /// Returns [`LanguageError::UnknownLanguage`] when none has the tag. A fallback language that
    /// is not there is skipped.
    pub fn new(languages: &Languages, tag: &str) -> Result<Self, LanguageError> {
        let Some(language) = languages.find(tag) else {
            return Err(LanguageError::UnknownLanguage(tag.to_owned()));
        };
        Ok(Self {
            selected: Arc::clone(language.first()),
            fallbacks: languages.chain(language).skip(1).cloned().collect(),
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

/// The message in the language of `pack`, or `None` when it is missing, needs another variable, is
/// blank or grows too long.
fn format<'a>(
    pack: &'a Pack,
    id: MessageId,
    arguments: Option<&Arguments<'_>>,
) -> Option<Cow<'a, str>> {
    if !pack.has_text(id.as_str()) {
        return None;
    }
    let bundle = pack.bundle();
    let pattern = bundle.get_message(id.as_str())?.value()?;
    let conventions = &pack.manifest().formats;
    let arguments = arguments.map(|arguments| arguments.to_fluent(conventions));
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, arguments.as_ref(), &mut errors);
    if !errors.is_empty() || text.len() > MAX_TEXT_BYTES {
        return None;
    }
    // A text can be blank only without its marks.
    let text = number_mark::resolve(text, conventions);
    (!is_blank(&text)).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_pack::pack;
    use crate::test_pack::pack_with;
    use crate::value::Date;
    use crate::value::Number;

    const TRACKS: MessageId = MessageId::new("tracks");
    const LENGTH: MessageId = MessageId::new("length");
    const ONLY_ENGLISH: MessageId = MessageId::new("only-english");
    const CHANGED: MessageId = MessageId::new("changed");

    fn languages() -> Languages {
        let english = "tracks = { $count ->\n    [one] { $count } track\n   *[other] { $count } \
                       tracks\n }\nlength = { $value } mm\nonly-english = Yard\n\
                       changed = Changed { $date }\n";
        let german = "tracks = { $count ->\n    [one] { $count } Gleis\n   *[other] { $count } \
                      Gleise\n }\nlength = { $value } mm\nchanged = Geändert { $date }\n";
        let austrian = "length = { $value } Millimeter\n";
        Languages::new([
            pack("en-GB", &[], english),
            pack_with("de-DE", &[], [",", "."], german),
            pack_with("de-AT", &["de-DE"], [",", " "], austrian),
        ])
    }

    #[test]
    fn selects_plural_forms_and_writes_numbers_as_the_language_does() {
        let count = |value| Arguments::new().number("count", Number { value, decimals: 0 });
        let languages = languages();
        let english = Translator::new(&languages, "en-GB").unwrap();
        let german = Translator::new(&languages, "de-DE").unwrap();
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
        let german = Translator::new(&languages(), "de-DE").unwrap();
        let text = german.text_with(CHANGED, &Arguments::new().date("date", date));
        assert_eq!(text, "Geändert 05,12,2026");
    }

    #[test]
    fn fills_gaps_from_the_fallback_languages() {
        let austrian = Translator::new(&languages(), "de-AT").unwrap();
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
        let english = Translator::new(&languages(), "en-GB").unwrap();
        assert_eq!(english.text(MessageId::new("no-such-message")), NO_MESSAGE);
        assert_eq!(english.text(LENGTH), NO_MESSAGE, "its variable is missing");
    }

    #[test]
    fn refuses_a_language_without_a_pack() {
        let result = Translator::new(&languages(), "fr-FR");
        assert_eq!(
            result.err(),
            Some(LanguageError::UnknownLanguage("fr-FR".to_owned()))
        );
    }

    #[test]
    fn a_user_pack_overrides_single_messages() {
        let packs = [
            pack("en-GB", &[], "a = English\nb = English\nc = English\n"),
            pack("de-DE", &[], "a = Deutsch\nb = Deutsch\n"),
            pack("de-DE", &[], "a = Eigen\n"),
            pack("de-AT", &["de-DE"], "x = X\n"),
        ];
        let languages = Languages::new(packs);
        for tag in ["de-DE", "de-AT"] {
            let translator = Translator::new(&languages, tag).unwrap();
            let texts = ["a", "b", "c"]
                .map(MessageId::new)
                .map(|id| translator.text(id));
            assert_eq!(texts, ["Eigen", "Deutsch", "English"], "{tag}");
        }
    }

    #[test]
    fn a_number_in_the_message_itself_is_written_as_the_language_does() {
        let packs = [
            pack("en-GB", &[], "a = English\n"),
            pack_with("de-DE", &[], [",", "."], "a = { 1234.5 } m\n"),
        ];
        let german = Translator::new(&Languages::new(packs), "de-DE").unwrap();
        let id = MessageId::new("a");
        assert_eq!(german.text(id), german.text_with(id, &Arguments::new()));
        assert!(!german.text(id).contains('\u{e000}'), "a mark is left");
    }

    /// A pack cannot take away the text of a control.
    #[test]
    fn a_message_without_a_usable_text_falls_back() {
        let term = format!("-t = {}\n", "x".repeat(4096));
        let grown = format!("{term}a = {}\n", "{ -t }".repeat(4));
        let in_call = format!(
            "{term}-s = x\na = {{ -s({}) }}\n",
            vec!["-t"; 2000].join(",")
        );
        for text in [
            "a = { \"  \" }\n",
            "a = { missing }\n",
            "a = { $unknown }\n",
            "a = { NUMBER(1) }\n",
            "a = { a }\n",
            "a = \u{200b}\u{2060}\n",
            "a = \u{2800}\n",
            "a = \u{e000}{ \"  \" }\n",
            "a = { \"\\u3164\" }\n",
            "a = { b }\nb = { a }\n",
            grown.as_str(),
            in_call.as_str(),
        ] {
            let packs = [pack("en-GB", &[], "a = Stop\n"), pack("fr-FR", &[], text)];
            let french = Translator::new(&Languages::new(packs), "fr-FR").unwrap();
            assert_eq!(french.text(MessageId::new("a")), "Stop", "{text:.40}");
        }
    }

    #[test]
    fn a_text_that_grows_with_its_variables_falls_back() {
        let repeated = format!("a = {}\n", "{ $name }".repeat(50));
        let languages = Languages::new([
            pack("en-GB", &[], "a = Stop\n"),
            pack("fr-FR", &[], &repeated),
        ]);
        let french = Translator::new(&languages, "fr-FR").unwrap();
        let text = |length| {
            let name = "x".repeat(length);
            french.text_with(MessageId::new("a"), &Arguments::new().text("name", &name))
        };
        assert_eq!(text(10).len(), 500);
        assert_eq!(text(MAX_TEXT_BYTES / 50 + 1), "Stop");
    }
}
