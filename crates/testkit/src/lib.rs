// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Contract suites and fakes of the extension points, for tests only (07 §3.2).

mod alarm_contract;
mod alone;
pub mod api;
mod backend_contract;
mod contract;
mod driving_contract;
mod fake_backend;
mod fake_clock;
mod fake_file_service;
mod fake_peer;
mod file_service_contract;
mod message_contract;
mod no_alarms;
mod no_messages;
mod order_contract;
mod specification;
mod stop_contract;
mod storage_contract;
mod test_folder;
mod track_contract;
