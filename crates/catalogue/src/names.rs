// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Names in several languages.

use std::collections::BTreeMap;

const ENGLISH: &str = "en";

/// The name in `language`, whatever its region, in English or in any language, in this order.
pub(crate) fn in_language<'a>(
    names: &'a BTreeMap<String, String>,
    language: &str,
) -> Option<&'a str> {
    let of_any_region = language.split('-').next();
    names
        .get(language)
        .or_else(|| names.get(of_any_region?))
        .or_else(|| names.get(ENGLISH))
        .or_else(|| names.values().next())
        .map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_for_every_region_serves_each_of_them() {
        let names = [("de", "Bogen"), ("en", "Curve"), ("en-US", "Curved track")];
        let mut names: BTreeMap<_, _> = names
            .map(|(tag, name)| (tag.to_owned(), name.to_owned()))
            .into();
        for (language, name) in [
            ("de-DE", "Bogen"),
            ("en-GB", "Curve"),
            ("en-US", "Curved track"),
            ("fr-FR", "Curve"),
        ] {
            assert_eq!(in_language(&names, language), Some(name), "{language}");
        }
        names.retain(|tag, _| tag == "de");
        assert_eq!(in_language(&names, "fr"), Some("Bogen"));
    }
}
