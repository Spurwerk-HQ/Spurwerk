// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::bundled::SOURCE_LANGUAGE;
pub use crate::check::LanguageCheck;
pub use crate::check::LanguageFinding;
pub use crate::check::check;
pub use crate::convention::Conventions;
pub use crate::error::LanguageError;
pub use crate::error::LanguageProblem;
pub use crate::error::MessagePlace;
pub use crate::languages::Language;
pub use crate::languages::Languages;
pub use crate::limit::MAX_CATALOGUE_FILES;
pub use crate::limit::MAX_FILE_BYTES;
pub use crate::manifest::FontChoice;
pub use crate::manifest::MANIFEST_NAME;
pub use crate::manifest::Manifest;
pub use crate::manifest::PACK_SCHEMA;
pub use crate::pack::CatalogueFile;
pub use crate::pack::Pack;
pub use crate::pack::PackSource;
pub use crate::template::TemplateFile;
pub use crate::template::template;
pub use crate::translator::Translator;
pub use crate::value::Arguments;
pub use crate::value::Date;
pub use crate::value::Number;
