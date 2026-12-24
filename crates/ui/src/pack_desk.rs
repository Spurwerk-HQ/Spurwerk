// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window needs to add themes and languages of the user (ADR-0006 rule 6, ADR-0010
//! rules 6 and 8).

use std::collections::BTreeMap;
use std::fmt::Debug;

use spwk_l10n::api::LanguageFinding;
use spwk_l10n::api::Languages;
use spwk_ports_platform::api::FileLocation;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::ThemeFinding;

/// Keeps the packs of the user, without making the window wait for the disk.
pub trait PackDesk: Debug {
    /// The packs of the user, those that cannot be used among them.
    fn installed(&self) -> &[InstalledPack];

    /// Begins to carry `request` out and returns at once; the window asks one after another.
    fn ask(&mut self, request: PackRequest);

    /// What became of the last request, once; `None` while it is not known.
    fn take_answer(&mut self) -> Option<PackAnswer>;
}

/// What a pack holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PackKind {
    /// The look of the program.
    Theme,
    /// The texts of the program.
    Language,
}

/// What a pack says about itself, and whether it is used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledPack {
    /// What it holds.
    pub kind: PackKind,
    /// The ID of a theme or the tag of a language, which is the name of its folder too.
    pub id: String,
    /// Its names by language tag; none where the manifest cannot be read.
    pub names: BTreeMap<String, String>,
    /// Its own version; empty where the manifest cannot be read.
    pub version: String,
    /// Whether its files are used.
    pub state: PackState,
}

/// Whether the files of a pack are used; the causes are in English for its author.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PackState {
    /// They are.
    #[default]
    Used,
    /// They were changed and cannot be used, so the program stays with what it read before.
    Outdated(String),
    /// Nothing of the pack is used.
    Refused(String),
}

impl InstalledPack {
    /// The name in the language `tag`, or in another one where it has none there.
    #[must_use]
    pub fn name(&self, tag: &str) -> &str {
        let name = self.names.get(tag).or_else(|| self.names.values().next());
        name.unwrap_or(&self.id)
    }
}

/// What the window asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackRequest {
    /// Looks through the pack in a ZIP file or beside a manifest, and installs nothing.
    Check(FileLocation),
    /// Installs the pack that was looked through last, in place of the version that is there.
    Install,
    /// Removes a pack.
    Remove(PackKind, String),
    /// Reads all packs again.
    Reload,
    /// Writes the files with which an author begins into a new folder.
    WriteTemplate(PackKind, FileLocation),
}

/// What became of a request.
#[derive(Debug)]
pub enum PackAnswer {
    /// A pack was looked through.
    Checked(CheckedPack),
    /// The packs of the user are these now.
    Loaded(Box<LoadedPacks>),
    /// The template is in the folder with this name.
    TemplateWritten(String),
    /// Nothing was done, for this reason in English.
    Failed(String),
}

/// A pack that is not installed yet.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedPack {
    /// The pack, unless it cannot be used.
    pub pack: Option<InstalledPack>,
    /// The version that it would replace.
    pub replaces: Option<String>,
    /// Everything that its author has to know, the reasons to refuse it first.
    pub findings: Vec<PackFinding>,
}

/// Something that the author of a pack has to know.
#[derive(Clone, Debug, PartialEq)]
pub enum PackFinding {
    /// The files cannot be read as a pack, for this reason in English.
    Unreadable(String),
    /// About a theme.
    Theme(ThemeFinding),
    /// About a language.
    Language(LanguageFinding),
    /// The system has no font of this family, which a language names.
    NoFont(String),
}

/// Everything that can be chosen, once the packs of the user have changed.
#[derive(Clone, Debug)]
pub struct LoadedPacks {
    /// The default theme and the others.
    pub themes: (InstalledTheme, Vec<InstalledTheme>),
    /// The languages.
    pub languages: Languages,
    /// The fonts that languages of the user bring or name.
    pub fonts: Vec<LanguageFont>,
}

/// A font that egui can read, for characters that the bundled ones lack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageFont {
    /// The tag of the language.
    pub language: String,
    /// The file.
    pub content: Vec<u8>,
    /// Which of the fonts in the file it is.
    pub index: u32,
}
