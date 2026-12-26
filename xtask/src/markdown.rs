// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Links and headings of a Markdown file as GitHub renders them.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::iter;

const FENCES: [&str; 2] = ["```", "~~~"];
const MAX_HEADING_LEVEL: usize = 6;

/// The target of a link and the line it stands in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Link {
    /// Line number, starting at 1.
    pub(crate) line: usize,
    pub(crate) target: String,
}

/// Every target of an inline link, an image or an HTML `src` or `href` outside code.
pub(crate) fn links(text: &str) -> Vec<Link> {
    let text = without_code(text);
    let mut links = Vec::new();
    for (start, opening) in text.match_indices("](") {
        let end = start + opening.len();
        let rest = text.get(end..).unwrap_or_default();
        if let Some(target) = inline_target(rest) {
            links.push((end, target));
        }
    }
    for attribute in ["src=\"", "href=\""] {
        for (start, opening) in text.match_indices(attribute) {
            let end = start + opening.len();
            let rest = text.get(end..).unwrap_or_default();
            if let Some((target, _)) = rest.split_once('"') {
                links.push((end, target));
            }
        }
    }
    links.sort_unstable();
    links
        .into_iter()
        .map(|(offset, target)| Link {
            line: line_at(&text, offset),
            target: target.to_owned(),
        })
        .collect()
}

/// The target at the start of `rest`, which follows the opening parenthesis of a link.
fn inline_target(rest: &str) -> Option<&str> {
    let mut depth = 0_usize;
    for (index, letter) in rest.char_indices() {
        match letter {
            '(' => depth += 1,
            ')' if depth == 0 => return rest.get(..index),
            ')' => depth -= 1,
            _ if letter.is_whitespace() => return rest.get(..index),
            _ => {}
        }
    }
    None
}

fn line_at(text: &str, offset: usize) -> usize {
    let before = text.get(..offset).unwrap_or_default();
    before.matches('\n').count() + 1
}

/// Every address in `text` that starts with `prefix`, outside code.
pub(crate) fn addresses(text: &str, prefix: &str) -> Vec<Link> {
    let text = without_code(text);
    let is_end = |letter: char| letter.is_whitespace() || ")>\"]".contains(letter);
    text.match_indices(prefix)
        .map(|(start, _)| {
            let rest = text.get(start..).unwrap_or_default();
            Link {
                line: line_at(&text, start),
                target: rest.split(is_end).next().unwrap_or_default().to_owned(),
            }
        })
        .collect()
}

/// `text` with every character of its code replaced by a space, so that offsets and lines stay.
fn without_code(text: &str) -> String {
    let mut prose = String::with_capacity(text.len());
    let mut paragraph = String::new();
    for (line, is_code) in lines(text) {
        if is_code || line.trim().is_empty() {
            push_without_code_spans(&mut prose, &paragraph);
            paragraph.clear();
        }
        if is_code {
            push_blank(&mut prose, line);
        } else {
            paragraph.push_str(line);
        }
    }
    push_without_code_spans(&mut prose, &paragraph);
    prose
}

/// The lines of `text` with their line ends, each with whether it belongs to a fenced block.
fn lines(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut open_fence = None;
    text.split_inclusive('\n').map(move |line| {
        let start = line.trim_start();
        let fence = FENCES.into_iter().find(|fence| start.starts_with(fence));
        let is_code = open_fence.is_some() || fence.is_some();
        if open_fence.is_none() {
            open_fence = fence;
        } else if fence == open_fence {
            open_fence = None;
        }
        (line, is_code)
    })
}

/// Appends `paragraph` to `prose` with its code spans blanked out.
fn push_without_code_spans(prose: &mut String, paragraph: &str) {
    let mut rest = paragraph;
    while let Some(start) = rest.find('`') {
        let (before, from_ticks) = rest.split_at(start);
        prose.push_str(before);
        let after_ticks = from_ticks.trim_start_matches('`');
        let (ticks, _) = from_ticks.split_at(from_ticks.len() - after_ticks.len());
        rest = if let Some(end) = closing_ticks(after_ticks, ticks) {
            let (span, behind) = from_ticks.split_at(ticks.len() + end + ticks.len());
            push_blank(prose, span);
            behind
        } else {
            prose.push_str(ticks);
            after_ticks
        };
    }
    prose.push_str(rest);
}

/// Where the next run of backticks as long as `ticks` starts in `text`.
fn closing_ticks(text: &str, ticks: &str) -> Option<usize> {
    let mut offset = 0;
    for part in text.split_inclusive(|letter| letter != '`') {
        let run = part.len() - part.trim_start_matches('`').len();
        if run == ticks.len() {
            return Some(offset);
        }
        offset += part.len();
    }
    None
}

fn push_blank(prose: &mut String, code: &str) {
    for letter in code.chars() {
        if letter == '\n' {
            prose.push(letter);
        } else {
            prose.extend(iter::repeat_n(' ', letter.len_utf8()));
        }
    }
}

/// The anchors that GitHub gives the headings of `text`, and the IDs that headings name for mdBook.
pub(crate) fn anchors(text: &str) -> BTreeSet<String> {
    let mut anchors = BTreeSet::new();
    let mut uses: BTreeMap<String, usize> = BTreeMap::new();
    for (line, is_code) in lines(text) {
        if is_code {
            continue;
        }
        let Some(heading) = heading(line) else {
            continue;
        };
        let (heading, id) = split_id(&heading);
        if let Some(id) = id {
            anchors.insert(id.to_owned());
            continue;
        }
        let name = anchor(heading);
        let count = uses.entry(name.clone()).or_default();
        let unique = match *count {
            0 => name,
            count => format!("{name}-{count}"),
        };
        *count += 1;
        anchors.insert(unique);
    }
    anchors
}

/// The text of a heading as a reader sees it, or `None` for another line.
fn heading(line: &str) -> Option<String> {
    let text = line.trim_start_matches('#');
    let level = line.len() - text.len();
    if !(1..=MAX_HEADING_LEVEL).contains(&level) || !text.starts_with(' ') {
        return None;
    }
    let mut rest = text.trim().trim_end_matches('#').trim_end();
    let mut visible = String::with_capacity(rest.len());
    while let Some((before, behind)) = rest.split_once("](") {
        visible.push_str(before);
        let target = inline_target(behind).unwrap_or_default();
        rest = behind.split_at(target.len()).1;
    }
    visible.push_str(rest);
    Some(visible)
}

/// Splits an ID such as `{#name}` from the end of a heading.
fn split_id(heading: &str) -> (&str, Option<&str>) {
    let id = heading
        .strip_suffix('}')
        .and_then(|heading| heading.rsplit_once(" {#"));
    id.map_or((heading, None), |(text, id)| (text, Some(id)))
}

/// Lower case, without punctuation and with `-` for each space.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter_map(|letter| match letter {
            ' ' => Some('-'),
            '-' | '_' => Some(letter),
            _ => letter.is_alphanumeric().then_some(letter),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(line: usize, target: &str) -> Link {
        Link {
            line,
            target: target.to_owned(),
        }
    }

    fn sorted(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn finds_links_images_and_html_sources() {
        let text = "[a](b.md) ![c](d.svg)\n[long\ntext](e.md#f \"title\")\n<img src=\"g.svg\">\n";
        assert_eq!(
            links(text),
            [
                link(1, "b.md"),
                link(1, "d.svg"),
                link(3, "e.md#f"),
                link(4, "g.svg"),
            ]
        );
    }

    #[test]
    fn keeps_parentheses_inside_a_target() {
        assert_eq!(links("[a](b_(c).md)"), [link(1, "b_(c).md")]);
    }

    #[test]
    fn ignores_links_in_code() {
        let text = "`[a](b)` ``[`](c)``\n```\n[d](e)\n```\n~~~text\n[f](g)\n~~~\n[h](i)\n";
        assert_eq!(links(text), [link(8, "i")]);
    }

    #[test]
    fn lets_a_lone_backtick_hide_nothing() {
        assert_eq!(links("a ` b\n\n[c](d) `\n"), [link(3, "d")]);
    }

    #[test]
    fn finds_addresses_up_to_their_end() {
        let text = "url: https://x.org/a\n[b](https://x.org/c#d) <https://x.org/e>\n";
        assert_eq!(
            addresses(text, "https://x.org/"),
            [
                link(1, "https://x.org/a"),
                link(2, "https://x.org/c#d"),
                link(2, "https://x.org/e"),
            ]
        );
    }

    #[test]
    fn names_anchors_as_github_does() {
        let text = "# 1. A `b_c` – D & E\n## [Link](x.md) (O-1)\n#no heading\n```\n# code\n```\n";
        assert_eq!(anchors(text), sorted(&["1-a-b_c--d--e", "link-o-1"]));
    }

    #[test]
    fn takes_the_id_that_a_heading_names() {
        assert_eq!(anchors("## Your data {#data}\n"), sorted(&["data"]));
    }

    #[test]
    fn numbers_repeated_headings() {
        assert_eq!(
            anchors("# A\n## A\n### A ###\n"),
            sorted(&["a", "a-1", "a-2"])
        );
    }
}
