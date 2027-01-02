// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files with which an author begins a theme (ADR-0010 rules 8 and 12).

use std::borrow::Cow;

use crate::dark;
use crate::manifest::MANIFEST_NAME;

const HEAD: &str = include_str!("../template/profile.theme.toml");
const GROUP: &str = "[extensions.\"org.spurwerk.spurwerk\".data.tokens.";

/// One file of a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateFile {
    /// The name in the folder of the theme.
    pub name: &'static str,
    /// The text.
    pub text: Cow<'static, str>,
}

/// A single portable profile with all available tokens commented out, plus both licence texts.
#[must_use]
pub fn template() -> Vec<TemplateFile> {
    let source = dark::SOURCE
        .lines()
        .skip_while(|line| !line.starts_with(GROUP) || line.ends_with(".palette]"));
    let mut profile = HEAD.to_owned();
    profile.push('\n');
    for line in source {
        if !line.starts_with('#')
            && let Some((name, _)) = line.split_once(" = ")
        {
            profile.push('#');
            profile.push_str(name);
            profile.push_str(" = ");
        } else {
            profile.push_str(line);
        }
        profile.push('\n');
    }
    vec![
        TemplateFile {
            name: MANIFEST_NAME,
            text: Cow::Owned(profile),
        },
        TemplateFile {
            name: "LICENSE-MIT",
            text: Cow::Borrowed(include_str!("../../../docs/spec/LICENSE-MIT")),
        },
        TemplateFile {
            name: "LICENSE-APACHE",
            text: Cow::Borrowed(include_str!("../../../docs/spec/LICENSE-APACHE")),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::check;
    use crate::installed::default_theme;
    use crate::token::ColourToken;
    use crate::token::DurationToken;
    use crate::token::EasingToken;
    use crate::token::LengthToken;
    use crate::token::PatternToken;
    use crate::token::TextToken;

    /// The tokens of `text` that are commented out, each with the comment above it.
    fn offered(text: &str) -> Vec<(String, bool)> {
        let mut group = "";
        let mut above = "";
        let mut tokens = Vec::new();
        for line in text.lines() {
            if let Some(name) = line.strip_prefix(GROUP) {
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
        let [profile, mit, apache] = &template[..] else {
            panic!("expected a profile and two licences")
        };
        assert_eq!(
            [profile.name, mit.name, apache.name],
            [MANIFEST_NAME, "LICENSE-MIT", "LICENSE-APACHE"]
        );
        assert!(!mit.text.is_empty() && !apache.text.is_empty());
        let check = check(&profile.text, &dark, &[], &[]);
        assert_eq!(check.findings, []);
        assert_eq!(check.theme.unwrap().theme(), dark.theme());
    }

    #[test]
    fn it_offers_every_token_with_its_comment_and_without_a_value() {
        let template = template();
        let profile = &template[0].text;
        let offered = offered(profile);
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
        let tokens = profile.lines().skip_while(|line| !line.starts_with(GROUP));
        assert!(
            !tokens
                .filter(|line| !line.starts_with('#'))
                .any(|line| line.contains('='))
        );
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
