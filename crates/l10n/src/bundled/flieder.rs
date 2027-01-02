// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compatibility of the Flieder catalogue with the host's formatting and fallback rules.

use flieder_i18n::Error;
use flieder_i18n::Message;
use spwk_shared_kernel::api::MessageId;

use super::SOURCES;
use crate::error::LanguageError;
use crate::error::LanguageProblem;
use crate::languages::Languages;
use crate::number_mark;
use crate::pack::CatalogueFile;
use crate::pack::Pack;
use crate::pack::PackSource;
use crate::test_pack;
use crate::translator::Translator;
use crate::value::Arguments;
use crate::value::Number;

#[test]
fn bundled_numbers_match_without_isolates() {
    const ID: MessageId = MessageId::new("settings-theme-low-contrast");
    for source in &SOURCES {
        let pack = Pack::parse(source).unwrap();
        let tag = &pack.manifest().tag;
        let shared = pack.catalogue();
        let host = Translator::new(&Languages::bundled().unwrap(), tag).unwrap();
        for value in [1.0, 1_234.0] {
            let count = Number { value, decimals: 0 };
            let args = Arguments::new().number("count", count);
            let fluent = args.to_fluent(host.conventions());
            let text = shared.format(ID.as_str(), Some(&fluent)).unwrap();
            assert!(!text.contains(['\u{2068}', '\u{2069}']), "{tag}");
            let localised = number_mark::resolve(text, host.conventions());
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
    let candidate = test_pack::pack("de-DE", &[], &reference);
    let shared = candidate.catalogue();
    assert!(matches!(
        shared.format("host-only", None),
        Err(Error::Missing { .. })
    ));
    assert_eq!(host.text(MessageId::new(label.id())), "Host theme");
    assert_eq!(host.text(MessageId::new("action")), "Host action");
    assert!(matches!(
        shared.format(label.id(), None),
        Err(Error::Missing { .. })
    ));
    assert!(matches!(
        shared.format("action", None),
        Err(Error::Format { .. })
    ));
    assert_ne!(shared.label(label), "");
}

#[test]
fn an_unregistered_number_function_preserves_the_stop_fallback() {
    const ID: MessageId = MessageId::new("action");
    let source = "action = { NUMBER(1) }\n";
    let languages = Languages::new([
        test_pack::pack("en-GB", &[], "action = Stop\n"),
        test_pack::pack("de-DE", &[], source),
    ]);
    let host = Translator::new(&languages, "de-DE").unwrap();
    assert_eq!(host.text(ID), "Stop");
    let candidate = test_pack::pack("de-DE", &[], source);
    assert!(matches!(
        candidate.catalogue().format(ID.as_str(), None),
        Err(Error::Format { .. })
    ));
}

#[test]
fn attributes_and_terms_do_not_count_as_translated_commands() {
    let source = "action =\n    .hint = Hint\n-term = Local\n";
    let candidate = test_pack::pack("de-DE", &[], source);
    assert!(!candidate.has_text("action"));
    assert!(!candidate.has_text("-term"));
    assert!(!candidate.has_text("term"));
    assert_eq!(
        candidate
            .catalogue()
            .attribute("action", "hint", None)
            .unwrap(),
        "Hint"
    );
}

#[test]
fn the_next_pack_supplies_blank_or_excessive_output() {
    const ID: MessageId = MessageId::new("action");
    let source = "action = { $value }\n";
    let languages = Languages::new([
        test_pack::pack("en-GB", &[], "action = Stop\n"),
        test_pack::pack("de-DE", &[], source),
    ]);
    let host = Translator::new(&languages, "de-DE").unwrap();
    let long = "x".repeat(flieder_i18n::sources::TEXT_BYTES + 1);
    for value in ["  ", long.as_str()] {
        let args = Arguments::new().text("value", value);
        assert_eq!(host.text_with(ID, &args), "Stop");
    }
}

#[test]
fn rejected_patterns_keep_the_active_translation_and_identify_the_source() {
    const ID: MessageId = MessageId::new("a");
    let languages = Languages::new([
        test_pack::pack("en-GB", &[], "a = Stop\n"),
        test_pack::pack("de-DE", &[], "a = Halt\n"),
    ]);
    let active = Translator::new(&languages, "de-DE").unwrap();
    let term = format!("-t = {}\n", "x".repeat(4096));
    let grown = format!("{term}a = {}\n", "{ -t }".repeat(4));
    let in_call = format!(
        "{term}-s = x\na = {{ -s({}) }}\n",
        vec!["-t"; 2000].join(",")
    );
    for text in ["a = { a }\n", "a = { b }\nb = { a }\n", &grown, &in_call] {
        let input = format!("# Translation\n{text}");
        let source = PackSource {
            manifest: &test_pack::manifest("de-DE", &[]),
            catalogue: &[CatalogueFile {
                name: "commands.ftl",
                text: &input,
            }],
        };
        let LanguageError::At {
            file,
            line,
            problem,
        } = Pack::parse(&source).unwrap_err()
        else {
            panic!("missing source location");
        };
        assert_eq!(file, "commands.ftl");
        if text.starts_with("-t") {
            let LanguageProblem::ExpansionLimit { id, bytes } = problem else {
                panic!("unexpected failure: {problem}");
            };
            assert_eq!(id, "a");
            assert!(bytes > flieder_i18n::sources::EXPANDED_BYTES);
            assert_eq!(line, input.lines().count());
        } else {
            let LanguageProblem::ReferenceCycle(id) = problem else {
                panic!("unexpected failure: {problem}");
            };
            assert!(matches!(id.as_str(), "a" | "b"));
            assert_eq!(line, if id == "a" { 2 } else { 3 });
        }
        assert_eq!(active.text(ID), "Halt");
    }
}
