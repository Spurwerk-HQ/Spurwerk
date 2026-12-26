// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The elements of an XML file, read as tolerantly as the program that writes them does.
//!
//! All data stand in attributes, so the text between the elements is skipped. A value may hold line
//! breaks, `<`, `>` and an `&` that begins no reference, and end tags ignore case.

use std::borrow::Cow;

use crate::character_reference::decoded;

/// Elements nested deeper than this are no plan.
const DEEPEST: usize = 64;
/// More elements than this are no plan.
const MOST_ELEMENTS: usize = 1_000_000;

/// An element without what it holds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Element<'a> {
    pub(crate) name: &'a str,
    /// The line on which it begins, from 1.
    pub(crate) line: usize,
    attributes: &'a str,
}

impl<'a> Element<'a> {
    /// The attributes in the order of the file.
    pub(crate) fn attributes(&self) -> impl Iterator<Item = (&'a str, Cow<'a, str>)> + use<'a> {
        let attributes = Attributes {
            rest: self.attributes,
        };
        attributes.filter_map(|attribute| {
            let (name, value) = attribute.ok()?;
            Some((name, decoded(value)))
        })
    }

    pub(crate) fn attribute(&self, name: &str) -> Option<Cow<'a, str>> {
        let mut attributes = self.attributes();
        attributes.find_map(|(other, value)| (other == name).then_some(value))
    }
}

/// Why no further element can be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    /// The file ends or stops making sense on this line.
    Broken(usize),
    /// The file has too many elements or nests them too deeply.
    Limit,
}

/// Reads the elements up to the end of the first one, the root.
#[derive(Debug)]
pub(crate) struct ElementReader<'a> {
    rest: &'a str,
    line: usize,
    open: Vec<&'a str>,
    count: usize,
    is_done: bool,
}

impl<'a> ElementReader<'a> {
    pub(crate) const fn new(text: &'a str) -> Self {
        Self {
            rest: text,
            line: 1,
            open: Vec::new(),
            count: 0,
            is_done: false,
        }
    }

    /// Goes on by `length` bytes and returns them.
    fn pass(&mut self, length: usize) -> &'a str {
        let (passed, rest) = self
            .rest
            .split_at_checked(length)
            .unwrap_or((self.rest, ""));
        self.line += passed.bytes().filter(|byte| *byte == b'\n').count();
        self.rest = rest;
        passed
    }

    /// Goes on behind the next `end`.
    fn pass_behind(&mut self, end: &str) -> Result<&'a str, Stop> {
        let Some(at) = self.rest.find(end) else {
            let line = self.line;
            self.pass(self.rest.len());
            return Err(Stop::Broken(line));
        };
        let passed = self.pass(at);
        self.pass(end.len());
        Ok(passed)
    }

    fn read(&mut self) -> Result<Option<Element<'a>>, Stop> {
        const PASSED: [(&str, &str); 4] = [
            ("<!--", "-->"),
            ("<![CDATA[", "]]>"),
            ("<!", ">"),
            ("<?", "?>"),
        ];
        loop {
            let text = self.rest.find('<').unwrap_or(self.rest.len());
            self.pass(text);
            if self.rest.is_empty() {
                return if self.open.is_empty() {
                    Ok(None)
                } else {
                    Err(Stop::Broken(self.line))
                };
            }
            if let Some((_, end)) = PASSED
                .iter()
                .find(|(start, _)| self.rest.starts_with(start))
            {
                self.pass_behind(end)?;
            } else if self.rest.starts_with("</") {
                self.close()?;
                if self.open.is_empty() {
                    self.is_done = true;
                    return Ok(None);
                }
            } else {
                return self.element().map(Some);
            }
        }
    }

    fn close(&mut self) -> Result<(), Stop> {
        let line = self.line;
        self.pass("</".len());
        let name = self.pass_behind(">")?.trim();
        let open = self.open.pop();
        let is_match = open.is_some_and(|open| open.eq_ignore_ascii_case(name));
        is_match.then_some(()).ok_or(Stop::Broken(line))
    }

    fn element(&mut self) -> Result<Element<'a>, Stop> {
        let line = self.line;
        self.pass("<".len());
        let name = self.pass(name_length(self.rest));
        if name.is_empty() {
            return Err(Stop::Broken(line));
        }
        let mut attributes = Attributes { rest: self.rest };
        let is_whole = attributes.by_ref().all(|attribute| attribute.is_ok());
        let attributes = self.pass(self.rest.len() - attributes.rest.len());
        if self.rest.starts_with("/>") {
            self.pass("/>".len());
            self.is_done = self.open.is_empty();
        } else if is_whole && self.rest.starts_with('>') {
            self.pass(">".len());
            self.open.push(name);
        } else {
            return Err(Stop::Broken(self.line));
        }
        self.count += 1;
        if self.count > MOST_ELEMENTS || self.open.len() > DEEPEST {
            return Err(Stop::Limit);
        }
        Ok(Element {
            name,
            line,
            attributes,
        })
    }
}

impl<'a> Iterator for ElementReader<'a> {
    type Item = Result<Element<'a>, Stop>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_done {
            return None;
        }
        let element = self.read();
        self.is_done |= !matches!(element, Ok(Some(_)));
        element.transpose()
    }
}

/// Something in a tag that is no attribute.
#[derive(Debug)]
struct NoAttribute;

/// The attributes at the beginning of `rest`, up to the end of the tag.
#[derive(Debug)]
struct Attributes<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Attributes<'a> {
    type Item = Result<(&'a str, &'a str), NoAttribute>;

    fn next(&mut self) -> Option<Self::Item> {
        self.rest = self.rest.trim_start();
        if self.rest.is_empty() || self.rest.starts_with(['>', '/']) {
            return None;
        }
        let attribute = attribute(self.rest);
        self.rest = attribute.map_or(self.rest, |(_, _, rest)| rest);
        Some(
            attribute
                .map(|(name, value, _)| (name, value))
                .ok_or(NoAttribute),
        )
    }
}

/// The name and the value of the attribute with which `text` begins, and what follows it.
fn attribute(text: &str) -> Option<(&str, &str, &str)> {
    let (name, rest) = text.split_at_checked(name_length(text))?;
    let value = rest.trim_start().strip_prefix('=')?.trim_start();
    let quote = value
        .chars()
        .next()
        .filter(|quote| matches!(quote, '"' | '\''))?;
    let (value, rest) = value.strip_prefix(quote)?.split_once(quote)?;
    (!name.is_empty()).then_some((name, value, rest))
}

/// The length in bytes of the name with which `text` begins.
fn name_length(text: &str) -> usize {
    text.find(|letter: char| {
        letter.is_whitespace() || matches!(letter, '=' | '/' | '>' | '<' | '"')
    })
    .unwrap_or(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names and lines of the elements, and why reading stopped before the end.
    fn names(text: &str) -> (Vec<(&str, usize)>, Option<Stop>) {
        let mut names = Vec::new();
        for element in ElementReader::new(text) {
            match element {
                Ok(element) => names.push((element.name, element.line)),
                Err(stop) => return (names, Some(stop)),
            }
        }
        (names, None)
    }

    #[test]
    fn elements_come_in_the_order_of_the_file_with_their_lines() {
        let text =
            "<?xml version=\"1.0\"?>\n<!DOCTYPE a>\n<a>\n text <!-- <x> --> <b/>\n<c>\n</c></a>";
        assert_eq!(names(text), (vec![("a", 3), ("b", 4), ("c", 5)], None));
    }

    #[test]
    fn values_may_hold_what_strict_xml_forbids() {
        let text = "<a one='1 > 0' two=\"Krauss & Co\nM&uuml;nchen <x/>\" three = \"\"/>";
        let element = ElementReader::new(text).next().unwrap().unwrap();
        let attributes: Vec<_> = element.attributes().collect();
        let expected = [
            ("one", "1 > 0"),
            ("two", "Krauss & Co\nMünchen <x/>"),
            ("three", ""),
        ];
        assert_eq!(
            attributes,
            expected.map(|(name, value)| (name, Cow::from(value)))
        );
        assert_eq!(element.attribute("three").as_deref(), Some(""));
        assert_eq!(element.attribute("four"), None);
    }

    #[test]
    fn end_tags_ignore_case_and_nothing_follows_the_root() {
        assert_eq!(
            names("<a><B></b ></A><c/>"),
            (vec![("a", 1), ("B", 1)], None)
        );
        assert_eq!(names("<a/><c/>"), (vec![("a", 1)], None));
        assert_eq!(names("no elements"), (Vec::new(), None));
    }

    #[test]
    fn a_file_that_breaks_off_keeps_what_was_read() {
        let begun = vec![("a", 1), ("b", 2)];
        for end in [
            "", "<c x=\"1", "<c x>", "<c x=1/>", "<c", "</a>", "<!-- ", "< d/>", "<c / >",
        ] {
            let text = format!("<a>\n<b>{end}");
            assert_eq!(
                names(&text),
                (begun.clone(), Some(Stop::Broken(2))),
                "{end}"
            );
        }
    }

    #[test]
    fn too_many_elements_stop() {
        let count = |inner: usize| {
            let text = format!("<a>{}</a>", "<b/>".repeat(inner));
            let mut elements = ElementReader::new(&text);
            elements.try_fold(0, |count, element| element.map(|_| count + 1))
        };
        assert_eq!(count(MOST_ELEMENTS - 1), Ok(MOST_ELEMENTS));
        assert_eq!(count(MOST_ELEMENTS), Err(Stop::Limit));
    }

    #[test]
    fn deep_nesting_stops() {
        let text = "<a>".repeat(DEEPEST + 1);
        let (read, stop) = names(&text);
        assert_eq!((read.len(), stop), (DEEPEST, Some(Stop::Limit)));
    }
}
