// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How deep the tables and arrays of a TOML text lie in one another.
//!
//! Building, copying and dropping what a text holds takes a stack that grows with its depth, so every
//! reader measures the depth first, without recursion. The parts of a dotted key count, because each
//! of them is a table of its own.
//!
//! The parser goes on after a mistake and builds something from the rest of the text. What it takes
//! for a key there does not follow from TOML, so from the mistake to the end of its line, or of the
//! brackets around it, every dot and every bracket counts as one more level.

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
    /// The line, counted from 1, that goes too deep, or the one with the mistake after which the
    /// depth is no longer certain.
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
    let mut mistake = None;
    while let Some((token, length)) = first_token(rest) {
        nesting.pass(token);
        mistake = nesting.mistake.map(|_| mistake.unwrap_or(line));
        if nesting.depth() > limit {
            return Err(TomlTooDeep {
                line: mistake.unwrap_or(line),
            });
        }
        let (passed, after) = rest.split_at_checked(length).unwrap_or((rest, &[]));
        let breaks = passed.iter().copied().filter(|byte| *byte == b'\n');
        line += breaks.count();
        rest = after;
    }
    Ok(())
}

/// What can lie around others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Container {
    Array,
    Table,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Open(Container),
    Close(Container),
    Dot,
    Equals,
    Comma,
    LineEnd,
    Word,
    String,
    Space,
    Comment,
}

/// What the scanner has just read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Place {
    /// Nothing of the next key or header.
    #[default]
    Start,
    /// The first bracket of a header.
    Header,
    /// A part of a key or of a header.
    Name,
    /// A dot after such a part.
    NameDot,
    /// The first of the two brackets that end the header of an array of tables.
    HeaderEnd,
    /// An equals sign, or nothing of the next element of an array.
    Value,
    /// A part of a value without quotation marks.
    Scalar,
    /// Space after such a part; a date goes on behind it.
    ScalarSpace,
    /// A whole value or header.
    End,
}

/// What is known after a mistake.
#[derive(Clone, Copy, Debug)]
struct Mistake {
    /// At least the depth of everything since the mistake.
    depth: usize,
    /// Whether the parser may have read a header since then.
    may_hide_header: bool,
}

/// Where the scanner is.
#[derive(Debug, Default)]
struct Nesting {
    place: Place,
    /// The brackets around the current header, or 0 outside one.
    header: usize,
    /// The depth of the table that the last header opened.
    section: usize,
    /// The depth of the innermost container.
    container: usize,
    /// The depth of what the current header or key names.
    value: usize,
    /// The containers in brackets around the scanner, each with the depth of what is around it. After
    /// a mistake they hold at least those that the parser has open.
    open: Vec<(Container, usize)>,
    mistake: Option<Mistake>,
}

impl Nesting {
    fn depth(&self) -> usize {
        let depth = self.value.max(self.container);
        self.mistake.map_or(depth, |mistake| mistake.depth)
    }

    fn pass(&mut self, token: Token) {
        if self.mistake.is_none() {
            if let Some(place) = self.next_place(token) {
                self.place = place;
                return;
            }
            self.mistake = Some(Mistake {
                depth: self.depth(),
                may_hide_header: self.header > 0,
            });
        }
        self.pass_after_mistake(token);
    }

    /// The place after `token`, or `None` where TOML does not allow it.
    fn next_place(&mut self, token: Token) -> Option<Place> {
        let is_in_header = self.header > 0;
        let is_in_brackets = !self.open.is_empty();
        Some(match (self.place, token) {
            (Place::Start, Token::LineEnd | Token::Comment) if !is_in_header => Place::Start,
            (Place::Start, Token::Open(Container::Array)) if !is_in_header && !is_in_brackets => {
                self.header = 1;
                self.value = 1;
                Place::Header
            }
            (Place::Header, Token::Open(Container::Array)) => {
                self.header = 2;
                Place::Start
            }
            (Place::Start | Place::Header, Token::Space) => Place::Start,
            (Place::Start | Place::Header | Place::NameDot, Token::Word | Token::String)
            | (Place::Name, Token::Space) => Place::Name,
            (Place::Name, Token::Dot) => {
                self.value += 1;
                Place::NameDot
            }
            (Place::NameDot, Token::Space) => Place::NameDot,
            (Place::Name, Token::Close(Container::Array)) if self.header == 2 => Place::HeaderEnd,
            (Place::Name | Place::HeaderEnd, Token::Close(Container::Array)) if is_in_header => {
                self.start_section(self.value)
            }
            (Place::Name, Token::Equals) if !is_in_header => Place::Value,
            (Place::Value, Token::LineEnd | Token::Comment) if is_in_brackets => Place::Value,
            (Place::Value, Token::Space) => Place::Value,
            (Place::Value | Place::ScalarSpace, Token::Word)
            | (Place::Scalar, Token::Word | Token::Dot) => Place::Scalar,
            (Place::Value, Token::Open(container)) => self.open(container),
            (Place::Start | Place::Value, Token::Close(container)) => self.close(container)?,
            (Place::Scalar | Place::ScalarSpace, Token::Space) => Place::ScalarSpace,
            (Place::Value, Token::String) | (Place::End, Token::Space) => Place::End,
            (Place::Scalar | Place::ScalarSpace | Place::End, token) => self.end_value(token)?,
            _ => return None,
        })
    }

    /// The place after a `token` that can follow a value.
    fn end_value(&mut self, token: Token) -> Option<Place> {
        match token {
            Token::LineEnd if self.open.is_empty() => {
                self.start_section(self.section);
                Some(Place::Start)
            }
            Token::LineEnd | Token::Comment => Some(Place::End),
            Token::Comma if !self.open.is_empty() => Some(self.start_entry()),
            Token::Close(container) => self.close(container),
            Token::Open(_)
            | Token::Dot
            | Token::Equals
            | Token::Comma
            | Token::Word
            | Token::String
            | Token::Space => None,
        }
    }

    /// Goes to the end of a header whose table lies `depth` deep.
    const fn start_section(&mut self, depth: usize) -> Place {
        self.header = 0;
        self.section = depth;
        self.container = depth;
        self.value = depth;
        Place::End
    }

    fn open(&mut self, container: Container) -> Place {
        self.open.push((container, self.container));
        self.container = self.value + 1;
        self.start_entry()
    }

    /// Goes to the next key of a table or the next element of an array.
    fn start_entry(&mut self) -> Place {
        self.value = self.container;
        match self.open.last() {
            Some((Container::Array, _)) => Place::Value,
            Some((Container::Table, _)) | None => Place::Start,
        }
    }

    /// Leaves the innermost container if the bracket fits.
    fn close(&mut self, container: Container) -> Option<Place> {
        let (_, around) = self.open.pop_if(|(open, _)| *open == container)?;
        self.container = around;
        self.value = around;
        Some(Place::End)
    }

    /// Counts what may make the text deeper, until a line starts outside all brackets.
    fn pass_after_mistake(&mut self, token: Token) {
        let Some(mistake) = &mut self.mistake else {
            return;
        };
        match token {
            Token::Dot => mistake.depth += 1,
            Token::Open(container) => {
                mistake.depth += 1;
                self.open.push((container, self.container));
            }
            Token::Close(container) => {
                mistake.depth += 1;
                self.open.pop_if(|(open, _)| *open == container);
            }
            Token::LineEnd if self.open.is_empty() => {
                let hidden = mistake.may_hide_header.then_some(mistake.depth);
                self.mistake = None;
                self.start_section(self.section.max(hidden.unwrap_or(0)));
                self.place = Place::Start;
            }
            Token::LineEnd => mistake.may_hide_header = true,
            Token::Equals
            | Token::Comma
            | Token::Word
            | Token::String
            | Token::Space
            | Token::Comment => {}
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
        b' ' | b'\t' => Token::Space,
        b'#' => return Some((Token::Comment, length_before(text, b"\r\n"))),
        b'"' | b'\'' => return Some((Token::String, string_length(text, *first))),
        _ => return Some((Token::Word, length_before(text, WORD_ENDS))),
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
mod tests;
