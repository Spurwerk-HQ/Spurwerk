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
use spwk_l10n::api::MANIFEST_NAME;
use spwk_l10n::api::MAX_CATALOGUE_FILES;
use spwk_l10n::api::MAX_FILE_BYTES;
use spwk_l10n::api::Pack;
use spwk_l10n::api::PackSource;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::ByteLimit;

use crate::start_error::StartError;

const LANGUAGES: PackShape = PackShape {
    endings: &["toml", "ftl"],
    files: MAX_CATALOGUE_FILES + 1,
    file_size: ByteLimit::new(MAX_FILE_BYTES as u64),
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
    /// A file of a language pack is wrong.
    #[error(transparent)]
    Language(#[from] LanguageError),
}

/// Reads the language packs of the user and reports those that cannot be used.
pub(crate) fn languages(data_root: &DataRoot, problems: &mut Vec<StartError>) -> Vec<Pack> {
    let read = data_root.section(Section::Languages).and_then(|folder| {
        spwk_data_root::api::read_packs(&NativeFileService, &folder, &LANGUAGES)
    });
    let folders = read.unwrap_or_else(|problem| {
        problems.push(StartError::DataRoot(problem));
        Vec::new()
    });
    let mut packs = Vec::new();
    for folder in folders {
        let (name, pack) = match folder {
            Ok(folder) => {
                let pack = language(&folder.name, &folder.files);
                (folder.name, pack)
            }
            Err(error) => (error.name, Err(error.problem.into())),
        };
        match pack {
            Ok(pack) => {
                if pack.has_right_to_left_text() {
                    problems.push(StartError::RightToLeft(name));
                }
                packs.push(pack);
            }
            Err(refusal) => problems.push(StartError::LanguagePack { name, refusal }),
        }
    }
    packs
}

/// Reads the language pack in the folder `name`, which has to be its tag.
fn language(name: &str, files: &[PackFile]) -> Result<Pack, PackRefusal> {
    let is_manifest = |file: &&PackFile| file.name == MANIFEST_NAME;
    let manifest = files.iter().find(is_manifest);
    let manifest = manifest.ok_or(PackRefusal::NoManifest(MANIFEST_NAME))?;
    let catalogue: Vec<_> = files
        .iter()
        .filter(|file| !is_manifest(file))
        .map(|file| CatalogueFile {
            name: &file.name,
            text: &file.text,
        })
        .collect();
    let pack = Pack::parse(&PackSource {
        manifest: &manifest.text,
        catalogue: &catalogue,
    })?;
    let tag = &pack.manifest().tag;
    if tag == name {
        Ok(pack)
    } else {
        Err(PackRefusal::WrongFolder(tag.clone()))
    }
}
