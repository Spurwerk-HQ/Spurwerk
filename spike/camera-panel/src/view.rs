// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The camera picture shared by every variant: the video, its state over it, and its node in the
//! accessibility tree.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Rect, Response, Sense, Stroke, Ui, Vec2,
    accesskit,
};

use crate::feed::{self, CamState, Camera};

/// Neutral text colour for normal states (O-81: colour only for a deviation).
pub const NEUTRAL: Color32 = Color32::from_gray(200);
/// Warning colour for a stalled picture.
pub const WARNING: Color32 = Color32::from_rgb(230, 180, 60);
/// Error colour for a lost connection and for the recording mark.
pub const ERROR: Color32 = Color32::from_rgb(240, 110, 100);

/// The short state shown in a chip or status bar, with its colour.
pub fn state_short(cam: &Camera, now: f64) -> (String, Color32) {
    match cam.state {
        CamState::NotConfigured => ("Not configured".into(), WARNING),
        CamState::Connecting { .. } => ("Connecting…".into(), NEUTRAL),
        CamState::Live => ("Live".into(), NEUTRAL),
        CamState::Stalled { .. } => (
            format!("No picture for {} s", cam.since_frame(now).floor()),
            WARNING,
        ),
        CamState::Lost { .. } => ("Connection lost".into(), ERROR),
    }
}

/// The full state sentence: the picture's description and the status line.
pub fn state_long(cam: &Camera, now: f64) -> String {
    match cam.state {
        CamState::NotConfigured => {
            "Camera not configured. Choose a camera in the settings.".into()
        }
        CamState::Connecting { .. } => format!("Connecting to {}.", cam.address),
        CamState::Live => "Live picture.".into(),
        CamState::Stalled { since } => format!(
            "No picture for {} s; showing the last picture, from {} ago.",
            cam.since_frame(now).floor(),
            feed::clock(now - since)
        ),
        CamState::Lost { retry_at, .. } => format!(
            "Connection lost. Next attempt in {} s.",
            (retry_at - now).ceil().max(0.0)
        ),
    }
}

/// The recording mark, if a recording runs: "Recording 0:12".
pub fn recording_text(cam: &Camera, now: f64) -> Option<String> {
    let since = cam.recording_since?;
    let mut s = format!("Recording {}", feed::clock(now - since));
    if cam.recording_gap >= 1.0 {
        s.push_str(&format!(", {} without picture", feed::clock(cam.recording_gap)));
    }
    Some(s)
}

/// Size of a 16:9 picture that fits `avail`.
pub fn fit(avail: Vec2) -> Vec2 {
    let w = avail.x.min(avail.y * 16.0 / 9.0).max(16.0);
    Vec2::new(w, w * 9.0 / 16.0)
}

/// Draws the picture of `cam` at `size` and gives it an `Image` node named after the camera.
///
/// The node is focusable, so a screen-reader user can land on it and hear the state.
pub fn picture(ui: &mut Ui, cam: &Camera, now: f64, size: Vec2, salt: &str) -> Response {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let id = Id::unique(("camera-picture", cam.name, salt));
    let resp = ui.interact(rect, id, Sense::focusable_noninteractive());
    paint(ui, cam, now, rect);
    if resp.has_focus() {
        ui.painter()
            .rect_stroke(rect, CornerRadius::ZERO, Stroke::new(2.0, Color32::from_rgb(150, 110, 230)), egui::StrokeKind::Inside);
    }
    let label = format!("Camera {}", cam.name);
    let mut desc = state_long(cam, now);
    if let Some(rec) = recording_text(cam, now) {
        desc.push(' ');
        desc.push_str(&rec);
        desc.push('.');
    }
    ui.ctx().accesskit_node_builder(id, |n| {
        n.set_role(accesskit::Role::Image);
        n.set_label(label);
        n.set_description(desc);
    });
    resp
}

/// Paints video, dimming and the centred state text into `rect`.
pub fn paint(ui: &Ui, cam: &Camera, now: f64, rect: Rect) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_gray(12));
    let showing_picture = matches!(cam.state, CamState::Live | CamState::Stalled { .. });
    if let (true, Some(tex)) = (showing_picture, cam.texture()) {
        let tint = if matches!(cam.state, CamState::Live) {
            Color32::WHITE
        } else {
            Color32::from_gray(90)
        };
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            tint,
        );
    }
    if !matches!(cam.state, CamState::Live) {
        let (short, colour) = state_short(cam, now);
        let long = state_long(cam, now);
        let font = FontId::proportional((rect.height() / 12.0).clamp(11.0, 22.0));
        painter.text(
            rect.center() - Vec2::new(0.0, font.size * 0.7),
            Align2::CENTER_CENTER,
            short,
            font.clone(),
            colour,
        );
        if rect.height() > 120.0 {
            painter.text(
                rect.center() + Vec2::new(0.0, font.size * 0.7),
                Align2::CENTER_CENTER,
                long,
                FontId::proportional(font.size * 0.7),
                NEUTRAL,
            );
        }
    }
}

/// The recording mark as a small widget: a ring and the text, in the error colour.
pub fn recording_mark(ui: &mut Ui, cam: &Camera, now: f64) {
    if let Some(text) = recording_text(cam, now) {
        ui.colored_label(ERROR, text);
    }
}
