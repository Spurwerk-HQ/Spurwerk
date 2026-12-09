// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Theme variants for O-34, switched at run time without a restart.

use eframe::egui::{self, Color32, Stroke, Theme, ThemePreference, Visuals};

/// The theme the spike applies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeChoice {
    /// Follows `RawInput::system_theme` as eframe reports it.
    FollowSystem,
    /// egui's dark visuals.
    Dark,
    /// egui's light visuals.
    Light,
    /// Illustrative high-contrast visuals built from egui's style fields.
    HighContrastDark,
}

impl ThemeChoice {
    /// Every choice, in the order of the selector.
    pub const ALL: [Self; 4] = [Self::FollowSystem, Self::Dark, Self::Light, Self::HighContrastDark];
}

/// Applies a theme to the context; takes effect on the next frame.
pub fn apply(ctx: &egui::Context, choice: ThemeChoice) {
    ctx.set_visuals_of(Theme::Dark, Visuals::dark());
    ctx.set_visuals_of(Theme::Light, Visuals::light());
    match choice {
        ThemeChoice::FollowSystem => ctx.set_theme(ThemePreference::System),
        ThemeChoice::Dark => ctx.set_theme(Theme::Dark),
        ThemeChoice::Light => ctx.set_theme(Theme::Light),
        ThemeChoice::HighContrastDark => {
            ctx.set_visuals_of(Theme::Dark, high_contrast_dark());
            ctx.set_theme(Theme::Dark);
        }
    }
}

fn high_contrast_dark() -> Visuals {
    let white = Color32::WHITE;
    let black = Color32::BLACK;
    let yellow = Color32::from_rgb(0xFF, 0xFF, 0x00);
    let cyan = Color32::from_rgb(0x1A, 0xEB, 0xFF);
    let mut v = Visuals::dark();
    v.panel_fill = black;
    v.window_fill = black;
    v.extreme_bg_color = black;
    v.faint_bg_color = black;
    v.override_text_color = Some(white);
    v.hyperlink_color = yellow;
    v.warn_fg_color = yellow;
    v.error_fg_color = Color32::from_rgb(0xFF, 0x80, 0x80);
    v.selection.bg_fill = cyan;
    v.selection.stroke = Stroke::new(2.0, black);
    v.window_stroke = Stroke::new(2.0, white);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.bg_fill = black;
        w.weak_bg_fill = black;
        w.bg_stroke = Stroke::new(2.0, white);
        w.fg_stroke = Stroke::new(1.5, white);
    }
    v.widgets.hovered.bg_stroke = Stroke::new(3.0, yellow);
    v.widgets.active.bg_stroke = Stroke::new(3.0, cyan);
    v.text_cursor.stroke = Stroke::new(3.0, white);
    v
}

/// Widget state of the theme view.
#[derive(Default)]
pub struct Gallery {
    check: bool,
    radio: u8,
    slider: f32,
    combo: usize,
    text: String,
}

/// Draws one of each common widget, so that a theme switch shows on all of them.
pub fn show(ui: &mut egui::Ui, g: &mut Gallery) {
    ui.heading("Heading: Plan workspace");
    ui.label("Body text: the turnout is set to the diverging route.");
    ui.weak("Weak text: last saved 12:04");
    ui.small("Small text: 1:87, H0");
    ui.horizontal(|ui| {
        let _ = ui.button("Button");
        ui.add_enabled(false, egui::Button::new("Disabled button"));
        let _ = ui.link("Link");
    });
    ui.checkbox(&mut g.check, "Check box");
    ui.horizontal(|ui| {
        ui.radio_value(&mut g.radio, 0, "Radio A");
        ui.radio_value(&mut g.radio, 1, "Radio B");
    });
    ui.add(egui::Slider::new(&mut g.slider, 0.0..=100.0).text("Slider"));
    ui.add(egui::TextEdit::singleline(&mut g.text).hint_text("Text field"));
    egui::ComboBox::from_label("Drop-down list").selected_text(["One", "Two", "Three"][g.combo % 3]).show_ui(
        ui,
        |ui| {
            for (i, t) in ["One", "Two", "Three"].iter().enumerate() {
                ui.selectable_value(&mut g.combo, i, *t);
            }
        },
    );
    ui.colored_label(ui.visuals().warn_fg_color, "Warning colour");
    ui.colored_label(ui.visuals().error_fg_color, "Error colour");
    ui.add(egui::ProgressBar::new(0.4).show_percentage());
    ui.code("code span");
    ui.separator();
    egui::CollapsingHeader::new("Collapsing header").default_open(true).show(ui, |ui| {
        ui.label("Content of the collapsing header");
    });
}
