// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The part of YAML that the issue forms use, with a line number at every value.
//!
//! Maps and lists in block style, texts without quotes on one line, and literal blocks (`|`).
//! Anything else is refused, so a text that YAML would read differently never passes.

use std::collections::VecDeque;

/// Characters that give a text without quotes another meaning when it starts with one.
const INDICATORS: &str = "\"'&*!|>%@`[]{},#?:-";

/// A value and the line it starts in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Node {
    /// Line number, starting at 1.
    pub(crate) line: usize,
    pub(crate) value: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    Text(String),
    List(Vec<Node>),
    Map(Vec<Entry>),
}

/// A key of a map with its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) line: usize,
    pub(crate) key: String,
    pub(crate) value: Node,
}

/// Why a file is outside the supported part of YAML.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{problem}")]
pub(crate) struct YamlError {
    /// Line number, starting at 1.
    pub(crate) line: usize,
    pub(crate) problem: Problem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Problem {
    #[error("the file holds no value")]
    Empty,
    #[error("the indentation fits no value above")]
    Indentation,
    #[error("a key followed by `:` is missing")]
    MissingKey,
    #[error("the key stands twice in its map")]
    DuplicateKey,
    #[error("the value is missing")]
    MissingValue,
    #[error("YAML gives this text another meaning; write it as a block after `|`")]
    AmbiguousText,
}

#[derive(Clone, Debug)]
struct Line<'text> {
    number: usize,
    indent: usize,
    content: &'text str,
}

/// Reads the single document `text`.
///
/// # Errors
///
/// Returns the first line that the supported part of YAML does not hold.
pub(crate) fn parse(text: &str) -> Result<Node, YamlError> {
    let mut parser = Parser::new(text);
    let Some(first) = parser.peek() else {
        return Err(Problem::Empty.at(1));
    };
    let document = parser.block(first.indent)?;
    match parser.peek() {
        None => Ok(document),
        Some(rest) => Err(Problem::Indentation.at(rest.number)),
    }
}

impl Problem {
    fn at(self, line: usize) -> YamlError {
        YamlError {
            line,
            problem: self,
        }
    }
}

/// The lines that are not read yet.
struct Parser<'text> {
    lines: VecDeque<Line<'text>>,
}

impl<'text> Parser<'text> {
    fn new(text: &'text str) -> Self {
        let line = |(number, content): (usize, &'text str)| {
            let trimmed = content.trim_start_matches(' ');
            Line {
                number,
                indent: content.len() - trimmed.len(),
                content: trimmed.trim_end(),
            }
        };
        Self {
            lines: (1..).zip(text.lines()).map(line).collect(),
        }
    }

    /// The next line that holds a value, without reading it.
    fn peek(&mut self) -> Option<Line<'text>> {
        while let Some(line) = self.lines.front() {
            if !line.content.is_empty() && !line.content.starts_with('#') {
                return Some(line.clone());
            }
            self.lines.pop_front();
        }
        None
    }

    /// Reads the list or map whose lines start at `indent`.
    fn block(&mut self, indent: usize) -> Result<Node, YamlError> {
        match self.peek() {
            Some(line) if item(line.content).is_some() => self.list(line.number, indent),
            Some(line) => self.map(line.number, indent),
            None => Err(Problem::Empty.at(1)),
        }
    }

    fn list(&mut self, start: usize, indent: usize) -> Result<Node, YamlError> {
        let mut items = Vec::new();
        while let Some(line) = self.next_at(indent)? {
            let content = item(line.content).ok_or(Problem::Indentation.at(line.number))?;
            self.lines.pop_front();
            if split_key(content).is_some() {
                let inner = indent + line.content.len() - content.len();
                self.lines.push_front(Line {
                    number: line.number,
                    indent: inner,
                    content,
                });
                items.push(self.map(line.number, inner)?);
            } else {
                items.push(plain_text(line.number, content)?);
            }
        }
        Ok(Node {
            line: start,
            value: Value::List(items),
        })
    }

    fn map(&mut self, start: usize, indent: usize) -> Result<Node, YamlError> {
        let mut entries: Vec<Entry> = Vec::new();
        while let Some(line) = self.next_at(indent)? {
            let (key, rest) = split_key(line.content).ok_or(Problem::MissingKey.at(line.number))?;
            if entries.iter().any(|entry| entry.key == key) {
                return Err(Problem::DuplicateKey.at(line.number));
            }
            self.lines.pop_front();
            let value = match rest {
                "" => self.nested(line.number, indent)?,
                "|" => self.literal(line.number, indent),
                text => plain_text(line.number, text)?,
            };
            entries.push(Entry {
                line: line.number,
                key: key.to_owned(),
                value,
            });
        }
        Ok(Node {
            line: start,
            value: Value::Map(entries),
        })
    }

    /// The next line if it belongs to the block at `indent`; a shallower line ends the block.
    fn next_at(&mut self, indent: usize) -> Result<Option<Line<'text>>, YamlError> {
        match self.peek() {
            Some(line) if line.indent > indent => Err(Problem::Indentation.at(line.number)),
            Some(line) if line.indent == indent => Ok(Some(line)),
            _ => Ok(None),
        }
    }

    /// Reads the block below a key that stands in line `key_line` at `indent`.
    fn nested(&mut self, key_line: usize, indent: usize) -> Result<Node, YamlError> {
        match self.peek() {
            Some(line) if line.indent > indent => self.block(line.indent),
            _ => Err(Problem::MissingValue.at(key_line)),
        }
    }

    /// Reads the lines below a `|` that are indented deeper than `indent`.
    fn literal(&mut self, key_line: usize, indent: usize) -> Node {
        let mut text = String::new();
        let mut margin = None;
        while let Some(line) = self.lines.front() {
            if !line.content.is_empty() {
                if line.indent <= indent {
                    break;
                }
                let margin = *margin.get_or_insert(line.indent);
                text.push_str(&" ".repeat(line.indent.saturating_sub(margin)));
                text.push_str(line.content);
            }
            text.push('\n');
            self.lines.pop_front();
        }
        text.truncate(text.trim_end().len());
        text.push('\n');
        Node {
            line: key_line,
            value: Value::Text(text),
        }
    }
}

/// The content of a list item, or `None` for another line.
fn item(content: &str) -> Option<&str> {
    content.strip_prefix("- ").map(str::trim_start)
}

/// The key of a line and what follows it on the line.
fn split_key(content: &str) -> Option<(&str, &str)> {
    let (key, rest) = content.split_once(':')?;
    let is_name = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
    let is_key = !key.is_empty() && key.chars().all(is_name);
    let ends = rest.is_empty() || rest.starts_with(' ');
    (is_key && ends).then_some((key, rest.trim_start()))
}

fn plain_text(line: usize, text: &str) -> Result<Node, YamlError> {
    let is_ambiguous = text.starts_with(|first| INDICATORS.contains(first))
        || text.contains(": ")
        || text.contains(" #")
        || text.ends_with(':');
    if is_ambiguous {
        return Err(Problem::AmbiguousText.at(line));
    }
    Ok(Node {
        line,
        value: Value::Text(text.to_owned()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(line: usize, value: &str) -> Node {
        Node {
            line,
            value: Value::Text(value.to_owned()),
        }
    }

    fn entry(line: usize, key: &str, value: Node) -> Entry {
        Entry {
            line,
            key: key.to_owned(),
            value,
        }
    }

    fn problem(text: &str) -> (usize, Problem) {
        let error = parse(text).unwrap_err();
        (error.line, error.problem)
    }

    #[test]
    fn reads_nested_maps_and_lists() {
        let parsed = parse("name: A bug\nbody:\n  - type: input\n    id: x\n  - plain\n").unwrap();
        let first = Node {
            line: 3,
            value: Value::Map(vec![
                entry(3, "type", text(3, "input")),
                entry(4, "id", text(4, "x")),
            ]),
        };
        let body = Node {
            line: 3,
            value: Value::List(vec![first, text(5, "plain")]),
        };
        assert_eq!(
            parsed.value,
            Value::Map(vec![
                entry(1, "name", text(1, "A bug")),
                entry(2, "body", body),
            ])
        );
    }

    #[test]
    fn reads_a_literal_block_with_its_blank_lines() {
        let parsed = parse("a: |\n  one: 1\n\n    # two\nb: c\n").unwrap();
        assert_eq!(
            parsed.value,
            Value::Map(vec![
                entry(1, "a", text(1, "one: 1\n\n  # two\n")),
                entry(5, "b", text(5, "c")),
            ])
        );
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let parsed = parse("# heading\n\na: b\n").unwrap();
        assert_eq!(parsed.value, Value::Map(vec![entry(3, "a", text(3, "b"))]));
    }

    #[test]
    fn refuses_text_that_yaml_reads_differently() {
        for value in ["one: two", "one #two", "\"one\"", "*one", "[one]", "ends:"] {
            let file = format!("a: b\nc: {value}\n");
            assert_eq!(problem(&file), (2, Problem::AmbiguousText), "{value}");
        }
    }

    #[test]
    fn refuses_broken_structure() {
        assert_eq!(problem(""), (1, Problem::Empty));
        assert_eq!(problem("a: b\n  c: d\n"), (2, Problem::Indentation));
        assert_eq!(problem("a:\n    b: c\n  d: e\n"), (3, Problem::Indentation));
        assert_eq!(problem("a: b\njust text\n"), (2, Problem::MissingKey));
        assert_eq!(problem("a: b\na: c\n"), (2, Problem::DuplicateKey));
        assert_eq!(problem("a:\nb: c\n"), (1, Problem::MissingValue));
    }
}
