// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A fake camera and the client's view of it: the connection states and a generated test picture.
//!
//! The fake peer stands in for an RTSP or MJPEG camera; nothing leaves the process.

use std::time::Duration;

use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};

/// Width of the generated picture, in pixels.
const PICTURE_W: usize = 320;
/// Height of the generated picture, in pixels (16:9).
const PICTURE_H: usize = 180;
/// Frame interval of the fake camera: 25 fps.
const FRAME_INTERVAL: f64 = 1.0 / 25.0;
/// Time the connection takes to come up when the peer answers.
const CONNECT_TIME: f64 = 1.2;
/// Time after which an unanswered connection attempt counts as lost.
const CONNECT_TIMEOUT: f64 = 4.0;
/// Time without a frame after which the picture counts as stalled.
pub const STALL_AFTER: f64 = 2.0;
/// Time stalled after which the client closes the connection.
const LOSE_AFTER_STALL: f64 = 10.0;
/// Time between a lost connection and the next attempt.
pub const RETRY_AFTER: f64 = 5.0;

/// What the client knows about its camera.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CamState {
    /// No camera behind the reference (ADR-0044 rule 5).
    NotConfigured,
    /// Connecting since the given time.
    Connecting { since: f64 },
    /// Frames arrive.
    Live,
    /// The connection is up, but no frame since the given time.
    Stalled { since: f64 },
    /// The connection is gone; the next attempt starts at the given time.
    Lost { since: f64, retry_at: f64 },
}

/// How the fake peer behaves; set from the prototype's peer window.
#[derive(Clone, Copy, PartialEq)]
pub struct Peer {
    /// Whether the peer accepts and keeps a connection.
    pub reachable: bool,
    /// Whether the peer sends frames.
    pub sending: bool,
}

/// One camera: its name, address, peer, client state, picture and recording.
pub struct Camera {
    pub name: &'static str,
    pub address: &'static str,
    pub peer: Peer,
    pub state: CamState,
    pub configured: bool,
    last_frame_at: f64,
    next_frame_at: f64,
    frames: u64,
    seed: f32,
    texture: Option<TextureHandle>,
    /// Start of the recording, if one runs.
    pub recording_since: Option<f64>,
    /// Seconds without a picture inside the running recording.
    pub recording_gap: f64,
    /// Snapshots taken, as their times.
    pub snapshots: Vec<f64>,
}

impl Camera {
    pub fn new(name: &'static str, address: &'static str, seed: f32) -> Self {
        Self {
            name,
            address,
            peer: Peer {
                reachable: true,
                sending: true,
            },
            state: CamState::Connecting { since: 0.0 },
            configured: true,
            last_frame_at: 0.0,
            next_frame_at: 0.0,
            frames: 0,
            seed,
            texture: None,
            recording_since: None,
            recording_gap: 0.0,
            snapshots: Vec::new(),
        }
    }

    /// Advances the client's state to `now` and renders a new frame when one is due.
    pub fn tick(&mut self, ctx: &egui::Context, now: f64, dt: f64) {
        if !self.configured {
            self.state = CamState::NotConfigured;
            return;
        }
        self.state = match self.state {
            CamState::NotConfigured => CamState::Connecting { since: now },
            CamState::Connecting { since } => {
                if self.peer.reachable && now - since >= CONNECT_TIME {
                    self.last_frame_at = now;
                    CamState::Live
                } else if now - since >= CONNECT_TIMEOUT {
                    lost(now)
                } else {
                    self.state
                }
            }
            CamState::Live | CamState::Stalled { .. } if !self.peer.reachable => lost(now),
            CamState::Live => {
                if now - self.last_frame_at >= STALL_AFTER {
                    CamState::Stalled {
                        since: self.last_frame_at,
                    }
                } else {
                    CamState::Live
                }
            }
            CamState::Stalled { since } => {
                if now - self.last_frame_at < STALL_AFTER {
                    CamState::Live
                } else if now - since >= LOSE_AFTER_STALL {
                    lost(now)
                } else {
                    self.state
                }
            }
            CamState::Lost { retry_at, .. } if now >= retry_at => {
                CamState::Connecting { since: now }
            }
            CamState::Lost { .. } => self.state,
        };
        let connected = matches!(self.state, CamState::Live | CamState::Stalled { .. });
        if connected && self.peer.sending && now >= self.next_frame_at {
            self.next_frame_at = now + FRAME_INTERVAL;
            self.last_frame_at = now;
            self.frames += 1;
            let image = picture(now as f32 + self.seed, self.seed);
            match &mut self.texture {
                Some(t) => t.set(image, TextureOptions::LINEAR),
                None => {
                    self.texture =
                        Some(ctx.load_texture(self.name, image, TextureOptions::LINEAR));
                }
            }
        }
        if self.recording_since.is_some() && !matches!(self.state, CamState::Live) {
            self.recording_gap += dt;
        }
    }

    /// Drops the connection now and tries again at once.
    pub fn retry_now(&mut self, now: f64) {
        self.state = CamState::Connecting { since: now };
    }

    /// The last picture received, if any.
    pub fn texture(&self) -> Option<&TextureHandle> {
        self.texture.as_ref()
    }

    /// Seconds since the last frame.
    pub fn since_frame(&self, now: f64) -> f64 {
        now - self.last_frame_at
    }

    /// Whether a snapshot can be taken: there is a current picture.
    pub fn can_snapshot(&self) -> bool {
        matches!(self.state, CamState::Live) && self.texture.is_some()
    }

    /// Whether a recording can start: the camera is connected.
    pub fn can_record(&self) -> bool {
        matches!(self.state, CamState::Live | CamState::Stalled { .. })
    }
}

fn lost(now: f64) -> CamState {
    CamState::Lost {
        since: now,
        retry_at: now + RETRY_AFTER,
    }
}

/// A test picture: sky, ground, a track and a train moving along it.
fn picture(t: f32, seed: f32) -> ColorImage {
    let mut pixels = Vec::with_capacity(PICTURE_W * PICTURE_H);
    let train_x = ((t * 40.0) % (PICTURE_W as f32 + 80.0)) - 80.0;
    let horizon = 70.0 + seed * 10.0;
    for y in 0..PICTURE_H {
        for x in 0..PICTURE_W {
            let (xf, yf) = (x as f32, y as f32);
            let mut c = if yf < horizon {
                let k = yf / horizon;
                Color32::from_rgb((90.0 + 60.0 * k) as u8, (130.0 + 50.0 * k) as u8, 190)
            } else {
                let k = (yf - horizon) / (PICTURE_H as f32 - horizon);
                Color32::from_rgb((70.0 + 30.0 * k) as u8, (95.0 + 20.0 * k) as u8, 60)
            };
            let rail = (yf - 130.0).abs() < 1.0 || (yf - 140.0).abs() < 1.0;
            if rail {
                c = Color32::from_gray(170);
            }
            let in_train = xf >= train_x && xf < train_x + 70.0 && (104.0..134.0).contains(&yf);
            if in_train {
                let window = (yf - 110.0).abs() < 5.0 && ((xf - train_x) as i32 % 14) < 8;
                c = if window {
                    Color32::from_rgb(230, 220, 150)
                } else {
                    Color32::from_rgb(150, 40, 35)
                };
            }
            pixels.push(c);
        }
    }
    ColorImage::new([PICTURE_W, PICTURE_H], pixels)
}

/// Formats seconds as `m:ss`.
pub fn clock(seconds: f64) -> String {
    let s = Duration::from_secs_f64(seconds.max(0.0)).as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}
