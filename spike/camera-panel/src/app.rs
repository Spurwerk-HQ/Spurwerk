// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The prototype's main window, the floating camera window, the variant switcher, the fake peer
//! window and the announcements.

use std::mem::discriminant;
use std::path::PathBuf;
use std::time::Instant;

use eframe::egui::{
    self, Align2, Color32, Key, RichText, Ui, ViewportBuilder, ViewportCommand, ViewportId,
    accesskit,
};

use crate::Args;
use crate::feed::{CamState, Camera};
use crate::scenario::Scenario;
use crate::shots::Capture;
use crate::throttle::Throttle;
use crate::variants::{self, Action, NAMES, Place, TRAIN_CAMERA};

/// Seconds the tour waits after the first step of a scenario, so the fake states settle.
const SETTLE_FIRST: f64 = 3.5;
/// Seconds the tour waits after a later step of the same scenario.
const SETTLE_NEXT: f64 = 1.0;

/// The floating camera window.
struct Float {
    full_screen: Option<usize>,
}

/// The screenshot tour: every variant in every scenario.
struct Tour {
    dir: PathBuf,
    steps: Vec<(usize, Scenario)>,
    next: usize,
    due: f64,
    shot: bool,
}

pub struct App {
    start: Instant,
    last: f64,
    variant: usize,
    cams: Vec<Camera>,
    selected: usize,
    throttle: Throttle,
    train_open: bool,
    float: Option<Float>,
    peer_window: bool,
    prev: Vec<std::mem::Discriminant<CamState>>,
    live: String,
    log: Vec<String>,
    tour: Option<Tour>,
    capture: Capture,
}

impl App {
    pub fn new(args: &Args) -> Self {
        let cams = vec![
            Camera::new("Station east", "192.168.1.40:554", 0.0),
            Camera::new("Yard", "192.168.1.41:554", 1.3),
            Camera::new("BR 212 cab", "192.168.1.60:80", 2.1),
        ];
        let prev = cams.iter().map(|c| discriminant(&c.state)).collect();
        let mut app = Self {
            start: Instant::now(),
            last: 0.0,
            variant: args.variant,
            cams,
            selected: 0,
            throttle: Throttle::new(),
            train_open: args.scenario.is_some() || args.shots.is_some(),
            float: args.float.then_some(Float { full_screen: None }),
            peer_window: false,
            prev,
            live: String::from("Cameras starting."),
            log: Vec::new(),
            tour: None,
            capture: Capture::new(),
        };
        if let Some(s) = args.scenario {
            s.apply(&mut app.cams, 0.0);
        }
        if let Some(dir) = &args.shots {
            let mut steps = Vec::new();
            for s in [Scenario::Live, Scenario::Stalled, Scenario::Lost, Scenario::Unconfigured] {
                for v in 0..NAMES.len() {
                    steps.push((v, s));
                }
            }
            app.tour = Some(Tour {
                dir: dir.clone(),
                steps,
                next: 0,
                due: 0.0,
                shot: false,
            });
        }
        app
    }

    fn announce(&mut self, text: String) {
        self.log.push(text.clone());
        self.live = text;
    }

    fn handle(&mut self, ctx: &egui::Context, now: f64, actions: Vec<Action>) {
        for a in actions {
            match a {
                Action::Snapshot(i) => {
                    if let Some(c) = self.cams.get_mut(i) {
                        c.snapshots.push(now);
                        let n = c.snapshots.len();
                        let text = format!("Snapshot {n} of {} saved.", c.name);
                        self.announce(text);
                    }
                }
                Action::ToggleRecording(i) => {
                    if let Some(c) = self.cams.get_mut(i) {
                        let text = if c.recording_since.take().is_some() {
                            format!("Recording of {} stopped and saved.", c.name)
                        } else {
                            c.recording_since = Some(now);
                            c.recording_gap = 0.0;
                            format!("Recording of {} started.", c.name)
                        };
                        self.announce(text);
                    }
                }
                Action::Retry(i) => {
                    if let Some(c) = self.cams.get_mut(i) {
                        c.retry_now(now);
                    }
                }
                Action::Select(i) | Action::ShowInPanel(i) => self.selected = i,
                Action::PopOut => self.float = Some(Float { full_screen: None }),
                Action::DockBack => self.float = None,
                Action::FullScreen(m) => {
                    if let Some(f) = &mut self.float {
                        f.full_screen = Some(m);
                        ctx.send_viewport_cmd_to(float_id(), ViewportCommand::SetMonitor(m));
                    }
                }
                Action::LeaveFullScreen => {
                    if let Some(f) = &mut self.float {
                        f.full_screen = None;
                        ctx.send_viewport_cmd_to(float_id(), ViewportCommand::Fullscreen(false));
                    }
                }
            }
        }
    }

    /// Announces state changes politely: a camera is never a safety input (ADR-0044 rule 6).
    fn announce_changes(&mut self) {
        let mut texts = Vec::new();
        for (c, prev) in self.cams.iter().zip(self.prev.iter_mut()) {
            let now = discriminant(&c.state);
            if now != *prev {
                *prev = now;
                let what = match c.state {
                    CamState::NotConfigured => "not configured",
                    CamState::Connecting { .. } => continue,
                    CamState::Live => "live",
                    CamState::Stalled { .. } => "picture stalled",
                    CamState::Lost { .. } => "connection lost",
                };
                texts.push(format!("Camera {}: {what}.", c.name));
            }
        }
        for t in texts {
            self.announce(t);
        }
    }

    fn keys(&mut self, ctx: &egui::Context, now: f64) {
        let typing = ctx.egui_wants_keyboard_input();
        let (prev, next, snap, rec, estop) = ctx.input(|i| {
            (
                i.key_pressed(Key::F7),
                i.key_pressed(Key::F8),
                !typing && i.key_pressed(Key::S) && i.modifiers.is_none(),
                !typing && i.key_pressed(Key::R) && i.modifiers.is_none(),
                i.key_pressed(Key::Escape) && i.modifiers.shift,
            )
        });
        if prev {
            self.variant = (self.variant + NAMES.len() - 1) % NAMES.len();
        }
        if next {
            self.variant = (self.variant + 1) % NAMES.len();
        }
        let mut actions = Vec::new();
        if snap && self.cams.get(self.selected).is_some_and(Camera::can_snapshot) {
            actions.push(Action::Snapshot(self.selected));
        }
        if rec {
            actions.push(Action::ToggleRecording(self.selected));
        }
        self.handle(ctx, now, actions);
        if estop {
            self.announce("Emergency stop (prototype: nothing is driven).".into());
        }
    }

    fn tour(&mut self, ctx: &egui::Context, now: f64) {
        if let Some(r) = self.capture.poll() {
            match r {
                Ok(p) => println!("saved {}", p.display()),
                Err(e) => eprintln!("screenshot failed: {e}"),
            }
        }
        let Some(tour) = &mut self.tour else { return };
        if self.capture.pending() || now < tour.due {
            return;
        }
        if tour.next > 0
            && !tour.shot
            && let Some(&(v, s)) = tour.steps.get(tour.next - 1)
        {
            let path = tour.dir.join(format!("{}-{}.png", ["a", "b", "c"][v], s.name()));
            self.capture.request(ctx, path);
            tour.shot = true;
            return;
        }
        tour.shot = false;
        let Some(&(v, s)) = tour.steps.get(tour.next) else {
            if !self.capture.pending() {
                std::process::exit(0);
            }
            return;
        };
        let first = tour.next == 0 || tour.steps.get(tour.next - 1).is_some_and(|p| p.1 != s);
        if first {
            s.apply(&mut self.cams, now);
        }
        self.variant = v;
        tour.due = now + if first { SETTLE_FIRST } else { SETTLE_NEXT };
        tour.next += 1;
    }
}

fn float_id() -> ViewportId {
    ViewportId::from_hash_of("camera-float")
}

/// The toolbar of every window: title, the backend label and the reserved safety controls at
/// its trailing end (design system 16 §2).
fn toolbar(ui: &mut Ui, title: &str) -> bool {
    let mut stop = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong());
        ui.separator();
        ui.label("Virtual layout");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let b = egui::Button::new(RichText::new("Emergency stop").color(Color32::WHITE).strong())
                .fill(Color32::from_rgb(190, 30, 30))
                .min_size(egui::vec2(160.0, 40.0));
            stop = ui.add(b).on_hover_text("Emergency stop (Shift+Escape)").clicked();
            ui.label("Track power on");
        });
    });
    stop
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = self.start.elapsed().as_secs_f64();
        let dt = now - self.last;
        self.last = now;
        for c in &mut self.cams {
            c.tick(&ctx, now, dt);
        }
        self.announce_changes();
        self.keys(&ctx, now);
        self.tour(&ctx, now);
        let mut actions = Vec::new();

        egui::Panel::top("toolbar").show(ui, |ui| {
            if toolbar(ui, "Spurwerk prototype: camera panel") {
                self.announce("Emergency stop (prototype: nothing is driven).".into());
            }
        });
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                let r = ui.label(&self.live);
                ctx.accesskit_node_builder(r.id, |n| n.set_live(accesskit::Live::Polite));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.weak("Prototype · fake cameras · F7/F8 switch variant");
                });
            });
        });
        let width = if self.variant == 1 { 640.0 } else { 360.0 };
        egui::Panel::right("throttle")
            .resizable(false)
            .exact_size(width)
            .show(ui, |ui| {
                if let Some(cam) = self.cams.get(TRAIN_CAMERA) {
                    actions.extend(variants::throttle_panel(
                        ui,
                        self.variant,
                        &mut self.throttle,
                        cam,
                        now,
                        &mut self.train_open,
                    ));
                }
            });
        egui::CentralPanel::default().show(ui, |ui| {
            if self.float.is_some() {
                ui.centered_and_justified(|ui| {
                    ui.label("Plan (placeholder). The camera panel is in its own window.");
                });
            } else {
                actions.extend(variants::camera_panel(
                    ui, self.variant, &self.cams, self.selected, now, Place::Docked,
                ));
            }
        });
        self.switcher(&ctx);
        self.peer(&ctx);
        if let Some(f) = &self.float {
            let place = if f.full_screen.is_some() { Place::FullScreen } else { Place::Floating };
            let name = self.cams.get(self.selected).map_or("", |c| c.name);
            let builder = ViewportBuilder::default()
                .with_title(format!("Camera {name}: Spurwerk prototype"))
                .with_inner_size([960.0, 600.0]);
            let (variant, cams, selected) = (self.variant, &self.cams, self.selected);
            let (more, closed, stop, esc) = ctx.show_viewport_immediate(float_id(), builder, |ui, _| {
                let mut stop = false;
                egui::Panel::top("float-toolbar").show(ui, |ui| stop = toolbar(ui, name));
                let mut more = Vec::new();
                egui::CentralPanel::default().show(ui, |ui| {
                    more = variants::camera_panel(ui, variant, cams, selected, now, place);
                });
                let c = ui.ctx().clone();
                let esc = c.input(|i| i.key_pressed(Key::Escape) && !i.modifiers.shift);
                (more, c.input(|i| i.viewport().close_requested()), stop, esc)
            });
            actions.extend(more);
            if esc && place == Place::FullScreen {
                actions.push(Action::LeaveFullScreen);
            }
            if stop {
                self.announce("Emergency stop (prototype: nothing is driven).".into());
            }
            if closed {
                actions.push(Action::DockBack);
            }
        }
        self.handle(&ctx, now, actions);
        ctx.request_repaint();
    }
}

impl App {
    /// The floating variant switcher, visibly not part of the design.
    fn switcher(&mut self, ctx: &egui::Context) {
        egui::Area::new(egui::Id::unique("variant-switcher"))
            .anchor(Align2::CENTER_BOTTOM, [0.0, -36.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(250, 230, 90))
                    .corner_radius(16)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let dark = |s: &str| RichText::new(s).color(Color32::BLACK).strong();
                            if ui.button(dark("<")).clicked() {
                                self.variant = (self.variant + NAMES.len() - 1) % NAMES.len();
                            }
                            ui.label(dark(&format!("Variant {}", NAMES[self.variant % NAMES.len()])));
                            if ui.button(dark(">")).clicked() {
                                self.variant = (self.variant + 1) % NAMES.len();
                            }
                            ui.toggle_value(&mut self.peer_window, dark("Fake peers"));
                        });
                    });
            });
    }

    /// The prototype's control of the fake cameras.
    fn peer(&mut self, ctx: &egui::Context) {
        let mut open = self.peer_window;
        egui::Window::new("Fake camera peers (prototype)")
            .open(&mut open)
            .show(ctx, |ui| {
                for c in &mut self.cams {
                    ui.label(RichText::new(c.name).strong());
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut c.configured, "configured");
                        ui.checkbox(&mut c.peer.reachable, "reachable");
                        ui.checkbox(&mut c.peer.sending, "sending frames");
                    });
                }
                ui.separator();
                ui.label("Announcements:");
                for l in self.log.iter().rev().take(8) {
                    ui.weak(l);
                }
            });
        self.peer_window = open;
    }
}
