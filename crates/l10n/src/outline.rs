// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A first look at a Fluent file, which keeps files that would harm the parser away from it.
//!
//! The parser calls itself for every nested placeable and call without a limit, so a file of
//! nothing but opening braces would exhaust the stack. This look follows the same grammar without
//! recursion. It stops at anything that the parser would refuse and that would let the two read
//! the rest of the file differently.

use std::collections::BTreeSet;
use std::ops::Range;

use crate::error::LanguageProblem;
use crate::limit::MAX_DEPTH;
use crate::limit::MAX_MESSAGE_BYTES;

/// A problem and its place in the text, in bytes.
type Found = (usize, LanguageProblem);

/// What a reference in a message names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Name<'a> {
    /// The ID of a message or a term, a term with its `-`.
    pub(crate) entry: &'a str,
    /// The attribute, or `None` for the value.
    attribute: Option<&'a str>,
}

impl<'a> Name<'a> {
    const fn value(entry: &'a str) -> Self {
        Self {
            entry,
            attribute: None,
        }
    }

    pub(crate) const fn is_value(self) -> bool {
        self.attribute.is_none()
    }
}

/// The value of a message or a term, or one of its attributes.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Pattern<'a> {
    pub(crate) name: Name<'a>,
    /// Where it begins, in bytes.
    pub(crate) start: usize,
    /// The bytes it takes in the file, up to the next pattern.
    pub(crate) length: usize,
    /// What it refers to, once for every reference.
    pub(crate) references: Vec<Name<'a>>,
    /// The names of its variables, without the `$`.
    pub(crate) variables: BTreeSet<&'a str>,
}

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

/// Goes through a file and returns the values and attributes of its messages and terms.
pub(crate) fn read(text: &str) -> Result<Vec<Pattern<'_>>, Found> {
    let mut outline = Outline::default();
    let mut start = 0;
    for (line_start, line) in lines(text) {
        if outline.levels.is_empty() {
            if let Some(id) = entry_id(line) {
                check_length(start, line_start)?;
                outline.begin(Name::value(id), line_start);
                start = line_start;
            } else if let Some(name) = outline.attribute(line) {
                outline.begin(name, line_start);
            }
        }
        if let Some(pattern) = outline.patterns.last_mut() {
            pattern.length += line.len();
        }
        if outline.is_in_text() && line.starts_with('#') {
            continue;
        }
        outline.follow(text, line_start..line_start + line.len())?;
    }
    check_length(start, text.len())?;
    if outline.levels.is_empty() {
        Ok(outline.patterns)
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
    is_identifier(id.strip_prefix('-').unwrap_or(id)).then_some(id)
}

fn is_identifier(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic()) && text.bytes().all(is_identifier_byte)
}

const fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

/// What the expression at the start of `text` names: a message, a term or an attribute of one.
///
/// A function looks like a message here. The name of an argument is no reference.
fn reference(text: &str) -> Option<Name<'_>> {
    let is_in_name = |c: char| c == '.' || u8::try_from(c).is_ok_and(is_identifier_byte);
    let end = text.find(|c| !is_in_name(c)).unwrap_or(text.len());
    let (name, after) = text.split_at_checked(end)?;
    let (entry, attribute) = name
        .split_once('.')
        .map_or((name, None), |(entry, attribute)| (entry, Some(attribute)));
    let is_entry = is_identifier(entry.strip_prefix('-').unwrap_or(entry));
    let is_argument = after.trim_start_matches([' ', '\r', '\n']).starts_with(':');
    (is_entry && !is_argument).then_some(Name { entry, attribute })
}

/// The name of the variable whose `$` stands at `offset`.
fn variable(line: &str, offset: usize) -> Option<&str> {
    let (_, name) = line.split_at_checked(offset + 1)?;
    let is_end = |c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_';
    name.split(is_end).next()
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

/// What the text holds up to the current place.
#[derive(Default)]
struct Outline<'a> {
    patterns: Vec<Pattern<'a>>,
    /// What is open, the innermost last.
    levels: Vec<Level>,
}

impl<'a> Outline<'a> {
    fn is_in_text(&self) -> bool {
        matches!(self.levels.last(), None | Some(Level::Variants))
    }

    fn begin(&mut self, name: Name<'a>, start: usize) {
        self.patterns.push(Pattern {
            name,
            start,
            length: 0,
            references: Vec::new(),
            variables: BTreeSet::new(),
        });
    }

    /// The attribute of the current message or term that begins in `line`.
    fn attribute(&self, line: &'a str) -> Option<Name<'a>> {
        let (name, _) = line
            .trim_start_matches(' ')
            .strip_prefix('.')?
            .split_once('=')?;
        let name = name.trim_end_matches(' ');
        let current = self.patterns.last().filter(|_| is_identifier(name))?;
        Some(Name {
            entry: current.name.entry,
            attribute: Some(name),
        })
    }

    /// Goes through the line of `text` at `place`.
    fn follow(&mut self, text: &'a str, place: Range<usize>) -> Result<(), Found> {
        let bytes = text.bytes().enumerate();
        let mut bytes = bytes.take(place.end).skip(place.start).peekable();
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
                (b'$' | b'-' | b'a'..=b'z' | b'A'..=b'Z', _) => {
                    let name = text.get(offset..).and_then(reference);
                    let variable = (byte == b'$').then(|| variable(text, offset)).flatten();
                    if let Some(pattern) = self.patterns.last_mut() {
                        pattern.references.extend(name);
                        pattern.variables.extend(variable);
                    }
                    while bytes
                        .next_if(|(_, byte)| is_identifier_byte(*byte) || *byte == b'.')
                        .is_some()
                    {}
                }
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
        let patterns = read(text).unwrap();
        let names: Vec<_> = patterns.iter().map(|pattern| name(pattern.name)).collect();
        assert_eq!(names, ["-brand", "plain", "several", "last", "last.title"]);
        assert_eq!(patterns[0].start, "# A comment with { and \"\n".len());
        let attributes = read("a =\n.b= x\n  .c  = y\n  d. = z\n").unwrap();
        let names: Vec<_> = attributes
            .iter()
            .map(|pattern| name(pattern.name))
            .collect();
        assert_eq!(names, ["a", "a.b", "a.c"]);
    }

    fn name(name: Name<'_>) -> String {
        let attribute = name.attribute.map(|attribute| format!(".{attribute}"));
        format!("{}{}", name.entry, attribute.unwrap_or_default())
    }

    #[test]
    fn finds_what_a_message_refers_to() {
        for (text, expected) in [
            ("a = b { c }", &["c"][..]),
            (
                "a = { c.d }{ -e }{ -f(g, h: -i.j, k\n : 1) }",
                &["c.d", "-e", "-f", "g", "-i.j"],
            ),
            ("a = { $b }{ -1 }{ \"{ c }\" }{ N($b.c, 1.5) }", &["N"]),
            ("a = { -b.c ->\n [d] e\n *[f] { g } h\n }", &["-b.c", "g"]),
            ("a = {{ b }}\n .c = { d }", &["b"]),
        ] {
            let patterns = read(text).unwrap();
            let references = patterns[0].references.iter().copied();
            assert_eq!(references.map(name).collect::<Vec<_>>(), expected, "{text}");
        }
    }

    #[test]
    fn finds_the_variables_of_each_message() {
        let text = "# $not\na = costs $5: { $price } { NUMBER($big_one, digits: 2) }\n\
                    b = { $x ->\n   *[other] { $in-side } { \"$quoted\" }\n }\nc = plain\n";
        let patterns = read(text).unwrap().into_iter();
        let variables: Vec<Vec<_>> = patterns
            .map(|pattern| pattern.variables.into_iter().collect())
            .collect();
        let expected = [vec!["big_one", "price"], vec!["in-side", "x"], vec![]];
        assert_eq!(variables, expected);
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
            let problem = read(&text).unwrap_err().1;
            assert_eq!(problem, LanguageProblem::TooDeep);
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
        assert!(read(r#"a = { "\u00e4 \U01f682 \\ \{ \"" }"#).is_ok());
    }

    #[test]
    fn a_message_has_a_largest_length() {
        let text = format!("a = b\nlong = {}\nc = d\n", "x".repeat(MAX_MESSAGE_BYTES));
        assert_eq!(read(&text), Err((6, LanguageProblem::MessageTooLong)));
    }
}
