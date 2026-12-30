// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask guide`: the user guide in every language (ADR-0019).

mod accessibility;
mod catalogue;
pub(crate) mod page;
mod style;

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::ExitStatus;

use spwk_theme::api::ThemeError;

use crate::folder;
use crate::folder::FolderError;
use crate::guide::catalogue::Catalogue;
use crate::guide::catalogue::CatalogueError;
use crate::guide::page::Files;
use crate::repository::Repository;
use crate::verdict::Verdict;

/// Where the built guide lies; Git ignores it.
pub(crate) const GUIDE_FOLDER: &str = "out/guide";
/// Where mdBook writes before the files that the guide needs are taken over.
const WORK_FOLDER: &str = "out/guide-work";
const SOURCE_FOLDER: &str = "docs/user";
const TRANSLATIONS: &str = "docs/user/po/de.po";
/// What the end of every page names; all programs of a release share the version of the workspace.
const PRODUCT: &str = concat!("Spurwerk ", env!("CARGO_PKG_VERSION"));
const TEMPLATE: &str = "messages.pot";
/// The name of axe-core beside the languages while they are checked.
const CHECKER: &str = "axe.js";

/// The languages of the guide, which are also the names of their folders.
pub(crate) const LANGUAGES: [&str; 2] = ["en-GB", "de"];
/// The files that the pages of all languages share.
const ASSET_FOLDER: &str = "assets";
const TOKENS: &str = "tokens.css";
const SEARCH_INDEX: &str = "searchindex.js";
/// A page that mdBook writes for a frame, which our template does without.
const FRAME_PAGE: &str = "toc.html";

/// Why the guide could not be built.
#[derive(Debug, thiserror::Error)]
pub(crate) enum GuideError {
    #[error(
        "`mdbook` could not run: {0}. Install mdbook and mdbook-i18n-helpers as docs/user/README.md \
         says"
    )]
    Start(#[source] io::Error),
    #[error("the browser could not run: {0}")]
    Browser(#[source] io::Error),
    #[error("`mdbook` ended with {0}")]
    Book(ExitStatus),
    #[error("{path} could not be read or written: {source}")]
    File { path: PathBuf, source: io::Error },
    #[error(transparent)]
    Folder(#[from] FolderError),
    #[error("{path}: {source}")]
    Catalogue {
        path: &'static str,
        source: CatalogueError,
    },
    #[error("the default theme cannot be read: {0}")]
    Theme(#[from] ThemeError),
    #[error("the result could not be written: {0}")]
    Output(#[from] io::Error),
}

/// Builds the guide in every language and checks its translation, its links and what it loads.
pub(crate) fn build(repository: &Repository, out: &mut impl Write) -> Result<Verdict, GuideError> {
    let template = template(repository)?;
    let source = repository.root().join(SOURCE_FOLDER);
    let mut problems = translations(repository)?.problems(&template);

    let target = repository.root().join(GUIDE_FOLDER);
    empty(&target)?;
    write_assets(repository, &target.join(ASSET_FOLDER))?;
    for language in LANGUAGES {
        let built = repository.root().join(WORK_FOLDER).join(language);
        let variables = [
            ("MDBOOK_BOOK__LANGUAGE", language),
            ("MDBOOK_BOOK__TITLE", PRODUCT),
        ];
        run_book(repository, &source, &built, &variables)?;
        take_over(&built, &target.join(language), language)?;
    }
    let (texts, binaries) = read_guide(&target)?;
    problems.extend(page::problems(&texts, &binaries));
    problems.extend(page::translation_problems(&texts));

    for problem in &problems {
        writeln!(out, "{problem}")?;
    }
    if !problems.is_empty() {
        return Ok(Verdict::Failed);
    }
    writeln!(out, "{}", target.display())?;
    Ok(Verdict::Passed)
}

/// Brings the texts in the German PO file in line with the pages; new texts have no translation.
pub(crate) fn update(repository: &Repository) -> Result<Verdict, GuideError> {
    let updated = translations(repository)?.updated(&template(repository)?);
    write(
        &repository.root().join(TRANSLATIONS),
        updated.to_po().as_bytes(),
    )?;
    Ok(Verdict::Passed)
}

/// Checks every page in the folder `built` of the repository with the axe-core in the file `axe` and
/// the Chromium `browser`.
pub(crate) fn check_accessibility(
    (repository, built): (&Repository, &str),
    axe: &str,
    browser: &str,
    out: &mut impl Write,
) -> Result<Verdict, GuideError> {
    let work = repository.root().join(WORK_FOLDER);
    let copy_of_guide = work.join("accessibility");
    empty(&copy_of_guide)?;
    copy(Path::new(axe), &copy_of_guide.join(CHECKER))?;
    let files = folder::files(&repository.root().join(built))?;
    for (name, path) in &files {
        copy(path, &copy_of_guide.join(name))?;
    }
    let mut problems = Vec::new();
    for (name, path) in files.iter().filter(|(name, _)| is_chapter(name)) {
        let depth = name.matches('/').count();
        let script = format!("{}{CHECKER}", "../".repeat(depth));
        let page = accessibility::prepared(&read(path)?, &script);
        let prepared = copy_of_guide.join(name);
        write(&prepared, page.as_bytes())?;
        let profile = work.join("browser");
        problems.extend(accessibility::problems(browser, &profile, &prepared, name)?);
    }
    for problem in &problems {
        writeln!(out, "{problem}")?;
    }
    Ok(if problems.is_empty() {
        Verdict::Passed
    } else {
        Verdict::Failed
    })
}

/// Whether a file is a page that stays open; the pages for the help command lead on at once.
fn is_chapter(name: &str) -> bool {
    page::is_page(name) && !name.contains("/help-")
}

fn translations(repository: &Repository) -> Result<Catalogue, GuideError> {
    let text = read(&repository.root().join(TRANSLATIONS))?;
    Catalogue::parse(&text).map_err(|source| GuideError::Catalogue {
        path: TRANSLATIONS,
        source,
    })
}

/// The texts that the pages hold now.
fn template(repository: &Repository) -> Result<Catalogue, GuideError> {
    let folder = repository.root().join(WORK_FOLDER).join("template");
    let output = format!("{{\"xgettext\":{{\"pot-file\":\"{TEMPLATE}\"}}}}");
    let source = repository.root().join(SOURCE_FOLDER);
    run_book(repository, &source, &folder, &[("MDBOOK_OUTPUT", &output)])?;
    Catalogue::parse(&read(&folder.join(TEMPLATE))?).map_err(|source| GuideError::Catalogue {
        path: TEMPLATE,
        source,
    })
}

/// Lets mdBook build the book in `source`; `variables` override its settings.
pub(crate) fn run_book(
    repository: &Repository,
    source: &Path,
    target: &Path,
    variables: &[(&str, &str)],
) -> Result<(), GuideError> {
    let status = Command::new("mdbook")
        .arg("build")
        .arg(source)
        .arg("--dest-dir")
        .arg(target)
        .envs(variables.iter().copied())
        .current_dir(repository.root())
        .status()
        .map_err(GuideError::Start)?;
    if status.success() {
        Ok(())
    } else {
        Err(GuideError::Book(status))
    }
}

/// Writes the shared web styles, scripts, typefaces and their licences.
pub(crate) fn write_assets(repository: &Repository, folder: &Path) -> Result<(), GuideError> {
    let source = repository.root().join(SOURCE_FOLDER).join(ASSET_FOLDER);
    for file in [
        "flieder-tokens.css",
        "flieder.css",
        "flieder-LICENCE.txt",
        "guide.css",
        "guide.js",
        "flieder-input.js",
        "appearance.js",
    ] {
        copy(&source.join(file), &folder.join(file))?;
    }
    let licence = repository.root().join("crates/theme/fonts/OFL.txt");
    copy(&licence, &folder.join("OFL.txt"))?;
    let icons = repository.root().join(crate::package::TABLER_LICENCE);
    copy(&icons, &folder.join("tabler-icons.txt"))?;
    let theme = spwk_theme::api::default_theme()?;
    let style = style::style_sheet(theme.theme());
    write(&folder.join(TOKENS), style.as_bytes())?;
    for (file, face, weight) in style::FONTS {
        write(&folder.join(file), spwk_theme::api::font_file(face, weight))?;
    }
    Ok(())
}

/// Copies the pages and the search index; the rest is of mdBook's own theme.
fn take_over(built: &Path, target: &Path, language: &str) -> Result<(), GuideError> {
    for path in folder::entries(built)? {
        let name = path.file_name().unwrap_or_default();
        let is_page = path
            .extension()
            .is_some_and(|extension| extension == "html");
        if name == SEARCH_INDEX {
            copy(&path, &target.join(name))?;
        } else if is_page && name != FRAME_PAGE {
            let html = page::guide_page(&read(&path)?, language, &name.to_string_lossy());
            write(&target.join(name), html.as_bytes())?;
        }
    }
    Ok(())
}

/// The pages and style sheets with their text, and the paths of all other files.
pub(crate) fn read_guide(folder: &Path) -> Result<(Files, BTreeSet<String>), GuideError> {
    let mut texts = Files::new();
    let mut others = BTreeSet::new();
    for (name, path) in folder::files(folder)? {
        if page::is_page(&name) || page::has_extension(&name, "css") {
            texts.insert(name, read(&path)?);
        } else {
            others.insert(name);
        }
    }
    Ok((texts, others))
}

/// Deletes the folder and everything in it, if it is there.
pub(crate) fn empty(folder: &Path) -> Result<(), GuideError> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(at(folder)(error)),
        _ => Ok(()),
    }
}

pub(crate) fn read(path: &Path) -> Result<String, GuideError> {
    fs::read_to_string(path).map_err(at(path))
}

pub(crate) fn copy(source: &Path, target: &Path) -> Result<(), GuideError> {
    write(target, &fs::read(source).map_err(at(source))?)
}

/// Writes a file and the folders above it.
pub(crate) fn write(path: &Path, content: &[u8]) -> Result<(), GuideError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(at(folder))?;
    }
    fs::write(path, content).map_err(at(path))
}

fn at(path: &Path) -> impl FnOnce(io::Error) -> GuideError {
    let path = path.to_path_buf();
    |source| GuideError::File { path, source }
}
