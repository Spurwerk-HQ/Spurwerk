// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What runs the layout beside the windows: the emergency-stop path and the operation runtime.

use std::io;
use std::thread::Scope;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::EventSink;
use spwk_hal::api::StopLane;
use spwk_runtime::api::Connection;
use spwk_shared_kernel::api::Clock;

use crate::runtime_thread::RuntimeInbox;
use crate::runtime_thread::RuntimeThread;
use crate::stop_path::Lane;
use crate::stop_path::StartedPath;
use crate::stop_path::StopPath;

/// Gives a connection the way for its events.
pub(crate) type EventSinks<'a> = &'a dyn Fn(ConnectionId) -> Box<dyn EventSink>;

/// A connection with its priority lane.
pub(crate) type WiredConnection = (Connection, Box<dyn StopLane>);

/// The window's ends of the operation.
#[derive(Debug)]
pub(crate) struct Operation<C> {
    pub(crate) runtime: RuntimeThread,
    pub(crate) stop: StartedPath<C>,
}

/// Starts the operation with what `connect` connects to the inbox of the runtime.
///
/// The emergency stop is ready before the runtime sends its first command.
pub(crate) fn start<'scope, C: Clock + Clone + 'scope>(
    scope: &'scope Scope<'scope, '_>,
    clock: C,
    connect: impl FnOnce(EventSinks<'_>) -> Vec<WiredConnection>,
) -> io::Result<Operation<C>> {
    let inbox = RuntimeInbox::new();
    let wire = |(connection, lane): WiredConnection| {
        let lane = Lane {
            id: connection.id,
            name: connection.name.clone(),
            writer: lane,
        };
        (connection, lane)
    };
    let (connections, lanes) = connect(&|connection| inbox.sink(connection))
        .into_iter()
        .map(wire)
        .unzip();
    let stop = StopPath::start(scope, clock.clone(), lanes)?;
    let runtime = RuntimeThread::start(scope, clock, inbox, connections)?;
    Ok(Operation { runtime, stop })
}
