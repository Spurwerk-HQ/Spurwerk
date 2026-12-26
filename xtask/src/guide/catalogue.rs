// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The translations of the user guide as a gettext PO file (ADR-0019 rule 3).

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The entry without a text, which describes the file itself. `mdbook-gettext` needs every line of
/// it, also those without a value.
const HEADER: &str = "msgid \"\"\nmsgstr \"\"\n\
    \"Project-Id-Version: Spurwerk user guide\\n\"\n\
    \"POT-Creation-Date: \\n\"\n\
    \"PO-Revision-Date: \\n\"\n\
    \"Last-Translator: \\n\"\n\
    \"Language-Team: \\n\"\n\
    \"Language: de\\n\"\n\
    \"MIME-Version: 1.0\\n\"\n\
    \"Content-Type: text/plain; charset=UTF-8\\n\"\n\
    \"Content-Transfer-Encoding: 8bit\\n\"\n\
    \"Plural-Forms: nplurals=2; plural=(n != 1);\\n\"\n";

/// The part of a PO file at `line` cannot be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("line {line} is no part of a PO file that this program reads")]
pub(crate) struct CatalogueError {
    line: usize,
}

/// A text of the guide and its translation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Entry {
    /// The pages that hold the text, separated by spaces.
    pages: String,
    source: String,
    translation: String,
    is_fuzzy: bool,
}

/// The texts of the guide in the order of its pages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Catalogue {
    entries: Vec<Entry>,
}

/// The string that a line without a keyword goes on with.
#[derive(Clone, Copy)]
enum Field {
    Source,
    Translation,
}

impl Catalogue {
    /// Reads a PO file or a template; entries that are commented out are left out.
    pub(crate) fn parse(text: &str) -> Result<Self, CatalogueError> {
        let mut entries = Vec::new();
        for block in blocks(text) {
            let entry = parse_entry(&block)?;
            if !entry.source.is_empty() {
                entries.push(entry);
            }
        }
        Ok(Self { entries })
    }

    /// What `self` lacks to translate every text of `template`, one sentence each.
    pub(crate) fn problems(&self, template: &Self) -> Vec<String> {
        let own = self.by_source();
        let wanted = template.by_source();
        let missing = template.entries.iter().filter_map(|text| {
            let problem = match own.get(text.source.as_str()) {
                None => "is missing",
                Some(entry) if entry.translation.is_empty() => "has no translation",
                Some(entry) if entry.is_fuzzy => "is fuzzy",
                Some(_) => return None,
            };
            Some(format!("{}: \"{}\" {problem}", text.pages, text.source))
        });
        let unused = self.entries.iter().filter_map(|entry| {
            let is_unused = !wanted.contains_key(entry.source.as_str());
            is_unused.then(|| format!("\"{}\" is in no page", entry.source))
        });
        missing.chain(unused).collect()
    }

    /// The texts of `template` with the translations that `self` has for them.
    pub(crate) fn updated(&self, template: &Self) -> Self {
        let own = self.by_source();
        let entries = template.entries.iter().map(|text| {
            let translated = own.get(text.source.as_str());
            Entry {
                translation: translated.map_or_else(String::new, |one| one.translation.clone()),
                is_fuzzy: translated.is_some_and(|one| one.is_fuzzy),
                ..text.clone()
            }
        });
        Self {
            entries: entries.collect(),
        }
    }

    /// The content of the PO file.
    pub(crate) fn to_po(&self) -> String {
        let mut text = HEADER.to_owned();
        for entry in &self.entries {
            let flag = if entry.is_fuzzy { "#, fuzzy\n" } else { "" };
            let (source, translation) = (quote(&entry.source), quote(&entry.translation));
            // Writing into a string cannot fail.
            let _written = write!(
                text,
                "\n#: {}\n{flag}msgid {source}\nmsgstr {translation}\n",
                entry.pages
            );
        }
        text
    }

    fn by_source(&self) -> BTreeMap<&str, &Entry> {
        let entries = self.entries.iter();
        entries
            .map(|entry| (entry.source.as_str(), entry))
            .collect()
    }
}

/// The lines between empty lines with their numbers, without those commented out.
fn blocks(text: &str) -> Vec<Vec<(usize, &str)>> {
    let mut blocks = vec![Vec::new()];
    for (number, line) in (1..).zip(text.lines()) {
        if line.trim().is_empty() {
            blocks.push(Vec::new());
        } else if !line.starts_with("#~")
            && let Some(block) = blocks.last_mut()
        {
            block.push((number, line));
        }
    }
    blocks
}

fn parse_entry(block: &[(usize, &str)]) -> Result<Entry, CatalogueError> {
    let mut entry = Entry::default();
    let mut field = None;
    for (line, text) in block.iter().copied() {
        let error = CatalogueError { line };
        if let Some(references) = text.strip_prefix("#:") {
            add_pages(&mut entry.pages, references);
            continue;
        }
        if let Some(flags) = text.strip_prefix("#,") {
            entry.is_fuzzy |= flags.split(',').any(|flag| flag.trim() == "fuzzy");
            continue;
        }
        if text.starts_with('#') {
            continue;
        }
        let quoted = if let Some(quoted) = text.strip_prefix("msgid ") {
            field = Some(Field::Source);
            quoted
        } else if let Some(quoted) = text.strip_prefix("msgstr ") {
            field = Some(Field::Translation);
            quoted
        } else {
            text
        };
        let content = unquote(quoted).ok_or(error)?;
        match field.ok_or(error)? {
            Field::Source => entry.source.push_str(&content),
            Field::Translation => entry.translation.push_str(&content),
        }
    }
    Ok(entry)
}

/// Adds the pages that `references` name; the numbers of the lines change too often to keep them.
fn add_pages(pages: &mut String, references: &str) {
    for reference in references.split_whitespace() {
        let page = reference.split(':').next().unwrap_or(reference);
        let page = page.replace('\\', "/");
        if !pages.split(' ').any(|known| known == page) {
            if !pages.is_empty() {
                pages.push(' ');
            }
            pages.push_str(&page);
        }
    }
}

fn quote(text: &str) -> String {
    let mut quoted = String::from("\"");
    for letter in text.chars() {
        match letter {
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            '"' | '\\' => quoted.extend(['\\', letter]),
            _ => quoted.push(letter),
        }
    }
    quoted.push('"');
    quoted
}

fn unquote(quoted: &str) -> Option<String> {
    let inner = quoted.trim().strip_prefix('"')?.strip_suffix('"')?;
    let mut text = String::with_capacity(inner.len());
    let mut letters = inner.chars();
    while let Some(letter) = letters.next() {
        text.push(match letter {
            '\\' => match letters.next()? {
                'n' => '\n',
                't' => '\t',
                escaped @ ('"' | '\\') => escaped,
                _ => return None,
            },
            '"' => return None,
            _ => letter,
        });
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = "msgid \"\"\nmsgstr \"\"\n\"Language: en-GB\\n\"\n\n\
        #: src\\a.md:1 src\\b.md:4\n#: src\\a.md:9\nmsgid \"One\"\nmsgstr \"\"\n\n\
        #: src/b.md:7\nmsgid \"\"\n\"A \\\"long\\\" \"\n\"text\\n\"\nmsgstr \"\"\n";

    fn catalogue(text: &str) -> Catalogue {
        Catalogue::parse(text).unwrap()
    }

    #[test]
    fn reads_texts_with_their_pages() {
        let template = catalogue(TEMPLATE);
        let sources: Vec<_> = template
            .entries
            .iter()
            .map(|entry| (entry.pages.as_str(), entry.source.as_str()))
            .collect();
        let expected = [
            ("src/a.md src/b.md", "One"),
            ("src/b.md", "A \"long\" text\n"),
        ];
        assert_eq!(sources, expected);
    }

    #[test]
    fn a_written_file_reads_the_same() {
        let text = "#: src/a.md\n#, fuzzy\nmsgid \"a\\\\b\\n\\\"c\\\"\"\nmsgstr \"ä\\t\"\n";
        let first = catalogue(text);
        assert_eq!(catalogue(&first.to_po()), first);
        assert!(first.to_po().starts_with("msgid \"\"\nmsgstr \"\"\n"));
    }

    #[test]
    fn names_what_is_missing_empty_fuzzy_or_unused() {
        let template =
            catalogue("#: a.md\nmsgid \"1\"\n\n#: a.md\nmsgid \"2\"\n\n#: b.md\nmsgid \"3\"\n");
        let own = catalogue(
            "msgid \"2\"\nmsgstr \"\"\n\n#, fuzzy\nmsgid \"3\"\nmsgstr \"drei\"\n\n\
             msgid \"4\"\nmsgstr \"vier\"\n\n#~ msgid \"5\"\n#~ msgstr \"fünf\"\n",
        );
        let expected = [
            "a.md: \"1\" is missing",
            "a.md: \"2\" has no translation",
            "b.md: \"3\" is fuzzy",
            "\"4\" is in no page",
        ];
        assert_eq!(own.problems(&template), expected);
    }

    #[test]
    fn an_update_keeps_translations_and_follows_the_pages() {
        let own = catalogue(
            "msgid \"Gone\"\nmsgstr \"Weg\"\n\n#: old.md\nmsgid \"One\"\nmsgstr \"Eins\"\n",
        );
        let updated = own.updated(&catalogue(TEMPLATE));
        let entries: Vec<_> = updated
            .entries
            .iter()
            .map(|entry| (entry.pages.as_str(), entry.translation.as_str()))
            .collect();
        assert_eq!(entries, [("src/a.md src/b.md", "Eins"), ("src/b.md", "")]);
    }

    #[test]
    fn refuses_what_is_no_po_file() {
        for (text, line) in [
            ("msgid One\n", 1),
            ("\n\"lost\"\n", 2),
            ("msgid \"a\\q\"\n", 1),
            ("msgid \"a\"b\"\n", 1),
        ] {
            assert_eq!(Catalogue::parse(text), Err(CatalogueError { line }));
        }
    }
}
