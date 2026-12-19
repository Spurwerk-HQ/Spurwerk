// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Builds the app's threads around the stop path, runs the trials and collects their records.

use std::fmt::Write as _;
use std::io;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::sync_channel;
use std::thread;
use std::time::Duration;

use crate::Config;
use crate::clock::{MS, ms, now_ns, sleep_until};
use crate::lane::{self, LaneParts, LaneSlot, Repeat};
use crate::latch::{self, InputSlot, Latch, Watched};
use crate::link::{self, LinkSpec, Transport};
use crate::load::{self, Hang, QueueEnd};
use crate::peer::{Pace, PeerLog};
use crate::record::{LinkTrial, Source, Trial};

/// Time to fill the queues and let the affinity take effect before the first trial.
const WARM_UP: Duration = Duration::from_secs(3);
/// Longest wait for one trial, watchdog limits included.
const TRIAL_TIMEOUT_NS: u64 = 12_000 * MS;
/// Wait after the confirmations for drive frames that follow the stop.
const GRACE: Duration = Duration::from_millis(50);
/// The heartbeat limits of O-45.
const UI_LIMIT_NS: u64 = 3_000 * MS;
const RUNTIME_LIMIT_NS: u64 = 1_000 * MS;
/// The connection-watchdog heartbeat period of O-45.
const HEARTBEAT_PERIOD_NS: u64 = 200 * MS;
/// Trial numbers of watchdog trials start here.
const WATCHDOG_TRIAL_BASE: u64 = 1_000_000;

/// One connection as the harness sees it.
struct Peer {
    name: &'static str,
    log: Arc<PeerLog>,
    slot: Arc<LaneSlot>,
}

/// The three connections of a run.
fn link_specs(cfg: &Config) -> Vec<LinkSpec> {
    let pace = |interval_ms: u64| {
        if cfg.slow_peers {
            Pace::Interval(interval_ms * MS)
        } else {
            Pace::Fast
        }
    };
    vec![
        LinkSpec {
            name: "udp",
            transport: Transport::Udp,
            frame_len: 20,
            send_interval_ns: MS,
            pace: pace(2),
            window_frames: cfg.window,
        },
        LinkSpec {
            name: "tcp",
            transport: Transport::Tcp {
                nodelay: cfg.tcp_nodelay,
            },
            frame_len: 90,
            send_interval_ns: MS,
            pace: pace(5),
            window_frames: cfg.window,
        },
        LinkSpec {
            name: "serial",
            transport: Transport::Serial { baud: cfg.baud },
            frame_len: 12,
            send_interval_ns: 0,
            pace: Pace::Fast,
            window_frames: cfg.window,
        },
    ]
}

/// A small generator for the random settle time between trials.
struct XorShift(u64);

impl XorShift {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn wait_for(deadline: u64, done: impl Fn() -> bool) {
    while !done() && now_ns() < deadline {
        thread::sleep(Duration::from_millis(1));
    }
}

/// Runs one stop from `start` until every lane is confirmed or lost, then releases the latch.
fn run_trial(latch: &Latch, peers: &[Peer], n: u64, source: Source, start: impl FnOnce()) -> Trial {
    let arm_ns = now_ns();
    let count_from = if source == Source::Input {
        arm_ns
    } else {
        u64::MAX
    };
    for p in peers {
        p.slot.reset_record();
        p.log.arm(n, count_from);
    }
    start();
    let deadline = arm_ns + TRIAL_TIMEOUT_NS;
    wait_for(deadline, || latch.latched() == n);
    wait_for(deadline, || {
        peers.iter().all(|p| {
            p.slot.confirmed_ns.load(Ordering::SeqCst) != 0 || p.slot.lost.load(Ordering::SeqCst)
        })
    });
    thread::sleep(GRACE);
    let r = &latch.record;
    let ok = r.trial.load(Ordering::SeqCst) == n;
    let input_ns = if ok {
        r.input_ns.load(Ordering::SeqCst)
    } else {
        arm_ns
    };
    let latched = if ok {
        r.latched_ns.load(Ordering::SeqCst).saturating_sub(input_ns)
    } else {
        0
    };
    let links = peers
        .iter()
        .map(|p| {
            let s = &p.slot;
            let l = &p.log;
            let get = |v: &std::sync::atomic::AtomicU64| v.load(Ordering::SeqCst);
            LinkTrial::from_times(
                p.name,
                input_ns,
                [
                    get(&s.handed_ns),
                    get(&s.picked_ns),
                    get(&s.wrote_ns),
                    get(&l.loco_stop_ns),
                    get(&l.power_off_ns),
                    get(&s.confirmed_ns),
                ],
                s.lost.load(Ordering::SeqCst),
                get(&s.writes),
                get(&l.frames_ahead),
                get(&l.drive_after_stop),
                get(&s.dropped),
            )
        })
        .collect();
    for p in peers {
        p.log.disarm();
    }
    latch.release();
    Trial {
        n,
        source,
        at_ns: input_ns,
        latched,
        links,
    }
}

/// What a run produced.
pub struct Outcome {
    pub trials: Vec<Trial>,
    /// The summary lines after the trial statistics.
    pub tail: String,
    /// `heartbeats.csv`: every connection-watchdog heartbeat with its due time and its delay.
    pub heartbeats_csv: String,
}

/// Runs every trial of `cfg` and returns the trials with the tail of the summary.
pub fn run(cfg: &Config) -> io::Result<Outcome> {
    let repeat = Repeat {
        interval_ns: cfg.repeat_ms * MS,
        lost_after_ns: 5_000 * MS,
    };
    let mut peers = Vec::new();
    let mut queue_ends = Vec::new();
    for spec in link_specs(cfg) {
        let link = link::open(spec)?;
        let slot = Arc::new(LaneSlot::default());
        let (sender, queue) = sync_channel(cfg.queue);
        queue_ends.push(QueueEnd {
            sender,
            feedback: Arc::clone(&link.feedback),
        });
        peers.push(Peer {
            name: link.spec.name,
            log: Arc::clone(&link.peer),
            slot: Arc::clone(&slot),
        });
        lane::spawn(
            cfg.design,
            LaneParts {
                spec: link.spec,
                wire: link.wire,
                feedback: link.feedback,
                slot,
                queue,
                priority: cfg.priority,
                repeat,
            },
        )?;
    }
    let ui_beat = Arc::new(Watched::new(UI_LIMIT_NS));
    let runtime_beat = Arc::new(Watched::new(RUNTIME_LIMIT_NS));
    let latch = Arc::new(Latch::new(
        vec![Arc::new(InputSlot::new())],
        vec![Arc::clone(&ui_beat), Arc::clone(&runtime_beat)],
        peers.iter().map(|p| Arc::clone(&p.slot)).collect(),
        HEARTBEAT_PERIOD_NS,
        cfg.latch_timer,
    ));
    latch::spawn(Arc::clone(&latch), cfg.priority)?;
    let ui_hang = Arc::new(Hang::default());
    let runtime_hang = Arc::new(Hang::default());
    load::spawn_ui(cfg.ui, Arc::clone(&ui_beat), Arc::clone(&ui_hang))?;
    load::spawn_runtime(
        queue_ends,
        Arc::clone(&runtime_beat),
        Arc::clone(&runtime_hang),
    )?;
    load::spawn_hogs(cfg.hogs)?;
    thread::sleep(WARM_UP);
    for p in &peers {
        p.log.take_heartbeats();
    }

    let mut rng = XorShift(now_ns() | 1);
    let mut trials = Vec::new();
    for n in 1..=cfg.trials {
        thread::sleep(Duration::from_millis(cfg.settle_ms + rng.next() % 200));
        trials.push(run_trial(&latch, &peers, n, Source::Input, || {
            latch.trigger(0, n)
        }));
    }
    let gaps = (ui_beat.max_gap_ns(), runtime_beat.max_gap_ns());
    for k in 1..=cfg.watchdog_trials {
        for (source, beat, hang, limit) in [
            (Source::UiWatchdog, &ui_beat, &ui_hang, UI_LIMIT_NS),
            (
                Source::RuntimeWatchdog,
                &runtime_beat,
                &runtime_hang,
                RUNTIME_LIMIT_NS,
            ),
        ] {
            thread::sleep(Duration::from_millis(cfg.settle_ms + rng.next() % 200));
            let n = WATCHDOG_TRIAL_BASE + 2 * k + u64::from(source == Source::RuntimeWatchdog);
            let hang_end = now_ns() + limit + 1_500 * MS;
            trials.push(run_trial(&latch, &peers, n, source, || {
                beat.arm(n);
                hang.until(hang_end);
            }));
            beat.disarm();
            sleep_until(hang_end + 100 * MS);
        }
    }
    let (tail, heartbeats_csv) = tail(&latch, &peers, gaps);
    Ok(Outcome {
        trials,
        tail,
        heartbeats_csv,
    })
}

/// Summary lines on the latch's punctuality and the heartbeats; gaps are the longest UI and
/// runtime heartbeat gaps during the input trials.
fn tail(latch: &Latch, peers: &[Peer], gaps: (u64, u64)) -> (String, String) {
    let mut csv = String::from("link,due_ms,delay_ms\n");
    let mut out = String::new();
    let p = &latch.punctuality;
    let beats = p.heartbeats.load(Ordering::Relaxed).max(1);
    let _ = writeln!(
        out,
        "latch heartbeats issued {}: late after due mean {:.3} ms, max {:.3} ms",
        beats,
        ms(p.late_sum_ns.load(Ordering::Relaxed)) / beats as f64,
        ms(p.late_max_ns.load(Ordering::Relaxed)),
    );
    for peer in peers {
        let beats = peer.log.take_heartbeats();
        for (due, at) in &beats {
            let _ = writeln!(
                csv,
                "{},{:.3},{:.3}",
                peer.name,
                ms(*due),
                ms(at.saturating_sub(*due))
            );
        }
        let mut d: Vec<u64> = beats
            .iter()
            .map(|(due, at)| at.saturating_sub(*due))
            .collect();
        d.sort_unstable();
        let pick = |q: f64| {
            d.get(((q * d.len() as f64).ceil() as usize).clamp(1, d.len().max(1)) - 1)
                .map_or(0.0, |v| ms(*v))
        };
        let _ = writeln!(
            out,
            "heartbeat at peer {}: {} received, delay after due p50 {:.3} ms, p95 {:.3} ms, max {:.3} ms",
            peer.name,
            d.len(),
            pick(0.5),
            pick(0.95),
            d.last().map_or(0.0, |v| ms(*v)),
        );
    }
    let _ = writeln!(
        out,
        "longest heartbeat gap during the input trials: ui {:.1} ms, runtime {:.1} ms; triggers ignored while latched {}",
        ms(gaps.0),
        ms(gaps.1),
        latch.record.ignored.load(Ordering::Relaxed),
    );
    (out, csv)
}
