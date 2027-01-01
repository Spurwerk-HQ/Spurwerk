// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the built pages of the guide refer to: links, anchors and everything a browser loads.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

use super::LANGUAGES;

/// The text files of the built guide by their path, with `/` between folders.
pub(crate) type Files = BTreeMap<String, String>;

/// Sets the language of help redirects and links each chapter to its translation.
pub(super) fn guide_page(frame: &str, language: &str, file: &str) -> String {
    if frame.contains("lang=\"@LANGUAGE@\"") {
        return frame.replacen("@LANGUAGE@", language, 1);
    }
    let chapter = file.replace('&', "&amp;").replace('"', "&quot;");
    with_appearance(frame, language).replacen("@CHAPTER@", &chapter, 1)
}

/// Inserts the page-local controls before any chapter or publisher content.
pub(crate) fn with_appearance(frame: &str, language: &str) -> String {
    let controls = if language == "de" {
        include_str!("../../../docs/user/theme/appearance.de.html")
    } else {
        include_str!("../../../docs/user/theme/appearance.en-GB.html")
    };
    frame.replacen("@APPEARANCE@", controls.trim_end(), 1)
}

/// Checks that a language change can retain each chapter's section links.
pub(super) fn translation_problems(files: &Files) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, page) in files {
        if !super::is_chapter(name) {
            continue;
        }
        let Some((language, chapter)) = name.split_once('/') else {
            continue;
        };
        for other in LANGUAGES {
            if language == other {
                continue;
            }
            let target = format!("{other}/{chapter}");
            let Some(translation) = files.get(&target) else {
                continue;
            };
            let anchors = ids(translation);
            for id in heading_ids(page).filter(|id| !anchors.contains(id)) {
                problems.push(format!("{name}#{id} has no matching section in {target}"));
            }
        }
    }
    problems
}

fn heading_ids(page: &str) -> impl Iterator<Item = &str> {
    tags(page)
        .filter(|tag| {
            matches!(
                tag.split_ascii_whitespace().next(),
                Some("h1" | "h2" | "h3" | "h4" | "h5" | "h6")
            )
        })
        .flat_map(id_attributes)
}

/// What the address of an e-mail link starts with.
const MAIL: &str = "mailto:";

/// Whether a browser follows a reference on its own or only when the reader asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Use {
    Loaded,
    Followed,
}

/// Finds every reference of a page or a style sheet that leads nowhere, every ID that is not unique
/// and everything that would be loaded from the network. `binaries` are the paths of the files without text.
pub(crate) fn problems(files: &Files, binaries: &BTreeSet<String>) -> Vec<String> {
    let ids: BTreeMap<&str, BTreeSet<&str>> = files
        .iter()
        .filter(|(path, _)| is_page(path))
        .map(|(path, text)| (path.as_str(), ids(text)))
        .collect();
    let leads_somewhere = |source: &str, target: &str| {
        let (path, anchor) = match target.split_once('#') {
            Some((path, anchor)) => (path, Some(anchor)),
            None => (target, None),
        };
        let path = if path.is_empty() {
            source.to_owned()
        } else {
            resolve(source, path)
        };
        let is_there = files.contains_key(&path) || binaries.contains(&path);
        let has_anchor = |anchor| {
            ids.get(path.as_str())
                .is_some_and(|ids| ids.contains(anchor))
        };
        is_there && anchor.is_none_or(has_anchor)
    };
    let mut problems = Vec::new();
    for (path, text) in files {
        if is_page(path) {
            let twice = repeated_ids(text).into_iter();
            problems.extend(twice.map(|id| format!("{path} has the id `{id}` twice")));
        }
        let references = if is_page(path) {
            page_references(text)
        } else {
            style_references(text)
        };
        for (use_, target) in references {
            if target.contains("://") || target.starts_with("//") || target.starts_with(MAIL) {
                if use_ == Use::Loaded {
                    problems.push(format!("{path} loads {target} from the network"));
                }
            } else if !leads_somewhere(path, target) {
                problems.push(format!("{path}: {target} leads nowhere"));
            }
        }
    }
    problems
}

pub(crate) fn is_page(path: &str) -> bool {
    has_extension(path, "html")
}

pub(crate) fn has_extension(path: &str, extension: &str) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|one| one == extension)
}

/// The values of `id` in a page.
fn ids(page: &str) -> BTreeSet<&str> {
    all_ids(page).collect()
}

fn all_ids(page: &str) -> impl Iterator<Item = &str> {
    tags(page).flat_map(id_attributes)
}

fn id_attributes(tag: &str) -> impl Iterator<Item = &str> {
    attributes(tag)
        .filter(|(name, _)| *name == "id")
        .map(|(_, value)| value)
}

/// The values of `id` that a page uses for a second element.
fn repeated_ids(page: &str) -> BTreeSet<&str> {
    let mut seen = BTreeSet::new();
    all_ids(page).filter(|id| !seen.insert(*id)).collect()
}

fn page_references(page: &str) -> Vec<(Use, &str)> {
    let mut references = Vec::new();
    for tag in tags(page) {
        let is_link = tag.starts_with("a ");
        let is_refresh = tag.starts_with("meta http-equiv=\"refresh\"");
        for (name, value) in attributes(tag) {
            match name {
                "href" if is_link => references.push((Use::Followed, value)),
                "href" | "src" | "srcset" | "poster" | "data" | "action" => {
                    references.push((Use::Loaded, value));
                }
                "content" if is_refresh => {
                    let target = value.split_once("url=").map_or(value, |(_, target)| target);
                    references.push((Use::Loaded, target));
                }
                _ => {}
            }
        }
    }
    references
}

/// The targets of `url("…")` and `@import "…"` in a style sheet.
fn style_references(style: &str) -> Vec<(Use, &str)> {
    ["url(\"", "@import \""]
        .into_iter()
        .flat_map(|opening| style.split(opening).skip(1))
        .filter_map(|rest| rest.split_once('"'))
        .map(|(target, _)| (Use::Loaded, target))
        .collect()
}

/// The inside of every opening tag. In a built page a `<` outside a tag is always escaped.
fn tags(page: &str) -> impl Iterator<Item = &str> {
    page.split('<').skip(1).filter_map(|rest| {
        let is_opening = rest.starts_with(|letter: char| letter.is_ascii_alphabetic());
        let (tag, _) = rest.split_once('>')?;
        is_opening.then_some(tag)
    })
}

/// The attributes with a quoted value.
fn attributes(tag: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut rest = tag;
    std::iter::from_fn(move || {
        let (before, behind) = rest.split_once("=\"")?;
        let (value, behind) = behind.split_once('"')?;
        rest = behind;
        let name = before.rsplit(char::is_whitespace).next()?;
        Some((name, value))
    })
}

/// The path that `target` means in the file at `source`.
pub(crate) fn resolve(source: &str, target: &str) -> String {
    let mut parts: Vec<&str> = source.split('/').collect();
    parts.pop();
    for part in target.split('/') {
        if part == ".." {
            parts.pop();
        } else if part != "." {
            parts.push(part);
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_redirects_use_the_guide_language_and_device_width() {
        let frame = include_str!("../../../docs/user/theme/redirect.hbs");
        for language in LANGUAGES {
            let page = guide_page(frame, language, "help-settings.html");
            assert!(page.contains(&format!("<html lang=\"{language}\"")));
            assert!(
                page.contains("name=\"viewport\" content=\"width=device-width, initial-scale=1\"")
            );
        }
    }

    #[test]
    fn language_links_target_the_same_chapter_without_scripts() {
        let frame = include_str!("../../../docs/user/theme/index.hbs");
        for (language, other) in [("de", "en-GB"), ("en-GB", "de")] {
            let link = format!("href=\"../{other}/@CHAPTER@\"");
            let anchor = frame.lines().find(|line| line.contains(&link)).unwrap();
            let chapter = guide_page(anchor, language, "languages.html");
            assert!(chapter.contains(&format!("href=\"../{other}/languages.html\"")));
        }
    }

    #[test]
    fn translations_keep_title_and_subsection_links_in_both_directions() {
        let pages = Files::from([
            (
                "en-GB/a.html".to_owned(),
                r#"<h1 id="a">Plan</h1><h3 id="cost">Cost</h3>"#.to_owned(),
            ),
            (
                "de/a.html".to_owned(),
                r#"<h1 id="a">Planung</h1><h3 id="preis">Preis</h3>"#.to_owned(),
            ),
        ]);
        assert_eq!(
            translation_problems(&pages),
            [
                "de/a.html#preis has no matching section in en-GB/a.html",
                "en-GB/a.html#cost has no matching section in de/a.html",
            ]
        );
    }

    fn found(files: &[(&str, &str)]) -> Vec<String> {
        let files = files.iter();
        let files = files.map(|(path, text)| ((*path).to_owned(), (*text).to_owned()));
        problems(&files.collect(), &["assets/a.ttf".to_owned()].into())
    }

    #[test]
    fn accepts_a_guide_that_holds_together() {
        let page = "<link rel=\"stylesheet\" href=\"../assets/a.css\"><h2 id=\"x\">X</h2>\
            <a href=\"#x\">x</a> <a class=\"b\" href=\"b.html#y\">y</a>\
            <a href=\"https://example.org/\">outside</a> <a href=\"mailto:a@example.org\">b</a> 1 &lt; 2";
        let target = "<meta http-equiv=\"refresh\" content=\"0; url=a.html#x\"><p id=\"y\">";
        let style = "@font-face { src: url(\"a.ttf\") }";
        let files = [
            ("en/a.html", page),
            ("en/b.html", target),
            ("assets/a.css", style),
        ];
        assert_eq!(found(&files), Vec::<String>::new());
    }

    #[test]
    fn names_links_and_anchors_that_lead_nowhere() {
        let page = "<a href=\"b.html\"> <a href=\"#z\"> <img src=\"c.png\">";
        let redirect = "<meta http-equiv=\"refresh\" content=\"0; url=a.html#gone\">";
        let expected = [
            "a.html: b.html leads nowhere",
            "a.html: #z leads nowhere",
            "a.html: c.png leads nowhere",
            "help.html: a.html#gone leads nowhere",
        ];
        assert_eq!(
            found(&[("a.html", page), ("help.html", redirect)]),
            expected
        );
    }

    #[test]
    fn names_an_id_that_two_elements_have() {
        let page = "<main id=\"x\"><h2 id=\"x\">X</h2><h2 id=\"y\">Y</h2>";
        assert_eq!(found(&[("a.html", page)]), ["a.html has the id `x` twice"]);
    }

    #[test]
    fn names_what_a_browser_would_load_from_the_network() {
        let page = "<script src=\"https://example.org/x.js\"></script>";
        let style = "@import \"//example.org/y.css\"; a { background: url(\"http://z/\") }";
        let expected = [
            "a.css loads http://z/ from the network",
            "a.css loads //example.org/y.css from the network",
            "a.html loads https://example.org/x.js from the network",
        ];
        assert_eq!(found(&[("a.html", page), ("a.css", style)]), expected);
    }
}
