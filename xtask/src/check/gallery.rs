// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whether the gallery shows every component of `ui-kit` (design system 13 §20).

use super::message::SourceFile;
use crate::finding::Finding;

/// What components are made of, so that their examples show it.
const PARTS: [&str; 1] = ["paint_ring"];

/// Reports each component of `kit` that no file of `gallery` names.
///
/// A component is a type with a public method `show` or a public function `paint_…`.
pub(crate) fn check(kit: &[SourceFile<'_>], gallery: &[SourceFile<'_>]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for file in kit {
        for (line, name) in components(file.text) {
            let is_shown = gallery.iter().any(|page| names(page.text, name));
            if !is_shown && !PARTS.contains(&name) {
                findings.push(Finding {
                    file: file.path.to_owned(),
                    line,
                    message: format!("`{name}` is missing in the gallery of `ui-theme-tools`"),
                });
            }
        }
    }
    findings
}

/// The components that a file defines, each with the line where it is drawn.
fn components(text: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut owner = None;
    for (index, line) in text.lines().enumerate() {
        if line.starts_with("impl") {
            owner = implemented_type(line);
        }
        if line.starts_with("    pub fn show(") || line.starts_with("    pub fn show<") {
            found.extend(owner.map(|owner| (index + 1, owner)));
        }
        if let Some(function) = line.strip_prefix("pub fn ")
            && function.starts_with("paint_")
        {
            found.push((index + 1, first_word(function)));
        }
    }
    found
}

/// The type in a line such as `impl<'a> Button<'a> {`, but none of an implemented trait.
fn implemented_type(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("impl")?;
    if rest.contains(" for ") {
        return None;
    }
    let rest = if rest.starts_with('<') {
        rest.split_once("> ")?.1
    } else {
        rest.trim_start()
    };
    Some(first_word(rest))
}

/// The identifier at the start of `text`.
fn first_word(text: &str) -> &str {
    let end = text.find(|one: char| !is_part_of_word(one));
    end.and_then(|end| text.get(..end)).unwrap_or(text)
}

fn is_part_of_word(one: char) -> bool {
    one.is_alphanumeric() || one == '_'
}

/// Whether `text` contains `name` as a whole word outside its imports.
fn names(text: &str, name: &str) -> bool {
    let code = text.lines().filter(|line| !line.starts_with("use "));
    let mut words = code.flat_map(|line| line.split(|one| !is_part_of_word(one)));
    words.any(|word| word == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIT: &str = "impl<'a> Button<'a> {\n    pub fn show(self) {}\n}\n\
                       impl<A: Copy> Dialog<'_, A> {\n    pub fn show(self) {}\n}\n\
                       impl Row {\n    pub(crate) fn show(self) {}\n}\n\
                       impl From<A> for B {\n}\n\
                       pub fn paint_track(a: B) {\n";

    fn file(text: &str) -> SourceFile<'_> {
        SourceFile { path: "a.rs", text }
    }

    #[test]
    fn finds_every_component() {
        let found = components(KIT);
        assert_eq!(found, [(2, "Button"), (5, "Dialog"), (12, "paint_track")]);
    }

    #[test]
    fn reports_what_is_missing() {
        let gallery = "use kit::Dialog;\nButton::new();\npaint_track();\nDialogs";
        let findings = check(&[file(KIT)], &[file(gallery)]);
        let lines: Vec<_> = findings.iter().map(|finding| finding.line).collect();
        assert_eq!(lines, [5]);
    }

    #[test]
    fn a_complete_gallery_passes() {
        let gallery = "Button::new();\nDialog::new();\npaint_track();";
        let findings = check(&[file(KIT)], &[file(gallery)]);
        assert_eq!(findings.len(), 0);
    }
}
