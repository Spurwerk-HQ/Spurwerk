// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A first look at a Fluent file, which keeps files that would harm the parser away from it.
//!
//! The parser calls itself for every nested placeable and call without a limit, so a file of
//! nothing but opening braces would exhaust the stack. This look follows the same grammar without
//! recursion. It stops at anything that the parser would refuse and that would let the two read
//! the rest of the file differently.

use crate::error::LanguageProblem;
use crate::limit::MAX_DEPTH;
use crate::limit::MAX_MESSAGE_BYTES;

/// A problem and its place in the text, in bytes.
type Found = (usize, LanguageProblem);

/// Something open around the current place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    /// Between `{` and `}`, where an expression stands.
    Placeable,
    /// Between `(` and `)`, where expressions stand.
    Call,
    /// After the arrow of a select expression, where texts stand until its `}`.
    Variants,
}

/// Goes through a file and returns the IDs of its messages and terms, a term with its `-`.
pub(crate) fn read(text: &str) -> Result<Vec<&str>, Found> {
    let mut outline = Outline::default();
    let mut ids = Vec::new();
    let mut start = 0;
    for (line_start, line) in lines(text) {
        if outline.levels.is_empty()
            && let Some(id) = entry_id(line)
        {
            check_length(start, line_start)?;
            ids.push(id);
            start = line_start;
        }
        if outline.is_in_text() && line.starts_with('#') {
            continue;
        }
        outline.follow(line).map_err(|(offset, problem)| {
            let place = line_start + offset;
            (place, problem)
        })?;
    }
    check_length(start, text.len())?;
    if outline.levels.is_empty() {
        Ok(ids)
    } else {
        Err((start, LanguageProblem::Unbalanced))
    }
}

/// The lines of `text` with their places.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split_inclusive('\n').scan(0, |next, line| {
        let start = *next;
        *next += line.len();
        Some((start, line))
    })
}

/// The ID in a line that begins a message or a term.
fn entry_id(line: &str) -> Option<&str> {
    let (id, _) = line.split_once('=')?;
    let id = id.trim_end_matches(' ');
    let name = id.strip_prefix('-').unwrap_or(id);
    let is_name = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';
    let is_id = name.starts_with(|c: char| c.is_ascii_alphabetic()) && name.bytes().all(is_name);
    is_id.then_some(id)
}

fn check_length(start: usize, end: usize) -> Result<(), Found> {
    if end - start > MAX_MESSAGE_BYTES {
        Err((start, LanguageProblem::MessageTooLong))
    } else {
        Ok(())
    }
}

/// Goes past the closing quote of a quoted text.
///
/// The parser panics at an escape that ends within a character, so escapes are checked here.
fn skip_quoted(bytes: &mut impl Iterator<Item = (usize, u8)>) -> Result<(), LanguageProblem> {
    let mut bytes = bytes.map(|(_, byte)| byte);
    loop {
        match bytes.next() {
            Some(b'"') => return Ok(()),
            Some(b'\\') => {
                let digits = match bytes.next() {
                    Some(b'\\' | b'{' | b'"') => 0,
                    Some(b'u') => 4,
                    Some(b'U') => 6,
                    Some(_) | None => return Err(LanguageProblem::Escape),
                };
                let escape = bytes.by_ref().take(digits);
                if escape.filter(u8::is_ascii_hexdigit).count() != digits {
                    return Err(LanguageProblem::Escape);
                }
            }
            Some(b'\n') | None => return Err(LanguageProblem::Unbalanced),
            Some(_) => {}
        }
    }
}

/// What is open at the current place, the innermost last.
#[derive(Default)]
struct Outline {
    levels: Vec<Level>,
}

impl Outline {
    fn is_in_text(&self) -> bool {
        matches!(self.levels.last(), None | Some(Level::Variants))
    }

    fn follow(&mut self, line: &str) -> Result<(), Found> {
        let mut bytes = line.bytes().enumerate().peekable();
        while let Some((offset, byte)) = bytes.next() {
            let unbalanced = Err((offset, LanguageProblem::Unbalanced));
            let level = self.levels.last().copied();
            match (byte, level) {
                (b'{', _) => self.open(offset, Level::Placeable)?,
                (b'}', Some(Level::Variants | Level::Placeable)) | (b')', Some(Level::Call)) => {
                    self.levels.pop();
                }
                (b'}', _) => return unbalanced,
                (_, None | Some(Level::Variants)) => {}
                (b'(', _) => self.open(offset, Level::Call)?,
                (b'"', _) => {
                    skip_quoted(&mut bytes).map_err(|problem| (offset, problem))?;
                }
                (b'-', Some(Level::Placeable))
                    if bytes.next_if(|next| next.1 == b'>').is_some() =>
                {
                    self.levels.pop();
                    self.levels.push(Level::Variants);
                }
                (b')' | b'=' | b'#' | b'[' | b']' | b'*' | b'>', _) => return unbalanced,
                _ => {}
            }
        }
        Ok(())
    }

    fn open(&mut self, offset: usize, level: Level) -> Result<(), Found> {
        if self.levels.len() == MAX_DEPTH {
            return Err((offset, LanguageProblem::TooDeep));
        }
        self.levels.push(level);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_ids_of_messages_and_terms() {
        let text = "# A comment with { and \"\n-brand = Spurwerk\nplain = { -brand }: a \"text\"\n\
                    several = { $count ->\n    [one] one \"{ $count }\"\n   *[other] \
                    { NUMBER($count, digits: 2) } { \"}\" }\n }\n  second line = { \"\\\"{\" }\n\
                    \n## Group\nlast =\n    text\n    .title = x\n";
        assert_eq!(read(text), Ok(vec!["-brand", "plain", "several", "last"]));
    }

    #[test]
    fn refuses_what_would_exhaust_the_parser() {
        let deep = |open: &str| format!("a = {}", open.repeat(50_000));
        let select = "{ $x ->\n *[a] \" ".repeat(5000);
        for text in [
            deep("{"),
            deep("{ \"}\" }{"),
            format!("a = {}", "{\n".repeat(5000)),
            format!("a = {{ {}", "A(".repeat(5000)),
            format!("a = {{ {}", "A({\nA({".repeat(5000)),
            format!("a = {select}"),
        ] {
            let result = read(&text).map_err(|(_, problem)| problem);
            assert_eq!(result, Err(LanguageProblem::TooDeep));
        }
    }

    /// The parser goes on with the next message after an error, so what is open must not hide it.
    #[test]
    fn stops_where_the_parser_would_start_anew() {
        for text in [
            "a = { \"text\nb = { $x }\n",
            "a = { b\nb = \" { $x ->\n *[a] x }",
            "a = }\n",
            "a = { b )\n",
            "a = { B(c }\n",
            "a = { $x",
        ] {
            let result = read(text).map_err(|(_, problem)| problem);
            assert_eq!(result, Err(LanguageProblem::Unbalanced), "{text}");
        }
    }

    /// The parser panics at an escape that ends within a character.
    #[test]
    fn refuses_a_wrong_escape() {
        for text in [
            "a = { \"\\u00\u{6a6}0\" }",
            "a = { \"\\U00\u{6a6}000\" }",
            "a = { \"\\u12\" }",
            "a = { \"\\x\" }",
            "a = { \"\\",
        ] {
            let result = read(text).map_err(|(_, problem)| problem);
            assert_eq!(result, Err(LanguageProblem::Escape), "{text}");
        }
        assert_eq!(read(r#"a = { "\u00e4 \U01f682 \\ \{ \"" }"#), Ok(vec!["a"]));
    }

    #[test]
    fn a_message_has_a_largest_length() {
        let text = format!("a = b\nlong = {}\nc = d\n", "x".repeat(MAX_MESSAGE_BYTES));
        assert_eq!(read(&text), Err((6, LanguageProblem::MessageTooLong)));
    }
}
