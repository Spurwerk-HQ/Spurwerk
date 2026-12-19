// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The spike's windows: the main window and one native window per floating group of panels,
//! each with its own docking layout; requests that cross windows; saving and restoring.

use eframe::egui::{self, Pos2, Ui, Vec2, ViewportBuilder, ViewportId};

use crate::Args;
use crate::chrome::{self, ChromeEvent, Geometry, Safety};
use crate::dock::{self, Dock, DockCtx, MAIN, Request, Target, WindowKey};
use crate::layout::{self, FLOAT_SIZE, LayoutFile, WindowFile};
use crate::log::EventLog;
use crate::panel::{Content, Panel};

/// Frames after the start at which the restored geometry is compared with the saved one.
const RESTORE_CHECK_FRAME: u64 = 30;

/// Offset of a window opened by "Float" from the top-left corner of the window it came from.
const FLOAT_OFFSET: Vec2 = Vec2::new(48.0, 48.0);

/// A native window holding panels that were undocked from another window.
struct FloatWindow {
    key: WindowKey,
    dock: Box<dyn Dock>,
    /// Where the window was asked to open, constant for its life, so that egui does not move it.
    spawn_pos: Option<Pos2>,
    spawn_size: Vec2,
    geometry: Geometry,
}

impl FloatWindow {
    fn title(&self) -> String {
        let names: Vec<&str> = self.dock.panels().iter().map(|p| p.title()).collect();
        format!("{} — Docking spike", names.join(", "))
    }
}

pub struct SpikeApp {
    args: Args,
    main: Box<dyn Dock>,
    main_geometry: Geometry,
    floats: Vec<FloatWindow>,
    next_key: WindowKey,
    content: Content,
    safety: Safety,
    log: EventLog,
    frame: u64,
    /// Saved outer positions of the restored windows, compared once after the start.
    restore_check: Option<Vec<(WindowKey, Option<[f32; 2]>)>>,
}

impl SpikeApp {
    pub fn new(args: Args, saved: Option<LayoutFile>) -> Self {
        let mut log = EventLog::open(&args.log);
        let mut content = Content::new();
        let kind = args.kind;
        content.push_message(log.event(&format!("start: {}", kind.name())));
        let mut app = Self {
            main: dock::new_dock(kind, &Panel::ALL, MAIN),
            main_geometry: Geometry::default(),
            floats: Vec::new(),
            next_key: MAIN + 1,
            content,
            safety: Safety {
                stop_active: false,
                track_power: true,
            },
            log,
            frame: 0,
            restore_check: None,
            args,
        };
        if let Some(saved) = saved {
            app.restore(saved);
        }
        app
    }

    fn note(&mut self, text: &str) {
        let line = self.log.event(text);
        self.content.push_message(line);
    }

    fn restore(&mut self, saved: LayoutFile) {
        let kind = self.args.kind;
        let mut expected = vec![(MAIN, saved.main.outer_pos)];
        match dock::load_dock(kind, saved.main.dock, MAIN) {
            Ok(main) => self.main = main,
            Err(e) => self.note(&format!("restore failed, main layout: {e}")),
        }
        for float in saved.floats {
            match dock::load_dock(kind, float.dock, float.key) {
                Ok(dock) => {
                    expected.push((float.key, float.outer_pos));
                    self.next_key = self.next_key.max(float.key + 1);
                    self.floats.push(FloatWindow {
                        key: float.key,
                        dock,
                        spawn_pos: float.outer_pos.map(Pos2::from),
                        spawn_size: Vec2::from(float.inner_size),
                        geometry: Geometry::default(),
                    });
                }
                Err(e) => self.note(&format!("restore failed, window {}: {e}", float.key)),
            }
        }
        self.note(&format!(
            "restored {} from {}: {} floating windows",
            kind.name(),
            self.args.layout.display(),
            self.floats.len()
        ));
        self.restore_check = Some(expected);
    }

    fn targets(&self) -> Vec<Target> {
        let mut targets = vec![Target {
            key: MAIN,
            title: String::from("Main window"),
        }];
        targets.extend(self.floats.iter().map(|f| Target {
            key: f.key,
            title: f.title(),
        }));
        targets
    }

    fn geometry(&self, key: WindowKey) -> Geometry {
        if key == MAIN {
            return self.main_geometry;
        }
        self.floats
            .iter()
            .find(|f| f.key == key)
            .map_or_else(Geometry::default, |f| f.geometry)
    }

    fn dock_mut(&mut self, key: WindowKey) -> &mut Box<dyn Dock> {
        match self.floats.iter().position(|f| f.key == key) {
            Some(index) => &mut self.floats[index].dock,
            None => &mut self.main,
        }
    }

    /// The window other than `except` whose frame contains the desktop point, floats first.
    fn window_at(&self, point: Pos2, except: WindowKey) -> Option<WindowKey> {
        let contains = |g: &Geometry| g.outer.is_some_and(|r| r.contains(point));
        self.floats
            .iter()
            .filter(|f| f.key != except && contains(&f.geometry))
            .map(|f| f.key)
            .next()
            .or_else(|| (except != MAIN && contains(&self.main_geometry)).then_some(MAIN))
    }

    fn open_float(&mut self, panel: Panel, pos: Option<Pos2>) {
        let key = self.next_key;
        self.next_key += 1;
        self.floats.push(FloatWindow {
            key,
            dock: dock::new_dock(self.args.kind, &[panel], key),
            spawn_pos: pos,
            spawn_size: Vec2::from(FLOAT_SIZE),
            geometry: Geometry::default(),
        });
        self.note(&format!(
            "{} floats in window {key}, asked at {pos:?}",
            panel.title()
        ));
    }

    fn apply(&mut self, host: WindowKey, request: Request) {
        match request {
            Request::Float(panel) => {
                if self.dock_mut(host).remove(panel) {
                    let pos = self.geometry(host).outer.map(|r| r.min + FLOAT_OFFSET);
                    self.open_float(panel, pos);
                }
            }
            Request::MoveTo(panel, target) => {
                if self.dock_mut(host).remove(panel) {
                    self.dock_mut(target).insert(panel);
                    self.note(&format!(
                        "{} moved to window {target} by menu",
                        panel.title()
                    ));
                }
            }
            Request::Dropped(panel, local) => {
                let desktop = self.geometry(host).inner.map(|r| r.min + local.to_vec2());
                match desktop.and_then(|p| self.window_at(p, host)) {
                    Some(target) => {
                        self.dock_mut(target).insert(panel);
                        self.note(&format!(
                            "{} dropped from window {host} at {local:?} (desktop {desktop:?}) into window {target}",
                            panel.title()
                        ));
                    }
                    None => {
                        self.note(&format!(
                            "{} dropped from window {host} at {local:?} (desktop {desktop:?})",
                            panel.title()
                        ));
                        self.open_float(panel, desktop);
                    }
                }
            }
        }
    }

    /// Moves every panel of a closing window back into the main window.
    fn dock_back(&mut self, key: WindowKey) {
        let Some(index) = self.floats.iter().position(|f| f.key == key) else {
            return;
        };
        let float = self.floats.remove(index);
        let panels = float.dock.panels();
        for &panel in &panels {
            self.main.insert(panel);
        }
        self.note(&format!(
            "window {key} closed; {:?} docked back into the main window",
            panels.iter().map(|p| p.title()).collect::<Vec<_>>()
        ));
    }

    fn handle(&mut self, event: ChromeEvent) {
        match event {
            ChromeEvent::Stop { window, by } => {
                if !self.safety.stop_active {
                    self.safety.stop_active = true;
                    self.note(&format!("emergency stop from window {window} by {by}"));
                }
            }
            ChromeEvent::Release { window } => {
                self.safety.stop_active = false;
                self.note(&format!("emergency stop released in window {window}"));
            }
            ChromeEvent::SaveLayout => self.save_layout(),
            ChromeEvent::LogGeometry => self.log_geometry(),
        }
    }

    fn log_geometry(&mut self) {
        let mut lines = vec![format!(
            "window 0 (main): {}",
            self.main_geometry.describe()
        )];
        lines.extend(self.floats.iter().map(|f| {
            format!(
                "window {} ({}): {}",
                f.key,
                f.title(),
                f.geometry.describe()
            )
        }));
        for line in lines {
            self.note(&line);
        }
    }

    fn window_file(key: WindowKey, dock: &dyn Dock, geometry: &Geometry, size: Vec2) -> WindowFile {
        WindowFile {
            key,
            outer_pos: geometry.outer.map(|r| [r.min.x, r.min.y]),
            inner_size: geometry.inner.map_or(size, |r| r.size()).into(),
            pixels_per_point: geometry.pixels_per_point,
            dock: dock.save().unwrap_or(serde_json::Value::Null),
        }
    }

    fn save_layout(&mut self) {
        let file = LayoutFile {
            crate_name: self.args.kind.name().to_owned(),
            main: Self::window_file(
                MAIN,
                self.main.as_ref(),
                &self.main_geometry,
                Vec2::from(layout::MAIN_SIZE),
            ),
            floats: self
                .floats
                .iter()
                .map(|f| Self::window_file(f.key, f.dock.as_ref(), &f.geometry, f.spawn_size))
                .collect(),
        };
        let result = layout::write(&self.args.layout, &file);
        self.log_geometry();
        match result {
            Ok(()) => self.note(&format!("layout saved to {}", self.args.layout.display())),
            Err(e) => self.note(&format!("layout not saved: {e}")),
        }
    }

    fn check_restore(&mut self) {
        let Some(expected) = self.restore_check.take() else {
            return;
        };
        for (key, saved) in expected {
            let observed = self.geometry(key).outer.map(|r| r.min);
            self.note(&format!(
                "restore check window {key}: saved outer {saved:?}, now {observed:?}"
            ));
        }
    }
}

/// Shows one floating window as a native viewport and returns whether it asked to close.
fn show_float(
    ctx: &egui::Context,
    float: &mut FloatWindow,
    cx: &mut DockCtx<'_>,
    safety: &mut Safety,
    events: &mut Vec<ChromeEvent>,
) -> bool {
    let mut builder = ViewportBuilder::default()
        .with_title(float.title())
        .with_inner_size(float.spawn_size)
        .with_min_inner_size([240.0, 160.0]);
    if let Some(pos) = float.spawn_pos {
        builder = builder.with_position(pos);
    }
    let id = ViewportId::from_hash_of(("spike-float", float.key));
    ctx.show_viewport_immediate(id, builder, |ui, _class| {
        let ctx = ui.ctx().clone();
        float.geometry = Geometry::observe(&ctx);
        chrome::shortcut(&ctx, float.key, events);
        chrome::frame(ui, float.key, safety, &float.geometry, events);
        egui::CentralPanel::default().show(ui, |ui| float.dock.ui(ui, cx));
        ctx.input(|i| i.viewport().close_requested())
    })
}

impl eframe::App for SpikeApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.frame += 1;
        let ctx = ui.ctx().clone();
        let targets = self.targets();
        let mut events = Vec::new();
        let mut requests: Vec<(WindowKey, Request)> = Vec::new();
        let mut closing = Vec::new();

        self.main_geometry = Geometry::observe(&ctx);
        chrome::shortcut(&ctx, MAIN, &mut events);
        chrome::frame(ui, MAIN, &mut self.safety, &self.main_geometry, &mut events);
        let mut cx = DockCtx {
            content: &mut self.content,
            targets: &targets,
            here: MAIN,
            requests: Vec::new(),
        };
        egui::CentralPanel::default().show(ui, |ui| self.main.ui(ui, &mut cx));
        requests.extend(cx.requests.drain(..).map(|r| (MAIN, r)));

        for float in &mut self.floats {
            cx.here = float.key;
            if show_float(&ctx, float, &mut cx, &mut self.safety, &mut events) {
                closing.push(float.key);
            }
            requests.extend(cx.requests.drain(..).map(|r| (float.key, r)));
        }

        for event in events {
            self.handle(event);
        }
        for (host, request) in requests {
            self.apply(host, request);
        }
        for key in closing {
            self.dock_back(key);
        }
        let emptied: Vec<WindowKey> = self
            .floats
            .iter()
            .filter(|f| f.dock.panels().is_empty())
            .map(|f| f.key)
            .collect();
        if !emptied.is_empty() {
            self.floats.retain(|f| !emptied.contains(&f.key));
            self.note(&format!("windows {emptied:?} closed, they held no panel"));
        }
        if self.frame == RESTORE_CHECK_FRAME {
            self.check_restore();
        }
    }

    fn on_exit(&mut self) {
        self.save_layout();
        self.note("exit");
    }
}
