// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::data_root::DataRoot;
pub use crate::error::DataRootError;
pub use crate::error::Problem;
pub use crate::layout::Section;
pub use crate::override_list::record_override;
pub use crate::pack_folder::PackFile;
pub use crate::pack_folder::PackFolder;
pub use crate::pack_folder::PackFolderError;
pub use crate::pack_folder::PackFolderProblem;
pub use crate::pack_folder::PackShape;
pub use crate::pack_folder::read_packs;
pub use crate::program_version::ProgramVersion;
pub use crate::removal::remove;
