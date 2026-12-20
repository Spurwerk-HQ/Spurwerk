// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The spike's window: a workbench around the plan canvas, the tour and the event log.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Id};

use crate::Args;
use crate::canvas::{Canvas, CanvasEvent, Roles, SelectionCue};
use crate::combo::{ComboChoice, ComboList, ListFollow, OpenFocus, OptionSelected};
use crate::log::Log;
use crate::model::{PlanObject, sample_plan};
use crate::probe::Probe;
use crate::shots::Capture;
use crate::tour::{self, Action, Tour};

/// Window title; the UI Automation and AT-SPI dumps find the window by it.
pub const TITLE: &str = "Spurwerk spike: AccessKit";
/// Text of the assertive notice band while the emergency stop is active.
pub const NOTICE: &str = "Emergency stop: all trains stopped.";
/// Article numbers offered in the inspector.
pub const ARTICLES: [&str; 3] = ["24611 left", "24612 right", "24711 straight"];
/// Folder, relative to the working directory, for screenshots taken with F12.
const LIVE_SHOTS: &str = "live-shots";

/// Tool chosen in the toolbar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Select,
    DrawTrack,
}

/// State of the modal delete dialog.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    Closed,
    /// Shown from the next frame on, with the focus on Cancel.
    Opening,
    Open,
}

/// Values of the inspector fields other than the name.
pub struct Inspector {
    pub radius_mm: f64,
    pub locked: bool,
    pub article: usize,
    pub speed: f64,
}

/// The spike's state.
pub struct SpikeApp {
    pub(crate) log: Log,
    pub(crate) objects: Vec<PlanObject>,
    pub(crate) canvas: Canvas,
    pub(crate) fallback_roles: bool,
    /// Whether the live regions sit under an id of their own, so that panels above cannot shift it.
    pub(crate) stable_live_ids: bool,
    /// Whether the root node gets the window title as its name, which egui 0.38.0 leaves unset.
    name_window: bool,
    /// Where the inspector's drop-down list puts its current choice besides its value.
    pub(crate) combo_choice: ComboChoice,
    /// How the inspector's drop-down list builds its open list and takes the keyboard.
    pub(crate) combo_list: ComboList,
    /// Where the focus goes when the `ui-kit` list opens.
    pub(crate) combo_open_focus: OpenFocus,
    /// Which option of the open `ui-kit` list carries the selected state.
    pub(crate) combo_selected: OptionSelected,
    pub(crate) list_follow: ListFollow,
    /// Tour key of the widget to focus once, and when.
    pub(crate) start_focus: Option<(String, Instant)>,
    pub(crate) tool: Tool,
    pub(crate) layers: [bool; 2],
    pub(crate) inspector: Inspector,
    /// Text of the polite live region in the status bar.
    pub(crate) status: String,
    /// Whether the notice band, an assertive live region, shows the emergency stop.
    pub(crate) estop: bool,
    pub(crate) dialog: Dialog,
    /// Widgets the tour can focus, by key; filled while drawing.
    pub(crate) ids: HashMap<&'static str, Id>,
    pub(crate) tour: Option<Tour>,
    pub(crate) pace: Duration,
    pub(crate) tour_from: usize,
    pub(crate) tour_text: String,
    pub(crate) probe: Option<Probe>,
    last_focus: Option<Id>,
    /// Id of the status bar's live region in the last frame.
    pub(crate) status_id: Option<Id>,
    capture: Capture,
}

impl SpikeApp {
    pub fn new(_cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        let mut log = Log::new(&args.log);
        log.line(format!(
            "start: roles {}, stable live ids {}, named window {}, selection cue {}, combo choice \
             {}, combo list {}, open focus {}, option selected {}, focus {:?}, tour {}, probe {}, \
             pace {} ms",
            if args.fallback_roles {
                "fallback"
            } else {
                "graphics"
            },
            args.stable_live_ids,
            args.name_window,
            match args.selection_cue {
                SelectionCue::State => "state",
                SelectionCue::StateAndDescription => "state and description",
            },
            args.combo_choice.name(),
            args.combo_list.name(),
            args.combo_open_focus.name(),
            args.combo_selected.name(),
            args.focus,
            args.tour,
            args.probe,
            args.step.as_millis()
        ));
        Self {
            log,
            objects: sample_plan(),
            canvas: Canvas::new(args.selection_cue),
            fallback_roles: args.fallback_roles,
            stable_live_ids: args.stable_live_ids,
            name_window: args.name_window,
            combo_choice: args.combo_choice,
            combo_list: args.combo_list,
            combo_open_focus: args.combo_open_focus,
            combo_selected: args.combo_selected,
            list_follow: ListFollow::default(),
            start_focus: args.focus.map(|key| (key, Instant::now() + args.step)),
            tool: Tool::Select,
            layers: [true, false],
            inspector: Inspector {
                radius_mm: 360.0,
                locked: false,
                article: 0,
                speed: 40.0,
            },
            status: "Ready.".to_owned(),
            estop: false,
            dialog: Dialog::Closed,
            ids: HashMap::new(),
            tour: args.tour.then(|| Tour::new(args.step, args.tour_from)),
            pace: args.step,
            tour_from: args.tour_from,
            tour_text: String::new(),
            probe: args.probe.then(|| Probe::new(args.step)),
            last_focus: None,
            status_id: None,
            capture: Capture::new(),
        }
    }

    /// Sets the text of the polite live region.
    pub(crate) fn set_status(&mut self, text: String) {
        self.log.line(format!("status (polite): {text}"));
        self.status = text;
    }

    pub(crate) fn emergency_stop(&mut self) {
        self.estop = true;
        self.log.line(format!("notice (assertive): {NOTICE}"));
    }

    pub(crate) fn release_stop(&mut self) {
        self.estop = false;
        self.set_status("Emergency stop released.".to_owned());
    }

    pub(crate) fn toggle_selection(&mut self, index: usize) {
        let Some(obj) = self.objects.get_mut(index) else {
            return;
        };
        obj.selected = !obj.selected;
        let verb = if obj.selected {
            "selected"
        } else {
            "deselected"
        };
        let name = obj.name.clone();
        let count = self.objects.iter().filter(|o| o.selected).count();
        let plural = if count == 1 { "object" } else { "objects" };
        self.set_status(format!("{name} {verb}. {count} {plural} selected."));
    }

    fn object_name(&self, index: usize) -> String {
        self.objects
            .get(index)
            .map(|o| o.name.clone())
            .unwrap_or_default()
    }

    fn on_canvas(&mut self, event: CanvasEvent) {
        match event {
            CanvasEvent::Focused(i) => self
                .log
                .line(format!("canvas: focus on {}", self.object_name(i))),
            CanvasEvent::Clicked(i) => self
                .log
                .line(format!("canvas: click on {}", self.object_name(i))),
            CanvasEvent::SelectionToggled(i) => self.toggle_selection(i),
            CanvasEvent::Opened(i) => {
                self.set_status(format!("{} opened in the inspector.", self.object_name(i)))
            }
            CanvasEvent::ContextMenu(i) => {
                self.set_status(format!(
                    "Context menu of {} requested.",
                    self.object_name(i)
                ));
            }
        }
    }

    fn drive_tour(&mut self, ctx: &egui::Context) {
        let due = self.tour.as_mut().and_then(Tour::due);
        if let Some((n, step)) = due {
            self.tour_text = format!("Tour step {n}/{}: {}", tour::STEPS.len(), step.expect);
            self.log.line(format!(
                "tour {n}/{}: {:?}; expect: {}",
                tour::STEPS.len(),
                step.action,
                step.expect
            ));
            self.run_step(ctx, step.action);
        }
        match &self.tour {
            Some(t) if t.finished() => {
                self.tour = None;
                self.tour_text = "Tour finished.".to_owned();
                self.log.line("tour finished");
            }
            Some(t) => ctx.request_repaint_after(t.wait()),
            None => {}
        }
    }

    fn run_step(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::Focus(key) => match self.ids.get(key) {
                Some(id) => ctx.memory_mut(|m| m.request_focus(*id)),
                None => self
                    .log
                    .line(format!("tour: no widget registered as {key}")),
            },
            Action::FocusObject(i) => self.canvas.focus(i),
            Action::ChooseArticle(i) => {
                self.inspector.article = i;
                let article = ARTICLES.get(i).copied().unwrap_or_default();
                self.log
                    .line(format!("inspector: article {article} chosen"));
            }
            Action::OpenArticleList | Action::CloseArticleList => {
                let Some(id) = self.ids.get("insp.article") else {
                    self.log.line("tour: no widget registered as insp.article");
                    return;
                };
                let popup = id.with("popup");
                if matches!(action, Action::OpenArticleList) {
                    egui::Popup::open_id(ctx, popup);
                    self.log.line("inspector: article list opened");
                } else {
                    egui::Popup::close_id(ctx, popup);
                    self.log.line("inspector: article list closed");
                }
            }
            Action::ToggleSelection => self.toggle_selection(self.canvas.current),
            Action::EmergencyStop => self.emergency_stop(),
            Action::ReleaseStop => self.release_stop(),
            Action::OpenDialog => self.dialog = Dialog::Opening,
            Action::CloseDialog => self.close_dialog(),
        }
    }

    pub(crate) fn close_dialog(&mut self) {
        self.dialog = Dialog::Closed;
        self.log.line("dialog closed");
        self.canvas.focus(self.canvas.current);
    }

    fn track_focus(&mut self, ctx: &egui::Context) {
        let focus = ctx.memory(|m| m.focused());
        if focus == self.last_focus {
            return;
        }
        self.last_focus = focus;
        let name = self.focus_name(focus);
        self.log.line(format!("focus: {name}"));
    }

    /// The tour key or plan object of the focused widget, for the log.
    pub(crate) fn focus_name(&self, focus: Option<Id>) -> String {
        focus.map_or_else(
            || "nothing".to_owned(),
            |id| {
                self.ids.iter().find(|(_, v)| **v == id).map_or_else(
                    || {
                        (0..self.objects.len())
                            .find(|i| Canvas::object_id(*i) == id)
                            .map_or_else(
                                || format!("{id:?}"),
                                |i| format!("object {}", self.object_name(i)),
                            )
                    },
                    |(k, _)| (*k).to_owned(),
                )
            },
        )
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        if !self.capture.pending() && ctx.input(|i| i.key_pressed(egui::Key::F12)) {
            let _ = std::fs::create_dir_all(LIVE_SHOTS);
            let name = format!("{LIVE_SHOTS}/live-{:04}.png", self.log.lines().len());
            self.log.line(format!("F12: screenshot requested, {name}"));
            self.capture.request(ctx, PathBuf::from(name));
        }
        if let Some(result) = self.capture.poll() {
            self.log.line(format!("{result:?}"));
        }
    }
}

impl eframe::App for SpikeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.name_window {
            ctx.accesskit_node_builder(egui::accesskit_root_id(), |n| n.set_label(TITLE));
        }
        self.stop_shortcut(&ctx);
        self.log_keys(&ctx);
        self.list_shortcut(&ctx);
        self.drive_start_focus(&ctx);
        self.drive_probe(&ctx);
        self.drive_tour(&ctx);
        self.screenshot(&ctx);
        egui::Panel::top("menu").show(ui, |ui| self.menu_bar(ui));
        egui::Panel::top("toolbar").show(ui, |ui| self.toolbar(ui));
        if self.estop {
            egui::Panel::top("notice").show(ui, |ui| self.notice(ui));
        }
        egui::Panel::bottom("status").show(ui, |ui| self.status_bar(ui));
        egui::Panel::left("objects")
            .default_size(330.0)
            .show(ui, |ui| self.object_panel(ui));
        egui::Panel::right("inspector")
            .default_size(300.0)
            .show(ui, |ui| self.inspector_panel(ui));
        let roles = if self.fallback_roles {
            Roles::fallback()
        } else {
            Roles::graphics()
        };
        let events = egui::CentralPanel::default()
            .show(ui, |ui| self.canvas.show(ui, &self.objects, roles))
            .inner;
        for event in events {
            self.on_canvas(event);
        }
        self.dialog(&ctx);
        self.track_focus(&ctx);
    }
}
