// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files with which an author begins a theme (ADR-0010 rules 8 and 12).

use std::borrow::Cow;

use crate::dark;
use crate::manifest::MANIFEST_NAME;

const MANIFEST: &str = include_str!("../template/theme.toml");
const HEAD: &str = include_str!("../template/head.toml");
/// The group of the raw colours, whose names each theme chooses.
const PALETTE: &str = "[palette]";

/// One file of a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateFile {
    /// The name in the folder of the theme.
    pub name: &'static str,
    /// The text.
    pub text: Cow<'static, str>,
}

/// A theme that sets nothing yet: a manifest to fill in, every token with its comment and without a
/// value, and the texts of the licences.
#[must_use]
pub fn template() -> Vec<TemplateFile> {
    let fixed = [
        (MANIFEST_NAME, MANIFEST),
        (
            "LICENSE-MIT",
            include_str!("../../../docs/spec/LICENSE-MIT"),
        ),
        (
            "LICENSE-APACHE",
            include_str!("../../../docs/spec/LICENSE-APACHE"),
        ),
    ];
    let fixed = fixed.map(|(name, text)| TemplateFile {
        name,
        text: Cow::Borrowed(text),
    });
    let tokens = dark::TOKEN_FILES.iter().map(|file| TemplateFile {
        name: file.name,
        text: Cow::Owned(without_values(file.text)),
    });
    fixed.into_iter().chain(tokens).collect()
}

/// The token file `text` of the default theme with every token commented out and without its value.
fn without_values(text: &str) -> String {
    let mut lines: Vec<Cow<'_, str>> = vec![Cow::Borrowed(HEAD.trim_end())];
    let mut is_in_palette = false;
    for line in text.lines().skip_while(|line| line.starts_with('#')) {
        if line.starts_with('[') {
            is_in_palette = line == PALETTE;
        }
        if is_in_palette {
            continue;
        }
        lines.push(match line.split_once(" = ") {
            Some((token, _)) if !line.starts_with('#') => Cow::Owned(format!("#{token} = ")),
            _ => Cow::Borrowed(line),
        });
    }
    lines.push(Cow::Borrowed(""));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::check;
    use crate::installed::default_theme;
    use crate::pack::PackSource;
    use crate::token::ColourToken;
    use crate::token::DurationToken;
    use crate::token::EasingToken;
    use crate::token::LengthToken;
    use crate::token::PatternToken;
    use crate::token::TextToken;
    use crate::token_file::TokenFile;

    fn token_files(template: &[TemplateFile]) -> Vec<TokenFile<'_>> {
        let files = template
            .iter()
            .filter(|file| file.name != MANIFEST_NAME && !file.name.starts_with("LICENSE"));
        files
            .map(|file| TokenFile {
                name: file.name,
                text: &file.text,
            })
            .collect()
    }

    /// The tokens of `text` that are commented out, each with the comment above it.
    fn offered(text: &str) -> Vec<(String, bool)> {
        let mut group = "";
        let mut above = "";
        let mut tokens = Vec::new();
        for line in text.lines() {
            if let Some(name) = line.strip_prefix('[') {
                group = name.trim_end_matches(']');
            } else if let Some(token) = line.strip_suffix(" = ")
                && let Some(token) = token.strip_prefix('#')
            {
                tokens.push((format!("{group}.{token}"), above.starts_with("# ")));
            }
            above = line;
        }
        tokens
    }

    #[test]
    fn it_is_a_theme_as_it_is() {
        let template = template();
        let dark = default_theme().unwrap();
        let source = PackSource {
            manifest: MANIFEST,
            token_files: &token_files(&template),
        };
        let check = check(&source, &dark, &[], &[]);
        assert_eq!(check.findings, []);
        assert_eq!(check.theme.unwrap().theme(), dark.theme());
    }

    #[test]
    fn it_offers_every_token_with_its_comment_and_without_a_value() {
        let template = template();
        let files = token_files(&template);
        let offered: Vec<_> = files.iter().flat_map(|file| offered(file.text)).collect();
        assert!(offered.iter().all(|(_, has_comment)| *has_comment));
        let mut names: Vec<_> = offered.iter().map(|(name, _)| name.as_str()).collect();
        let mut all: Vec<&str> = Vec::new();
        all.extend(ColourToken::ALL.iter().map(|token| token.name()));
        all.extend(LengthToken::ALL.iter().map(|token| token.name()));
        all.extend(TextToken::ALL.iter().map(|token| token.name()));
        all.extend(PatternToken::ALL.iter().map(|token| token.name()));
        all.extend(DurationToken::ALL.iter().map(|token| token.name()));
        all.extend(EasingToken::ALL.iter().map(|token| token.name()));
        names.sort_unstable();
        all.sort_unstable();
        assert_eq!(names, all);
        for file in files {
            let tokens = file.text.lines().filter(|line| line.contains(" = "));
            let mut values = tokens.filter(|line| !line.ends_with(" = "));
            assert_eq!(values.find(|line| !line.starts_with("# ")), None);
        }
    }

    #[test]
    fn it_carries_its_licence() {
        for file in template() {
            let has_licence = file.name.starts_with("LICENSE")
                || file
                    .text
                    .contains("SPDX-License-Identifier: MIT OR Apache-2.0");
            assert!(has_licence, "{}", file.name);
            assert!(!file.text.contains("GPL"), "{}", file.name);
        }
    }
}
