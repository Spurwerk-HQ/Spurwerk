// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Messages between the app and an extension's process: a length, then the message in postcard.

use std::io::{self, Read, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::model::{Drive, Finding, Piece, Refusal, Vehicle};

/// Largest message either side reads.
pub const MAX_FRAME: usize = 256 << 20;

/// How the engine is set up for one extension.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub optimise: bool,
    pub single_pass: bool,
    pub fuel: bool,
    pub epoch: bool,
    pub max_memory: usize,
    pub precompiled: bool,
    /// Vector instructions, which ADR-0057 switches off.
    pub simd: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            optimise: true,
            single_pass: false,
            fuel: true,
            epoch: true,
            max_memory: 256 << 20,
            precompiled: false,
            simd: false,
        }
    }
}

/// What one call may use.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Budget {
    pub fuel: u64,
    pub deadline_ms: u64,
}

impl Budget {
    pub const LARGE: Self = Self { fuel: u64::MAX / 2, deadline_ms: 600_000 };
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Call {
    CheckLayout(Vec<Piece>),
    CheckByQuery { total: u32, page: u32 },
    OnOccupancy { section: u32, occupied: bool },
    Simulate { dt_ms: f64, vehicles: Vec<Vehicle> },
    Misbehave { kind: String, amount: u32 },
    Script { source: String, seed: u64, memory_limit: u32 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    Findings(Vec<Finding>),
    Drives(Vec<Drive>),
    Vehicles(Vec<Vehicle>),
    Number(u32),
    Script(Result<(), ScriptFailure>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScriptFailure {
    pub line: u32,
    pub kind: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ToProcess {
    Load { code: Vec<u8>, settings: Settings },
    Call { call: Call, budget: Budget },
    Answer(Answer),
}

/// What the extension asks of the app; each request waits for its answer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Request {
    Drive(Drive),
    FindPiece(u32),
    ListPieces { first: u32, count: u32 },
    IsFree(u32),
    WaitFree(u32),
    WaitMs(u32),
    NowMs,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Answer {
    Drive(Result<(), Refusal>),
    Piece(Option<Piece>),
    Pieces(Vec<Piece>),
    Flag(bool),
    Done,
    Millis(u64),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum FromProcess {
    Ready,
    Loaded { compile_us: u64, instantiate_us: u64, interface: String },
    Refused(String),
    Request(Request),
    /// One way, never answered.
    Log(String),
    Returned { outcome: Outcome, fuel_used: u64, guest_ns: u64 },
    Failed(String),
}

pub fn encode<T: Serialize>(message: &T) -> io::Result<Vec<u8>> {
    let mut frame = postcard::to_extend(message, vec![0_u8; 4]).map_err(io::Error::other)?;
    let length = u32::try_from(frame.len() - 4).map_err(io::Error::other)?;
    frame[..4].copy_from_slice(&length.to_le_bytes());
    Ok(frame)
}

pub fn send<T: Serialize>(to: &mut impl Write, message: &T) -> io::Result<()> {
    to.write_all(&encode(message)?)?;
    to.flush()
}

pub fn receive<T: DeserializeOwned>(from: &mut impl Read) -> io::Result<T> {
    let mut length = [0_u8; 4];
    from.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length) as usize;
    if length > MAX_FRAME {
        return Err(io::Error::other("message above the limit"));
    }
    let mut body = vec![0_u8; length];
    from.read_exact(&mut body)?;
    postcard::from_bytes(&body).map_err(io::Error::other)
}

/// Marks the start of a stop request, so that a stray byte on the channel cannot hide the next one.
const STOP_MARK: [u8; 4] = *b"STOP";

/// Nanoseconds of the system clock, which both processes share.
pub fn now_ns() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| u64::try_from(time.as_nanos()).unwrap_or(u64::MAX))
}

/// A stop request: the mark, the vehicle and the time it was sent.
pub fn stop_frame(vehicle: u32) -> [u8; 16] {
    let mut frame = [0; 16];
    frame[..4].copy_from_slice(&STOP_MARK);
    frame[4..8].copy_from_slice(&vehicle.to_le_bytes());
    frame[8..].copy_from_slice(&now_ns().to_le_bytes());
    frame
}

/// The vehicle and the sending time of the next stop request; skips what is none.
pub fn read_stop(from: &mut impl Read) -> io::Result<(u32, u64)> {
    let mut mark = [0; 4];
    from.read_exact(&mut mark)?;
    while mark != STOP_MARK {
        mark.rotate_left(1);
        from.read_exact(&mut mark[3..])?;
    }
    let mut vehicle = [0; 4];
    let mut time = [0; 8];
    from.read_exact(&mut vehicle)?;
    from.read_exact(&mut time)?;
    Ok((u32::from_le_bytes(vehicle), u64::from_le_bytes(time)))
}

