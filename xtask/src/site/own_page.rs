// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The pages that belong to the site itself, in English and German.

use crate::guide::page;
use crate::release_version::ReleaseVersion;
use crate::repository::Repository;
use crate::repository::RepositoryError;
use crate::site::merge::SiteFiles;

const SOURCE: &str = "docs/site";
const PAGES: [&str; 4] = ["index", "legal-notice", "privacy", "release-key"];
const KEY: &str = "release-keys/cosign.pub";

/// A language of the pages.
#[derive(Clone, Copy, Debug)]
struct Language {
    /// The name of its folder in the source.
    source: &'static str,
    /// Its folder on the site.
    folder: &'static str,
    /// The way from its folder to the root of the site.
    root: &'static str,
}

const LANGUAGES: [Language; 2] = [
    Language {
        source: "en-GB",
        folder: "",
        root: "",
    },
    Language {
        source: "de",
        folder: "de/",
        root: "../",
    },
];

/// Who answers for the site: a name and a postal address, one line each.
#[derive(Clone, Copy, Debug)]
pub(super) struct Publisher<'a>(&'a str);

impl<'a> Publisher<'a> {
    /// The shortest entry has a name, a street and a town.
    const MIN_LINES: usize = 3;

    /// Accepts a name and an address of at least three lines.
    pub(super) fn parse(text: &'a str) -> Option<Self> {
        let lines = text.lines().filter(|line| !line.trim().is_empty());
        (lines.count() >= Self::MIN_LINES).then_some(Self(text))
    }

    fn html(self) -> String {
        let lines = self.0.lines().map(str::trim);
        let lines: Vec<_> = lines.filter(|line| !line.is_empty()).map(escaped).collect();
        lines.join("<br>\n")
    }
}

/// Every page for a site with `releases`.
pub(super) fn files(
    repository: &Repository,
    publisher: Publisher<'_>,
    releases: &[ReleaseVersion],
) -> Result<SiteFiles, RepositoryError> {
    let key = escaped(repository.read(KEY)?.trim());
    let publisher = publisher.html();
    let mut site = SiteFiles::new();
    for language in LANGUAGES {
        let read = |name: &str| {
            let text = repository.read(&format!("{SOURCE}/{}/{name}.html", language.source));
            text.map(|text| text.replace("\r\n", "\n"))
        };
        let releases = if releases.is_empty() {
            read("no-release")?
        } else {
            read("releases")?.replace("@GUIDES@", &guides(releases, language))
        };
        let frame = page::with_appearance(&read("frame")?, language.source);
        for page in PAGES {
            let content = read(page)?
                .replace("@RELEASES@", releases.trim_end())
                .replace("@KEY@", &key)
                .replace("@PUBLISHER@", &publisher);
            let name = format!("{page}.html");
            let text = frame
                .replace("@TITLE@", title(&content))
                .replace("@PAGE@", &name)
                .replace("@CONTENT@", content.trim_end())
                .replace("@ROOT@", language.root);
            site.insert(format!("{}{name}", language.folder), text.into_bytes());
        }
    }
    Ok(site)
}

/// A link to the guide of every release, the latest first.
fn guides(releases: &[ReleaseVersion], language: Language) -> String {
    let mut releases = releases.to_vec();
    releases.sort_by(|one, other| other.cmp(one));
    let links = releases.iter().map(|version| {
        format!(
            "<li><a href=\"@ROOT@guide/{version}/{}/index.html\">Spurwerk {version}</a></li>",
            language.source
        )
    });
    links.collect::<Vec<_>>().join("\n")
}

/// The text of the first heading.
fn title(page: &str) -> &str {
    let heading = page.split_once("<h1>").map_or(page, |(_, rest)| rest);
    heading
        .split_once("</h1>")
        .map_or(heading, |(title, _)| title)
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Example & Sons\nExample Street 1\n12345 Example Town\n";

    fn site(releases: &[&str]) -> SiteFiles {
        let releases = releases.iter();
        let releases: Option<Vec<_>> = releases.map(|text| ReleaseVersion::parse(text)).collect();
        let publisher = Publisher::parse(EXAMPLE).unwrap();
        files(&Repository::of_this_crate(), publisher, &releases.unwrap()).unwrap()
    }

    fn text<'a>(site: &'a SiteFiles, path: &str) -> &'a str {
        str::from_utf8(&site[path]).unwrap()
    }

    #[test]
    fn every_page_is_there_in_both_languages_and_no_mark_is_left() {
        for releases in [&[][..], &["1.0.0"][..]] {
            let site = site(releases);
            assert_eq!(site.len(), PAGES.len() * LANGUAGES.len());
            for path in site.keys() {
                let page = text(&site, path);
                let mut marks = page.split('@').skip(1).step_by(2);
                let is_mark = |text: &str| text.chars().all(|one| one.is_ascii_uppercase());
                assert!(!marks.any(is_mark), "{path}");
            }
        }
    }

    #[test]
    fn every_page_has_one_localised_form_without_scripting() {
        let pages = site(&[]);
        for path in pages.keys() {
            let html = text(&pages, path);
            let name = if path.starts_with("de/") {
                "Darstellung"
            } else {
                "Appearance"
            };
            assert!(
                html.contains(&format!("<summary>{name}</summary>")),
                "{path}"
            );
            assert_eq!(html.matches("name=\"scheme\"").count(), 5, "{path}");
            assert_eq!(html.matches("name=\"print\"").count(), 4, "{path}");
            assert_eq!(html.matches("name=\"density\"").count(), 4, "{path}");
            assert_eq!(html.matches("name=\"orientation\"").count(), 2, "{path}");
            for choice in ["light", "dark", "light-contrast", "dark-contrast"] {
                let key = format!("name=\"print\" value=\"{choice}\"");
                assert!(html.contains(&key), "{path}: {choice}");
            }
            assert!(
                html.contains("name=\"print\" value=\"light\" checked"),
                "{path}"
            );
            assert!(
                html.contains("name=\"orientation\" value=\"portrait\" checked"),
                "{path}"
            );
        }
    }

    #[test]
    fn the_legal_notice_names_the_publisher_without_becoming_html() {
        let site = site(&[]);
        for path in ["legal-notice.html", "de/legal-notice.html", "privacy.html"] {
            let expected = "Example &amp; Sons<br>\nExample Street 1<br>\n12345 Example Town";
            assert!(text(&site, path).contains(expected), "{path}");
        }
    }

    #[test]
    fn a_publisher_without_an_address_is_refused() {
        assert!(Publisher::parse("").is_none());
        assert!(Publisher::parse("Someone\n\n \n").is_none());
    }

    #[test]
    fn the_latest_guide_comes_first() {
        let site = site(&["1.0.0-alpha.2", "1.0.0-alpha.10"]);
        let page = text(&site, "de/index.html");
        let place = |version| {
            let link = format!("href=\"../guide/{version}/de/index.html\"");
            page.find(&link).unwrap()
        };
        assert!(place("1.0.0-alpha.10") < place("1.0.0-alpha.2"));
    }

    #[test]
    fn the_key_on_the_site_is_the_one_of_the_repository() {
        let key = Repository::of_this_crate().read(KEY).unwrap();
        assert!(text(&site(&[]), "release-key.html").contains(key.trim()));
    }
}
