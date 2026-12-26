// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How deep the tables and arrays of a TOML text lie in one another.
//!
//! Building, copying and dropping what a text holds takes a stack that grows with its depth, so every
//! reader measures the depth first, without recursion. The parts of a dotted key count, because each
//! of them is a table of its own.

/// How many tables and arrays may lie in one another in a TOML file that the program reads.
///
/// A name in a header counts once, also where it names an array of tables.
pub const MAX_TOML_DEPTH: usize = 64;

const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// What ends a word outside quotation marks.
const WORD_ENDS: &[u8] = b".=,[]{} \t#\r\n";

/// A TOML text whose tables and arrays lie deeper than [`MAX_TOML_DEPTH`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TomlTooDeep {
    /// The line, counted from 1, that goes too deep.
    pub line: usize,
}

/// Measures the depth of `text`, which does not have to be valid TOML.
///
/// # Errors
///
/// Returns [`TomlTooDeep`] when tables and arrays lie deeper than [`MAX_TOML_DEPTH`].
pub fn check_toml_depth(text: &[u8]) -> Result<(), TomlTooDeep> {
    check_depth(text, MAX_TOML_DEPTH)
}

fn check_depth(text: &[u8], limit: usize) -> Result<(), TomlTooDeep> {
    let mut rest = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
    let mut nesting = Nesting::default();
    let mut line = 1;
    loop {
        let next = first_token(rest);
        // The end of the text ends its last line.
        let (token, length) = next.unwrap_or((Token::LineEnd, 0));
        nesting.pass(token);
        if nesting.depth() > limit {
            return Err(TomlTooDeep { line });
        }
        if next.is_none() {
            return Ok(());
        }
        let (passed, after) = rest.split_at_checked(length).unwrap_or((rest, &[]));
        let breaks = passed.iter().copied().filter(|byte| *byte == b'\n');
        line += breaks.count();
        rest = after;
    }
}

/// What can lie around others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Container {
    Array,
    Table,
}

/// The parts of a text that decide about its depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Open(Container),
    Close(Container),
    Dot,
    Equals,
    Comma,
    LineEnd,
    /// A word, a string, a comment or space.
    Other,
}

/// What the scanner reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Place {
    Header,
    #[default]
    Key,
    Value,
}

/// Where the scanner is.
#[derive(Debug, Default)]
struct Nesting {
    place: Place,
    /// The depth of the table that the last header opened.
    section: usize,
    /// The depth of the innermost container.
    container: usize,
    /// The depth of what the current header or key names.
    value: usize,
    /// The containers in brackets around the scanner, each with the depth of what is around it.
    open: Vec<(Container, usize)>,
}

impl Nesting {
    fn depth(&self) -> usize {
        self.value.max(self.container)
    }

    fn pass(&mut self, token: Token) {
        match (token, self.place) {
            (Token::Dot, Place::Header | Place::Key) => self.value += 1,
            (Token::Equals, Place::Key) => self.place = Place::Value,
            (Token::Open(container), Place::Key) if self.open.is_empty() => {
                // A table in brackets cannot start a line, so the parser skips the bracket.
                if container == Container::Array {
                    self.place = Place::Header;
                    self.value = 1;
                }
            }
            (Token::Close(Container::Array), Place::Header) => self.end_header(),
            (Token::Open(container), Place::Key | Place::Value) => {
                self.open.push((container, self.container));
                self.container = self.value + 1;
                self.start_entry();
            }
            (Token::Close(container), _) => self.close(container),
            (Token::Comma, Place::Key | Place::Value) => self.start_entry(),
            (Token::LineEnd, place) if self.open.is_empty() => {
                if place == Place::Header {
                    self.end_header();
                }
                self.container = self.section;
                self.start_entry();
            }
            _ => {}
        }
    }

    fn end_header(&mut self) {
        self.section = self.value;
        self.container = self.value;
        self.start_entry();
    }

    /// Goes to the next key of a table or the next element of an array.
    fn start_entry(&mut self) {
        self.value = self.container;
        self.place = match self.open.last() {
            Some((Container::Array, _)) => Place::Value,
            Some((Container::Table, _)) | None => Place::Key,
        };
    }

    /// Leaves the innermost container if the bracket fits; a wrong one makes the text invalid.
    fn close(&mut self, container: Container) {
        if let Some((_, around)) = self.open.pop_if(|(open, _)| *open == container) {
            self.container = around;
            self.value = around;
            self.place = Place::Value;
        }
    }
}

/// The token at the start of `text` and its length, or `None` at the end.
fn first_token(text: &[u8]) -> Option<(Token, usize)> {
    let first = text.first()?;
    let token = match first {
        b'[' => Token::Open(Container::Array),
        b']' => Token::Close(Container::Array),
        b'{' => Token::Open(Container::Table),
        b'}' => Token::Close(Container::Table),
        b'.' => Token::Dot,
        b'=' => Token::Equals,
        b',' => Token::Comma,
        b'\r' | b'\n' => Token::LineEnd,
        b' ' | b'\t' => Token::Other,
        b'#' => return Some((Token::Other, length_before(text, b"\r\n"))),
        b'"' | b'\'' => return Some((Token::Other, string_length(text, *first))),
        _ => return Some((Token::Other, length_before(text, WORD_ENDS))),
    };
    Some((token, 1))
}

fn length_before(text: &[u8], ends: &[u8]) -> usize {
    let end = text.iter().position(|byte| ends.contains(byte));
    end.unwrap_or(text.len())
}

/// The length of the string at the start of `text`, which begins with `quote`. One in single quotation
/// marks ends at the latest with its line.
fn string_length(text: &[u8], quote: u8) -> usize {
    let long_mark = [quote; 3];
    let is_long = text.starts_with(&long_mark);
    let mark: &[u8] = if is_long { &long_mark } else { &[quote] };
    let has_escapes = quote == b'"';
    let mut length = mark.len();
    while let Some(rest) = text.get(length..).filter(|rest| !rest.is_empty()) {
        if let Some(after) = rest.strip_prefix(mark) {
            // Up to two more quotation marks belong to the content of a long string.
            let more = after.iter().take_while(|byte| **byte == quote).count();
            return length + mark.len() + if is_long { more.min(2) } else { 0 };
        }
        length += match rest {
            [b'\n', ..] if !is_long => return length,
            [b'\\', b'\\' | b'"', ..] if has_escapes => 2,
            _ => 1,
        };
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use toml::de::DeTable;
    use toml::de::DeValue;

    use super::*;

    /// The depth that the scanner finds.
    fn depth(text: &str) -> usize {
        let fits = |limit: &usize| check_depth(text.as_bytes(), *limit).is_ok();
        (0..=text.len()).find(fits).unwrap()
    }

    /// How many tables and arrays lie in one another in `value`, with itself.
    fn depth_of(value: &DeValue<'_>) -> usize {
        match value {
            DeValue::Table(table) => depth_in(table) + 1,
            DeValue::Array(array) => {
                let deepest = array.iter().map(|one| depth_of(one.get_ref())).max();
                deepest.unwrap_or(0) + 1
            }
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_) => 0,
        }
    }

    fn depth_in(table: &DeTable<'_>) -> usize {
        let deepest = table.values().map(|one| depth_of(one.get_ref())).max();
        deepest.unwrap_or(0)
    }

    #[test]
    fn counts_every_way_to_nest() {
        for (text, expected) in [
            ("", 0),
            ("a = 1\nb = 1.5", 0),
            ("a.b.c = 1.5", 2),
            ("\"a.b\".'c.d' = 1", 1),
            ("[a . b]\nc.d = 1", 3),
            ("[a.b]\n[c]\nd = 1", 2),
            ("[[a.b]]", 2),
            ("a = [[], [[1.0]]]", 3),
            ("a = { b.c = { d = 1 } }\ne = 1", 3),
            ("a = { b.c = 1, d.e.f = 1 }", 3),
            ("a = [ { b = 1 }, # ]]] {{{\n { c = [ ] } ]", 3),
            ("a = '[[['\nb = \"[[[\\\"[[[\"", 0),
            ("a = '''\n[[['''''\nb = \"\"\"[\\\"\"\"[\"\"\"\"\"", 0),
            ("\u{feff}\"a.b\" = 1", 0),
            ("a = [1]\r\nb = [1]", 1),
        ] {
            assert_eq!(depth(text), expected, "{text}");
        }
    }

    #[test]
    fn names_the_line_that_goes_too_deep() {
        let deepest = "[".repeat(MAX_TOML_DEPTH);
        let text = |brackets: &str| format!("a = '''\n\n'''\nb = {brackets}");
        assert_eq!(check_toml_depth(text(&deepest).as_bytes()), Ok(()));
        let deeper = text(&format!("{deepest}["));
        let too_deep = TomlTooDeep { line: 4 };
        assert_eq!(check_toml_depth(deeper.as_bytes()), Err(too_deep));
    }

    proptest! {
        /// What the parser builds lies at most twice as deep as the scanner says, because a header
        /// may name an array and its last table at once. The parser also builds something from a text
        /// that it then refuses; there, one header and one missing bracket can escape the scanner.
        #[test]
        fn never_overlooks_what_the_parser_builds(
            parts in prop::collection::vec(prop::sample::select(vec![
                "a", "b", ".", " = ", "[", "]", "[[", "]]", "{", "}", ", ", "\n", "\"", "'", "\"\"\"",
                "'''", "\\", "#", "1", " = 1\n", ".b = {", "a = [", "\n[a.b]\n", "\n[[a.b]]\n",
            ]), 0..24),
        ) {
            let text = parts.concat();
            let (table, errors) = DeTable::parse_recoverable(&text);
            let names = text.lines().map(|line| line.matches('.').count() + 1).max();
            let header = if errors.is_empty() { 0 } else { names.unwrap_or(0) + 1 };
            let expected = 2 * (depth(&text) + header);
            prop_assert!(depth_in(table.get_ref()) <= expected, "{}", text);
        }
    }
}
