// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::docking::StoredArea;
pub use crate::docking::StoredArrangement;
pub use crate::docking::StoredPart;
pub use crate::docking::StoredPlace;
pub use crate::docking::StoredWindow;
pub use crate::full_screen::StoredMonitor;
pub use crate::migration::schema_version;
pub use crate::problem::SaveError;
pub use crate::problem::SettingsProblem;
pub use crate::settings::Settings;
pub use crate::store::SettingsStore;
