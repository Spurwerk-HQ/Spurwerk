// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Keeping what the protocol monitor recorded in a file (R-HW-20).

use std::collections::BTreeMap;
use std::fmt::Debug;

use spwk_hal::api::ConnectionId;
use spwk_ports_platform::api::FileLocation;

use crate::message_desk::MonitorEntry;

/// Writes the record of the protocol monitor into a file. No call waits.
pub trait RecordStore: Debug {
    /// Begins to write `record` into `file`, which the user chose.
    fn save(&mut self, file: FileLocation, record: MessageRecord);

    /// What became of the last record, told once.
    fn saved(&mut self) -> Option<Result<(), RecordProblem>>;
}

/// What the protocol monitor recorded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageRecord {
    /// The names that the user gave the connections.
    pub connections: BTreeMap<ConnectionId, String>,
    /// The messages and the gaps between them, the oldest first.
    pub entries: Vec<MonitorEntry>,
}

/// Why a record was not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecordProblem {
    /// The folder does not exist.
    NoFolder,
    /// The file or its folder is protected.
    Denied,
    /// The disk is full.
    NoSpace,
    /// Something else went wrong.
    NotWritten,
}
