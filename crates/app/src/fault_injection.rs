// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The proof of the emergency stop (R-SAFE-11, ADR-0011 rule 9): how long a stop takes from its
//! input to the peer while other parts of the program are broken.
//!
//! Any backend whose test peer is a [`BackendFixture`] runs through it.

use std::panic::resume_unwind;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionId;
use spwk_runtime::api::Connection;
use spwk_shared_kernel::api::Clock as _;
use spwk_shared_kernel::api::Timestamp;
use spwk_testkit::api::BackendFixture;
use spwk_testkit::api::PeerFrame;
use spwk_testkit::api::QueueFlow;
use spwk_testkit::api::measure_alone;
use spwk_ui::api::StopTrigger as _;
use spwk_ui::api::Supervision as _;

use crate::fault_injection::fault::Fault;
use crate::fault_injection::fault::Injection;
use crate::fault_injection::hang::Hang;
use crate::operation;
use crate::operation::Operation;
use crate::operation::WiredConnection;
use crate::system_clock::SystemClock;

mod fault;
mod hang;
mod sabotage;

/// How often a stop is measured under one fault.
const RUNS: usize = 40;
/// How often a silent thread is measured; every run lasts as long as its limit.
const SILENT_RUNS: usize = 5;
/// The share of the runs, in per cent, that has to keep the bound.
const PERCENTILE: usize = 95;
/// The bound of the hosted runners. It is the budget of the reference hardware (O-45).
const BOUND: Duration = Duration::from_millis(50);
/// When a stop counts as lost, longer than the limit of every watched thread.
const ARRIVAL_LIMIT: Duration = Duration::from_secs(5);
/// How long the peer is watched after a stop.
const AFTERMATH: Duration = Duration::from_millis(20);
const POLL: Duration = Duration::from_micros(200);

/// Puts something between the program and the backend with its lane.
type Wiring<'a> = &'a (dyn Fn(WiredConnection) -> WiredConnection + Sync);

/// How a stop failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    /// The runtime did not take over the peer in [`ARRIVAL_LIMIT`].
    NoStart,
    /// The stop did not arrive in [`ARRIVAL_LIMIT`].
    Lost,
    /// A command reached the peer between the stop and its release.
    CommandAfterStop,
    /// The stops took this long at [`PERCENTILE`], more than [`BOUND`].
    Late(Duration),
}

/// Stops the layout again and again under `fault`, each time with a new peer from `create`.
fn check_input<F: Peer>(
    create: impl Fn() -> F,
    wiring: Wiring<'_>,
    fault: Fault,
) -> Result<(), Failure> {
    let run = |_| {
        let clock = SystemClock::new();
        measure(&create(), clock, wiring, fault, |_hang, operation| {
            let at = clock.now();
            operation.trigger.trigger(StopInput::Shortcut);
            at
        })
    };
    let latencies: Result<Vec<_>, _> = measure_alone(|| (0..RUNS).map(run).collect());
    judge(latencies?)
}

/// Lets a thread fall silent, several times at once, each with a new peer from `create`.
fn check_silence<F: Peer>(
    create: impl Fn() -> F + Sync,
    wiring: Wiring<'_>,
    silent: Watched,
) -> Result<(), Failure> {
    let run = || {
        let fault = match silent {
            Watched::Runtime => Fault::HungRuntime,
            Watched::Windows => Fault::BlockedWindows,
        };
        let clock = SystemClock::new();
        // The last sign of life comes right after the time that each of them returns, so that the
        // measured latency is never too short.
        let latency = measure(
            &create(),
            clock,
            wiring,
            fault,
            |hang, operation| match silent {
                Watched::Runtime => hang.passed_at().unwrap(),
                Watched::Windows => {
                    let at = clock.now();
                    operation.windows.beat();
                    at
                }
            },
        );
        latency.map(|latency| latency.saturating_sub(silent.limit()))
    };
    let run_all = || {
        thread::scope(|scope| {
            let runs: Vec<_> = (0..SILENT_RUNS).map(|_| scope.spawn(run)).collect();
            let join = |run: thread::ScopedJoinHandle<'_, _>| {
                run.join().unwrap_or_else(|panic| resume_unwind(panic))
            };
            runs.into_iter().map(join).collect()
        })
    };
    let latencies: Result<Vec<_>, _> = measure_alone(run_all);
    judge(latencies?)
}

/// What the suite asks of the fixture of a backend.
trait Peer: BackendFixture<Backend: 'static, Lane: 'static> + Sync {}

impl<F: BackendFixture<Backend: 'static, Lane: 'static> + Sync> Peer for F {}

/// Runs the program with `peer`, injects `fault`, lets `cause` cause a stop and returns how long
/// after the time that `cause` returns it arrived.
fn measure<F: Peer>(
    peer: &F,
    clock: SystemClock,
    wiring: Wiring<'_>,
    fault: Fault,
    cause: impl FnOnce(&Hang, &Operation<SystemClock>) -> Timestamp,
) -> Result<Duration, Failure> {
    let hang = Hang::new(clock);
    thread::scope(|scope| {
        let started = operation::start(scope, clock, |events| {
            let id = ConnectionId::new(1);
            let (backend, lane) = peer.connect(events(id), Box::new(clock));
            let connection = Connection {
                id,
                name: "Peer".to_owned(),
                backend: Box::new(backend),
            };
            vec![wiring(hang.wire((connection, Box::new(lane))))]
        });
        let mut operation = started.unwrap();
        // The threads of the scope end in any case, also when a check below fails.
        let _end = hang.end_with_this();
        wait_until(|| !peer.frames().is_empty(), Failure::NoStart)?;
        let injection = Injection::start(scope, fault, peer, &hang, &mut operation.runtime);

        let caused_at = cause(&hang, &operation);
        wait_until(|| !peer.stops().is_empty(), Failure::Lost)?;
        let arrived_at = peer.stops().first().copied().unwrap();

        // What waited may move again and must not reach the peer before the release.
        peer.set_queue(QueueFlow::Free);
        injection.end();
        hang.end();
        thread::sleep(AFTERMATH);
        expect_silence(&peer.frames())?;
        Ok(arrived_at.since(caused_at))
    })
}

fn wait_until(is_reached: impl Fn() -> bool, failure: Failure) -> Result<(), Failure> {
    let start = Instant::now();
    while !is_reached() {
        if start.elapsed() > ARRIVAL_LIMIT {
            return Err(failure);
        }
        thread::sleep(POLL);
    }
    Ok(())
}

/// No switching follows the stop, which is not released yet.
fn expect_silence(frames: &[PeerFrame]) -> Result<(), Failure> {
    let after_stop = frames
        .iter()
        .skip_while(|frame| **frame != PeerFrame::StopLocomotives);
    let is_switching =
        |frame: &PeerFrame| matches!(frame, PeerFrame::Command(Command::SwitchTrackPower(_)));
    if after_stop.copied().any(|frame| is_switching(&frame)) {
        return Err(Failure::CommandAfterStop);
    }
    Ok(())
}

fn judge(mut latencies: Vec<Duration>) -> Result<(), Failure> {
    latencies.sort_unstable();
    let rank = (latencies.len() * PERCENTILE).div_ceil(100);
    let at_percentile = latencies[rank - 1];
    let longest = latencies[latencies.len() - 1];
    #[expect(clippy::print_stdout, reason = "the measured times are the evidence")]
    {
        println!("{PERCENTILE} % within {at_percentile:?}, longest {longest:?}");
    }
    if at_percentile > BOUND {
        return Err(Failure::Late(at_percentile));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
