// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! When the frames that drew new pictures were done: `present` returned, and the GPU finished.
//!
//! eframe runs `ui`, then paints: egui's prepare step (the uploads), one `Queue::submit` and
//! `Queue::present`. The start of the next `ui` call is therefore the first moment after
//! `present` returned that the app sees; the view asks for that next frame at once whenever it
//! uploaded a picture. At that moment the frame's submission is the queue's latest, so a
//! `Queue::on_submitted_work_done` callback registered there fires when the GPU has executed it.
//! A polling thread blocks in `Device::poll` so the callback runs when the GPU completes.
//! Neither signal includes DWM composition, the cross-adapter copy to the display's GPU or
//! scan-out.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use eframe::wgpu;

use crate::view::Uploaded;

/// Longest single wait of the polling thread, so it notices the stop flag.
const POLL_TIMEOUT: Duration = Duration::from_millis(100);
/// Pause of the polling thread when no submission is in flight.
const IDLE: Duration = Duration::from_millis(1);

/// A picture with the three moments of its way to the screen.
pub struct Shown {
    pub upload: Uploaded,
    /// The start of the `ui` call after the frame whose paint uploaded it.
    pub present_returned: Instant,
    /// When the GPU had executed that frame's submission.
    pub gpu_done: Instant,
}

/// Tracks frames that uploaded pictures until the GPU has executed them.
pub struct FrameTimes {
    queue: wgpu::Queue,
    done_tx: Sender<(u64, Instant)>,
    done_rx: Receiver<(u64, Instant)>,
    pending: HashMap<u64, (Instant, Vec<Uploaded>)>,
    next: u64,
    stop: Arc<AtomicBool>,
    poller: Option<JoinHandle<()>>,
}

impl FrameTimes {
    /// Starts the polling thread for `device`.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let poller = std::thread::Builder::new()
            .name(String::from("gpu-poll"))
            .spawn(move || {
                while !flag.load(Ordering::Relaxed) {
                    let wait = wgpu::PollType::Wait {
                        submission_index: None,
                        timeout: Some(POLL_TIMEOUT),
                    };
                    if let Err(e) = device.poll(wait) {
                        eprintln!("device poll: {e}");
                    }
                    std::thread::sleep(IDLE);
                }
            })
            .ok();
        let (done_tx, done_rx) = channel();
        Self {
            queue,
            done_tx,
            done_rx,
            pending: HashMap::new(),
            next: 0,
            stop,
            poller,
        }
    }

    /// Called at the start of `ui` with the pictures the previous frame uploaded.
    pub fn frame_started(&mut self, uploads: Vec<Uploaded>) {
        if uploads.is_empty() {
            return;
        }
        let now = Instant::now();
        let id = self.next;
        self.next += 1;
        let tx = self.done_tx.clone();
        self.queue.on_submitted_work_done(move || {
            let _ = tx.send((id, Instant::now()));
        });
        self.pending.insert(id, (now, uploads));
    }

    /// The pictures whose frames the GPU has finished since the last call.
    pub fn finished(&mut self) -> Vec<Shown> {
        let mut out = Vec::new();
        while let Ok((id, gpu_done)) = self.done_rx.try_recv() {
            if let Some((present_returned, uploads)) = self.pending.remove(&id) {
                out.extend(uploads.into_iter().map(|upload| Shown {
                    upload,
                    present_returned,
                    gpu_done,
                }));
            }
        }
        out
    }
}

impl Drop for FrameTimes {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(p) = self.poller.take() {
            let _ = p.join();
        }
    }
}
