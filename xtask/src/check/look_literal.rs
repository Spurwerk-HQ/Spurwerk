// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Colours, sizes and fonts that code outside the `theme` crate writes itself (ADR-0010 rule 1).

use crate::finding::Finding;

/// Calls that set a colour, a size or a font, and that must not get a number written in place.
const CALLS: [&str; 22] = [
    "Color32::from_rgb",
    "Color32::from_rgb_additive",
    "Color32::from_rgba_premultiplied",
    "Color32::from_rgba_unmultiplied",
    "Color32::from_gray",
    "Color32::from_black_alpha",
    "Color32::from_white_alpha",
    "Colour::opaque",
    "Rgba::from_rgb",
    "Rgba::from_gray",
    "FontId::new",
    "FontId::proportional",
    "FontId::monospace",
    "Stroke::new",
    "Margin::same",
    "Margin::symmetric",
    "CornerRadius::same",
    "Vec2::new",
    "Vec2::splat",
    "Dip::new",
    "add_space",
    ".size",
];

/// Names that are a colour or a font of their own.
const NAMES: [&str; 3] = ["hex_color!", "Colour::from_hex", "FontFamily::Name(\""];

/// Colours that stand for the absence of one.
const NO_COLOUR: [&str; 2] = ["TRANSPARENT", "PLACEHOLDER"];

const TEST_MODULE: &str = "#[cfg(test)]";

/// Finds every line of a Rust file, its tests aside, that writes a value a token has to give.
pub(crate) fn check(file: &str, text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (code, line) in text.lines().zip(1..) {
        let code = code.trim_start();
        if code == TEST_MODULE {
            break;
        }
        if code.starts_with("//") {
            continue;
        }
        if let Some(literal) = literal(code) {
            findings.push(Finding {
                file: file.to_owned(),
                line,
                message: format!("`{literal}` is a value that a design token has to give"),
            });
        }
    }
    findings
}

fn literal(code: &str) -> Option<&'static str> {
    let call = CALLS.iter().find(|call| gets_a_number(code, call));
    let name = NAMES.iter().find(|name| code.contains(**name));
    call.or(name)
        .copied()
        .or_else(|| names_a_colour(code).then_some("Color32"))
}

/// Whether `code` holds `call` with a number among its arguments on the same line.
fn gets_a_number(code: &str, call: &str) -> bool {
    code.split(call).skip(1).any(|rest| {
        let Some(arguments) = rest.strip_prefix('(') else {
            return false;
        };
        let arguments = arguments.split(')').next().unwrap_or(arguments);
        arguments.split(',').any(|argument| {
            argument
                .trim_start()
                .starts_with(|c: char| c.is_ascii_digit())
        })
    })
}

/// Whether `code` holds a constant such as `Color32::RED`.
fn names_a_colour(code: &str) -> bool {
    code.split("Color32::").skip(1).any(|rest| {
        let is_constant = rest.starts_with(|c: char| c.is_ascii_uppercase());
        is_constant && !NO_COLOUR.iter().any(|name| rest.starts_with(name))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_found(code: &str) -> bool {
        !check("a.rs", code).is_empty()
    }

    #[test]
    fn finds_values_written_in_place() {
        let lines = [
            "let red = Color32::from_rgb(0xDA, 0x1A, 0x32);",
            "ui.painter().rect_filled(rect, radius, Color32::RED);",
            "let font = FontId::proportional(14.0);",
            "ui.label(RichText::new(text).size(14.0));",
            "ui.add_space(8.0);",
            "Stroke::new(1.5, colour)",
            "const COLOUR: Color32 = hex_color!(\"#DA1A32\");",
        ];
        for line in lines {
            assert!(is_found(line), "{line}");
        }
    }

    #[test]
    fn accepts_values_from_tokens() {
        let lines = [
            "let fill = Color32::from_rgb(colour.red, colour.green, colour.blue);",
            "ui.add_space(theme.length(LengthToken::Space2).get());",
            "let nothing = Color32::TRANSPARENT;",
            "let size = response.rect.size();",
            "/// Never `Color32::RED`.",
            "Stroke::new(width, colour)",
        ];
        for line in lines {
            assert!(!is_found(line), "{line}");
        }
    }

    #[test]
    fn leaves_tests_alone() {
        let text =
            "fn a() {}\n#[cfg(test)]\nmod tests {\n    const A: Color32 = Color32::RED;\n}\n";
        assert_eq!(check("a.rs", text), []);
    }
}
