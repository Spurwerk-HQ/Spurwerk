// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Which files the checks of view code read: looks from tokens, texts from catalogues.

use std::path::Path;

use super::gallery;
use super::inline_text;
use super::look_literal;
use super::message;
use super::message::SourceFile;
use super::message::Sources;
use crate::code;
use crate::finding::Finding;
use crate::repository::Repository;
use crate::repository::RepositoryError;

const CRATE_FOLDER: &str = "crates/";
const THEME_FOLDER: &str = "crates/theme/";
/// The start of the folders of `ui`, `ui-kit` and the other crates that draw.
const UI_FOLDERS: &str = "crates/ui";
const KIT_FOLDER: &str = "crates/ui-kit/";
const GALLERY_FOLDER: &str = "crates/ui-theme-tools/";
const SOURCE_CATALOGUE: &str = "crates/l10n/languages/en-GB/";
const GERMAN_CATALOGUE: &str = "crates/l10n/languages/de-DE/";

/// A file that was read.
struct LoadedFile {
    path: String,
    text: String,
}

/// Checks that every crate but `theme` leaves its look to the design tokens.
pub(crate) fn check_looks(repository: &Repository) -> Result<Vec<Finding>, RepositoryError> {
    let files = load_program(repository)?;
    let outside = files
        .iter()
        .filter(|file| !file.path.starts_with(THEME_FOLDER));
    let findings = outside.map(|file| look_literal::check(&file.path, &file.text));
    Ok(findings.flatten().collect())
}

/// Checks that texts come from the catalogues and that code and catalogues fit together.
pub(crate) fn check_texts(repository: &Repository) -> Result<Vec<Finding>, RepositoryError> {
    let code = load_program(repository)?;
    let source = load(repository, SOURCE_CATALOGUE, "ftl")?;
    let german = load(repository, GERMAN_CATALOGUE, "ftl")?;
    let mut findings = message::check(&Sources {
        code: &borrow(&code),
        source: &borrow(&source),
        german: &borrow(&german),
    });
    for file in code.iter().filter(|file| file.path.starts_with(UI_FOLDERS)) {
        findings.extend(inline_text::check(&file.path, &file.text));
    }
    Ok(findings)
}

/// Checks that the gallery shows every component.
pub(crate) fn check_gallery(repository: &Repository) -> Result<Vec<Finding>, RepositoryError> {
    let code = load_program(repository)?;
    let mut kit = borrow(&code);
    let mut pages = kit.clone();
    kit.retain(|file| file.path.starts_with(KIT_FOLDER));
    pages.retain(|file| file.path.starts_with(GALLERY_FOLDER));
    Ok(gallery::check(&kit, &pages))
}

fn borrow(files: &[LoadedFile]) -> Vec<SourceFile<'_>> {
    let files = files.iter();
    files
        .map(|file| SourceFile {
            path: &file.path,
            text: &file.text,
        })
        .collect()
}

/// Reads the Rust files of the crates that are not for tests only.
fn load_program(repository: &Repository) -> Result<Vec<LoadedFile>, RepositoryError> {
    let mut files = load(repository, CRATE_FOLDER, "rs")?;
    let tests: Vec<String> = files
        .iter()
        .flat_map(|file| code::test_files(&file.path, &file.text))
        .collect();
    files.retain(|file| {
        let is_part_of_tests = tests
            .iter()
            .any(|module| code::belongs_to(&file.path, module));
        !is_part_of_tests && !code::is_test_target(&file.path)
    });
    Ok(files)
}

fn load(
    repository: &Repository,
    folder: &str,
    extension: &str,
) -> Result<Vec<LoadedFile>, RepositoryError> {
    let mut loaded = Vec::new();
    for path in repository.files()? {
        let has_extension = Path::new(&path)
            .extension()
            .is_some_and(|found| found == extension);
        if path.starts_with(folder) && has_extension {
            let text = repository.read(&path)?;
            loaded.push(LoadedFile { path, text });
        }
    }
    Ok(loaded)
}
