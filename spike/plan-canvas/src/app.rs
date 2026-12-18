// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The spike window: applies the window part of the reference profile, runs the script or lets
//! the user pan and zoom, and writes the results.

use std::fmt::Write as _;
use std::time::Instant;

use eframe::egui::{self, Vec2};

use crate::Args;
use crate::gpu::{CanvasGpu, Lod};
use crate::layout::{self, Layout};
use crate::record::{self, FrameRecord};
use crate::script::{self, Phase};
use crate::tess;
use crate::view::{Camera, FrameStats, PlanView};

/// The window of the reference profile, in physical pixels at 100 % scale (03 §4.17).
const REFERENCE_WINDOW: Vec2 = Vec2::new(1920.0, 1080.0);
/// Frames for the window size to settle after the profile is applied.
const SETTLE_FRAMES: u32 = 30;
/// Frames drawn before measuring, at the fit view.
const WARMUP_FRAMES: u32 = 120;

/// Frames between the end of the script and closing, so that pending screenshots arrive.
const CLOSE_AFTER_FRAMES: u32 = 10;

enum State {
    Settling(u32),
    Warmup(u32),
    Running(u32),
    Interactive,
    Done(u32),
}

/// Saves the next painted frame as a PNG file.
fn shot(ctx: &egui::Context, path: std::path::PathBuf) {
    ctx.request_screenshot(move |image| {
        let [w, h] = image.resolution();
        let saved = std::fs::create_dir_all(path.parent().unwrap_or(&path))
            .map_err(|e| e.to_string())
            .and_then(|()| {
                image::save_buffer(
                    &path,
                    image.as_raw(),
                    w as u32,
                    h as u32,
                    image::ExtendedColorType::Rgba8,
                )
                .map_err(|e| e.to_string())
            });
        if let Err(e) = saved {
            eprintln!("could not save {}: {e}", path.display());
        }
    });
}

pub struct SpikeApp {
    args: Args,
    view: PlanView,
    layout: Layout,
    srgb: bool,
    header: String,
    state: State,
    camera: Option<Camera>,
    script: Vec<Phase>,
    start: Option<Camera>,
    last_frame: Option<Instant>,
    records: Vec<FrameRecord>,
    last_stats: FrameStats,
    last_lod: Option<Lod>,
    last_interval_ms: f64,
}

impl SpikeApp {
    pub fn new(cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        let mut header = String::new();
        let t0 = Instant::now();
        let layout = layout::generate(args.pieces);
        let t_layout = t0.elapsed();
        let t1 = Instant::now();
        let tiles = tess::tessellate(&layout, args.polarity);
        let t_tess = t1.elapsed();
        let t2 = Instant::now();
        let view = PlanView::new(&layout, &tiles);
        let t_index = t2.elapsed();
        let _ = writeln!(header, "Spurwerk plan canvas spike, run {:?}", args.run);
        let _ = writeln!(
            header,
            "args: {}",
            std::env::args().skip(1).collect::<Vec<_>>().join(" ")
        );
        let _ = writeln!(
            header,
            "layout: {} pieces ({} turnouts), {} objects, {} levels, extent {:.0} x {:.0} mm, {} tiles",
            layout.pieces.len(),
            layout.turnouts(),
            layout.objects.len(),
            layout.levels,
            layout.extent.max[0] - layout.extent.min[0],
            layout.extent.max[1] - layout.extent.min[1],
            tiles.len(),
        );
        let _ = writeln!(
            header,
            "startup: generate {:.1} ms, tessellate {:.1} ms, index {:.1} ms",
            t_layout.as_secs_f64() * 1e3,
            t_tess.as_secs_f64() * 1e3,
            t_index.as_secs_f64() * 1e3,
        );
        let mut srgb = false;
        if let Some(rs) = cc.wgpu_render_state.as_ref() {
            srgb = rs.target_format.is_srgb();
            let t3 = Instant::now();
            let up = CanvasGpu::install(rs, args.msaa, &tiles);
            let _ = writeln!(
                header,
                "upload: {:.1} ms, vertices {:.1} MiB, indices {:.1} MiB, sleepers {:.1} MiB",
                t3.elapsed().as_secs_f64() * 1e3,
                up.vertex_bytes as f64 / 1048576.0,
                up.index_bytes as f64 / 1048576.0,
                up.instance_bytes as f64 / 1048576.0,
            );
            let info = rs.adapter.get_info();
            let _ = writeln!(header, "adapter: {info:?}");
            let _ = writeln!(
                header,
                "target format {:?}, msaa {}, present {:?}",
                rs.target_format, args.msaa, args.present_mode
            );
            for a in &rs.available_adapters {
                let i = a.get_info();
                let _ = writeln!(
                    header,
                    "available: {} ({:?}, {:?})",
                    i.name, i.backend, i.device_type
                );
            }
        }
        print!("{header}");
        let state = State::Settling(0);
        Self {
            args,
            view,
            layout,
            srgb,
            header,
            state,
            camera: None,
            script: Vec::new(),
            start: None,
            last_frame: None,
            records: Vec::new(),
            last_stats: FrameStats::default(),
            last_lod: None,
            last_interval_ms: 0.0,
        }
    }

    /// Sets the zoom factor to 100 % scale in frame 1 and, once egui uses it, the window to
    /// 1920 × 1080 physical pixels in frame 5.
    fn apply_profile(&self, ctx: &egui::Context, frame: u32) {
        if !self.args.reference_window {
            return;
        }
        match frame {
            1 => {
                let native = ctx.native_pixels_per_point().unwrap_or(1.0);
                ctx.set_zoom_factor(1.0 / native);
            }
            5 => {
                let size = REFERENCE_WINDOW / ctx.pixels_per_point();
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
            }
            _ => {}
        }
    }

    fn window_line(ctx: &egui::Context) -> String {
        let ppp = ctx.pixels_per_point();
        let native = ctx.native_pixels_per_point().unwrap_or(f32::NAN);
        let inner = ctx.input(|i| i.viewport().inner_rect);
        match inner {
            Some(r) => format!(
                "window: inner {:.0} x {:.0} px, pixels per point {ppp}, native {native}",
                r.width() * ppp,
                r.height() * ppp
            ),
            None => format!("window: inner size unknown, pixels per point {ppp}, native {native}"),
        }
    }

    fn advance(&mut self, ctx: &egui::Context, canvas: egui::Rect) {
        match self.state {
            State::Settling(n) => {
                self.apply_profile(ctx, n);
                self.state = if n >= SETTLE_FRAMES {
                    let size = [canvas.width() as f64, canvas.height() as f64];
                    let fit = script::fit(&self.layout.extent, size);
                    self.script = script::phases(&self.layout.extent, size);
                    self.start = Some(fit);
                    self.camera = Some(fit);
                    let ppp = ctx.pixels_per_point();
                    let _ = writeln!(self.header, "{}", Self::window_line(ctx));
                    let _ = writeln!(
                        self.header,
                        "canvas: {:.0} x {:.0} px, script {} frames after {WARMUP_FRAMES} warm-up frames",
                        canvas.width() * ppp,
                        canvas.height() * ppp,
                        script::total_frames(&self.script)
                    );
                    if self.args.run.is_some() {
                        State::Warmup(0)
                    } else {
                        State::Interactive
                    }
                } else {
                    State::Settling(n + 1)
                };
            }
            State::Warmup(n) => {
                self.state = if n >= WARMUP_FRAMES {
                    State::Running(0)
                } else {
                    State::Warmup(n + 1)
                };
            }
            State::Running(n) => {
                let start = self.start.unwrap_or(Camera {
                    centre: [0.0, 0.0],
                    scale: 1.0,
                });
                match script::camera_at(&self.script, start, n) {
                    Some((cam, _)) => {
                        self.camera = Some(cam);
                        self.state = State::Running(n + 1);
                        if let (Some(dir), Some(phase)) =
                            (&self.args.shots, script::phase_end(&self.script, n))
                        {
                            shot(ctx, dir.join(format!("{n:04}-{phase}.png")));
                        }
                    }
                    None => self.finish(),
                }
            }
            State::Done(n) => {
                if n >= CLOSE_AFTER_FRAMES {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                self.state = State::Done(n + 1);
            }
            State::Interactive => {}
        }
    }

    fn finish(&mut self) {
        self.state = State::Done(0);
        let Some(name) = &self.args.run else {
            return;
        };
        let dir = self.args.out.join(name);
        match record::write(&dir, &self.header, &self.records) {
            Ok(summary) => println!("{summary}\nwritten to {}", dir.display()),
            Err(e) => eprintln!("could not write results to {}: {e}", dir.display()),
        }
    }

    fn interact(&mut self, ui: &egui::Ui, response: &egui::Response, canvas: egui::Rect) {
        let cam = self.camera.get_or_insert_with(|| {
            script::fit(
                &self.layout.extent,
                [canvas.width() as f64, canvas.height() as f64],
            )
        });
        if response.dragged() {
            let d = response.drag_delta();
            cam.centre[0] -= d.x as f64 / cam.scale;
            cam.centre[1] += d.y as f64 / cam.scale;
        }
        let zoom = ui.input(|i| i.zoom_delta()) as f64;
        let scroll = ui.input(|i| i.smooth_scroll_delta.y) as f64;
        let factor = zoom * (scroll / 400.0).exp();
        if (factor - 1.0).abs() > 1e-6
            && let Some(p) = response.hover_pos()
        {
            let before = [
                cam.centre[0] + (p.x - canvas.center().x) as f64 / cam.scale,
                cam.centre[1] - (p.y - canvas.center().y) as f64 / cam.scale,
            ];
            cam.scale = (cam.scale * factor).clamp(0.02, 40.0);
            cam.centre = [
                before[0] - (p.x - canvas.center().x) as f64 / cam.scale,
                before[1] + (p.y - canvas.center().y) as f64 / cam.scale,
            ];
        }
    }
}

impl eframe::App for SpikeApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let t0 = Instant::now();
        let interval_ms = self
            .last_frame
            .map_or(0.0, |l| t0.duration_since(l).as_secs_f64() * 1e3);
        self.last_frame = Some(t0);
        let ctx = ui.ctx().clone();

        egui::Panel::top("stats").show(ui, |ui| {
            let cam = self.camera.map_or(String::from("-"), |c| format!("{:.3}", c.scale));
            ui.label(format!(
                "{:6.2} ms  scale {cam} dip/mm  lod {}  tiles {}  indices {}  sleepers {}  labels {}  shapes {}",
                self.last_interval_ms,
                self.last_lod.map_or("-", Lod::name),
                self.last_stats.tiles,
                self.last_stats.indices,
                self.last_stats.sleepers,
                self.last_stats.labels,
                self.last_stats.shapes,
            ));
        });
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let (canvas, response) =
                    ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
                self.advance(&ctx, canvas);
                let pointer = if matches!(self.state, State::Interactive) {
                    self.interact(ui, &response, canvas);
                    response.hover_pos()
                } else {
                    Some(canvas.center())
                };
                if let Some(cam) = self.camera {
                    let (stats, lod) = self.view.show(
                        ui,
                        canvas,
                        &cam,
                        pointer,
                        !self.args.egui_tracks,
                        self.srgb,
                    );
                    self.last_stats = stats;
                    self.last_lod = Some(lod);
                    if let State::Running(n) = self.state {
                        let phase = script::camera_at(
                            &self.script,
                            self.start.unwrap_or(cam),
                            n.saturating_sub(1),
                        )
                        .map_or("end", |(_, p)| p);
                        self.records.push(FrameRecord {
                            frame: n,
                            phase,
                            scale: cam.scale,
                            lod: lod.name(),
                            interval_ms,
                            ui_ms: 0.0,
                            eframe_cpu_ms: frame.info().cpu_usage.map(|c| f64::from(c) * 1e3),
                            stats,
                        });
                    }
                }
            });
        if let Some(last) = self.records.last_mut()
            && last.ui_ms == 0.0
        {
            last.ui_ms = t0.elapsed().as_secs_f64() * 1e3;
        }
        self.last_interval_ms = interval_ms;
        ctx.request_repaint();
    }
}
