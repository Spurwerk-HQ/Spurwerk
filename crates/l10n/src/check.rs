// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Looking a language pack through for its translator (R-L10N-7).

use std::collections::BTreeMap;

use spwk_shared_kernel::api::BoundedList;

use crate::bundled;
use crate::error::LanguageError;
use crate::error::LanguageProblem;
use crate::error::MessagePlace;
use crate::languages::Languages;
use crate::limit::MAX_PROBLEMS;
use crate::pack::Inspection;
use crate::pack::Pack;
use crate::pack::PackSource;
use crate::pack::PlacedMessage;
use crate::pack::Reading;

/// What the look at a language pack found.
#[derive(Debug)]
pub struct LanguageCheck {
    /// Everything that is wrong, the reasons to refuse the pack first.
    pub findings: Vec<LanguageFinding>,
    /// The pack, unless it is refused.
    pub pack: Option<Pack>,
}

/// Something that a translator has to know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LanguageFinding {
    /// The pack cannot be used.
    Refused(LanguageError),
    /// A text runs from right to left, which the program cannot show in the right order.
    RightToLeft(MessagePlace),
    /// A message uses a variable that the source language does not have there, so that the user sees
    /// its name.
    UnknownVariable {
        /// The name without the `$`.
        name: String,
        /// The ID of the message.
        message: String,
        /// Where the message begins.
        place: MessagePlace,
    },
    /// A message lacks a variable of the source language.
    MissingVariable {
        /// The name without the `$`.
        name: String,
        /// The ID of the message.
        message: String,
        /// Where the message begins.
        place: MessagePlace,
    },
    /// A pattern exceeds the expanded source limit and prevents import.
    TooLarge {
        /// The number of bytes after expanding references.
        bytes: usize,
        /// The ID of the message.
        message: String,
        /// Where the message begins.
        place: MessagePlace,
    },
    /// The program has no message with this ID.
    Obsolete {
        /// The ID of the message.
        message: String,
        /// Where the message begins.
        place: MessagePlace,
    },
    /// Neither the pack nor its fallback languages have a text for a message.
    Missing {
        /// The ID of the message.
        message: String,
        /// Where the message begins in the source language.
        source: MessagePlace,
    },
    /// There is more than is listed.
    More,
}

/// Looks for everything that is wrong with the pack in `source`.
///
/// Its fallback languages may be bundled ones or among `languages`.
///
/// # Errors
///
/// Returns [`LanguageError`] when a bundled file is wrong, which the tests of this crate rule out.
pub fn check(
    source: &PackSource<'_>,
    languages: &Languages,
) -> Result<LanguageCheck, LanguageError> {
    let reading = match Reading::inspect(source, Inspection::Diagnostics) {
        Ok(reading) if reading.problems.items().is_empty() => reading,
        Ok(reading) => return Ok(refused(reading.problems)),
        Err(problem) => {
            return Ok(LanguageCheck {
                findings: vec![LanguageFinding::Refused(problem)],
                pack: None,
            });
        }
    };
    let english = bundled::source_messages()?;
    let english: BTreeMap<&str, &PlacedMessage> = english
        .iter()
        .map(|message| (message.id.as_str(), message))
        .collect();
    let mut findings = BoundedList::new(MAX_PROBLEMS);
    let right_to_left = reading.right_to_left.clone();
    findings.extend(right_to_left.map(LanguageFinding::RightToLeft));
    let mut obsolete = Vec::new();
    for message in &reading.messages {
        match english.get(message.id.as_str()) {
            Some(original) => findings.extend(variable_findings(message, original)),
            None => obsolete.push(LanguageFinding::Obsolete {
                message: message.id.clone(),
                place: message.place.clone(),
            }),
        }
    }
    findings.extend(obsolete);
    let more = findings.is_cut().then_some(LanguageFinding::More);
    let mut findings = findings.into_items();
    findings.extend(more);
    let pack = match reading.into_pack(source) {
        Ok(pack) => pack,
        Err(LanguageError::At {
            file,
            line,
            problem: LanguageProblem::ExpansionLimit { id, bytes },
        }) => {
            return Ok(LanguageCheck {
                findings: vec![LanguageFinding::TooLarge {
                    bytes,
                    message: id,
                    place: MessagePlace { file, line },
                }],
                pack: None,
            });
        }
        Err(problem) => {
            return Ok(LanguageCheck {
                findings: vec![LanguageFinding::Refused(problem)],
                pack: None,
            });
        }
    };
    let others = Languages::bundled()?;
    let own = others.find(&pack.manifest().tag);
    let fallbacks = pack.manifest().fallback.iter();
    let fallbacks = fallbacks.filter(|tag| *tag != bundled::SOURCE_LANGUAGE);
    let others: Vec<_> = fallbacks
        .filter_map(|tag| languages.find(tag))
        .chain(own)
        .collect();
    let is_missing =
        |id: &str| !pack.has_message(id) && !others.iter().any(|language| language.has_text(id));
    let missing = english.values().filter(|message| is_missing(&message.id));
    findings.extend(missing.map(|message| LanguageFinding::Missing {
        message: message.id.clone(),
        source: message.place.clone(),
    }));
    Ok(LanguageCheck {
        findings,
        pack: Some(pack),
    })
}

fn refused(problems: BoundedList<LanguageError>) -> LanguageCheck {
    let more = problems.is_cut().then_some(LanguageFinding::More);
    let problems = problems.into_items().into_iter();
    LanguageCheck {
        findings: problems.map(LanguageFinding::Refused).chain(more).collect(),
        pack: None,
    }
}

/// The variables in which `message` differs from `original`.
fn variable_findings<'a>(
    message: &'a PlacedMessage,
    original: &'a PlacedMessage,
) -> impl Iterator<Item = LanguageFinding> + use<'a> {
    let unknown = message.variables.difference(&original.variables);
    let unknown = unknown.map(|name| LanguageFinding::UnknownVariable {
        name: name.clone(),
        message: message.id.clone(),
        place: message.place.clone(),
    });
    let missing = original.variables.difference(&message.variables);
    let missing = missing.map(|name| LanguageFinding::MissingVariable {
        name: name.clone(),
        message: message.id.clone(),
        place: message.place.clone(),
    });
    unknown.chain(missing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::CatalogueFile;
    use crate::test_pack;

    fn checked(tag: &str, fallback: &[&str], text: &str) -> Vec<LanguageFinding> {
        let source = PackSource {
            manifest: &test_pack::manifest(tag, fallback),
            catalogue: &[CatalogueFile {
                name: "a.ftl",
                text,
            }],
        };
        check(&source, &Languages::bundled().unwrap())
            .unwrap()
            .findings
    }

    fn place(line: usize) -> MessagePlace {
        MessagePlace {
            file: "a.ftl".to_owned(),
            line,
        }
    }

    #[test]
    fn a_regional_pack_needs_only_what_differs() {
        assert_eq!(checked("de-AT", &["de-DE"], "dialog-close = Zu\n"), []);
        assert_eq!(checked("de-DE", &[], "dialog-close = Zu\n"), []);
    }

    #[test]
    fn a_pack_of_its_own_lacks_what_it_does_not_say() {
        let findings = checked("nl-NL", &["en-GB"], "dialog-close = Dicht\n");
        let missing = |id: &str| {
            let is_it = |one: &&LanguageFinding| matches!(one, LanguageFinding::Missing { message, .. } if message == id);
            findings.iter().find(is_it).cloned()
        };
        assert_eq!(missing("dialog-close"), None);
        let Some(LanguageFinding::Missing { source, .. }) = missing("start-data-root-in-use")
        else {
            panic!("nothing is missing");
        };
        assert_eq!(source.file, "start.ftl");
        assert!(source.line > 1);
    }

    #[test]
    fn variables_and_ids_are_compared_with_the_source() {
        let text = "start-data-root-in-use = { $folde }\nold-message = x\n";
        let name = |name: &str| name.to_owned();
        let message = name("start-data-root-in-use");
        let expected = [
            LanguageFinding::UnknownVariable {
                name: name("folde"),
                message: message.clone(),
                place: place(1),
            },
            LanguageFinding::MissingVariable {
                name: name("folder"),
                message,
                place: place(1),
            },
            LanguageFinding::Obsolete {
                message: name("old-message"),
                place: place(2),
            },
        ];
        assert_eq!(checked("de-DE", &[], text), expected);
    }

    #[test]
    fn a_message_that_grows_too_large_is_told_once() {
        let term = format!("-t = {}\n", "x".repeat(5000));
        let text = format!("{term}\ndialog-close = {}\n", "{ -t }".repeat(4));
        let expected = [LanguageFinding::TooLarge {
            bytes: 20_068,
            message: "dialog-close".to_owned(),
            place: place(3),
        }];
        assert_eq!(checked("de-DE", &[], &text), expected);
        let findings = checked("nl-NL", &["en-GB"], &text);
        let tells = |one: &&LanguageFinding| matches!(one, LanguageFinding::TooLarge { message, .. } | LanguageFinding::Missing { message, .. } if message == "dialog-close");
        assert_eq!(findings.iter().filter(tells).count(), 1);
    }

    #[test]
    fn right_to_left_text_is_told_with_its_line() {
        let text = "# \u{5d0}\ndialog-close = \u{5d0}\n";
        let expected = [LanguageFinding::RightToLeft(place(2))];
        assert_eq!(checked("de-DE", &[], text), expected);
    }

    #[test]
    fn every_syntax_error_is_told() {
        let findings = checked("de-DE", &[], "a b\nc = d\ne f\n");
        let lines: Vec<_> = findings
            .iter()
            .filter_map(|finding| match finding {
                LanguageFinding::Refused(LanguageError::At { line, .. }) => Some(*line),
                LanguageFinding::Refused(_)
                | LanguageFinding::RightToLeft(_)
                | LanguageFinding::UnknownVariable { .. }
                | LanguageFinding::MissingVariable { .. }
                | LanguageFinding::TooLarge { .. }
                | LanguageFinding::Obsolete { .. }
                | LanguageFinding::Missing { .. }
                | LanguageFinding::More => None,
            })
            .collect();
        assert_eq!(lines, [1, 3]);
    }

    #[test]
    fn long_lists_of_findings_are_cut_and_say_so() {
        let more = LanguageFinding::More;
        for wrong in ["a = b\n", "a b\n"] {
            let findings = checked("de-DE", &[], &wrong.repeat(MAX_PROBLEMS + 2));
            assert_eq!(findings.len(), MAX_PROBLEMS + 1, "{wrong}");
            assert_eq!(findings.last(), Some(&more), "{wrong}");
        }
        let line = |number| format!("unknown-{number} = b\n");
        let unknown = (0..=MAX_PROBLEMS).map(line).collect::<Vec<_>>().concat();
        let findings = checked("de-DE", &[], &unknown);
        let missing = |one: &&LanguageFinding| matches!(one, LanguageFinding::Missing { .. });
        let missing = findings.iter().filter(missing).count();
        assert_eq!(findings.len() - missing, MAX_PROBLEMS + 1);
        assert!(findings.contains(&more));
    }
}
