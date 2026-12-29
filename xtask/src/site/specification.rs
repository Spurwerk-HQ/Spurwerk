// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The specifications of `docs/spec/` as pages and the schemas under their own addresses.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::folder;
use crate::guide;
use crate::guide::page;
use crate::repository::Repository;
use crate::site::SiteError;
use crate::site::merge::SiteFiles;

const SOURCE: &str = "docs/spec";
/// The settings and the template of the book, which mdBook reads beside the pages.
const BOOK: &str = "docs/site/specification";
const WORK_FOLDER: &str = "out/site-work";
const FILES_ON_GITHUB: &str = "https://github.com/Spurwerk-HQ/Spurwerk/blob/v";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// What the `$id` of every schema starts with (ADR-0017 rule 5).
const SITE: &str = "https://spurwerk.org/";
/// The page of a folder in the repository, and on the site.
const README: &str = "README.md";
const INDEX: &str = "index.md";

/// Builds the pages and takes over every other file unchanged.
pub(super) fn files(repository: &Repository) -> Result<SiteFiles, SiteError> {
    let work = repository.root().join(WORK_FOLDER);
    let (book, built) = (work.join("source"), work.join("built"));
    guide::empty(&book)?;
    guide::empty(&built)?;
    for (name, path) in folder::files(&repository.root().join(BOOK))? {
        guide::copy(&path, &book.join(name))?;
    }

    let mut site = SiteFiles::new();
    let mut summary = String::from("# Summary\n\n");
    for (name, path) in folder::files(&repository.root().join(SOURCE))? {
        if page::has_extension(&name, "md") {
            let text = guide::read(&path)?.replace("\r\n", "\n");
            let name = page_name(&name);
            let _infallible = writeln!(summary, "- [{}]({name})", title(&text));
            let text = with_links_for_the_site(&text, &name);
            guide::write(&book.join("src").join(name), text.as_bytes())?;
        } else {
            let content = read_bytes(&path)?;
            if let Some(address) = schema_address(&name, &content)? {
                site.insert(address, content.clone());
            }
            site.insert(format!("spec/{name}"), content);
        }
    }
    guide::write(&book.join("src/SUMMARY.md"), summary.as_bytes())?;

    guide::run_book(repository, &book, &built, &[])?;
    let pages = folder::files(&built)?.into_iter();
    for (name, path) in pages.filter(|(name, _)| page::is_page(name) && !name.ends_with("toc.html"))
    {
        let html = page::with_appearance(&guide::read(&path)?, "en-GB");
        site.insert(format!("spec/{name}"), html.into_bytes());
    }
    Ok(site)
}

fn read_bytes(path: &PathBuf) -> Result<Vec<u8>, SiteError> {
    fs::read(path).map_err(|source| SiteError::File {
        path: path.clone(),
        source,
    })
}

/// The heading of a page as plain text for the summary.
fn title(text: &str) -> &str {
    let heading = text.lines().find_map(|line| line.strip_prefix("# "));
    heading.unwrap_or("Specification")
}

/// The page of a folder is its index on the site.
fn page_name(path: &str) -> String {
    path.strip_suffix(README)
        .map_or_else(|| path.to_owned(), |folder| format!("{folder}{INDEX}"))
}

/// The address of a schema on the site, which its `$id` names; other files have none.
fn schema_address(name: &str, content: &[u8]) -> Result<Option<String>, SiteError> {
    if !page::has_extension(name, "json") {
        return Ok(None);
    }
    let json: serde_json::Value =
        serde_json::from_slice(content).map_err(|source| SiteError::Json {
            name: name.to_owned(),
            source,
        })?;
    let id = json.get("$id").and_then(serde_json::Value::as_str);
    Ok(id.and_then(|id| id.strip_prefix(SITE)).map(str::to_owned))
}

/// Lets the links of the page `name` lead to pages of the site, or to the repository at the tag of
/// this version where they leave the specifications or name a folder, which the site does not list.
fn with_links_for_the_site(text: &str, name: &str) -> String {
    let mut parts = text.split("](");
    let mut result = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        result.push_str("](");
        match part.split_once(')') {
            Some((target, rest)) => {
                result.push_str(&link(target, name));
                result.push(')');
                result.push_str(rest);
            }
            None => result.push_str(part),
        }
    }
    result
}

fn link(target: &str, name: &str) -> String {
    if target.starts_with('#') || target.contains("://") {
        return target.to_owned();
    }
    let (path, anchor) = target
        .find('#')
        .map_or((target, ""), |start| target.split_at(start));
    let full = page::resolve(&format!("{SOURCE}/{name}"), path);
    let is_folder = path.ends_with('/');
    if Path::new(&full).starts_with(SOURCE) && !is_folder {
        format!("{}{anchor}", page_name(path))
    } else {
        format!("{FILES_ON_GITHUB}{VERSION}/{full}{anchor}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_lead_to_pages_or_to_the_repository() {
        let page = "depot/1/index.md";
        for (target, expected) in [
            ("#here", "#here"),
            ("https://example.org/a", "https://example.org/a"),
            ("fields.md#x", "fields.md#x"),
            ("../../README.md", "../../index.md"),
            ("openapi.json", "openapi.json"),
        ] {
            assert_eq!(link(target, page), expected);
        }
        let folder = format!("{FILES_ON_GITHUB}{VERSION}/docs/spec/depot/1/examples/");
        assert_eq!(link("examples/", page), folder);
        let outside = link("../../../adr/0029-x.md#rule", page);
        let expected = format!("{FILES_ON_GITHUB}{VERSION}/docs/adr/0029-x.md#rule");
        assert_eq!(outside, expected);
        let text = with_links_for_the_site("[a](b.md) and [c](../README.md#d).", page);
        assert_eq!(text, "[a](b.md) and [c](../index.md#d).");
    }

    #[test]
    fn a_schema_is_published_where_its_id_says() {
        let schema = br#"{"$id": "https://spurwerk.org/schemas/project/track-1.json"}"#;
        let address = schema_address("project/schemas/track-1.json", schema).unwrap();
        assert_eq!(address.as_deref(), Some("schemas/project/track-1.json"));
        assert_eq!(schema_address("a.json", b"{}").unwrap(), None);
        assert_eq!(schema_address("a.wit", b"$id").unwrap(), None);
        assert!(schema_address("a.json", b"{").is_err());
    }

    #[test]
    fn every_schema_of_the_repository_has_an_address_of_its_own() {
        let folder = Repository::of_this_crate().root().join(SOURCE);
        let mut addresses = std::collections::BTreeSet::new();
        for (name, path) in folder::files(&folder).unwrap() {
            let content = read_bytes(&path).unwrap();
            if let Some(address) = schema_address(&name, &content).unwrap() {
                assert!(
                    address.starts_with(super::super::merge::SCHEMAS),
                    "{address}"
                );
                assert!(addresses.insert(address), "{name}");
            }
        }
        assert!(!addresses.is_empty());
    }
}
