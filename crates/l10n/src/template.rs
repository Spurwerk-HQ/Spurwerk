// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files with which a translator begins (ADR-0006 rule 6).

use crate::bundled;
use crate::manifest::MANIFEST_NAME;

/// One file of a template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemplateFile {
    /// The name in the folder of the language.
    pub name: &'static str,
    /// The text.
    pub text: &'static str,
}

/// A language pack to translate: a manifest to fill in, every message of the source language with its
/// comment, and the text of the licence.
#[must_use]
pub fn template() -> Vec<TemplateFile> {
    let fixed = [
        TemplateFile {
            name: MANIFEST_NAME,
            text: include_str!("../template/language.toml"),
        },
        TemplateFile {
            name: "LICENSE.md",
            text: include_str!("../../../LICENSE.md"),
        },
    ];
    let messages = bundled::source_catalogue().iter();
    let messages = messages.map(|file| TemplateFile {
        name: file.name,
        text: file.text,
    });
    fixed.into_iter().chain(messages).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::check;
    use crate::languages::Languages;
    use crate::pack::CatalogueFile;
    use crate::pack::PackSource;

    #[test]
    fn it_can_be_installed_as_it_is() {
        let template = template();
        let manifest = template.iter().find(|file| file.name == MANIFEST_NAME);
        let catalogue: Vec<_> = template
            .iter()
            .filter(|file| file.name != MANIFEST_NAME && file.name != "LICENSE.md")
            .map(|file| CatalogueFile {
                name: file.name,
                text: file.text,
            })
            .collect();
        let source = PackSource {
            manifest: manifest.unwrap().text,
            catalogue: &catalogue,
        };
        let check = check(&source, &Languages::bundled().unwrap()).unwrap();
        assert_eq!(check.findings, []);
        assert_eq!(check.pack.unwrap().manifest().licence, "GPL-3.0-or-later");
    }
}
