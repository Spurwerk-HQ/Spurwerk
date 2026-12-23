// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The app's side of one extension: starts the process, answers its requests, hears its stop
//! requests on their own channel and ends it.

use std::io::{self, BufReader};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::model::{Piece, Refusal};
use crate::wire::{
    self, Answer, Budget, Call, FromProcess, Outcome, Request, Settings, ToProcess, now_ns,
};

/// Largest extension the app sends to a process.
pub const MAX_CODE: usize = 64 << 20;
/// Drive commands per second above which the app refuses.
const DRIVES_PER_SECOND: u32 = 100;

#[derive(Default)]
pub struct Counters {
    pub logs: AtomicU64,
    pub drives: AtomicU64,
    pub refused_drives: AtomicU64,
}

/// What the test app offers its extensions.
#[derive(Clone, Default)]
pub struct World {
    pub pieces: Arc<Vec<Piece>>,
    pub counters: Arc<Counters>,
    /// The app no longer reads what the extension sends, except stop requests.
    pub hung: Arc<AtomicBool>,
    /// Never answers a request to wait.
    pub hold_waits: bool,
    pub refusal: Option<Refusal>,
    pub print: bool,
    /// Script time, which only waiting moves.
    pub clock_ms: Arc<AtomicU64>,
    pub lines: Arc<Mutex<String>>,
}

#[derive(Debug)]
pub enum Failure {
    Refused(String),
    Failed(String),
    /// The app's own deadline passed and it killed the process.
    Killed,
    Ended(String),
}

pub struct Returned {
    pub outcome: Outcome,
    pub fuel_used: u64,
    pub guest_ns: u64,
}

#[derive(Clone, Debug)]
pub struct Start {
    pub ready: Duration,
    /// From starting the process to an extension that can be called.
    pub total: Duration,
    pub compile_us: u64,
    pub instantiate_us: u64,
    pub interface: String,
}

pub struct Extension {
    pub child: Child,
    input: Arc<Mutex<ChildStdin>>,
    messages: Receiver<FromProcess>,
    /// Vehicle and nanoseconds from sending to receiving.
    pub stops: Receiver<(u32, u64)>,
    started: Instant,
}

fn send(input: &Mutex<ChildStdin>, message: &ToProcess) -> io::Result<()> {
    wire::send(&mut *input.lock().unwrap_or_else(PoisonError::into_inner), message)
}

pub struct Desk {
    pub world: World,
    second: Instant,
    drives: u32,
}

impl Desk {
    pub fn new(world: World) -> Self {
        Self { world, second: Instant::now(), drives: 0 }
    }

    pub fn answer(&mut self, request: &Request) -> Option<Answer> {
        Some(match *request {
            Request::Drive(_) => {
                if self.second.elapsed() >= Duration::from_secs(1) {
                    self.second = Instant::now();
                    self.drives = 0;
                }
                self.drives += 1;
                self.world.counters.drives.fetch_add(1, Ordering::Relaxed);
                Answer::Drive(if let Some(refusal) = self.world.refusal {
                    Err(refusal)
                } else if self.drives > DRIVES_PER_SECOND {
                    self.world.counters.refused_drives.fetch_add(1, Ordering::Relaxed);
                    Err(Refusal::RateLimited)
                } else {
                    Ok(())
                })
            }
            Request::FindPiece(id) => Answer::Piece(self.world.pieces.get(id as usize).copied()),
            Request::ListPieces { first, count } => {
                let pieces = &self.world.pieces;
                let first = (first as usize).min(pieces.len());
                let last = (first + count as usize).min(pieces.len());
                Answer::Pieces(pieces[first..last].to_vec())
            }
            Request::IsFree(block) => Answer::Flag(block % 2 == 0),
            Request::WaitFree(_) | Request::WaitMs(_) if self.world.hold_waits => return None,
            Request::WaitFree(_) => Answer::Done,
            Request::WaitMs(duration) => {
                self.world.clock_ms.fetch_add(u64::from(duration), Ordering::Relaxed);
                Answer::Done
            }
            Request::NowMs => Answer::Millis(self.world.clock_ms.load(Ordering::Relaxed)),
        })
    }
}

impl Extension {
    /// Starts a process and waits for its first message.
    pub fn spawn(world: World, direct: bool) -> io::Result<Self> {
        let started = Instant::now();
        let role = if direct { "extension-direct" } else { "extension" };
        let mut child = Command::new(std::env::current_exe()?)
            .args(["--role", role])
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let (Some(input), Some(output), Some(stop)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(io::Error::other("no pipes"));
        };
        let input = Arc::new(Mutex::new(input));
        let (sender, messages) = mpsc::channel();
        let answers = Arc::clone(&input);
        thread::spawn(move || {
            let mut output = BufReader::with_capacity(64 << 10, output);
            let mut desk = Desk::new(world);
            while let Ok(message) = wire::receive(&mut output) {
                while desk.world.hung.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_millis(5));
                }
                match message {
                    FromProcess::Log(text) => {
                        desk.world.counters.logs.fetch_add(1, Ordering::Relaxed);
                        if desk.world.print {
                            desk.world.lines.lock().unwrap_or_else(PoisonError::into_inner).push_str(&text);
                        }
                    }
                    FromProcess::Request(request) => {
                        if let Some(answer) = desk.answer(&request)
                            && send(&answers, &ToProcess::Answer(answer)).is_err()
                        {
                            break;
                        }
                    }
                    other => drop(sender.send(other)),
                }
            }
        });
        let (stop_sender, stops) = mpsc::channel();
        thread::spawn(move || {
            let mut stop = stop;
            while let Ok((vehicle, sent)) = wire::read_stop(&mut stop) {
                drop(stop_sender.send((vehicle, now_ns().saturating_sub(sent))));
            }
        });
        Ok(Self { child, input, messages, stops, started })
    }

    fn next(&mut self, wait: Duration) -> Result<FromProcess, Failure> {
        match self.messages.recv_timeout(wait) {
            Ok(FromProcess::Refused(reason)) => Err(Failure::Refused(reason)),
            Ok(FromProcess::Failed(reason)) => Err(Failure::Failed(reason)),
            Ok(message) => Ok(message),
            Err(RecvTimeoutError::Timeout) => {
                self.end();
                Err(Failure::Killed)
            }
            Err(RecvTimeoutError::Disconnected) => {
                Err(Failure::Ended(self.child.wait().map_or_else(|e| e.to_string(), |s| s.to_string())))
            }
        }
    }

    /// Loads the extension's code; the app kills the process after `wait`.
    pub fn load(&mut self, code: Vec<u8>, settings: Settings, wait: Duration) -> Result<Start, Failure> {
        if code.len() > MAX_CODE {
            self.end();
            return Err(Failure::Refused(format!("{} bytes are above the limit", code.len())));
        }
        self.next(wait)?;
        let ready = self.started.elapsed();
        send(&self.input, &ToProcess::Load { code, settings }).map_err(|e| Failure::Ended(e.to_string()))?;
        match self.next(wait)? {
            FromProcess::Loaded { compile_us, instantiate_us, interface } => {
                Ok(Start { ready, total: self.started.elapsed(), compile_us, instantiate_us, interface })
            }
            other => Err(Failure::Failed(format!("{other:?}"))),
        }
    }

    pub fn begin(&self, call: Call, budget: Budget) -> io::Result<()> {
        send(&self.input, &ToProcess::Call { call, budget })
    }

    pub fn finish(&mut self, wait: Duration) -> Result<Returned, Failure> {
        match self.next(wait)? {
            FromProcess::Returned { outcome, fuel_used, guest_ns } => {
                Ok(Returned { outcome, fuel_used, guest_ns })
            }
            other => Err(Failure::Failed(format!("{other:?}"))),
        }
    }

    pub fn call(&mut self, call: Call, budget: Budget) -> Result<Returned, Failure> {
        self.begin(call, budget).map_err(|e| Failure::Ended(e.to_string()))?;
        self.finish(Duration::from_secs(60))
    }

    pub fn end(&mut self) {
        let _gone = self.child.kill();
        let _gone = self.child.wait();
    }
}

impl Drop for Extension {
    fn drop(&mut self) {
        self.end();
    }
}

/// Starts a process and loads `code` into it.
pub fn start(code: &[u8], settings: Settings, world: World) -> Result<(Extension, Start), Failure> {
    let mut extension = Extension::spawn(world, false).map_err(|e| Failure::Ended(e.to_string()))?;
    let start = extension.load(code.to_vec(), settings, Duration::from_secs(120))?;
    Ok((extension, start))
}

