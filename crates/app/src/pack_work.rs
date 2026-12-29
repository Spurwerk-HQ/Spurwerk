// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Looking through, installing and removing themes and languages of the user (ADR-0006 rule 3,
//! ADR-0010 rule 6).

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::sync::Arc;

use spwk_l10n::api::Languages;
use spwk_l10n::api::Pack as LanguagePack;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::Manifest;
use spwk_ui::api::CheckedPack;
use spwk_ui::api::InstalledPack;
use spwk_ui::api::LoadedPacks;
use spwk_ui::api::PackFinding;
use spwk_ui::api::PackKind;
use spwk_ui::api::PackState;
use spwk_user_packs::api::InstallTarget;
use spwk_user_packs::api::MAX_ARCHIVE_SIZE;
use spwk_user_packs::api::PackContent;
use spwk_user_packs::api::PackFile;
use spwk_user_packs::api::PackProblem;

use crate::kept_packs::Candidate;
use crate::kept_packs::KeptPacks;
use crate::language_fonts;
use crate::user_packs;
use crate::user_packs::LANGUAGES;
use crate::user_packs::THEMES;

/// What the user reads when something at all goes wrong.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum PackFailure {
    /// A file cannot be read or written.
    #[error(transparent)]
    File(#[from] FileError),
    /// The files are no pack, or it cannot be written.
    #[error(transparent)]
    Pack(#[from] PackProblem),
    /// Nothing says whether the files are a theme or a language.
    #[error("there is neither profile.theme.toml nor language.toml")]
    NoPack,
    /// The data root has no place for packs.
    #[error("the data folder cannot be used")]
    NoFolder,
    /// No pack was looked through that could be installed.
    #[error("there is nothing to install")]
    NothingChecked,
    /// The program has no thread left, or its own languages are damaged.
    #[error("the program lacks what it needs")]
    Program,
}

/// Where the packs lie and what ships with the program.
#[derive(Clone, Debug)]
pub(crate) struct PackPlaces {
    pub(crate) themes: Option<FileLocation>,
    pub(crate) languages: Option<FileLocation>,
    /// The folders with the fonts of the system.
    pub(crate) fonts: Vec<FileLocation>,
    /// The default theme and the other bundled ones.
    pub(crate) bundled: Arc<Themes>,
}

/// How often themes are completed: as they are, with kept files for those that fail, and without
/// those that fail then too.
const ATTEMPTS: std::ops::Range<u8> = 0..3;

/// The default theme and the others.
type Themes = (InstalledTheme, Vec<InstalledTheme>);

/// What the packs held when they could last be used.
#[derive(Clone, Debug, Default)]
pub(crate) struct Memory {
    themes: KeptPacks,
    languages: KeptPacks,
}

/// A pack that can be installed as it is.
#[derive(Clone, Debug)]
pub(crate) struct ReadyPack {
    kind: PackKind,
    id: String,
    files: Vec<PackFile>,
    original: Option<PackContent>,
}

fn target(kind: PackKind, original: Option<&PackContent>) -> InstallTarget<'_> {
    match (kind, original) {
        (PackKind::Language, _) => InstallTarget::Any,
        (PackKind::Theme, None) => InstallTarget::New,
        (PackKind::Theme, Some(original)) => InstallTarget::Replace {
            shape: &THEMES,
            original,
        },
    }
}

/// Every pack of the user, with what the window can choose from.
#[derive(Debug)]
pub(crate) struct Library {
    pub(crate) installed: Vec<InstalledPack>,
    pub(crate) loaded: LoadedPacks,
}

impl PackPlaces {
    fn folder(&self, kind: PackKind) -> Result<&FileLocation, PackFailure> {
        let folder = match kind {
            PackKind::Theme => &self.themes,
            PackKind::Language => &self.languages,
        };
        folder.as_ref().ok_or(PackFailure::NoFolder)
    }

    /// Reads all packs of the user. What `memory` holds takes the place of files that were spoilt
    /// since.
    pub(crate) fn load(&self, memory: &mut Memory) -> Result<Library, PackFailure> {
        let (themes, mut installed) = self.load_themes(&mut memory.themes)?;
        let kept = &mut memory.languages;
        let folder = self.folder(PackKind::Language)?;
        let languages = kept.read(folder, &LANGUAGES, language_fonts::sound_language)?;
        kept.keep(&languages);
        installed.extend(summaries(&languages, language_summary, PackKind::Language));
        let used = languages
            .iter()
            .filter_map(|language| language.used.as_ref());
        let fonts =
            used.filter_map(|(content, pack)| language_fonts::font(content, pack, &self.fonts));
        let fonts = fonts.collect();
        let used = languages.into_iter().filter_map(|language| language.used);
        let languages = Languages::with_user_packs(used.map(|(_, pack)| pack).collect());
        Ok(Library {
            installed,
            loaded: LoadedPacks {
                themes,
                languages: languages.or(Err(PackFailure::Program))?,
                fonts,
            },
        })
    }

    fn load_themes(
        &self,
        kept: &mut KeptPacks,
    ) -> Result<(Themes, Vec<InstalledPack>), PackFailure> {
        let folder = self.folder(PackKind::Theme)?;
        let mut candidates = kept.read(folder, &THEMES, user_packs::theme)?;
        let (default, bundled) = self.bundled.as_ref();
        // A theme also depends on its base theme. Whatever is still refused after the kept files
        // took its place stays out.
        let mut themes = Vec::new();
        for _ in ATTEMPTS {
            let used = candidates.iter().filter_map(|one| one.used.as_ref());
            let packs = used.map(|(_, pack)| pack.clone()).collect();
            let (installed, refused) = spwk_theme::api::install(default, bundled, packs);
            themes = installed;
            for one in refused {
                let mut candidates = candidates.iter_mut();
                if let Some(candidate) = candidates.find(|candidate| candidate.id == one.id) {
                    kept.replace(candidate, &one.error.into(), user_packs::theme);
                }
            }
        }
        kept.keep(&candidates);
        let summaries = summaries(
            &candidates,
            |pack| theme_summary(pack.manifest()),
            PackKind::Theme,
        );
        let themes = [bundled.clone(), themes].concat();
        Ok(((default.clone(), themes), summaries))
    }
    /// Looks through the pack in the archive `file`, or in the folder of the manifest `file`.
    pub(crate) fn check(
        &self,
        file: &FileLocation,
        memory: &mut Memory,
    ) -> Result<(CheckedPack, Option<ReadyPack>), PackFailure> {
        let (kind, content) = read(file)?;
        let library = self.load(memory)?;
        let (pack, findings) = match kind {
            PackKind::Theme => self.check_theme(&content, &library),
            PackKind::Language => self.check_language(&content, &library)?,
        };
        let mut installed = library.installed.into_iter();
        let old = pack
            .as_ref()
            .and_then(|pack| installed.find(|one| one.kind == kind && one.id == pack.id));
        let mut original = None;
        if let Some(theme) = pack.as_ref().filter(|_| kind == PackKind::Theme) {
            let folder = self.folder(kind)?;
            let previous = memory.themes.previous_profile(old.as_ref());
            let checked = previous.and_then(|previous| {
                spwk_user_packs::api::check_installation(
                    folder,
                    &theme.id,
                    &content.files,
                    target(kind, previous),
                )?;
                Ok(previous)
            });
            match checked {
                Ok(previous) => original = previous.cloned(),
                Err(problem) => {
                    let (pack, findings) = unreadable(&problem);
                    return Ok((
                        CheckedPack {
                            pack,
                            findings,
                            replaces: None,
                        },
                        None,
                    ));
                }
            }
        }
        let ready = pack.as_ref().map(|pack| ReadyPack {
            kind,
            id: pack.id.clone(),
            files: content.files,
            original,
        });
        let checked = CheckedPack {
            pack,
            replaces: old
                .map(|old| old.version)
                .filter(|version| !version.is_empty()),
            findings,
        };
        Ok((checked, ready))
    }

    fn check_theme(
        &self,
        content: &PackContent,
        library: &Library,
    ) -> (Option<InstalledPack>, Vec<PackFinding>) {
        let (default, bundled) = self.bundled.as_ref();
        let users = library.loaded.themes.1.get(bundled.len()..);
        let check = user_packs::with_theme(content, |source| {
            spwk_theme::api::check(source, default, bundled, users.unwrap_or_default())
        });
        let check = match check {
            Ok(check) => check,
            Err(problem) => return unreadable(&problem),
        };
        let pack = check
            .theme
            .as_ref()
            .map(|theme| theme_summary(theme.manifest()));
        let findings = check.findings.into_iter().map(PackFinding::Theme);
        (pack, findings.collect())
    }

    fn check_language(
        &self,
        content: &PackContent,
        library: &Library,
    ) -> Result<(Option<InstalledPack>, Vec<PackFinding>), PackFailure> {
        let languages = &library.loaded.languages;
        let check =
            user_packs::with_language(content, |source| spwk_l10n::api::check(source, languages));
        let check = match check {
            Ok(check) => check.or(Err(PackFailure::Program))?,
            Err(problem) => return Ok(unreadable(&problem)),
        };
        let mut findings: Vec<_> = check
            .findings
            .into_iter()
            .map(PackFinding::Language)
            .collect();
        let Some(pack) = check.pack else {
            return Ok((None, findings));
        };
        if let Err(problem) = language_fonts::sound_language(content) {
            return Ok(unreadable(&problem));
        }
        let missing = language_fonts::missing_family(&pack, &self.fonts);
        findings.extend(missing.map(PackFinding::NoFont));
        Ok((Some(language_summary(&pack)), findings))
    }

    /// Puts a pack that was looked through in the place of its version there.
    pub(crate) fn install(&self, pack: &ReadyPack) -> Result<(), PackFailure> {
        let folder = self.folder(pack.kind)?;
        let files = &NativeFileService;
        Ok(spwk_user_packs::api::install(
            files,
            folder,
            &pack.id,
            &pack.files,
            target(pack.kind, pack.original.as_ref()),
        )?)
    }

    pub(crate) fn remove(&self, kind: PackKind, id: &str) -> Result<(), PackFailure> {
        Ok(spwk_user_packs::api::remove(self.folder(kind)?, id)?)
    }
}

/// Writes the files with which an author begins into the new folder `place`.
pub(crate) fn write_template(kind: PackKind, place: &FileLocation) -> Result<(), PackFailure> {
    let file = |name: &str, text: &str| PackFile {
        name: name.to_owned(),
        content: text.into(),
    };
    let files: Vec<_> = match kind {
        PackKind::Theme => {
            let template = spwk_theme::api::template().into_iter();
            template.map(|one| file(one.name, &one.text)).collect()
        }
        PackKind::Language => {
            let template = spwk_l10n::api::template().into_iter();
            template.map(|one| file(one.name, one.text)).collect()
        }
    };
    let service = &NativeFileService;
    Ok(spwk_user_packs::api::create(service, place, &files)?)
}

/// Reads the files of a pack and tells what it holds.
fn read(file: &FileLocation) -> Result<(PackKind, PackContent), PackFailure> {
    let kinds = [(PackKind::Theme, &THEMES), (PackKind::Language, &LANGUAGES)];
    let extension = file.as_path().extension().and_then(OsStr::to_str);
    if extension.is_some_and(|extension| extension.eq_ignore_ascii_case("zip")) {
        let archive = NativeFileService.read(file, MAX_ARCHIVE_SIZE)?;
        for (kind, shape) in kinds {
            match spwk_user_packs::api::unpack(&archive, shape) {
                Err(PackProblem::NoManifest(_)) => {}
                content => return Ok((kind, content?)),
            }
        }
        return Err(PackFailure::NoPack);
    }
    let name = file.name();
    let kind = kinds.into_iter().find(|(_, shape)| shape.manifest == name);
    let folder = file.as_path().parent().map(ToOwned::to_owned);
    let ((kind, shape), folder) = kind.zip(folder).ok_or(PackFailure::NoPack)?;
    let folder = FileLocation::new(folder);
    let content = spwk_user_packs::api::read_folder(&NativeFileService, &folder, shape)?;
    Ok((kind, content))
}

fn unreadable(problem: &impl ToString) -> (Option<InstalledPack>, Vec<PackFinding>) {
    let finding = PackFinding::Unreadable(problem.to_string());
    (None, vec![finding])
}

fn summaries<T>(
    candidates: &[Candidate<T>],
    summary: impl Fn(&T) -> InstalledPack,
    kind: PackKind,
) -> Vec<InstalledPack> {
    let summaries = candidates.iter().map(|candidate| {
        let known = candidate.used.as_ref().map(|(_, pack)| summary(pack));
        InstalledPack {
            state: candidate.state.clone(),
            ..known.unwrap_or_else(|| InstalledPack {
                kind,
                id: candidate.id.clone(),
                names: BTreeMap::new(),
                version: String::new(),
                state: PackState::Used,
            })
        }
    });
    summaries.collect()
}
fn theme_summary(manifest: &Manifest) -> InstalledPack {
    let mut names = manifest.names.clone();
    names.insert(String::new(), manifest.name.clone());
    InstalledPack {
        kind: PackKind::Theme,
        id: manifest.id.clone(),
        names,
        version: manifest.version.clone(),
        state: PackState::Used,
    }
}

fn language_summary(pack: &LanguagePack) -> InstalledPack {
    let manifest = pack.manifest();
    InstalledPack {
        kind: PackKind::Language,
        id: manifest.tag.clone(),
        names: BTreeMap::from([(manifest.tag.clone(), manifest.native_name.clone())]),
        version: manifest.version.clone(),
        state: PackState::Used,
    }
}
