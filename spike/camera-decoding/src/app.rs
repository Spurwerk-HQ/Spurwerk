// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The camera view window: a grid of 1, 4 or 9 cameras, their supervision (lost, retried) and
//! the measurement of a run.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui;
use eframe::egui_wgpu;

use crate::camera::{Config, Failure, Generation};
use crate::results::{CameraLine, Run};
use crate::source::Counters;
use crate::timing::FrameTimes;
use crate::view::{CameraCallback, Uploaded, VideoGpu};
use crate::window::{apply_reference_window, window_line};

/// Time after the measured seconds for the last measured pictures to reach the screen.
const DRAIN: Duration = Duration::from_millis(500);
/// Interval of the view's own repaints when no picture arrives.
const IDLE_REPAINT: Duration = Duration::from_millis(50);

/// Options of a viewing run.
pub struct ViewArgs {
    pub name: String,
    pub out: std::path::PathBuf,
    pub configs: Vec<Config>,
    pub warmup: Duration,
    pub measure: Duration,
    /// A decode call longer than this counts as a hang.
    pub budget: Duration,
    /// Delay before a lost camera is tried again.
    pub retry: Duration,
}

enum State {
    Running(Generation),
    Lost { since: Instant, why: &'static str },
}

/// Received and dropped counts of a camera at one moment.
#[derive(Clone, Copy, Default)]
struct Snapshot {
    received: u64,
    dropped: u64,
}

struct Camera {
    config: Config,
    counters: Arc<Counters>,
    state: State,
    generations: u32,
    lost: Vec<(f64, &'static str)>,
    latest: Option<crate::frame::Picture>,
    has_picture: bool,
    taken: u64,
    at_start: Option<Snapshot>,
    at_end: Option<Snapshot>,
}

impl Camera {
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            received: self.counters.received.load(Ordering::Relaxed),
            dropped: self.counters.dropped.load(Ordering::Relaxed),
        }
    }
}

pub struct CameraApp {
    args: ViewArgs,
    cameras: Vec<Camera>,
    uploaded_tx: Sender<Uploaded>,
    uploaded_rx: Receiver<Uploaded>,
    times: Option<FrameTimes>,
    run: Run,
    start: Instant,
    frame: u32,
    window: String,
    done: bool,
}

impl CameraApp {
    pub fn new(cc: &eframe::CreationContext<'_>, mut args: ViewArgs) -> Self {
        let mut adapter = String::from("adapter: none");
        let mut times = None;
        if let Some(rs) = cc.wgpu_render_state.as_ref() {
            VideoGpu::install(rs, args.configs.len());
            adapter = format!(
                "adapter: {:?}\ntarget format {:?}",
                rs.adapter.get_info(),
                rs.target_format
            );
            times = Some(FrameTimes::new(rs.device.clone(), rs.queue.clone()));
        }
        let cameras = std::mem::take(&mut args.configs)
            .into_iter()
            .map(|mut config| {
                let ctx = cc.egui_ctx.clone();
                config.wake = Arc::new(move || ctx.request_repaint());
                let counters = Arc::new(Counters::default());
                let state = State::Running(Generation::start(&config, &counters, config.fault));
                Camera {
                    config,
                    counters,
                    state,
                    generations: 1,
                    lost: Vec::new(),
                    latest: None,
                    has_picture: false,
                    taken: 0,
                    at_start: None,
                    at_end: None,
                }
            })
            .collect();
        let (uploaded_tx, uploaded_rx) = channel();
        let run = Run::new(&args.name, adapter);
        Self {
            args,
            cameras,
            uploaded_tx,
            uploaded_rx,
            times,
            run,
            start: Instant::now(),
            frame: 0,
            window: String::new(),
            done: false,
        }
    }

    fn supervise(&mut self) {
        let now = Instant::now();
        let t = (now - self.start).as_secs_f64();
        for c in &mut self.cameras {
            let why = match &c.state {
                State::Running(g) => match g.health.failure() {
                    Failure::Panic => Some("panic"),
                    Failure::SourceEnded => Some("source ended"),
                    Failure::None => g
                        .busy_for()
                        .is_some_and(|d| d > self.args.budget)
                        .then_some("hang"),
                },
                State::Lost { since, .. } => {
                    if now - *since >= self.args.retry {
                        c.state = State::Running(Generation::start(&c.config, &c.counters, None));
                        c.generations += 1;
                        eprintln!("camera retried at {t:.2} s");
                    }
                    None
                }
            };
            if let Some(why) = why {
                if let State::Running(g) = &c.state {
                    self.run.add_health(&g.health);
                    g.stop();
                }
                eprintln!("camera lost at {t:.2} s: {why}");
                c.lost.push((t, why));
                c.state = State::Lost { since: now, why };
            }
        }
    }

    /// Whether a picture that arrived at `arrival` belongs to the measured seconds.
    fn measured(&self, arrival: Instant) -> bool {
        let from = self.start + self.args.warmup;
        arrival >= from && arrival < from + self.args.measure
    }

    /// Takes new pictures from the decoders and the timings of the frames that drew earlier ones.
    fn take_pictures(&mut self) {
        let uploads: Vec<Uploaded> = self.uploaded_rx.try_iter().collect();
        if let Some(times) = self.times.as_mut() {
            times.frame_started(uploads);
            for s in times.finished() {
                if self.measured(s.upload.arrival) {
                    self.run.add(&s);
                }
            }
        }
        for c in &mut self.cameras {
            if let State::Running(g) = &c.state {
                while let Ok(p) = g.pictures.try_recv() {
                    if c.latest.is_some() {
                        self.run.superseded_in_view += 1;
                    }
                    c.latest = Some(p);
                    c.taken += 1;
                }
            }
        }
    }

    /// Records the receiver counts when the measured seconds begin and end.
    fn snapshot_counts(&mut self) {
        let t = self.start.elapsed();
        let end = self.args.warmup + self.args.measure;
        for c in &mut self.cameras {
            if c.at_start.is_none() && t >= self.args.warmup {
                c.at_start = Some(c.snapshot());
            }
            if c.at_end.is_none() && t >= end {
                c.at_end = Some(c.snapshot());
            }
        }
    }

    /// Lays out the cameras; returns whether a new picture goes to the GPU in this frame.
    fn grid(&mut self, ui: &mut egui::Ui) -> bool {
        let n = self.cameras.len();
        let cols = (1..).find(|c| c * c >= n).unwrap_or(1);
        let rows = n.div_ceil(cols);
        let full = ui.max_rect();
        let cell = egui::vec2(full.width() / cols as f32, full.height() / rows as f32);
        // 16:9 pictures, letterboxed in their cells.
        let pic = if cell.x / cell.y > 16.0 / 9.0 {
            egui::vec2(cell.y * 16.0 / 9.0, cell.y)
        } else {
            egui::vec2(cell.x, cell.x * 9.0 / 16.0)
        };
        let painter = ui.painter().clone();
        let mut any_new = false;
        for (i, c) in self.cameras.iter_mut().enumerate() {
            let origin =
                full.min + egui::vec2((i % cols) as f32 * cell.x, (i / cols) as f32 * cell.y);
            let rect = egui::Rect::from_center_size(origin + cell / 2.0, pic);
            let picture = c.latest.take();
            any_new |= picture.is_some();
            c.has_picture |= picture.is_some();
            if c.has_picture {
                painter.add(egui_wgpu::Callback::new_paint_callback(
                    rect,
                    CameraCallback {
                        camera: i,
                        picture: std::sync::Mutex::new(picture),
                        uploaded: self.uploaded_tx.clone(),
                    },
                ));
            }
            let label = match &c.state {
                State::Running(_) => format!("camera {} · {} pictures", i + 1, c.taken),
                State::Lost { why, .. } => format!("camera {} lost ({why}), retrying", i + 1),
            };
            painter.text(
                rect.left_top() + egui::vec2(6.0, 6.0),
                egui::Align2::LEFT_TOP,
                label,
                egui::FontId::proportional(14.0),
                egui::Color32::WHITE,
            );
        }
        any_new
    }

    fn finish(&mut self, ctx: &egui::Context) {
        self.done = true;
        let cameras: Vec<CameraLine> = self
            .cameras
            .iter()
            .map(|c| {
                let a = c.at_start.unwrap_or_default();
                let b = c.at_end.unwrap_or_else(|| c.snapshot());
                CameraLine {
                    received: c.counters.received.load(Ordering::Relaxed),
                    skipped_at_start: c.counters.skipped_at_start.load(Ordering::Relaxed),
                    dropped: c.counters.dropped.load(Ordering::Relaxed),
                    received_measured: b.received - a.received,
                    dropped_measured: b.dropped - a.dropped,
                    refused: c.counters.refused.load(Ordering::Relaxed),
                    generations: c.generations,
                    lost: c.lost.clone(),
                }
            })
            .collect();
        for c in &self.cameras {
            if let State::Running(g) = &c.state {
                self.run.add_health(&g.health);
                g.stop();
            }
        }
        let header = format!(
            "args: {}\n{}",
            std::env::args().skip(1).collect::<Vec<_>>().join(" "),
            self.window
        );
        if let Err(e) = self
            .run
            .write(&self.args.out, &header, &cameras, self.args.measure)
        {
            eprintln!("could not write results: {e}");
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for CameraApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.frame += 1;
        apply_reference_window(&ctx, self.frame);
        if self.frame == 30 {
            self.window = window_line(&ctx);
        }
        self.take_pictures();
        self.supervise();
        self.snapshot_counts();
        let any_new = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::BLACK))
            .show(ui, |ui| self.grid(ui))
            .inner;
        if !self.done && self.start.elapsed() >= self.args.warmup + self.args.measure + DRAIN {
            self.finish(&ctx);
        }
        if any_new {
            // The next frame's start marks when this frame's present returned.
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(IDLE_REPAINT);
        }
    }
}
