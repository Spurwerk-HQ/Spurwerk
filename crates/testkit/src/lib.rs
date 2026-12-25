// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Contract suites and fakes of the extension points, for tests only (07 §3.2).

pub mod api;
mod backend_contract;
mod contract;
mod fake_backend;
mod fake_clock;
mod fake_file_service;
mod file_service_contract;
mod graphics;
mod storage_contract;
mod test_folder;
