// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The ports between Spurwerk and the files of other programs and people (07 §3.1).

pub mod api;

mod catalogue_importer;
mod document_exporter;
mod drawn;
mod export_loss;
mod exporter;
mod formula;
mod imported_layout;
mod imported_vehicles;
mod layout_importer;
mod list_importer;
mod vehicle_importer;
