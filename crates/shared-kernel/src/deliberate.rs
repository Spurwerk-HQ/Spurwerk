// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Breaks the architecture check and the build of the portable layers on purpose.

/// Asks the file system, which no crate of this layer may do.
pub fn exists() -> bool {
    std::fs::exists("deliberate").is_ok()
}

#[cfg(target_arch = "wasm32")]
compile_error!("broken on purpose");
