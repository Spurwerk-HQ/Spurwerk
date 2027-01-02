// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The proof of the emergency stop (R-SAFE-11, ADR-0011 rule 9): how long a stop takes from its
//! input to every command station while other parts of the program are broken, and that nothing
//! starts again after its release.
//!
//! Any backend whose test peer is a [`BackendFixture`] runs through it.

use std::panic::resume_unwind;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use spwk_emergency_stop::api::Stop;
use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::CONNECTION_LIMIT;
use spwk_shared_kernel::api::Timestamp;
use spwk_testkit::api::BackendFixture;
use spwk_testkit::api::measure_alone;

use crate::fault_injection::fault::Fault;
use crate::fault_injection::rig::Question;
use crate::fault_injection::sabotage::Sabotage;
use crate::fault_injection::screen::Screen;

mod fault;
mod hang;
mod rig;
mod sabotage;
mod screen;
mod window;

/// How often a stop is measured under one fault.
const RUNS: usize = 40;
/// How often a silence is measured; every run lasts as long as its limit.
const SILENT_RUNS: usize = 6;
/// How far from the limit of a lost connection, in milliseconds, a silent command station answers
/// again.
const DISTANCES: [u64; 4] = [0, 1, 5, 20];
/// Every so many runs the peers are watched for longer after the release.
const LONG_RUN: usize = 10;
/// The share of the runs, in per cent, that has to keep the bound.
const PERCENTILE: usize = 95;
/// The bound of the hosted runners, which is the budget of the reference hardware (O-45). The virtual
/// Macs wake a waiting thread up to a few hundred milliseconds late, so there the bound only shows
/// that nothing holds the stop up.
const BOUND: Duration = if cfg!(target_os = "macos") {
    Duration::from_millis(500)
} else {
    Duration::from_millis(50)
};
/// When a stop counts as lost, longer than the limit of every watched thread.
const ARRIVAL_LIMIT: Duration = Duration::from_secs(5);
/// How long the layout may take to come to rest. No watched thread may stop it meanwhile, which would
/// hide that it ran on.
const REST_LIMIT: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_micros(200);

/// What stops the layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    /// The user presses the control in a window.
    Control,
    /// The user at the keyboard.
    Shortcut,
    /// Someone at the first command station itself.
    StopKey,
    /// The connection to the second command station breaks.
    LostConnection,
    /// The second command station answers nothing any more, while the first goes on.
    SilentPeer,
    /// The program ends without having asked.
    End,
    /// The operating system ends the program.
    SystemEnd,
    /// A thread gives no sign of life any more.
    Silence(Watched),
}

/// How a stop failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    /// The program did not take over the command stations in [`ARRIVAL_LIMIT`].
    NoStart,
    /// What had to be broken did not break in [`ARRIVAL_LIMIT`].
    NoFault,
    /// The window did not ask before it closed, or asked without need.
    WrongQuestion,
    /// The window did not close after everything had stopped, or closed before.
    WrongEnd,
    /// The layout stopped although nobody wanted that.
    Unwanted,
    /// A peer or window had already seen this stop before the user answered.
    BeforeAnswer(Stop),
    /// The latch recorded a different first stop, or one before its cause.
    WrongStop {
        expected: StopCause,
        earliest: Timestamp,
        observed: Stop,
    },
    /// The stop did not arrive in [`ARRIVAL_LIMIT`].
    Lost,
    /// A track kept its power although the stop had arrived.
    NoEffect,
    /// A stop arrived before its cause.
    Early,
    /// A command reached a command station between the stop and its release.
    CommandAfterStop,
    /// The release did not end the stop.
    NoRelease,
    /// Something from before the stop reached a command station after the release.
    CommandAfterRelease,
    /// The stops took this long at [`PERCENTILE`], more than [`BOUND`].
    Late(Duration),
}

/// When what was broken works again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Repair {
    BeforeRelease,
    AfterRelease,
}

/// How long the command stations are watched after the release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Watch {
    Short,
    /// Longer than the runtime keeps a command to a locomotive back.
    Long,
}

/// One stop that is measured.
#[derive(Clone, Copy, Debug)]
struct Scene {
    sabotage: Sabotage,
    fault: Fault,
    cause: Cause,
    repair: Repair,
    watch: Watch,
}

/// What the suite asks of the fixture of a backend.
trait Peer: BackendFixture<Backend: 'static, Lane: 'static> + Sync {}

impl<F: BackendFixture<Backend: 'static, Lane: 'static> + Sync> Peer for F {}

impl Scene {
    /// The scene of the run with number `run`.
    const fn new(sabotage: Sabotage, (cause, fault): (Cause, Fault), run: usize) -> Self {
        // A thread that is still silent stops the layout again at once.
        let repair = if run.is_multiple_of(2) || matches!(cause, Cause::Silence(_)) {
            Repair::BeforeRelease
        } else {
            Repair::AfterRelease
        };
        let watch = if run % LONG_RUN == 1 {
            Watch::Long
        } else {
            Watch::Short
        };
        Self {
            sabotage,
            fault,
            cause,
            repair,
            watch,
        }
    }
}

/// Stops the layout through `cause` again and again under `fault`, each time with new peers from
/// `create`.
fn check_cause<F: Peer>(
    create: impl Fn() -> F,
    sabotage: Sabotage,
    broken: (Cause, Fault),
) -> Result<(), Failure> {
    let mut screen = Screen::open();
    let run = |run| {
        let scene = Scene::new(sabotage, broken, run);
        rig::measure([&create(), &create()], scene, &mut screen)
    };
    let latencies: Result<Vec<_>, _> = measure_alone(|| (0..RUNS).map(run).collect());
    judge(latencies?)
}

/// Measures the stop while quitting, with a new pair of peers for each run.
fn check_quit<F: Peer>(create: impl Fn() -> F, question: Question) -> Result<(), Failure> {
    let runs = match question {
        Question::Confirm { .. } => RUNS,
        Question::Unanswered => SILENT_RUNS,
    };
    let run = |_| rig::quit([&create(), &create()], question);
    let latencies: Result<Vec<_>, _> = measure_alone(|| (0..runs).map(run).collect());
    judge(latencies?)
}

/// Stops the layout through `cause`, a silence, several times at once, each with new peers from
/// `create`.
fn check_silence<F: Peer>(create: impl Fn() -> F + Sync, cause: Cause) -> Result<(), Failure> {
    let fault = if cause == Cause::Silence(Watched::Runtime) {
        Fault::HungRuntime
    } else {
        Fault::BlockedWindows
    };
    let run = |run| {
        let scene = Scene::new(Sabotage::None, (cause, fault), run);
        rig::measure([&create(), &create()], scene, &mut Screen::open())
    };
    let latencies = measure_alone(|| run_at_once(0..SILENT_RUNS, run));
    judge(latencies?)
}

/// Lets a command station answer again right before and right after it counts as lost, each time with
/// new peers from `create`.
fn check_return<F: Peer>(create: impl Fn() -> F + Sync) -> Result<(), Failure> {
    let silences = DISTANCES.into_iter().flat_map(|distance| {
        let distance = Duration::from_millis(distance);
        [
            CONNECTION_LIMIT.saturating_sub(distance),
            CONNECTION_LIMIT + distance,
        ]
    });
    let run = |silence| rig::fall_silent([&create(), &create()], silence);
    let results: Result<Vec<()>, _> = measure_alone(|| run_at_once(silences, run));
    results.map(drop)
}

/// Runs `run` with every one of `inputs`, each on a thread of its own.
fn run_at_once<I: Send, T: Send>(
    inputs: impl IntoIterator<Item = I>,
    run: impl Fn(I) -> Result<T, Failure> + Sync,
) -> Result<Vec<T>, Failure> {
    let run = &run;
    thread::scope(|scope| {
        let start = |input| scope.spawn(move || run(input));
        let runs: Vec<_> = inputs.into_iter().map(start).collect();
        let join = |run: thread::ScopedJoinHandle<'_, _>| {
            run.join().unwrap_or_else(|panic| resume_unwind(panic))
        };
        runs.into_iter().map(join).collect()
    })
}

fn wait_until(is_reached: impl FnMut() -> bool, failure: Failure) -> Result<(), Failure> {
    wait_within(ARRIVAL_LIMIT, is_reached, failure)
}

fn wait_within(
    limit: Duration,
    mut is_reached: impl FnMut() -> bool,
    failure: Failure,
) -> Result<(), Failure> {
    let start = Instant::now();
    while !is_reached() {
        if start.elapsed() > limit {
            return Err(failure);
        }
        thread::sleep(POLL);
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
