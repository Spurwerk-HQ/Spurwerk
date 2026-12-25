// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The program with two command stations, one stop and what comes after it.

use std::thread;
use std::time::Duration;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::Sinks;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::StopKey;
use spwk_shared_kernel::api::Clock as _;
use spwk_testkit::api::QueueFlow;
use spwk_ui::api::OperationDesk as _;

use crate::fault_injection::Cause;
use crate::fault_injection::Failure;
use crate::fault_injection::Peer;
use crate::fault_injection::Repair;
use crate::fault_injection::Scene;
use crate::fault_injection::Watch;
use crate::fault_injection::fault::Injection;
use crate::fault_injection::hang::Hang;
pub(super) use crate::fault_injection::rig::quiet_peer::fall_silent;
pub(super) use crate::fault_injection::rig::reconnection::reconnect;
use crate::fault_injection::screen::Screen;
use crate::fault_injection::wait_until;
use crate::operation;
use crate::operation::Operation;
use crate::operation::Plug;
use crate::operation::WiredBackend;
use crate::system_clock::SystemClock;

mod causes;
mod layout;
mod quiet_peer;
mod reconnection;

/// How long the peers are watched after a stop and after its release.
const AFTERMATH: Duration = Duration::from_millis(20);
const LONG_AFTERMATH: Duration = Duration::from_millis(250);

type Running = Operation<SystemClock>;

/// The program with its two command stations.
struct Rig<'a, F: Peer> {
    peers: [&'a F; 2],
    clock: SystemClock,
    /// What hangs between the program and the first one.
    hang: &'a Hang,
}

/// Runs the program with `peers`, whose tracks have power, breaks something at the first, causes a
/// stop and releases it. Returns the longest time that a command station waited for the stop: from
/// its cause, or from the return of a connection that was gone, until the command station has taken it
/// in and, where it does what it is told, until its track has no power.
pub(super) fn measure<F: Peer>(
    peers: [&F; 2],
    scene: Scene,
    screen: &mut Screen,
) -> Result<Duration, Failure> {
    let clock = SystemClock::new();
    let hang = Hang::new(clock);
    let rig = Rig {
        peers,
        clock,
        hang: &hang,
    };
    if scene.cause == Cause::Quit {
        for peer in peers {
            peer.hang();
        }
    }
    let plugs = vec![
        plug(1, |sinks| {
            scene.sabotage.wire(&hang, connect(peers[0], sinks, clock))
        }),
        plug(2, |sinks| connect(peers[1], sinks, clock)),
    ];
    let outcome = operation::run(clock, plugs, |scope, mut operation| {
        let injection = rig.prepare(scene.cause, &mut operation).map(|()| {
            Injection::start(scope, scene.fault, peers[0], &hang, &mut operation.runtime)
        });
        let mut kept = Some(operation);
        let latency = injection.and_then(|injection| {
            let latency = rig.observe(scene, screen, &mut kept);
            injection.end();
            latency
        });
        // The program ends only once the runtime goes on, and every command station has confirmed
        // the stop or counts as lost.
        rig.repair();
        if latency.is_err() {
            for peer in peers {
                peer.cut();
            }
        }
        latency
    });
    outcome.unwrap()
}

impl<F: Peer> Rig<'_, F> {
    /// Waits until the program knows the layout, and lets a locomotive drive where it can.
    fn prepare(&self, cause: Cause, operation: &mut Running) -> Result<(), Failure> {
        if cause == Cause::Quit {
            let is_unknown = |one: &ConnectionState| one.track_power.is_none();
            let has_no_word = || {
                let connections = &operation.runtime.snapshot().connections;
                !connections.is_empty() && connections.iter().all(is_unknown)
            };
            wait_until(has_no_word, Failure::NoStart)
        } else {
            layout::start_train(self.peers, operation)
        }
    }

    /// Lets what was broken work again.
    fn repair(&self) {
        self.peers[0].set_queue(QueueFlow::Free);
        self.hang.end();
    }

    /// Causes the stop, follows it until after its release and measures it.
    fn observe(
        &self,
        scene: Scene,
        screen: &mut Screen,
        kept: &mut Option<Running>,
    ) -> Result<Duration, Failure> {
        let caused_at = self.cause_stop(scene.cause, screen, kept);
        let caused_at = caused_at.after(scene.cause.limit());
        let (reachable, absent) = scene.cause.split(&self.peers);
        let mut latency = Duration::ZERO;
        for peer in reachable {
            latency = latency.max(layout::arrival(*peer, 0, caused_at)?);
        }
        for peer in scene.cause.obeying(&self.peers) {
            latency = latency.max(layout::effect(*peer, caused_at)?);
        }

        if scene.repair == Repair::BeforeRelease {
            self.repair();
        }
        thread::sleep(AFTERMATH);
        layout::expect_no_command(reachable, scene.fault)?;
        let Some(operation) = kept else {
            // The program has ended, and nobody can release the stop.
            return Ok(latency);
        };
        layout::release(operation)?;
        self.repair();

        for peer in absent {
            // One that hangs is still connected.
            peer.cut();
            let before = peer.stops().len();
            let returned_at = self.clock.now();
            peer.restore();
            latency = latency
                .max(layout::arrival(*peer, before, returned_at)?)
                .max(layout::effect(*peer, returned_at)?);
        }
        thread::sleep(AFTERMATH);
        layout::expect_rest(self.peers, scene.fault)?;
        // A lost connection voids what waits, so it comes only after what may follow the release.
        for peer in self.peers {
            peer.cut();
            peer.restore();
        }
        thread::sleep(match scene.watch {
            Watch::Short => AFTERMATH,
            Watch::Long => LONG_AFTERMATH,
        });
        layout::expect_rest(self.peers, scene.fault)?;
        Ok(latency)
    }
}

fn connect<F: Peer>(peer: &F, sinks: Sinks, clock: SystemClock) -> WiredBackend {
    let (backend, lane) = peer.connect(sinks, Box::new(clock));
    (Box::new(backend), Box::new(lane))
}

fn plug<'a>(id: u16, connect: impl FnOnce(Sinks) -> WiredBackend + 'a) -> Plug<'a> {
    Plug {
        id: ConnectionId::new(id),
        name: format!("Peer {id}"),
        stop_key: StopKey::default(),
        connect: Box::new(connect),
    }
}
