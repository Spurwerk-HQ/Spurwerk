// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One camera: a receiver thread and a decoder thread per generation (ADR-0047 rule 4). A panic
//! is caught at the decoder thread's boundary; a picture that takes longer than the time budget
//! counts as a hang. Either marks the camera lost, and it is started again after a delay.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

use crate::decode::{Kind, Output, VideoDecoder};
use crate::frame::{Codec, Encoded, Picture};
use crate::source::{self, Counters, Source};

/// Encoded pictures queued between receiver and decoder (160 ms at 25 fps).
const ENCODED_QUEUE: usize = 4;
/// Decoded pictures queued between decoder and view.
const PICTURE_QUEUE: usize = 2;
/// Access units whose arrival is remembered for pictures that come out later.
const ARRIVALS: usize = 16;
/// How often an idle decoder thread looks at its stop flag.
const POLL: Duration = Duration::from_millis(100);

/// A fault injected into a camera's first generation, to show the isolation.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    PanicAt(u64),
    HangAt(u64),
}

/// How a generation ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    None = 0,
    Panic = 1,
    SourceEnded = 2,
}

/// What a generation's threads report to the view.
#[derive(Default)]
pub struct Health {
    /// Microseconds since the camera's epoch plus one while a decode call runs, else 0.
    busy_since_us: AtomicU64,
    failure: AtomicU8,
    pub decode_errors: AtomicU64,
    /// Decoded pictures the view had not taken before a newer one arrived.
    pub superseded: AtomicU64,
}

impl Health {
    fn fail(&self, f: Failure) {
        let _ = self
            .failure
            .compare_exchange(0, f as u8, Ordering::Relaxed, Ordering::Relaxed);
    }

    pub fn failure(&self) -> Failure {
        match self.failure.load(Ordering::Relaxed) {
            1 => Failure::Panic,
            2 => Failure::SourceEnded,
            _ => Failure::None,
        }
    }
}

/// The parts of a camera that stay across generations.
pub struct Config {
    pub source: Source,
    pub codec: Codec,
    pub decoder: Kind,
    pub fault: Option<Fault>,
    /// Wakes the view when a picture is ready.
    pub wake: Waker,
}

/// Asks the view to repaint.
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// One running generation of a camera.
pub struct Generation {
    pub pictures: Receiver<Picture>,
    pub health: Arc<Health>,
    stop: Arc<AtomicBool>,
    epoch: Instant,
}

impl Generation {
    /// Starts the receiver and decoder threads.
    pub fn start(config: &Config, counters: &Arc<Counters>, fault: Option<Fault>) -> Self {
        let (enc_tx, enc_rx) = sync_channel::<Encoded>(ENCODED_QUEUE);
        let (pic_tx, pic_rx) = sync_channel::<Picture>(PICTURE_QUEUE);
        let health = Arc::new(Health::default());
        let stop = Arc::new(AtomicBool::new(false));
        let epoch = Instant::now();
        {
            let (src, codec, counters, stop, health) = (
                config.source.clone(),
                config.codec,
                Arc::clone(counters),
                Arc::clone(&stop),
                Arc::clone(&health),
            );
            thread::Builder::new()
                .name(String::from("camera-rx"))
                .spawn(move || {
                    if let Err(e) = source::run(&src, codec, enc_tx, counters, stop) {
                        eprintln!("receiver ended: {e}");
                        health.fail(Failure::SourceEnded);
                    }
                })
                .ok();
        }
        {
            let (kind, stop, health, wake) = (
                config.decoder,
                Arc::clone(&stop),
                Arc::clone(&health),
                Arc::clone(&config.wake),
            );
            thread::Builder::new()
                .name(String::from("camera-decode"))
                .spawn(move || {
                    let decoder = Faulty {
                        inner: kind.create(),
                        fault,
                        count: 0,
                    };
                    let caught = catch_unwind(AssertUnwindSafe(|| {
                        decode_loop(decoder, &enc_rx, &pic_tx, &health, &stop, epoch, &*wake);
                    }));
                    if caught.is_err() {
                        health.fail(Failure::Panic);
                    }
                })
                .ok();
        }
        Self {
            pictures: pic_rx,
            health,
            stop,
            epoch,
        }
    }

    /// How long the current decode call has been running.
    pub fn busy_for(&self) -> Option<Duration> {
        let since = self.health.busy_since_us.load(Ordering::Relaxed);
        (since != 0).then(|| {
            let started = self.epoch + Duration::from_micros(since - 1);
            Instant::now().saturating_duration_since(started)
        })
    }

    /// Tells both threads to end; a hung decoder thread ends once its call returns.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for Generation {
    fn drop(&mut self) {
        self.stop();
    }
}

fn micros(d: Duration) -> u32 {
    u32::try_from(d.as_micros()).unwrap_or(u32::MAX)
}

fn decode_loop(
    mut decoder: Faulty,
    rx: &Receiver<Encoded>,
    tx: &SyncSender<Picture>,
    health: &Health,
    stop: &AtomicBool,
    epoch: Instant,
    wake: &(dyn Fn() + Send + Sync),
) {
    // Arrival of recent access units by tag, for decoders that return a picture later.
    let mut arrivals: VecDeque<(u64, Instant)> = VecDeque::with_capacity(ARRIVALS);
    while !stop.load(Ordering::Relaxed) {
        let e = match rx.recv_timeout(POLL) {
            Ok(e) => e,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let t0 = Instant::now();
        let since = u64::try_from(t0.duration_since(epoch).as_micros()).unwrap_or(u64::MAX - 1);
        health.busy_since_us.store(since + 1, Ordering::Relaxed);
        let tag = decoder.count;
        if arrivals.len() == ARRIVALS {
            arrivals.pop_front();
        }
        arrivals.push_back((tag, e.arrival));
        let result = decoder.decode(&e.data, tag);
        let t1 = Instant::now();
        health.busy_since_us.store(0, Ordering::Relaxed);
        let (out_tag, convert) = match result {
            Ok(Some(c)) => c,
            Ok(None) => continue,
            Err(msg) => {
                if health.decode_errors.fetch_add(1, Ordering::Relaxed) == 0 {
                    eprintln!("decode error: {msg}");
                }
                continue;
            }
        };
        let planes = convert();
        let picture = Picture {
            planes,
            arrival: arrivals
                .iter()
                .find(|(t, _)| *t == out_tag)
                .map_or(e.arrival, |(_, a)| *a),
            decode_us: micros(t1 - t0),
            convert_us: micros(t1.elapsed()),
        };
        match tx.try_send(picture) {
            Ok(()) => wake(),
            Err(TrySendError::Full(_)) => {
                health.superseded.fetch_add(1, Ordering::Relaxed);
            }
            Err(TrySendError::Disconnected(_)) => return,
        }
    }
}

/// Wraps a decoder and injects the configured fault.
struct Faulty {
    inner: Box<dyn VideoDecoder>,
    fault: Option<Fault>,
    count: u64,
}

impl Faulty {
    fn decode(&mut self, unit: &[u8], tag: u64) -> Result<Option<Output>, String> {
        self.count += 1;
        match self.fault {
            Some(Fault::PanicAt(n)) if n == self.count => panic!("injected decoder panic"),
            Some(Fault::HangAt(n)) if n == self.count => thread::sleep(Duration::from_secs(20)),
            _ => {}
        }
        self.inner.decode(unit, tag)
    }
}
