// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The packs that the user put into the data root.

use std::path::Path;

use spwk_data_root::api::DataRoot;
use spwk_data_root::api::DataRootError;
use spwk_data_root::api::Section;
use spwk_l10n::api::CatalogueFile;
use spwk_l10n::api::FontChoice;
use spwk_l10n::api::LanguageError;
use spwk_l10n::api::Pack as LanguagePack;
use spwk_l10n::api::PackSource as LanguageSource;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
#[cfg(feature = "desktop")]
use spwk_theme::api::InstalledTheme;
#[cfg(feature = "desktop")]
use spwk_theme::api::Pack as ThemePack;
#[cfg(feature = "desktop")]
use spwk_theme::api::ThemeError;
use spwk_user_packs::api::PackContent;
use spwk_user_packs::api::PackFile;
use spwk_user_packs::api::PackProblem;
use spwk_user_packs::api::PackShape;

use crate::start_error::StartError;

/// The largest text beside a pack, such as a licence, and the most of them.
const NOTE_SIZE: ByteLimit = ByteLimit::new(1 << 20);
const NOTES: usize = 8;

/// The largest font in a language pack.
const FONT_SIZE: ByteLimit = ByteLimit::new(32 << 20);

/// The most that is read of the texts of all language packs, and of all themes.
const ALL_TEXTS: ByteLimit = ByteLimit::new(16 << 20);
/// The most that is read of the fonts of all language packs.
const ALL_FONTS: ByteLimit = ByteLimit::new(256 << 20);

const LANGUAGE_FILE: ByteLimit = ByteLimit::new(spwk_l10n::api::MAX_FILE_BYTES as u64);

pub(crate) const LANGUAGES: PackShape = PackShape {
    manifest: spwk_l10n::api::MANIFEST_NAME,
    endings: &[
        ("toml", LANGUAGE_FILE),
        ("ftl", LANGUAGE_FILE),
        ("ttf", FONT_SIZE),
        ("otf", FONT_SIZE),
        ("txt", NOTE_SIZE),
        ("md", NOTE_SIZE),
    ],
    files: spwk_l10n::api::MAX_CATALOGUE_FILES + 1 + NOTES,
    size: ByteLimit::new(48 << 20),
    sums: &[
        (&["toml", "ftl", "txt", "md"], ALL_TEXTS),
        (&["ttf", "otf"], ALL_FONTS),
    ],
};

#[cfg(feature = "desktop")]
pub(crate) const THEMES: PackShape = PackShape {
    manifest: spwk_theme::api::MANIFEST_NAME,
    endings: &[
        (
            "toml",
            ByteLimit::new(spwk_theme::api::MAX_FILE_BYTES as u64),
        ),
        ("txt", NOTE_SIZE),
        ("md", NOTE_SIZE),
    ],
    files: 1 + NOTES,
    size: ByteLimit::new(8 << 20),
    sums: &[(&["toml", "txt", "md"], ALL_TEXTS)],
};

/// Why a pack of the user is not used.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum PackRefusal {
    /// The folder cannot be read.
    #[error(transparent)]
    Folder(#[from] PackProblem),
    /// The folder has another name than the pack.
    #[error("the folder must be called {0}")]
    WrongFolder(String),
    /// A file of a language pack is wrong.
    #[error(transparent)]
    Language(#[from] LanguageError),
    /// A file of a theme is wrong or the theme cannot be completed.
    #[cfg(feature = "desktop")]
    #[error(transparent)]
    Theme(#[from] ThemeError),
}

/// Reads the language packs of the user and reports those that cannot be used.
pub(crate) fn languages(data_root: &DataRoot, problems: &mut Vec<StartError>) -> Vec<LanguagePack> {
    let refused = |name, refusal| StartError::LanguagePack { name, refusal };
    let packs = read(
        data_root,
        Section::Languages,
        &LANGUAGES,
        language,
        refused,
        problems,
    );
    let right_to_left = packs.iter().filter(|pack| pack.has_right_to_left_text());
    let tags = right_to_left.map(|pack| pack.manifest().tag.clone());
    problems.extend(tags.map(StartError::RightToLeft));
    packs
}

/// Reads the themes of the user, completes them from their base themes, which end at `default` and
/// may be among the other `bundled` ones, and reports those that cannot be used.
#[cfg(feature = "desktop")]
pub(crate) fn themes(
    data_root: &DataRoot,
    default: &InstalledTheme,
    bundled: &[InstalledTheme],
    problems: &mut Vec<StartError>,
) -> Vec<InstalledTheme> {
    let refused = |name, refusal| StartError::ThemePack { name, refusal };
    let packs = read(
        data_root,
        Section::Themes,
        &THEMES,
        theme,
        refused,
        problems,
    );
    let (themes, unusable) = spwk_theme::api::install(default, bundled, packs);
    problems.extend(
        unusable
            .into_iter()
            .map(|one| refused(one.id, one.error.into())),
    );
    themes
}

/// Reads the packs in `section` with `parse` and reports those that cannot be used.
fn read<T>(
    data_root: &DataRoot,
    section: Section,
    shape: &PackShape,
    parse: impl Fn(&PackContent) -> Result<(String, T), PackRefusal>,
    refused: impl Fn(String, PackRefusal) -> StartError,
    problems: &mut Vec<StartError>,
) -> Vec<T> {
    let found = data_root.section(section).and_then(|folder| {
        find(&folder, shape, parse).map_err(|error| DataRootError {
            folder,
            problem: error.into(),
        })
    });
    let found = found.unwrap_or_else(|problem| {
        problems.push(StartError::DataRoot(problem));
        Vec::new()
    });
    let mut packs = Vec::new();
    for (name, pack) in found {
        match pack {
            Ok((_, pack)) => packs.push(pack),
            Err(refusal) => problems.push(refused(name, refusal)),
        }
    }
    packs
}

/// The name of a folder and the pack in it with its files, or why it is not used.
pub(crate) type Found<T> = (String, Result<(PackContent, T), PackRefusal>);

/// Reads the packs in `folder` with `parse`, which names each of them.
pub(crate) fn find<T>(
    folder: &FileLocation,
    shape: &PackShape,
    parse: impl Fn(&PackContent) -> Result<(String, T), PackRefusal>,
) -> Result<Vec<Found<T>>, FileError> {
    let read = spwk_user_packs::api::read_packs(&NativeFileService, folder, shape)?;
    let packs = read.into_iter().map(|read| {
        let content = match read {
            Ok(content) => content,
            Err(error) => return (error.name, Err(error.problem.into())),
        };
        let folder = content.name.clone();
        let pack = parse(&content).and_then(|(name, pack)| {
            // So no name stands twice.
            if name == folder {
                Ok((content, pack))
            } else {
                Err(PackRefusal::WrongFolder(name))
            }
        });
        (folder, pack)
    });
    Ok(packs.collect())
}

/// Reads a language pack and names it by its tag; whether its font is sound stays open.
pub(crate) fn language(pack: &PackContent) -> Result<(String, LanguagePack), PackRefusal> {
    let language = with_language(pack, LanguagePack::parse)??;
    if let Some(FontChoice::File { name, licence }) = &language.manifest().font {
        for name in [name, licence] {
            if !pack.files.iter().any(|file| file.name == *name) {
                return Err(PackProblem::NoFile(name.clone()).into());
            }
        }
    }
    Ok((language.manifest().tag.clone(), language))
}

/// Gives `use_it` the texts of a language pack.
pub(crate) fn with_language<T>(
    pack: &PackContent,
    use_it: impl FnOnce(&LanguageSource<'_>) -> T,
) -> Result<T, PackProblem> {
    let mut catalogue = Vec::new();
    for file in with_ending(pack, "ftl") {
        catalogue.push(CatalogueFile {
            name: &file.name,
            text: file.text()?,
        });
    }
    Ok(use_it(&LanguageSource {
        manifest: text_of(pack, spwk_l10n::api::MANIFEST_NAME)?,
        catalogue: &catalogue,
    }))
}

/// Reads a theme and names it by its ID.
#[cfg(feature = "desktop")]
pub(crate) fn theme(pack: &PackContent) -> Result<(String, ThemePack), PackRefusal> {
    let profile = with_theme(pack, ThemePack::parse)??;
    spwk_user_packs::api::check_pack_names(&profile.manifest().id, &pack.files)?;
    Ok((profile.manifest().id.clone(), profile))
}

/// Passes the sole profile document to the theme reader.
#[cfg(feature = "desktop")]
pub(crate) fn with_theme<T>(
    pack: &PackContent,
    use_it: impl FnOnce(&str) -> T,
) -> Result<T, PackProblem> {
    let name = spwk_theme::api::MANIFEST_NAME;
    let profile = text_of(pack, name)?;
    if with_ending(pack, "toml").any(|file| file.name != name) {
        return Err(PackProblem::ExtraProfile);
    }
    Ok(use_it(profile))
}

fn text_of<'a>(pack: &'a PackContent, name: &'static str) -> Result<&'a str, PackProblem> {
    let file = pack.files.iter().find(|file| file.name == name);
    let file = file.ok_or(PackProblem::NoManifest(name))?;
    file.text()
}

fn with_ending<'a>(pack: &'a PackContent, ending: &str) -> impl Iterator<Item = &'a PackFile> {
    let has_ending =
        move |file: &&PackFile| Path::new(&file.name).extension() == Some(ending.as_ref());
    pack.files.iter().filter(has_ending)
}
