// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The spike window: views, run-time switches, change tracking and the screenshot run.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, FontData, FontDefinitions, FontFamily, FontId, FontInsert, FontPriority, InsertFontFamily,
    TextStyle, Theme,
};

use crate::Args;
use crate::log::Log;
use crate::platform::{self, Snapshot};
use crate::samples;
use crate::shots::Capture;
use crate::themes::{self, Gallery, ThemeChoice};

/// Interval between two readings of the platform settings.
const POLL: Duration = Duration::from_millis(500);
/// Frames a screenshot step waits, so that lazily loaded fallback fonts appear.
const SETTLE_FRAMES: u32 = 8;
/// Factor of the large-text switch.
const LARGE_TEXT: f32 = 1.5;
/// A second proportional font for the run-time font switch; it covers Latin, Hebrew and Arabic.
#[cfg(windows)]
const ALT_FONT: &str = r"C:\Windows\Fonts\segoeui.ttf";
/// A second proportional font for the run-time font switch; it covers Latin, Hebrew and Arabic.
#[cfg(not(windows))]
const ALT_FONT: &str = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf";
/// Folder, relative to the working directory, for screenshots taken with F12.
const LIVE_SHOTS: &str = "live-shots";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Text,
    Themes,
    Platform,
}

/// One step of the screenshot run.
#[derive(Clone, Copy, Debug)]
enum Step {
    Text,
    TextAfterPackFonts,
    TextAltFontFirst,
    Theme(ThemeChoice),
    LargeTextAltFont,
    Platform,
}

struct ShotRun {
    dir: PathBuf,
    steps: Vec<Step>,
    index: usize,
    frames: u32,
}

/// State of the spike window.
pub struct SpikeApp {
    pack_fonts: Vec<PathBuf>,
    pack_fonts_registered: bool,
    view: View,
    theme: ThemeChoice,
    large_text: bool,
    alt_font: bool,
    base_text_styles: BTreeMap<TextStyle, FontId>,
    log: Log,
    seen_system_theme: Option<Option<Theme>>,
    seen_theme: Option<Theme>,
    seen_ppp: Option<Option<f32>>,
    seen_snapshot: Option<Snapshot>,
    last_poll: Option<Instant>,
    capture: Capture,
    run: Option<ShotRun>,
    edit_rtl: String,
    gallery: Gallery,
}

impl SpikeApp {
    /// Creates the window state; logs the start-up configuration.
    pub fn new(cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        let mut log = Log::new(&args.log);
        log.line(format!(
            "start: egui 0.38.0, system font fallback {}, pack fonts {:?}",
            args.system_fonts, args.pack_fonts
        ));
        let run = args.shots.map(|dir| {
            let _ = std::fs::create_dir_all(&dir);
            let mut steps = vec![Step::Text];
            if !args.pack_fonts.is_empty() {
                steps.push(Step::TextAfterPackFonts);
            }
            steps.push(Step::TextAltFontFirst);
            steps.extend(
                [ThemeChoice::Dark, ThemeChoice::Light, ThemeChoice::HighContrastDark].map(Step::Theme),
            );
            steps.extend([Step::LargeTextAltFont, Step::Platform]);
            ShotRun { dir, steps, index: 0, frames: 0 }
        });
        let base_text_styles = cc.egui_ctx.global_style().text_styles.clone();
        Self {
            pack_fonts: args.pack_fonts,
            pack_fonts_registered: false,
            view: View::Text,
            theme: ThemeChoice::FollowSystem,
            large_text: false,
            alt_font: false,
            base_text_styles,
            log,
            seen_system_theme: None,
            seen_theme: None,
            seen_ppp: None,
            seen_snapshot: None,
            last_poll: None,
            capture: Capture::new(),
            run,
            edit_rtl: "مرحبا 42 Spurwerk".to_owned(),
            gallery: Gallery::default(),
        }
    }

    fn register_pack_fonts(&mut self, ctx: &egui::Context) {
        for path in &self.pack_fonts {
            match std::fs::read(path) {
                Ok(bytes) => {
                    let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    let len = bytes.len();
                    let lowest = |family| InsertFontFamily { family, priority: FontPriority::Lowest };
                    ctx.add_font(FontInsert::new(
                        &name,
                        FontData::from_owned(bytes),
                        vec![lowest(FontFamily::Proportional), lowest(FontFamily::Monospace)],
                    ));
                    self.log.line(format!("add_font at run time: {name}, {len} bytes, lowest priority"));
                }
                Err(e) => self.log.line(format!("cannot read pack font {}: {e}", path.display())),
            }
        }
        self.pack_fonts_registered = true;
    }

    fn apply_fonts(&mut self, ctx: &egui::Context) {
        let mut defs = FontDefinitions::default();
        if self.alt_font {
            match std::fs::read(ALT_FONT) {
                Ok(bytes) => {
                    defs.font_data.insert("SegoeUI".to_owned(), FontData::from_owned(bytes).into());
                    defs.families.entry(FontFamily::Proportional).or_default().insert(0, "SegoeUI".to_owned());
                }
                Err(e) => self.log.line(format!("cannot read {ALT_FONT}: {e}")),
            }
        }
        ctx.set_fonts(defs);
        self.log.line(format!("set_fonts at run time: Segoe UI first {}", self.alt_font));
        if self.pack_fonts_registered {
            self.register_pack_fonts(ctx);
        }
    }

    fn apply_text_size(&mut self, ctx: &egui::Context) {
        let factor = if self.large_text { LARGE_TEXT } else { 1.0 };
        let base = self.base_text_styles.clone();
        ctx.all_styles_mut(|style| {
            for (ts, font) in &base {
                style.text_styles.insert(ts.clone(), FontId::new(font.size * factor, font.family.clone()));
            }
        });
        self.log.line(format!("text styles scaled at run time by {factor}"));
    }

    fn apply_theme(&mut self, ctx: &egui::Context, choice: ThemeChoice) {
        self.theme = choice;
        themes::apply(ctx, choice);
        self.apply_text_size(ctx);
        self.log.line(format!("theme applied at run time: {choice:?}"));
    }

    fn track_changes(&mut self, ctx: &egui::Context) {
        let system_theme = ctx.system_theme();
        if self.seen_system_theme != Some(system_theme) {
            self.log.line(format!("eframe RawInput::system_theme = {system_theme:?}"));
            self.seen_system_theme = Some(system_theme);
        }
        let theme = ctx.theme();
        if self.seen_theme != Some(theme) {
            self.log.line(format!("egui effective theme = {theme:?}"));
            self.seen_theme = Some(theme);
        }
        let ppp = ctx.input(|i| i.viewport().native_pixels_per_point);
        if self.seen_ppp != Some(ppp) {
            self.log.line(format!("eframe native_pixels_per_point = {ppp:?}"));
            self.seen_ppp = Some(ppp);
        }
        if self.last_poll.is_none_or(|t| t.elapsed() >= POLL) {
            self.last_poll = Some(Instant::now());
            let snap = platform::read();
            if self.seen_snapshot.as_ref() != Some(&snap) {
                self.log.line(format!("platform settings: {snap:?}"));
                self.seen_snapshot = Some(snap);
            }
        }
        ctx.request_repaint_after(POLL);
    }

    fn start_step(&mut self, ctx: &egui::Context, step: Step) {
        self.log.line(format!("screenshot step {step:?}"));
        match step {
            Step::Text => self.view = View::Text,
            Step::TextAfterPackFonts => {
                self.view = View::Text;
                self.register_pack_fonts(ctx);
            }
            Step::TextAltFontFirst => {
                self.view = View::Text;
                self.alt_font = true;
                self.apply_fonts(ctx);
            }
            Step::Theme(choice) => {
                self.view = View::Themes;
                self.alt_font = false;
                self.apply_fonts(ctx);
                self.apply_theme(ctx, choice);
            }
            Step::LargeTextAltFont => {
                self.view = View::Themes;
                self.large_text = true;
                self.alt_font = true;
                self.apply_fonts(ctx);
                self.apply_theme(ctx, ThemeChoice::Dark);
            }
            Step::Platform => self.view = View::Platform,
        }
    }

    fn drive_run(&mut self, ctx: &egui::Context) {
        if let Some(result) = self.capture.poll() {
            match result {
                Ok(path) => self.log.line(format!("saved {}", path.display())),
                Err(e) => self.log.line(format!("screenshot failed: {e}")),
            }
            if let Some(run) = self.run.as_mut() {
                run.index += 1;
                run.frames = 0;
            }
        }
        let Some((step, frames, index, dir)) =
            self.run.as_ref().map(|r| (r.steps.get(r.index).copied(), r.frames, r.index, r.dir.clone()))
        else {
            return;
        };
        let Some(step) = step else {
            self.log.line("screenshot run finished");
            self.run = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        if frames == 0 {
            self.start_step(ctx, step);
        } else if frames == SETTLE_FRAMES && !self.capture.pending() {
            let name = format!("{:02}-{}.png", index + 1, format!("{step:?}").to_lowercase().replace(['(', ')'], "-"));
            self.capture.request(ctx, dir.join(name.replace("-.png", ".png")));
        }
        if let Some(run) = self.run.as_mut() {
            run.frames += 1;
        }
        ctx.request_repaint();
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal_wrapped(|ui| {
            for (v, label) in [(View::Text, "Text"), (View::Themes, "Themes"), (View::Platform, "Platform")] {
                ui.selectable_value(&mut self.view, v, label);
            }
            ui.separator();
            for choice in ThemeChoice::ALL {
                if ui.selectable_label(self.theme == choice, format!("{choice:?}")).clicked() {
                    self.apply_theme(&ctx, choice);
                }
            }
            ui.separator();
            if ui.checkbox(&mut self.large_text, "Text ×1.5").changed() {
                self.apply_text_size(&ctx);
            }
            if ui.checkbox(&mut self.alt_font, "Segoe UI first").changed() {
                self.apply_fonts(&ctx);
            }
            if !self.pack_fonts.is_empty() && !self.pack_fonts_registered && ui.button("Register pack fonts").clicked() {
                self.register_pack_fonts(&ctx);
            }
        });
    }

    fn platform_view(&self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::Grid::new("platform").num_columns(2).striped(true).show(ui, |ui| {
            let mut row = |k: &str, v: String| {
                ui.label(k);
                ui.monospace(v);
                ui.end_row();
            };
            row("eframe system_theme", format!("{:?}", ctx.system_theme()));
            row("egui effective theme", format!("{:?}", ctx.theme()));
            row("native_pixels_per_point", format!("{:?}", ctx.input(|i| i.viewport().native_pixels_per_point)));
            row("zoom_factor", format!("{}", ctx.zoom_factor()));
            row("egui text cursor width", format!("{}", ctx.global_style().visuals.text_cursor.stroke.width));
            if let Some(s) = &self.seen_snapshot {
                row("AppsUseLightTheme", format!("{:?}", s.apps_use_light_theme));
                row("High contrast on", format!("{:?}", s.high_contrast_on));
                row("Contrast scheme", format!("{:?}", s.high_contrast_scheme));
                row("Caret width (SPI)", format!("{:?}", s.caret_width));
                row("TextScaleFactor", format!("{:?}", s.text_scale_factor));
                row("CursorBaseSize", format!("{:?}", s.cursor_base_size));
                for (name, c) in &s.sys_colours {
                    row(&format!("GetSysColor {name}"), format!("#{:02X}{:02X}{:02X}", c & 0xFF, (c >> 8) & 0xFF, (c >> 16) & 0xFF));
                }
            }
        });
    }
}

impl eframe::App for SpikeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.track_changes(&ctx);
        self.drive_run(&ctx);
        if self.run.is_none() && !self.capture.pending() && ctx.input(|i| i.key_pressed(egui::Key::F12)) {
            let _ = std::fs::create_dir_all(LIVE_SHOTS);
            let name = format!("{LIVE_SHOTS}/live-{:04}.png", self.log.lines().len());
            self.log.line(format!("F12: screenshot requested, {name}"));
            self.capture.request(&ctx, PathBuf::from(name));
        }
        if self.run.is_none()
            && let Some(result) = self.capture.poll()
        {
            self.log.line(format!("{result:?}"));
        }
        egui::Frame::central_panel(ui.style()).show(ui, |ui| self.content(ui));
    }
}

impl SpikeApp {
    fn content(&mut self, ui: &mut egui::Ui) {
        ui.set_min_size(ui.available_size());
        self.controls(ui);
        ui.separator();
        let log_height = 150.0;
        egui::ScrollArea::vertical().max_height((ui.available_height() - log_height).max(100.0)).show(ui, |ui| {
            match self.view {
                View::Text => samples::show(ui, &mut self.edit_rtl),
                View::Themes => themes::show(ui, &mut self.gallery),
                View::Platform => self.platform_view(ui),
            }
        });
        ui.separator();
        egui::ScrollArea::vertical().id_salt("log").stick_to_bottom(true).show(ui, |ui| {
            for line in self.log.lines() {
                ui.monospace(line);
            }
        });
    }
}
