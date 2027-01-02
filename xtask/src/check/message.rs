// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Message IDs in code against the language catalogues (ADR-0006 rule 5).

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::code;
use crate::finding::Finding;

const CONSTRUCTOR: &str = "MessageId::new(";

/// The place where something stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place<'a> {
    file: &'a str,
    line: usize,
}

impl Place<'_> {
    fn finding(self, message: String) -> Finding {
        Finding {
            file: self.file.to_owned(),
            line: self.line,
            message,
        }
    }
}

/// A file by its path and text.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SourceFile<'a> {
    pub(crate) path: &'a str,
    pub(crate) text: &'a str,
}

/// What the message IDs are checked in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sources<'a> {
    /// The Rust files that can name messages.
    pub(crate) code: &'a [SourceFile<'a>],
    /// The `en-GB` catalogue, which every message comes from.
    pub(crate) source: &'a [SourceFile<'a>],
    /// The `de-DE` catalogue, which has to be complete.
    pub(crate) german: &'a [SourceFile<'a>],
}

/// Finds unknown and unused IDs, messages without a comment and messages missing in German.
pub(crate) fn check(sources: &Sources<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let messages = messages(sources.source);
    let german = messages_by_id(sources.german);
    let used = used_ids(sources.code, &mut findings);
    let known: BTreeSet<_> = messages.iter().map(|message| message.id).collect();
    for (id, place) in &used {
        if !known.contains(id) {
            findings.push(place.finding(format!("no message has the ID `{id}`")));
        }
    }
    for message in &messages {
        let id = message.id;
        if !message.has_comment {
            let problem = format!("`{id}` needs a comment for translators right above it");
            findings.push(message.place.finding(problem));
        }
        if !used.contains_key(id) {
            findings.push(message.place.finding(format!("nothing uses `{id}`")));
        }
        if !german.contains_key(id) {
            findings.push(message.place.finding(format!("`{id}` is missing in de-DE")));
        }
    }
    for (id, place) in &german {
        if !known.contains(id) {
            findings.push(place.finding(format!("en-GB has no message `{id}`")));
        }
    }
    findings
}

/// The IDs that code names, each with the first place; a computed ID is a finding.
fn used_ids<'a>(
    files: &[SourceFile<'a>],
    findings: &mut Vec<Finding>,
) -> BTreeMap<&'a str, Place<'a>> {
    let mut used = BTreeMap::new();
    for file in files {
        for (line, code) in code::lines(file.text) {
            let place = Place {
                file: file.path,
                line,
            };
            for argument in code.split(CONSTRUCTOR).skip(1) {
                let literal = argument.strip_prefix('"');
                if let Some((id, _)) = literal.and_then(|rest| rest.split_once('"')) {
                    used.entry(id).or_insert(place);
                } else {
                    let problem = "a message ID has to be written out where it is made";
                    findings.push(place.finding(problem.to_owned()));
                }
            }
        }
    }
    used
}

/// A message of a catalogue.
struct Message<'a> {
    id: &'a str,
    place: Place<'a>,
    has_comment: bool,
}

fn messages<'a>(files: &[SourceFile<'a>]) -> Vec<Message<'a>> {
    let mut messages = Vec::new();
    for file in files {
        let mut previous = "";
        for (text, line) in file.text.lines().zip(1..) {
            if let Some(id) = message_id(text) {
                messages.push(Message {
                    id,
                    place: Place {
                        file: file.path,
                        line,
                    },
                    has_comment: previous.starts_with("# "),
                });
            }
            previous = text;
        }
    }
    messages
}

fn messages_by_id<'a>(files: &[SourceFile<'a>]) -> BTreeMap<&'a str, Place<'a>> {
    let messages = messages(files).into_iter();
    messages
        .map(|message| (message.id, message.place))
        .collect()
}

/// The ID of the message that starts on the line, if one does.
fn message_id(line: &str) -> Option<&str> {
    let (id, _) = line.split_once('=')?;
    let id = id.trim_end();
    let is_id = id.starts_with(|c: char| c.is_ascii_alphabetic())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    is_id.then_some(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(code: &str, source: &str, german: &str) -> Vec<String> {
        let file = |path, text| [SourceFile { path, text }];
        let findings = check(&Sources {
            code: &file("a.rs", code),
            source: &file("en.ftl", source),
            german: &file("de.ftl", german),
        });
        findings.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn accepts_complete_catalogues() {
        let code = "const A: MessageId = MessageId::new(\"a-b\");";
        let source = "# Where it appears.\na-b = Text { $x ->\n   *[other] y\n }\n";
        assert_eq!(problems(code, source, "a-b = Wort\n"), [""; 0]);
    }

    #[test]
    fn finds_every_kind_of_problem() {
        let code = "MessageId::new(\"a\"), MessageId::new(\"unknown\"), MessageId::new(name)";
        let source = "a = Text\n# Comment.\nunused = Text\n";
        assert_eq!(
            problems(code, source, "unused = Wort\nold = Wort\n"),
            [
                "a.rs:1: a message ID has to be written out where it is made",
                "a.rs:1: no message has the ID `unknown`",
                "en.ftl:1: `a` needs a comment for translators right above it",
                "en.ftl:1: `a` is missing in de-DE",
                "en.ftl:3: nothing uses `unused`",
                "de.ftl:2: en-GB has no message `old`",
            ]
        );
    }
}
