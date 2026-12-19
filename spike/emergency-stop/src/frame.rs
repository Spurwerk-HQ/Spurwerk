// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Frames of the fake protocol and the peer's replies.
//!
//! A frame is a kind byte, its total length (u16, little endian) and an id (u64), padded to the
//! link's frame length. The id is the sequence number of a drive frame, the trial of a stop frame
//! and the due time of a heartbeat. A reply is a kind byte and a u64.

use std::io::{self, Read};

/// Bytes of the frame header.
pub const HEADER_LEN: usize = 11;
/// Longest frame of the spike.
pub const MAX_FRAME: usize = 128;
/// Bytes of a reply.
pub const REPLY_LEN: usize = 9;

/// What a frame carries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// A queued command of the main lane, such as a speed.
    Drive,
    /// The stop to every locomotive.
    LocoStop,
    /// Track power off, sent after [`Kind::LocoStop`] (O-38).
    PowerOff,
    /// The connection-watchdog heartbeat the latch thread drives (ADR-0011 rule 7).
    Heartbeat,
}

impl Kind {
    fn byte(self) -> u8 {
        match self {
            Kind::Drive => 0x01,
            Kind::LocoStop => 0xE1,
            Kind::PowerOff => 0xE2,
            Kind::Heartbeat => 0xBB,
        }
    }

    fn from_byte(b: u8) -> Option<Self> {
        match b {
            0x01 => Some(Kind::Drive),
            0xE1 => Some(Kind::LocoStop),
            0xE2 => Some(Kind::PowerOff),
            0xBB => Some(Kind::Heartbeat),
            _ => None,
        }
    }
}

/// A decoded frame header.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub kind: Kind,
    pub id: u64,
    pub len: usize,
}

/// A buffer large enough for any frame.
pub type FrameBuf = [u8; MAX_FRAME];

/// Writes a frame of `len` bytes into `buf` and returns it.
pub fn encode(buf: &mut FrameBuf, kind: Kind, id: u64, len: usize) -> &[u8] {
    let len = len.clamp(HEADER_LEN, MAX_FRAME);
    buf[0] = kind.byte();
    buf[1..3].copy_from_slice(&u16::try_from(len).unwrap_or(u16::MAX).to_le_bytes());
    buf[3..HEADER_LEN].copy_from_slice(&id.to_le_bytes());
    buf[HEADER_LEN..len].fill(0x55);
    &buf[..len]
}

/// Decodes the frame at the start of `bytes`, if it is complete.
pub fn decode(bytes: &[u8]) -> Option<Frame> {
    if bytes.len() < HEADER_LEN {
        return None;
    }
    let kind = Kind::from_byte(bytes[0])?;
    let len = usize::from(u16::from_le_bytes([bytes[1], bytes[2]]));
    if !(HEADER_LEN..=MAX_FRAME).contains(&len) || bytes.len() < len {
        return None;
    }
    let mut id = [0u8; 8];
    id.copy_from_slice(&bytes[3..HEADER_LEN]);
    Some(Frame {
        kind,
        id: u64::from_le_bytes(id),
        len,
    })
}

/// Reads exactly one frame from a byte stream.
pub fn read_frame(r: &mut impl Read, buf: &mut FrameBuf) -> io::Result<Frame> {
    r.read_exact(&mut buf[..HEADER_LEN])?;
    let len = usize::from(u16::from_le_bytes([buf[1], buf[2]]));
    if !(HEADER_LEN..=MAX_FRAME).contains(&len) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "frame length"));
    }
    r.read_exact(&mut buf[HEADER_LEN..len])?;
    decode(&buf[..len]).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "frame kind"))
}

/// Splits a byte stream that arrives in arbitrary pieces into frames.
#[derive(Default)]
pub struct StreamParser {
    pending: Vec<u8>,
}

impl StreamParser {
    /// Appends bytes read from the stream.
    pub fn push(&mut self, bytes: &[u8]) {
        self.pending.extend_from_slice(bytes);
    }

    /// Takes the next complete frame.
    pub fn next_frame(&mut self) -> Option<Frame> {
        let frame = decode(&self.pending)?;
        self.pending.drain(..frame.len);
        Some(frame)
    }
}

/// A reply from the peer to the app.
#[derive(Clone, Copy, Debug)]
pub enum Reply {
    /// Bytes of drive frames the peer has processed so far.
    Processed(u64),
    /// The peer has the stop of this trial (both frames).
    StopConfirmed(u64),
}

/// Encodes a reply.
pub fn encode_reply(reply: Reply) -> [u8; REPLY_LEN] {
    let (kind, value) = match reply {
        Reply::Processed(v) => (0xA0, v),
        Reply::StopConfirmed(v) => (0xA1, v),
    };
    let mut out = [0u8; REPLY_LEN];
    out[0] = kind;
    out[1..].copy_from_slice(&value.to_le_bytes());
    out
}

/// Decodes a reply.
pub fn decode_reply(bytes: &[u8; REPLY_LEN]) -> Option<Reply> {
    let mut value = [0u8; 8];
    value.copy_from_slice(&bytes[1..]);
    let value = u64::from_le_bytes(value);
    match bytes[0] {
        0xA0 => Some(Reply::Processed(value)),
        0xA1 => Some(Reply::StopConfirmed(value)),
        _ => None,
    }
}
