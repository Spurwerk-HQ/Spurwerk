// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading a theme pack: its manifest and its token files.

use std::collections::BTreeMap;
use std::ops::Range;
use std::time::Duration;

use serde::Deserialize;
use toml::Spanned;
use toml::de::DeTable;
use toml::de::DeValue;

use crate::colour::Colour;
use crate::error::ThemeError;
use crate::error::ThemeProblem;
use crate::limit::MAX_FILE_BYTES;
use crate::limit::MAX_TOKEN_FILES;
use crate::limit::MAX_VALUES;
use crate::setting;
use crate::setting::Palette;
use crate::setting::Settings;
use crate::token::ColourToken;
use crate::token::DurationToken;
use crate::token::EasingToken;
use crate::token::LengthToken;
use crate::token::PatternToken;
use crate::token::TextToken;
use crate::token::Token;
use crate::value::DashPattern;
use crate::value::Dip;
use crate::value::Easing;
use crate::value::TextStyle;

/// The version of the token set that this program knows.
const SCHEMA: u32 = 1;

const MANIFEST_NAME: &str = "theme.toml";
const PALETTE: &str = "palette";
const COMPONENT: &str = "component";

/// The texts of a theme pack, which can come from anyone.
#[derive(Clone, Copy, Debug)]
pub struct PackSource<'a> {
    /// The text of `theme.toml`.
    pub manifest: &'a str,
    /// The files that set tokens.
    pub token_files: &'a [TokenFile<'a>],
}

/// One file that sets tokens.
#[derive(Clone, Copy, Debug)]
pub struct TokenFile<'a> {
    /// The name that messages use.
    pub name: &'a str,
    /// The text, in TOML.
    pub text: &'a str,
}

/// What `theme.toml` says about a theme.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Manifest {
    /// Version of the token set the theme was written for.
    pub schema: u32,
    /// The theme's ID.
    pub id: String,
    /// The theme's own version.
    pub version: String,
    /// Names by language tag.
    pub name: BTreeMap<String, String>,
    /// ID of the theme that gives every value this one does not set.
    pub base: Option<String>,
    /// What the theme is made for.
    pub mode: Mode,
    /// Who made the theme.
    pub author: String,
    /// The licence as an SPDX expression.
    pub licence: String,
}

/// What a theme is made for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// Light surfaces.
    Light,
    /// Dark surfaces.
    Dark,
    /// Text with a contrast of at least 7:1.
    HighContrast,
}

/// A theme pack that was read: well formed, though not yet complete.
#[derive(Clone, Debug, PartialEq)]
pub struct Pack {
    manifest: Manifest,
    pub(crate) colours: Settings<ColourToken, Colour>,
    pub(crate) lengths: Settings<LengthToken, Dip>,
    pub(crate) text_styles: Settings<TextToken, TextStyle>,
    pub(crate) patterns: Settings<PatternToken, DashPattern>,
    pub(crate) durations: Settings<DurationToken, Duration>,
    pub(crate) easings: Settings<EasingToken, Easing>,
}

impl Pack {
    /// Reads a pack within fixed limits for size, count and depth.
    ///
    /// # Errors
    ///
    /// Returns [`ThemeError`] with file and line of the first problem.
    pub fn parse(source: &PackSource<'_>) -> Result<Self, ThemeError> {
        let manifest = parse_manifest(source.manifest)?;
        if source.token_files.len() > MAX_TOKEN_FILES {
            return Err(ThemeError::TooManyFiles);
        }
        let documents = source
            .token_files
            .iter()
            .map(Document::parse)
            .collect::<Result<Vec<_>, _>>()?;
        check_count(&documents)?;
        let palette = read_palette(&documents)?;
        let mut pack = Self {
            manifest,
            colours: Settings::default(),
            lengths: Settings::default(),
            text_styles: Settings::default(),
            patterns: Settings::default(),
            durations: Settings::default(),
            easings: Settings::default(),
        };

        for document in &documents {
            for entry in document.entries()? {
                if entry.group == PALETTE {
                    continue;
                }

                pack.set(&entry, &palette)
                    .map_err(|problem| document.error(entry.span, problem))?;
            }
        }
        Ok(pack)
    }

    /// What the pack says about itself.
    #[must_use]
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    fn set(&mut self, entry: &Entry<'_>, palette: &Palette) -> Result<(), ThemeProblem> {
        let name = entry.name();
        let value = entry.value;
        if let Some(token) = ColourToken::from_name(&name) {
            return self.colours.insert(token, setting::colour(value, palette)?);
        }
        if let Some(token) = LengthToken::from_name(&name) {
            let length = setting::reference_or(value, setting::length)?;
            return self.lengths.insert(token, length);
        }
        if let Some(token) = TextToken::from_name(&name) {
            let style = setting::reference_or(value, setting::text_style)?;
            return self.text_styles.insert(token, style);
        }
        if let Some(token) = PatternToken::from_name(&name) {
            let pattern = setting::reference_or(value, setting::dash_pattern)?;
            return self.patterns.insert(token, pattern);
        }
        if let Some(token) = DurationToken::from_name(&name) {
            let duration = setting::reference_or(value, setting::duration)?;
            return self.durations.insert(token, duration);
        }
        if let Some(token) = EasingToken::from_name(&name) {
            let easing = setting::reference_or(value, setting::easing)?;
            return self.easings.insert(token, easing);
        }
        Err(ThemeProblem::UnknownToken(name))
    }
}

/// One line that sets a value.
struct Entry<'a> {
    group: &'a str,
    /// The component whose part the value is for, in the group of component tokens.
    component: Option<&'a str>,
    key: &'a str,
    value: &'a DeValue<'a>,
    span: Range<usize>,
}

impl Entry<'_> {
    /// The full name of the token.
    fn name(&self) -> String {
        match self.component {
            Some(component) => format!("{}.{component}.{}", self.group, self.key),
            None => format!("{}.{}", self.group, self.key),
        }
    }
}

/// A token file whose TOML is sound.
struct Document<'a> {
    file: &'a TokenFile<'a>,
    table: DeTable<'a>,
}

impl<'a> Document<'a> {
    fn parse(file: &'a TokenFile<'a>) -> Result<Self, ThemeError> {
        check_size(file.name, file.text)?;
        let table = DeTable::parse(file.text)
            .map_err(|error| syntax_error(file.name, file.text, &error))?
            .into_inner();
        Ok(Self { file, table })
    }

    fn error(&self, span: Range<usize>, problem: ThemeProblem) -> ThemeError {
        error_at(self.file.name, self.file.text, span.start, problem)
    }

    /// Every value of the file with its group, or an error for a value outside a group.
    fn entries(&self) -> Result<Vec<Entry<'_>>, ThemeError> {
        let mut entries = Vec::new();
        for (group, content) in &self.table {
            let Some(roles) = content.get_ref().as_table() else {
                let problem = ThemeProblem::Value("a group of tokens, such as `[surface]`");
                return Err(self.error(group.span(), problem));
            };
            if group.get_ref() != COMPONENT {
                entries.extend(group_entries(group.get_ref(), None, roles));
                continue;
            }

            for (component, content) in roles {
                let Some(parts) = content.get_ref().as_table() else {
                    let problem = ThemeProblem::Value(
                        "the tokens of a component, such as `[component.button]`",
                    );
                    return Err(self.error(component.span(), problem));
                };
                entries.extend(group_entries(
                    group.get_ref(),
                    Some(component.get_ref()),
                    parts,
                ));
            }
        }
        Ok(entries)
    }
}

fn group_entries<'a>(
    group: &'a str,
    component: Option<&'a str>,
    values: &'a DeTable<'a>,
) -> impl Iterator<Item = Entry<'a>> {
    values.iter().map(move |(key, value)| Entry {
        group,
        component,
        key: key.get_ref(),
        value: value.get_ref(),
        span: key.span(),
    })
}

fn parse_manifest(text: &str) -> Result<Manifest, ThemeError> {
    check_size(MANIFEST_NAME, text)?;
    let manifest: Spanned<Manifest> =
        toml::from_str(text).map_err(|error| syntax_error(MANIFEST_NAME, text, &error))?;
    let manifest = manifest.into_inner();
    if manifest.schema == SCHEMA {
        Ok(manifest)
    } else {
        let problem = ThemeProblem::Value("a token set of schema 1");
        Err(error_at(MANIFEST_NAME, text, 0, problem))
    }
}

fn check_count(documents: &[Document<'_>]) -> Result<(), ThemeError> {
    let mut count = 0;
    for document in documents {
        let entries = document.entries()?;
        count += entries.len();
        if count > MAX_VALUES {
            return Err(document.error(0..0, ThemeProblem::TooManyValues));
        }
    }
    Ok(())
}

fn read_palette(documents: &[Document<'_>]) -> Result<Palette, ThemeError> {
    let mut palette = Palette::new();
    for document in documents {
        for entry in document.entries()? {
            if entry.group != PALETTE {
                continue;
            }
            let colour = setting::raw_colour(entry.value)
                .map_err(|problem| document.error(entry.span.clone(), problem))?;
            if palette.insert(entry.key.to_owned(), colour).is_some() {
                let problem = ThemeProblem::Duplicate(format!("{PALETTE}.{}", entry.key));
                return Err(document.error(entry.span, problem));
            }
        }
    }
    Ok(palette)
}

fn check_size(file: &str, text: &str) -> Result<(), ThemeError> {
    if text.len() <= MAX_FILE_BYTES {
        return Ok(());
    }
    Err(ThemeError::At {
        file: file.to_owned(),
        line: 1,
        problem: ThemeProblem::FileTooLarge,
    })
}

fn syntax_error(file: &str, text: &str, error: &toml::de::Error) -> ThemeError {
    let offset = error.span().map_or(0, |span| span.start);
    let problem = ThemeProblem::Syntax(error.message().to_owned());
    error_at(file, text, offset, problem)
}

fn error_at(file: &str, text: &str, offset: usize, problem: ThemeProblem) -> ThemeError {
    let before = text.bytes().take(offset);
    ThemeError::At {
        file: file.to_owned(),
        line: 1 + before.filter(|byte| *byte == b'\n').count(),
        problem,
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use super::*;

    const MANIFEST: &str = "schema = 1\nid = \"test\"\nversion = \"1.0.0\"\nmode = \"dark\"\n\
        author = \"Someone\"\nlicence = \"MIT\"\n[name]\nen-GB = \"Test\"\n";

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
        let link = pack.colours.resolve(ColourToken::TextLink);
        assert_eq!(link, Ok(Colour::opaque(1, 2, 3)));
    }

    #[test]
    fn reads_the_tokens_of_a_component() {
        let pack =
            parse("[component.menu]\nfill = \"surface.raised\"\n[surface]\nraised = \"#010203\"")
                .unwrap();
        let fill = pack.colours.resolve(ColourToken::MenuFill);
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
            pack.colours.resolve(ColourToken::TextLink),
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
        assert_eq!(pack.lengths.resolve(LengthToken::Space1), Ok(Dip::new(4.0)));
        assert_eq!(
            pack.lengths.resolve(LengthToken::StrokeIcon),
            Ok(Dip::new(1.5))
        );
        let pattern = pack.patterns.resolve(PatternToken::Dash).unwrap();
        assert_eq!((pattern.dash, pattern.gap), (Dip::new(9.0), Dip::new(6.0)));
        let body = pack.text_styles.resolve(TextToken::Body).unwrap();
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
        assert!(matches!(problem(&deep), (2, ThemeProblem::Syntax(_))));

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

    #[test]
    fn refuses_a_manifest_it_does_not_know() {
        let manifests = [
            MANIFEST.replace("schema = 1", "schema = 2"),
            MANIFEST.replace("id = \"test\"\n", ""),
            MANIFEST.replace("[name]", "script = \"x\"\n[name]"),
        ];
        for manifest in &manifests {
            let source = PackSource {
                manifest,
                token_files: &[],
            };
            assert!(Pack::parse(&source).is_err(), "{manifest}");
        }
    }
}
