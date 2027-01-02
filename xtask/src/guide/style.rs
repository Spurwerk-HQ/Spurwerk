// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The design tokens and the typefaces of the app for the guide (ADR-0019 rule 2).

use std::fmt::Write as _;

use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;
use spwk_theme::api::Theme;
use spwk_theme::api::Typeface;
use spwk_theme::api::Weight;

/// The files of the typefaces that the guide uses, with their names.
pub(crate) const FONTS: [(&str, Typeface, Weight); 3] = [
    ("NotoSans-Regular.ttf", Typeface::Sans, Weight::Regular),
    ("NotoSans-SemiBold.ttf", Typeface::Sans, Weight::SemiBold),
    ("NotoSansMono-Regular.ttf", Typeface::Mono, Weight::Regular),
];

/// The tokens of `theme` as custom properties of a style sheet.
///
/// Lengths are relative to the font size of the browser, which stands for that of `type.body`.
pub(crate) fn style_sheet(theme: &Theme) -> String {
    let unit = theme.text_style(TextToken::Body).size.get();
    let faces = FONTS.map(|(file, face, weight)| {
        format!(
            "@font-face {{ font-family: \"{}\"; font-weight: {}; src: url(\"{file}\"); }}\n",
            family(face),
            number(weight)
        )
    });
    let mut style = faces.concat();
    style.push_str(":root {\n");
    let mut add = |name: &str, value: String| {
        // Writing into a string cannot fail.
        let _written = writeln!(style, "  --{}: {value};", name.replace('.', "-"));
    };
    for token in ColourToken::ALL {
        let colour = theme.colour(*token);
        let channels = [colour.red, colour.green, colour.blue, colour.alpha];
        let [red, green, blue, alpha] = channels.map(|channel| format!("{channel:02x}"));
        add(token.name(), format!("#{red}{green}{blue}{alpha}"));
    }
    for token in LengthToken::ALL {
        let length = theme.length(*token).get() / unit;
        add(token.name(), format!("{length}rem"));
    }
    for token in TextToken::ALL {
        let text = theme.text_style(*token);
        let (weight, size) = (number(text.weight), text.size.get() / unit);
        let line_height = text.line_height.get() / text.size.get();
        let family = family(text.face);
        let font = format!(
            "{weight} {size}rem/{line_height} \"{family}\", {}",
            fallback(text.face)
        );
        add(token.name(), font);
    }
    style.push_str("}\n");
    style
}

const fn family(face: Typeface) -> &'static str {
    match face {
        Typeface::Sans => "Noto Sans",
        Typeface::Mono => "Noto Sans Mono",
    }
}

const fn fallback(face: Typeface) -> &'static str {
    match face {
        Typeface::Sans => "sans-serif",
        Typeface::Mono => "monospace",
    }
}

const fn number(weight: Weight) -> u16 {
    match weight {
        Weight::Regular => 400,
        Weight::SemiBold => 600,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_token_becomes_a_property() {
        let theme = spwk_theme::api::default_theme().unwrap();
        let style = style_sheet(theme.theme());
        for line in [
            "  --surface-window: #17181aff;",
            "  --component-button-fill-rest: #26292dff;",
            "  --type-subtitle: 600 1.142857",
            "  --size-control: 2rem;",
            "@font-face { font-family: \"Noto Sans Mono\"; font-weight: 400;",
        ] {
            assert!(style.contains(line), "{line}\n{style}");
        }
        let names = ColourToken::ALL.iter().map(|token| token.name());
        for name in names.chain(LengthToken::ALL.iter().map(|token| token.name())) {
            let property = format!("--{}:", name.replace('.', "-"));
            assert!(style.contains(&property), "{property}");
        }
    }
}
