// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The packs that the user put into the data root.

use spwk_data_root::api::DataRoot;
use spwk_data_root::api::PackFile;
use spwk_data_root::api::PackFolderProblem;
use spwk_data_root::api::PackShape;
use spwk_data_root::api::Section;
use spwk_l10n::api::CatalogueFile;
use spwk_l10n::api::LanguageError;
use spwk_l10n::api::Pack as LanguagePack;
use spwk_l10n::api::PackSource as LanguageSource;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::ByteLimit;
#[cfg(feature = "desktop")]
use spwk_theme::api::InstalledTheme;
#[cfg(feature = "desktop")]
use spwk_theme::api::Pack as ThemePack;
#[cfg(feature = "desktop")]
use spwk_theme::api::ThemeError;

use crate::start_error::StartError;

/// The largest number of bytes in all language packs, and in all themes, of the user.
const MAX_PACKS_BYTES: ByteLimit = ByteLimit::new(16 * 1024 * 1024);

const LANGUAGES: PackShape = PackShape {
    endings: &["toml", "ftl"],
    files: spwk_l10n::api::MAX_CATALOGUE_FILES + 1,
    file_size: ByteLimit::new(spwk_l10n::api::MAX_FILE_BYTES as u64),
    total_size: MAX_PACKS_BYTES,
};

#[cfg(feature = "desktop")]
const THEMES: PackShape = PackShape {
    endings: &["toml"],
    files: 1,
    file_size: ByteLimit::new(spwk_theme::api::MAX_FILE_BYTES as u64),
    total_size: MAX_PACKS_BYTES,
};

/// Why a pack of the user is not used.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum PackRefusal {
    /// The folder cannot be read.
    #[error(transparent)]
    Folder(#[from] PackFolderProblem),
    /// The folder has no manifest.
    #[error("the file {0} is missing")]
    NoManifest(&'static str),
    /// The folder has another name than the pack.
    #[error("the folder must be called {0}")]
    WrongFolder(String),
    /// A profile ID cannot be used as a portable folder name.
    #[cfg(feature = "desktop")]
    #[error("the profile needs a portable folder name")]
    ForbiddenName,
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

/// Reads the themes of the user, completes them from their base themes, which end at `default`,
/// and reports those that cannot be used.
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

/// Reads the packs in `section` with `parse`, which also gets the name of the folder.
fn read<T>(
    data_root: &DataRoot,
    section: Section,
    shape: &PackShape,
    parse: impl Fn(&str, &[PackFile]) -> Result<T, PackRefusal>,
    refused: impl Fn(String, PackRefusal) -> StartError,
    problems: &mut Vec<StartError>,
) -> Vec<T> {
    let folders = data_root
        .section(section)
        .and_then(|folder| spwk_data_root::api::read_packs(&NativeFileService, &folder, shape));
    let folders = folders.unwrap_or_else(|problem| {
        problems.push(StartError::DataRoot(problem));
        Vec::new()
    });
    let mut packs = Vec::new();
    for folder in folders {
        let (name, pack) = match folder {
            Ok(folder) => {
                let pack = parse(&folder.name, &folder.files);
                (folder.name, pack)
            }
            Err(error) => (error.name, Err(error.problem.into())),
        };
        match pack {
            Ok(pack) => packs.push(pack),
            Err(refusal) => problems.push(refused(name, refusal)),
        }
    }
    packs
}

/// Reads the language pack in the folder `name`, which has to be its tag.
fn language(name: &str, files: &[PackFile]) -> Result<LanguagePack, PackRefusal> {
    let (manifest, others) = split(files, spwk_l10n::api::MANIFEST_NAME)?;
    let catalogue: Vec<_> = others
        .map(|file| CatalogueFile {
            name: &file.name,
            text: &file.text,
        })
        .collect();
    let pack = LanguagePack::parse(&LanguageSource {
        manifest,
        catalogue: &catalogue,
    })?;
    check_folder(name, &pack.manifest().tag)?;
    Ok(pack)
}

/// Reads the theme in the folder `name`, which has to be its ID.
#[cfg(feature = "desktop")]
fn theme(name: &str, files: &[PackFile]) -> Result<ThemePack, PackRefusal> {
    let (profile, _) = split(files, spwk_theme::api::MANIFEST_NAME)?;
    let pack = ThemePack::parse(profile)?;
    let path = format!("{name}/{}", spwk_theme::api::MANIFEST_NAME);
    if name.starts_with('.') || !spwk_ports_storage::api::is_portable_path(&path) {
        return Err(PackRefusal::ForbiddenName);
    }
    check_folder(name, &pack.manifest().id)?;
    Ok(pack)
}

/// The text of the file called `manifest` and the other files.
fn split<'a>(
    files: &'a [PackFile],
    manifest: &'static str,
) -> Result<(&'a str, impl Iterator<Item = &'a PackFile>), PackRefusal> {
    let is_manifest = move |file: &&PackFile| file.name == manifest;
    let text = files
        .iter()
        .find(is_manifest)
        .map(|file| file.text.as_str());
    let text = text.ok_or(PackRefusal::NoManifest(manifest))?;
    let others = files.iter().filter(move |file| !is_manifest(file));
    Ok((text, others))
}

/// Checks that a folder is called as its pack calls itself, so that no name stands twice.
fn check_folder(folder: &str, name: &str) -> Result<(), PackRefusal> {
    if folder == name {
        Ok(())
    } else {
        Err(PackRefusal::WrongFolder(name.to_owned()))
    }
}
