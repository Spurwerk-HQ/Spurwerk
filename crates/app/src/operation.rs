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
use crate::stop_path::Trigger;
use crate::window_supervision::Stations;
use crate::window_supervision::WindowSupervision;

/// Gives a connection the way for its events.
pub(crate) type EventSinks<'a> = &'a dyn Fn(ConnectionId) -> Box<dyn EventSink>;

/// A connection with its priority lane.
pub(crate) type WiredConnection = (Connection, Box<dyn StopLane>);

/// The window's ends of the operation.
#[derive(Debug)]
pub(crate) struct Operation<C> {
    pub(crate) runtime: RuntimeThread,
    pub(crate) stop: StopPath,
    pub(crate) trigger: Trigger<C>,
    /// Watches over the windows.
    pub(crate) windows: WindowSupervision<C>,
    /// Why threads of the emergency stop run at normal priority.
    pub(crate) refused: Vec<thread_priority::Error>,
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
            watchdog: connection.backend.capabilities().connection_watchdog,
            writer: lane,
        };
        (connection, lane)
    };
    let (connections, lanes): (Vec<_>, _) = connect(&|connection| inbox.sink(connection))
        .into_iter()
        .map(wire)
        .unzip();
    let StartedPath {
        path: stop,
        trigger,
        hearts,
        refused,
    } = StopPath::start(scope, clock.clone(), lanes)?;
    let stations = if connections.is_empty() {
        Stations::None
    } else {
        Stations::Connected
    };
    let windows = WindowSupervision::start(scope, hearts.windows, stations)?;
    let runtime = RuntimeThread::start(scope, (clock, hearts.runtime), inbox, connections)?;
    Ok(Operation {
        runtime,
        stop,
        trigger,
        windows,
        refused,
    })
}
