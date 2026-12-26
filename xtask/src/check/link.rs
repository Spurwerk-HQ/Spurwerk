// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Links to files and headings of the repository; no link is looked up on the network.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::finding::Finding;
use crate::markdown;
use crate::markdown::Link;

/// The addresses under which GitHub shows the files and folders of `main`.
const OWN_ADDRESSES: [&str; 2] = [
    "https://github.com/Spurwerk-HQ/Spurwerk/blob/main/",
    "https://github.com/Spurwerk-HQ/Spurwerk/tree/main/",
];

/// The files and folders of the repository with the anchors of the Markdown files.
#[derive(Debug, Default)]
pub(crate) struct Targets {
    paths: BTreeSet<String>,
    anchors: BTreeMap<String, BTreeSet<String>>,
}

impl Targets {
    /// The targets that `files` and the folders above them offer.
    pub(crate) fn new(files: &[String]) -> Self {
        let mut paths = BTreeSet::from([String::new()]);
        for file in files {
            let folders = file.match_indices('/');
            paths.extend(folders.filter_map(|(end, _)| file.get(..end).map(str::to_owned)));
            paths.insert(file.clone());
        }
        Self {
            paths,
            anchors: BTreeMap::new(),
        }
    }

    /// Adds the headings of the Markdown file at `path`.
    pub(crate) fn add_headings(&mut self, path: &str, text: &str) {
        self.anchors
            .insert(path.to_owned(), markdown::anchors(text));
    }

    /// Finds every link in the file at `path` that leads nowhere.
    pub(crate) fn check(&self, path: &str, text: &str) -> Vec<Finding> {
        let mut broken: Vec<Link> = markdown::links(text)
            .into_iter()
            .filter(|link| !has_scheme(&link.target) && !self.leads_somewhere(path, &link.target))
            .collect();
        for address in OWN_ADDRESSES {
            let own = markdown::addresses(text, address).into_iter();
            broken.extend(own.filter(|link| {
                let target = link.target.strip_prefix(address).unwrap_or_default();
                !self.leads_somewhere("", target)
            }));
        }
        broken
            .into_iter()
            .map(|link| Finding {
                file: path.to_owned(),
                line: link.line,
                message: format!("the link `{}` leads nowhere", link.target),
            })
            .collect()
    }

    /// Whether `target`, written in the file at `source`, names a file, a folder or a heading.
    fn leads_somewhere(&self, source: &str, target: &str) -> bool {
        let (path, anchor) = match target.split_once('#') {
            Some((path, anchor)) => (path, Some(anchor)),
            None => (target, None),
        };
        let resolved = if path.is_empty() {
            Some(source.to_owned())
        } else {
            resolve(source, path)
        };
        let Some(resolved) = resolved else {
            return false;
        };
        let has_anchor = |anchor| {
            let anchors = self.anchors.get(&resolved);
            anchors.is_none_or(|anchors| anchors.contains(anchor))
        };
        self.paths.contains(&resolved) && anchor.is_none_or(has_anchor)
    }
}

fn has_scheme(target: &str) -> bool {
    target.contains("://") || target.starts_with("mailto:")
}

/// The path from the root that `path` means in the file at `source`, or `None` above the root.
fn resolve(source: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    if !path.starts_with('/') {
        parts.extend(source.split('/'));
        parts.pop();
    }
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn targets() -> Targets {
        let files = ["README.md", "docs/a.md", "docs/plan/b.md", "x.svg"].map(str::to_owned);
        let mut targets = Targets::new(&files);
        targets.add_headings("README.md", "# Top\n");
        targets.add_headings("docs/a.md", "# A\n## Part one\n");
        targets.add_headings("docs/plan/b.md", "");
        targets
    }

    fn messages(path: &str, text: &str) -> Vec<String> {
        targets()
            .check(path, text)
            .into_iter()
            .map(|finding| finding.message)
            .collect()
    }

    #[test]
    fn accepts_links_that_lead_somewhere() {
        let text = "[a](#part-one) [b](plan/b.md) [c](../README.md#top) [d](plan/) [e](..)\n\
                    [f](https://example.org/x#y) [g](mailto:a@example.org) [h](/x.svg)\n\
                    [i](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/a.md#a)\n\
                    [j](https://github.com/Spurwerk-HQ/Spurwerk/tree/main/docs)\n";
        assert_eq!(messages("docs/a.md", text), Vec::<String>::new());
    }

    #[test]
    fn refuses_missing_files_and_headings() {
        for target in [
            "c.md",
            "../../README.md",
            "A.md",
            "#part-two",
            "../README.md#bottom",
            "https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/c.md",
            "https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/a.md#c",
        ] {
            let found = messages("docs/a.md", &format!("[x]({target})\n"));
            assert_eq!(found, [format!("the link `{target}` leads nowhere")]);
        }
    }
}
