// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::article_update::ArticleUpdate;
pub use crate::article_use::ArticleReference;
pub use crate::article_use::ArticleUse;
pub use crate::command::Command;
pub use crate::command::CommandError;
pub use crate::copied::Copied;
pub use crate::copied::CopyError;
pub use crate::edit_summary::EditKind;
pub use crate::edit_summary::EditSummary;
pub use crate::editor::Editor;
pub use crate::editor::Outcome;
pub use crate::listed_parts::ListedPart;
pub use crate::listed_parts::ListedParts;
pub use crate::part_comparison::Balance;
pub use crate::part_comparison::ComparedPart;
pub use crate::part_comparison::PartComparison;
pub use crate::parts::Part;
pub use crate::parts::PartKind;
pub use crate::project::Project;
pub use crate::project::ProjectError;
pub use crate::settings::GREATEST_KINK;
pub use crate::settings::GRID_SPACINGS;
pub use crate::settings::ProjectSettings;
pub use crate::settings::ProjectSettingsError;
