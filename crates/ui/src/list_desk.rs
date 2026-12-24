// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the window learns about lists of articles in files (R-IO-7).

use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::Separator;
use spwk_ports_platform::api::FileLocation;

/// What the user wants to do with a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListPurpose {
    /// Take over its prices.
    Prices,
    /// See its parts beside those of the plan.
    Parts,
}

/// Which list is read and how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRequest {
    /// What it is read for.
    pub purpose: ListPurpose,
    /// The importer.
    pub importer: ComponentId,
    /// The file with the list.
    pub file: FileLocation,
    /// What stands between its fields; without it, the importer recognises that.
    pub separator: Option<Separator>,
}

/// What a list holds, before it changes anything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListPreview {
    /// How it was read.
    pub request: ListRequest,
    /// Its content.
    pub list: ImportedList,
}

/// The file with the prices of the user cannot be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnreadPrices;
