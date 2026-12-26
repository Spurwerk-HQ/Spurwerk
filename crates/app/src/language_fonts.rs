// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The fonts that languages of the user bring or name (04 §7.6).

use spwk_l10n::api::FontChoice;
use spwk_l10n::api::Pack as LanguagePack;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::FileLocation;
use spwk_ui::api::LanguageFont;
use spwk_user_packs::api::PackContent;
use spwk_user_packs::api::PackFont;
use spwk_user_packs::api::PackProblem;

use crate::user_packs;
use crate::user_packs::PackRefusal;

/// Reads a language pack like [`user_packs::language`] and refuses it for a font that nothing can
/// be drawn with.
pub(crate) fn sound_language(content: &PackContent) -> Result<(String, LanguagePack), PackRefusal> {
    let (tag, pack) = user_packs::language(content)?;
    if let Some(FontChoice::File { name, .. }) = &pack.manifest().font
        && of_file(content, name).is_none()
    {
        return Err(PackProblem::NoFont(name.clone()).into());
    }
    Ok((tag, pack))
}

/// The font of a language, unless the system lacks it.
pub(crate) fn font(
    content: &PackContent,
    pack: &LanguagePack,
    folders: &[FileLocation],
) -> Option<LanguageFont> {
    let PackFont { content, index } = match pack.manifest().font.as_ref()? {
        FontChoice::File { name, .. } => of_file(content, name)?,
        FontChoice::System(family) => of_system(folders, family)?,
    };
    Some(LanguageFont {
        language: pack.manifest().tag.clone(),
        content,
        index,
    })
}

/// The family that a language names although the system does not have it.
pub(crate) fn missing_family(pack: &LanguagePack, folders: &[FileLocation]) -> Option<String> {
    let Some(FontChoice::System(family)) = &pack.manifest().font else {
        return None;
    };
    of_system(folders, family).is_none().then(|| family.clone())
}

fn of_file(pack: &PackContent, name: &str) -> Option<PackFont> {
    let file = pack.files.iter().find(|file| file.name == name)?;
    spwk_user_packs::api::check_font(file.content.clone(), 0)
}

fn of_system(folders: &[FileLocation], family: &str) -> Option<PackFont> {
    spwk_user_packs::api::find_font(&NativeFileService, folders, family)
}
