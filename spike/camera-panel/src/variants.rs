// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Three structurally different camera panels and three places for the train camera in the
//! throttle.
//!
//! A, "Overlay": the picture fills the panel, state and actions float over it; the train camera
//! sits above the throttle. B, "Toolbar": a toolbar above and a status bar below the picture; the
//! train camera sits beside the throttle. C, "Wall": every camera in a grid with a rail listing
//! them; the train camera is a section of the throttle that opens on demand.

use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, Rect, Stroke, Ui, UiBuilder, Vec2};

use crate::feed::{CamState, Camera};
use crate::throttle::{self, Throttle};
use crate::view::{self, NEUTRAL};

/// The variant names shown in the switcher.
pub const NAMES: [&str; 3] = ["A (Overlay)", "B (Toolbar)", "C (Wall)"];

/// Where the camera panel is shown.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    Docked,
    Floating,
    FullScreen,
}

/// What the user asked for in this frame.
pub enum Action {
    Snapshot(usize),
    ToggleRecording(usize),
    Retry(usize),
    Select(usize),
    PopOut,
    DockBack,
    FullScreen(usize),
    LeaveFullScreen,
    ShowInPanel(usize),
}

/// The layout cameras' indices; the train camera is the last camera.
pub const LAYOUT_CAMERAS: [usize; 2] = [0, 1];
/// Index of the train camera of the throttle's vehicle.
pub const TRAIN_CAMERA: usize = 2;

/// Draws the camera panel of `variant`.
pub fn camera_panel(
    ui: &mut Ui,
    variant: usize,
    cams: &[Camera],
    selected: usize,
    now: f64,
    place: Place,
) -> Vec<Action> {
    let mut out = Vec::new();
    let Some(cam) = cams.get(selected) else {
        return out;
    };
    match variant {
        0 => overlay(ui, cam, selected, now, place, &mut out),
        1 => toolbar(ui, cams, selected, now, place, &mut out),
        _ => wall(ui, cams, selected, now, place, &mut out),
    }
    out
}

/// Snapshot, record and retry for one camera.
fn camera_actions(ui: &mut Ui, cam: &Camera, i: usize, out: &mut Vec<Action>) {
    let snap = ui
        .add_enabled(cam.can_snapshot(), egui::Button::new("Snapshot"))
        .on_hover_text("Snapshot (S)")
        .on_disabled_hover_text("No current picture to take");
    if snap.clicked() {
        out.push(Action::Snapshot(i));
    }
    let recording = cam.recording_since.is_some();
    let label = if recording { "Stop recording" } else { "Record" };
    let rec = ui
        .add_enabled(recording || cam.can_record(), egui::Button::new(label).selected(recording))
        .on_hover_text("Start or stop recording (R)")
        .on_disabled_hover_text("Recording needs a connected camera");
    if rec.clicked() {
        out.push(Action::ToggleRecording(i));
    }
    if matches!(cam.state, CamState::Lost { .. }) && ui.button("Try again now").clicked() {
        out.push(Action::Retry(i));
    }
}

/// Pop out, dock back and full screen.
fn window_actions(ui: &mut Ui, place: Place, out: &mut Vec<Action>) {
    match place {
        Place::Docked => {
            if ui.button("Own window").on_hover_text("Move to its own window").clicked() {
                out.push(Action::PopOut);
            }
        }
        Place::Floating => {
            if ui.button("Dock").on_hover_text("Back into the main window").clicked() {
                out.push(Action::DockBack);
            }
            ui.menu_button("Full screen", |ui| {
                for m in 0..2 {
                    if ui.button(format!("On monitor {}", m + 1)).clicked() {
                        out.push(Action::FullScreen(m));
                    }
                }
            });
        }
        Place::FullScreen => {
            if ui.button("Leave full screen (Esc)").clicked() {
                out.push(Action::LeaveFullScreen);
            }
        }
    }
}

fn overlay(ui: &mut Ui, cam: &Camera, i: usize, now: f64, place: Place, out: &mut Vec<Action>) {
    let size = view::fit(ui.available_size());
    let resp = view::picture(ui, cam, now, size, "panel");
    let rect = resp.rect;
    let veil = Frame::new()
        .fill(Color32::from_black_alpha(170))
        .inner_margin(Margin::same(6))
        .corner_radius(CornerRadius::same(4));
    let top = Rect::from_min_size(rect.min + Vec2::splat(8.0), Vec2::new(rect.width() - 16.0, 40.0));
    ui.scope_builder(UiBuilder::new().max_rect(top), |ui| {
        ui.horizontal(|ui| {
            veil.show(ui, |ui| {
                let (short, colour) = view::state_short(cam, now);
                ui.colored_label(colour, format!("{} · {}", cam.name, short));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                veil.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        window_actions(ui, place, out);
                        camera_actions(ui, cam, i, out);
                    });
                });
            });
        });
    });
    if cam.recording_since.is_some() {
        let bottom = Rect::from_min_size(
            egui::pos2(rect.min.x + 8.0, rect.max.y - 40.0),
            Vec2::new(rect.width() - 16.0, 32.0),
        );
        ui.scope_builder(UiBuilder::new().max_rect(bottom), |ui| {
            veil.show(ui, |ui| view::recording_mark(ui, cam, now));
        });
    }
}

fn toolbar(ui: &mut Ui, cams: &[Camera], i: usize, now: f64, place: Place, out: &mut Vec<Action>) {
    let Some(cam) = cams.get(i) else { return };
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("camera-choice")
            .selected_text(cam.name)
            .show_ui(ui, |ui| {
                for &c in &LAYOUT_CAMERAS {
                    if let Some(other) = cams.get(c)
                        && ui.selectable_label(c == i, other.name).clicked()
                    {
                        out.push(Action::Select(c));
                    }
                }
            });
        ui.separator();
        camera_actions(ui, cam, i, out);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            window_actions(ui, place, out);
        });
    });
    let status_h = 26.0;
    let size = view::fit(ui.available_size() - Vec2::new(0.0, status_h + 8.0));
    view::picture(ui, cam, now, size, "panel");
    ui.horizontal(|ui| {
        let (short, colour) = view::state_short(cam, now);
        ui.colored_label(colour, short);
        ui.separator();
        ui.colored_label(NEUTRAL, format!("{} · H.264 · 1920 × 1080 · 25 fps", cam.address));
        if cam.recording_since.is_some() {
            ui.separator();
            view::recording_mark(ui, cam, now);
        }
        if let Some(t) = cam.snapshots.last() {
            ui.separator();
            ui.label(format!("Last snapshot {} ago", crate::feed::clock(now - t)));
        }
    });
}

fn wall(ui: &mut Ui, cams: &[Camera], sel: usize, now: f64, place: Place, out: &mut Vec<Action>) {
    egui::Panel::left("camera-rail")
        .resizable(false)
        .exact_size(200.0)
        .show(ui, |ui| {
            ui.heading("Cameras");
            for &c in &LAYOUT_CAMERAS {
                let Some(cam) = cams.get(c) else { continue };
                let (short, colour) = view::state_short(cam, now);
                let text = egui::RichText::new(format!("{}\n{}", cam.name, short))
                    .color(if c == sel { Color32::WHITE } else { colour });
                if ui.selectable_label(c == sel, text).clicked() {
                    out.push(Action::Select(c));
                }
                if cam.recording_since.is_some() {
                    view::recording_mark(ui, cam, now);
                }
            }
            ui.separator();
            if let Some(cam) = cams.get(sel) {
                ui.label(egui::RichText::new(cam.name).strong());
                ui.vertical(|ui| camera_actions(ui, cam, sel, out));
            }
            ui.separator();
            ui.vertical(|ui| window_actions(ui, place, out));
        });
    egui::CentralPanel::default().show(ui, |ui| {
        let avail = ui.available_size();
        let cell = view::fit(Vec2::new(avail.x / 2.0 - 8.0, avail.y));
        ui.horizontal_wrapped(|ui| {
            for &c in &LAYOUT_CAMERAS {
                let Some(cam) = cams.get(c) else { continue };
                let r = view::picture(ui, cam, now, cell, "wall");
                if c == sel {
                    ui.painter().rect_stroke(
                        r.rect,
                        CornerRadius::ZERO,
                        Stroke::new(3.0, Color32::from_rgb(120, 80, 200)),
                        egui::StrokeKind::Outside,
                    );
                }
                if ui.interact(r.rect, r.id.with("pick"), egui::Sense::click()).clicked() {
                    out.push(Action::Select(c));
                }
            }
        });
    });
}

/// Draws the throttle with its train camera as `variant` places it.
pub fn throttle_panel(
    ui: &mut Ui,
    variant: usize,
    t: &mut Throttle,
    cam: &Camera,
    now: f64,
    open: &mut bool,
) -> Vec<Action> {
    let mut out = Vec::new();
    let vehicle = t.vehicle;
    throttle::group(ui, vehicle, |ui| match variant {
        0 => {
            t.header(ui);
            let size = view::fit(Vec2::new(ui.available_width(), 400.0));
            view::picture(ui, cam, now, size, "throttle");
            train_camera_line(ui, cam, now, &mut out);
            ui.separator();
            t.controls(ui);
        }
        1 => {
            t.header(ui);
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(250.0);
                    t.controls(ui);
                });
                ui.vertical(|ui| {
                    let size = view::fit(Vec2::new(ui.available_width(), 400.0));
                    view::picture(ui, cam, now, size, "throttle");
                    train_camera_line(ui, cam, now, &mut out);
                });
            });
        }
        _ => {
            t.header(ui);
            t.controls(ui);
            ui.separator();
            let label = if *open { "Hide train camera" } else { "Show train camera" };
            ui.toggle_value(open, label);
            if *open {
                let size = view::fit(Vec2::new(ui.available_width(), 300.0));
                view::picture(ui, cam, now, size, "throttle");
                train_camera_line(ui, cam, now, &mut out);
            }
        }
    });
    out
}

fn train_camera_line(ui: &mut Ui, cam: &Camera, now: f64, out: &mut Vec<Action>) {
    ui.horizontal_wrapped(|ui| {
        let (short, colour) = view::state_short(cam, now);
        ui.colored_label(colour, format!("Train camera · {short}"));
        camera_actions(ui, cam, TRAIN_CAMERA, out);
        if ui.button("Show in camera panel").clicked() {
            out.push(Action::ShowInPanel(TRAIN_CAMERA));
        }
        view::recording_mark(ui, cam, now);
    });
}
