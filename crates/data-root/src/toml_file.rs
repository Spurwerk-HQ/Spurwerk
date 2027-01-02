// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading the files of the layout, all of them TOML.

use serde::de::DeserializeOwned;
use spwk_shared_kernel::api::check_toml_depth;

use crate::error::Problem;

/// What `content` holds.
///
/// # Errors
///
/// Returns [`Problem::Damaged`] when it is no TOML of this form or nests too deep.
pub(crate) fn parse<T: DeserializeOwned>(content: &[u8]) -> Result<T, Problem> {
    check_toml_depth(content).or(Err(Problem::Damaged))?;
    toml::from_slice(content).or(Err(Problem::Damaged))
}
