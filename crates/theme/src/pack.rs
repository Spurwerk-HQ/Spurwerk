// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading a theme pack: its manifest and its token files.

use std::collections::BTreeMap;

use spwk_shared_kernel::api::BoundedList;

use crate::alias;
use crate::alias::ALIASES;
use crate::alias::Alias;
use crate::alias::FormerName;
use crate::alias::Present;
use crate::error;
use crate::error::ThemeError;
use crate::error::ThemeProblem;
use crate::limit::MAX_PROBLEMS;
use crate::limit::MAX_TOKEN_FILES;
use crate::limit::MAX_VALUES;
use crate::manifest;
use crate::manifest::Manifest;
use crate::setting;
use crate::setting::Palette;
use crate::token_file::Document;
use crate::token_file::Entry;
use crate::token_file::ThemePlace;
use crate::token_file::TokenFile;
use crate::token_settings::TokenSettings;

const PALETTE: &str = "palette";

/// The texts of a theme pack, which can come from anyone.
#[derive(Clone, Copy, Debug)]
pub struct PackSource<'a> {
    /// The text of `theme.toml`.
    pub manifest: &'a str,
    /// The files that set tokens.
    pub token_files: &'a [TokenFile<'a>],
}

/// A theme pack that was read: well formed, though not yet complete.
#[derive(Clone, Debug, PartialEq)]
pub struct Pack {
    manifest: Manifest,
    settings: TokenSettings,
}

impl Pack {
    /// Reads a pack within fixed limits for size, count and depth.
    ///
    /// # Errors
    ///
    /// Returns [`ThemeError`] with file and line of the first problem.
    pub fn parse(source: &PackSource<'_>) -> Result<Self, ThemeError> {
        let reading = Reading::of(source)?;
        match reading.problems.into_items().into_iter().next() {
            Some(problem) => Err(problem),
            None => Ok(reading.pack),
        }
    }

    /// What the pack says about itself.
    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub(crate) fn into_parts(self) -> (Manifest, TokenSettings) {
        (self.manifest, self.settings)
    }
}

/// A pack as far as it can be read.
pub(crate) struct Reading {
    pub(crate) pack: Pack,
    /// What is wrong with it, by file and line.
    pub(crate) problems: BoundedList<ThemeError>,
    /// Where each token of the pack is set.
    pub(crate) places: BTreeMap<String, ThemePlace>,
    /// The former names of tokens that it uses.
    pub(crate) former_names: Vec<FormerName>,
}

impl Reading {
    /// Reads as much of a pack as its problems allow.
    ///
    /// # Errors
    ///
    /// Returns [`ThemeError`] for a wrong manifest and for more files or values than allowed.
    pub(crate) fn of(source: &PackSource<'_>) -> Result<Self, ThemeError> {
        Self::with_aliases(source, ALIASES)
    }

    /// Reads a pack in which tokens may have the former names of `aliases`.
    fn with_aliases(source: &PackSource<'_>, aliases: &[Alias]) -> Result<Self, ThemeError> {
        let manifest = manifest::parse(source.manifest)?;
        if source.token_files.len() > MAX_TOKEN_FILES {
            return Err(ThemeError::TooManyFiles);
        }
        let mut problems = BoundedList::new(MAX_PROBLEMS);
        let mut documents = Vec::new();
        for file in source.token_files {
            match Document::parse(file) {
                Ok(document) => documents.push(document),
                Err(problem) => problems.push(problem),
            }
        }
        let entries: Vec<_> = documents
            .iter()
            .flat_map(|document| document.entries(&mut problems))
            .collect();
        if let Some(entry) = entries.get(MAX_VALUES) {
            return Err(entry.error(ThemeProblem::TooManyValues));
        }

        let palette = read_palette(&entries, &mut problems);
        let mut settings = TokenSettings::default();
        let mut places = BTreeMap::new();
        let mut former_names = Vec::new();
        for entry in entries.iter().filter(|entry| entry.group != PALETTE) {
            let Present { name, value } = alias::present(entry, aliases, &mut former_names);
            match settings.set(&name, &value, &palette) {
                Ok(()) => {
                    places.insert(name, entry.place());
                }
                Err(problem) => problems.push(entry.error(problem)),
            }
        }
        problems.sort_by_key(|problem| place_of(problem, source.token_files));
        Ok(Self {
            pack: Pack { manifest, settings },
            problems,
            places,
            former_names,
        })
    }
}

/// The number of the file and the line of a problem, for the order in which an author meets them.
fn place_of(problem: &ThemeError, files: &[TokenFile<'_>]) -> Option<(usize, usize)> {
    let ThemeError::At { file, line, .. } = problem else {
        return None;
    };
    let index = files
        .iter()
        .position(|one| error::quoted_name(one.name) == *file)?;
    Some((index, *line))
}

fn read_palette(entries: &[Entry<'_>], problems: &mut BoundedList<ThemeError>) -> Palette {
    let mut palette = Palette::new();
    for entry in entries.iter().filter(|entry| entry.group == PALETTE) {
        match setting::raw_colour(entry.value) {
            Ok(colour) => {
                if palette.insert(entry.key.to_owned(), colour).is_some() {
                    let name = error::quoted_name(&entry.name());
                    problems.push(entry.error(ThemeProblem::Duplicate(name)));
                }
            }
            Err(problem) => problems.push(entry.error(problem)),
        }
    }
    palette
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use spwk_shared_kernel::api::MAX_TOML_DEPTH;
    use spwk_shared_kernel::api::is_plain_line;

    use super::*;
    use crate::colour::Colour;
    use crate::limit::MAX_FILE_BYTES;
    use crate::test_pack::MANIFEST;
    use crate::token::ColourToken;
    use crate::token::LengthToken;
    use crate::token::PatternToken;
    use crate::token::TextToken;
    use crate::value::Dip;

    fn parse(text: &str) -> Result<Pack, ThemeError> {
        Pack::parse(&PackSource {
            manifest: MANIFEST,
            token_files: &[TokenFile {
                name: "a.toml",
                text,
            }],
        })
    }

    fn problem(text: &str) -> (usize, ThemeProblem) {
        match parse(text) {
            Err(ThemeError::At { line, problem, .. }) => (line, problem),
            other => panic!("expected a problem with a line, got {other:?}"),
        }
    }

    #[test]
    fn follows_references_through_the_palette_and_other_tokens() {
        let pack = parse(
            "[text]\nlink = \"text.primary\"\nprimary = \"palette.ink\"\n[palette]\nink = \"#010203\"",
        )
        .unwrap();
        let link = pack.settings.colours.resolve(ColourToken::TextLink);
        assert_eq!(link, Ok(Colour::opaque(1, 2, 3)));
    }

    #[test]
    fn a_token_still_works_under_its_former_name() {
        const RENAMED: &[Alias] = &[Alias {
            former: "text.normal",
            present: "text.primary",
        }];
        let read = |text| {
            let source = PackSource {
                manifest: MANIFEST,
                token_files: &[TokenFile {
                    name: "a.toml",
                    text,
                }],
            };
            Reading::with_aliases(&source, RENAMED).unwrap()
        };
        let reading = read("[text]\nlink = \"text.normal\"\nnormal = \"#010203\"\n");
        assert_eq!(reading.problems.items(), []);
        let link = reading.pack.settings.colours.resolve(ColourToken::TextLink);
        assert_eq!(link, Ok(Colour::opaque(1, 2, 3)));
        let name = |line| FormerName {
            former: "text.normal",
            present: "text.primary",
            place: ThemePlace {
                file: "a.toml".to_owned(),
                line,
            },
        };
        assert_eq!(reading.former_names, [name(2), name(3)]);
        assert_eq!(reading.places["text.primary"].line, 3);

        let both = read("[text]\nnormal = \"#010203\"\nprimary = \"#010203\"\n");
        assert_eq!(both.problems.items().len(), 1, "the token is set twice");
    }

    #[test]
    fn every_alias_leads_to_a_token() {
        for alias in ALIASES {
            let set = |name: &str| {
                let mut settings = TokenSettings::default();
                let value = toml::de::DeValue::Boolean(true);
                settings.set(name, &value, &Palette::new())
            };
            let is_unknown = |name| matches!(set(name), Err(ThemeProblem::UnknownToken(_)));
            assert!(is_unknown(alias.former), "{alias:?}");
            assert!(!is_unknown(alias.present), "{alias:?}");
        }
    }

    #[test]
    fn reads_the_tokens_of_a_component() {
        let pack =
            parse("[component.menu]\nfill = \"surface.raised\"\n[surface]\nraised = \"#010203\"")
                .unwrap();
        let fill = pack.settings.colours.resolve(ColourToken::MenuFill);
        assert_eq!(fill, Ok(Colour::opaque(1, 2, 3)));
        assert_eq!(
            problem("[component.menu]\nfil = \"#010203\""),
            (
                2,
                ThemeProblem::UnknownToken("component.menu.fil".to_owned())
            )
        );
        assert!(matches!(
            problem("[component]\nmenu = 1"),
            (2, ThemeProblem::Value(_))
        ));
    }

    #[test]
    fn stops_at_a_circle_of_references() {
        let pack = parse("[text]\nlink = \"text.primary\"\nprimary = \"text.link\"").unwrap();
        assert_eq!(
            pack.settings.colours.resolve(ColourToken::TextLink),
            Err(ThemeError::ReferenceDepth { token: "text.link" })
        );
    }

    #[test]
    fn reads_every_kind_of_value() {
        let pack = parse(
            "[space]\n1 = 4\n[stroke]\nicon = 1.5\n[pattern]\ndash = [9, 6]\n[type]\n\
             body = { face = \"sans\", weight = 400, size = 14, line-height = 20 }",
        )
        .unwrap();
        assert_eq!(
            pack.settings.lengths.resolve(LengthToken::Space1),
            Ok(Dip::new(4.0))
        );
        assert_eq!(
            pack.settings.lengths.resolve(LengthToken::StrokeIcon),
            Ok(Dip::new(1.5))
        );
        let pattern = pack.settings.patterns.resolve(PatternToken::Dash).unwrap();
        assert_eq!((pattern.dash, pattern.gap), (Dip::new(9.0), Dip::new(6.0)));
        let body = pack.settings.text_styles.resolve(TextToken::Body).unwrap();
        assert_eq!(
            (body.size, body.line_height),
            (Dip::new(14.0), Dip::new(20.0))
        );
    }

    #[test]
    fn names_the_line_of_a_problem() {
        assert_eq!(
            problem("[surface]\n\nwindos = \"#000000\""),
            (3, ThemeProblem::UnknownToken("surface.windos".to_owned()))
        );
        assert_eq!(
            problem("[text]\nlink = \"palette.ink\""),
            (2, ThemeProblem::UnknownReference("palette.ink".to_owned()))
        );
        assert_eq!(
            problem("[text]\nlink = \"space.1\""),
            (2, ThemeProblem::UnknownReference("space.1".to_owned()))
        );
        assert!(matches!(
            problem("[text]\nlink = "),
            (2, ThemeProblem::Syntax(_))
        ));
        assert!(matches!(problem("text = 1"), (1, ThemeProblem::Value(_))));
    }

    #[test]
    fn a_message_quotes_a_name_with_escapes_and_cut() {
        let long = "x".repeat(MAX_FILE_BYTES / 2);
        for name in ["\\u001b[2J\\u202e", &long] {
            for text in [
                format!("[surface]\n\"{name}\" = 1"),
                format!("[text]\nlink = \"{name}\""),
                format!("[palette]\n\"{name}\" = \"#000000\"\n\"{name}\" = \"#000000\""),
            ] {
                let error = parse(&text).unwrap_err().to_string();
                assert!(is_plain_line(&error, 300), "{}", error.escape_debug());
            }
        }
    }

    #[test]
    fn refuses_values_of_the_wrong_form() {
        let wrong = [
            "[text]\nlink = 5",
            "[text]\nlink = \"#12345\"",
            "[palette]\nink = \"text.link\"",
            "[space]\n1 = -4",
            "[space]\n1 = 1001",
            "[space]\n1 = nan",
            "[space]\n1 = \"#000000\"",
            "[delay]\ntoast = 10001",
            "[delay]\ntoast = -1",
            "[delay]\ntoast = 0.5",
            "[easing]\nenter = [0, 0, 1]",
            "[easing]\nenter = [0, 0, 1, 1, 1]",
            "[easing]\nenter = [0, 0, 1, 1.5]",
            "[pattern]\ndash = [9]",
            "[pattern]\ndash = [9, 0]",
            "[pattern]\ndash = [9, 6, 3]",
            "[type]\nbody = { face = \"serif\", weight = 400, size = 14, line-height = 20 }",
            "[type]\nbody = { face = \"sans\", weight = 500, size = 14, line-height = 20 }",
            "[type]\nbody = { face = \"sans\", weight = 400, size = 11, line-height = 20 }",
            "[type]\nbody = { face = \"sans\", weight = 400, size = 14, line-height = 13 }",
            "[type]\nbody = { face = \"sans\", weight = 400, size = 14 }",
        ];
        for text in wrong {
            assert!(
                matches!(problem(text), (2, ThemeProblem::Value(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn refuses_a_token_set_twice() {
        let token_files = ["a.toml", "b.toml"].map(|name| TokenFile {
            name,
            text: "[space]\n1 = 4",
        });
        let result = Pack::parse(&PackSource {
            manifest: MANIFEST,
            token_files: &token_files,
        });
        assert_eq!(
            result,
            Err(ThemeError::At {
                file: "b.toml".to_owned(),
                line: 2,
                problem: ThemeProblem::Duplicate("space.1".to_owned()),
            })
        );
    }

    #[test]
    fn refuses_more_than_the_limits_allow() {
        let too_large = "#".repeat(MAX_FILE_BYTES + 1);
        assert_eq!(problem(&too_large), (1, ThemeProblem::FileTooLarge));

        let mut entries = "[palette]\n".to_owned();
        for number in 0..=MAX_VALUES {
            writeln!(entries, "c{number} = \"#000000\"").unwrap();
        }
        assert_eq!(problem(&entries).1, ThemeProblem::TooManyValues);

        let deep = format!("[text]\nlink = {}", "[".repeat(1000));
        assert_eq!(problem(&deep), (2, ThemeProblem::TooDeep));
        let dotted = format!("[text]\n{}link = 1", "a.".repeat(MAX_TOML_DEPTH));
        assert_eq!(problem(&dotted), (2, ThemeProblem::TooDeep));

        let files = [TokenFile {
            name: "a",
            text: "",
        }; MAX_TOKEN_FILES + 1];
        let source = PackSource {
            manifest: MANIFEST,
            token_files: &files,
        };
        assert_eq!(Pack::parse(&source), Err(ThemeError::TooManyFiles));
    }
}
