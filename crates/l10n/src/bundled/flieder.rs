// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compatibility of the Flieder catalogue with the host's formatting and fallback rules.

use flieder_i18n::Catalogue;
use flieder_i18n::Error;
use flieder_i18n::Message;
use flieder_i18n::Options;
use spwk_shared_kernel::api::MessageId;

use super::SOURCES;
use crate::languages::Languages;
use crate::number_mark;
use crate::pack::Pack;
use crate::test_pack;
use crate::translator::Translator;
use crate::value::Arguments;
use crate::value::Number;

fn catalogue<'a>(tag: &str, texts: impl IntoIterator<Item = &'a str>) -> Catalogue {
    let options = Options {
        isolate: false,
        formatter: Some(number_mark::mark),
        fallback: None,
    };
    Catalogue::try_new_with_options(tag, texts, options).unwrap()
}

#[test]
fn bundled_numbers_match_without_isolates() {
    const ID: MessageId = MessageId::new("settings-theme-low-contrast");
    for source in &SOURCES {
        let pack = Pack::parse(source).unwrap();
        let tag = &pack.manifest().tag;
        let shared = catalogue(tag, source.catalogue.iter().map(|file| file.text));
        let host = Translator::new(&Languages::bundled().unwrap(), tag).unwrap();
        for value in [1.0, 1_234.0] {
            let count = Number { value, decimals: 0 };
            let args = Arguments::new().number("count", count);
            let fluent = args.to_fluent(host.conventions());
            let text = shared.format(ID.as_str(), Some(&fluent)).unwrap();
            assert!(!text.contains(['\u{2068}', '\u{2069}']), "{tag}");
            let localised = number_mark::resolve(&text, host.conventions());
            assert_eq!(localised, host.text_with(ID, &args), "{tag}");
        }
    }
}

#[test]
fn shared_labels_do_not_count_as_host_translations() {
    let label = Message::Theme;
    let reference = format!("action = {{ {} }}\n", label.id());
    let german = test_pack::pack("de-DE", &[], &reference);
    assert!(!german.has_text(label.id()));
    let english = format!("{} = Host theme\naction = Host action\n", label.id());
    let languages = Languages::new([test_pack::pack("en-GB", &[], &english), german]);
    let host = Translator::new(&languages, "de-DE").unwrap();
    let shared = catalogue("de-DE", [reference.as_str()]);
    assert!(matches!(
        shared.format("host-only", None),
        Err(Error::Missing { .. })
    ));
    assert_eq!(host.text(MessageId::new(label.id())), "Host theme");
    assert_eq!(host.text(MessageId::new("action")), "Host action");
    for id in [label.id(), "action"] {
        assert_eq!(shared.format(id, None).unwrap(), shared.label(label));
    }
}

#[test]
fn number_builtin_changes_the_host_fallback() {
    const ID: MessageId = MessageId::new("action");
    let source = "action = { NUMBER(1) }\n";
    let languages = Languages::new([
        test_pack::pack("en-GB", &[], "action = Stop\n"),
        test_pack::pack("de-DE", &[], source),
    ]);
    let host = Translator::new(&languages, "de-DE").unwrap();
    assert_eq!(host.text(ID), "Stop");
    let shared = catalogue("de-DE", [source]);
    let text = shared.format(ID.as_str(), None).unwrap();
    assert_eq!(number_mark::resolve(&text, host.conventions()), "1");
}
