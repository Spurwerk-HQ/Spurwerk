// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What runs the layout beside the windows: the emergency-stop path and the operation runtime.

use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::io;
use std::sync::Arc;
use std::thread;
use std::thread::Scope;

use spwk_hal::api::Backend;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::Sinks;
use spwk_hal::api::StopLane;
use spwk_hal::api::Turns;
use spwk_runtime::api::Connection;
use spwk_runtime::api::StopKey;
use spwk_shared_kernel::api::Clock;

use crate::message_inbox::MessageInbox;
use crate::operation::operation_end::OperationEnd;
use crate::runtime_thread::RuntimeInbox;
use crate::runtime_thread::RuntimeThread;
use crate::stop_path::AlarmInbox;
use crate::stop_path::Lane;
use crate::stop_path::PathEnd;
use crate::stop_path::StartedPath;
use crate::stop_path::StopPath;
use crate::stop_path::Trigger;
use crate::window_supervision::Stations;
use crate::window_supervision::WindowSupervision;

pub(crate) mod operation_end;

/// A backend with its priority lane.
pub(crate) type WiredBackend = (Box<dyn Backend>, Box<dyn StopLane>);

/// A connection that the start of the operation makes.
pub(crate) struct Plug<'a> {
    pub(crate) id: ConnectionId,
    /// The name that the user gave the connection.
    pub(crate) name: String,
    /// Whether a stop key of the command station is within reach.
    pub(crate) stop_key: StopKey,
    /// Connects to the command station, which tells the sinks what happens.
    pub(crate) connect: Box<dyn FnOnce(Sinks) -> WiredBackend + 'a>,
}

/// The window's ends of the operation.
///
/// The fields are dropped in their order, so that the end of the operation comes last.
#[derive(Debug)]
pub(crate) struct Operation<C: Clock> {
    pub(crate) runtime: RuntimeThread,
    /// What the protocol monitor shows.
    pub(crate) messages: MessageInbox,
    pub(crate) stop: StopPath,
    pub(crate) trigger: Trigger<C>,
    /// Watches over the windows.
    pub(crate) windows: WindowSupervision<C>,
    /// Why threads of the emergency stop run at normal priority.
    pub(crate) refused: Vec<thread_priority::Error>,
    /// Stops the layout if the program lets go of it while it may run; drop it after the runtime.
    pub(crate) end: OperationEnd<C>,
}

impl Debug for Plug<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let mut plug = formatter.debug_struct("Plug");
        plug.field("id", &self.id).field("name", &self.name);
        plug.finish_non_exhaustive()
    }
}

/// Connects `plugs` and runs `program` with the operation.
///
/// The program starts its other threads in the scope that it gets. When it returns, a layout that
/// may run on is stopped at once. Then those threads finish their work, however long that takes, and
/// the emergency stop ends last (ADR-0011 rule 11).
///
/// # Errors
///
/// Returns the platform's error when a thread of the operation cannot start.
pub(crate) fn run<'env, C, T>(
    clock: C,
    plugs: Vec<Plug<'_>>,
    program: impl for<'scope> FnOnce(&'scope Scope<'scope, 'env>, Operation<C>) -> T,
) -> io::Result<T>
where
    C: Clock + Clone + 'static,
{
    thread::scope(|scope| {
        let (operation, path_end) = start(scope, clock, plugs)?;
        let outcome = thread::scope(|scope| program(scope, operation));
        drop(path_end);
        Ok(outcome)
    })
}

/// Connects `plugs` and starts the operation with them.
///
/// The emergency stop is ready before the runtime sends its first command.
fn start<'scope, C: Clock + Clone + 'scope>(
    scope: &'scope Scope<'scope, '_>,
    clock: C,
    plugs: Vec<Plug<'_>>,
) -> io::Result<(Operation<C>, PathEnd)> {
    let turns = Arc::<Turns>::default();
    let inbox = RuntimeInbox::new(Arc::clone(&turns));
    let alarm_inbox = AlarmInbox::new(turns);
    let messages = MessageInbox::new();
    let plug_in = |plug: Plug<'_>| {
        let Plug {
            id,
            name,
            stop_key,
            connect,
        } = plug;
        let (alarm_sink, alarms) = alarm_inbox.sink(id);
        let (backend, writer) = connect(Sinks {
            events: inbox.sink(id),
            alarms: alarm_sink,
            messages: messages.sink(id),
        });
        let lane = Lane {
            alarms,
            name: name.clone(),
            watchdog: backend.capabilities().connection_watchdog,
            writer,
        };
        let connection = Connection {
            id,
            name,
            stop_key,
            backend,
        };
        (connection, lane)
    };
    let (connections, lanes): (Vec<_>, _) = plugs.into_iter().map(plug_in).unzip();
    let StartedPath {
        path: stop,
        trigger,
        hearts,
        refused,
        watch_end,
        end: path_end,
    } = StopPath::start(scope, clock.clone(), alarm_inbox, lanes)?;
    let stations = if connections.is_empty() {
        Stations::None
    } else {
        Stations::Connected
    };
    let windows = WindowSupervision::start(scope, hearts.windows, stations)?;
    let (runtime, runtime_end) =
        RuntimeThread::start(scope, (clock, hearts.runtime), inbox, connections)?;
    let end = OperationEnd::new(runtime.layout(), runtime_end, trigger.clone(), watch_end);
    let operation = Operation {
        runtime,
        messages,
        stop,
        trigger,
        windows,
        refused,
        end,
    };
    Ok((operation, path_end))
}

#[cfg(test)]
mod tests;
