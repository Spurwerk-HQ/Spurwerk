// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The spike window: builds and uploads the scene, applies the window part of the reference
//! profile, runs the script or lets the user fly the camera, and writes the results.

use std::fmt::Write as _;
use std::time::Instant;

use eframe::egui;
use eframe::egui_wgpu;

use crate::Args;
use crate::camera::{self, Camera, Orbit};
use crate::gpu::{FrameUniform, SceneGpu, Shadows};
use crate::layout;
use crate::math::{Frustum, Mat4, Vec3, distance_to_box, normalize};
use crate::pass::{FrameDraw, ViewCallback};
use crate::record::{self, FrameRecord, FrameStats};
use crate::scene::{self, Kind, Scene, SceneOptions};
use crate::script::Script;
use crate::window::{apply_reference_window, shot, window_line};

/// Frames for the window size to settle after the profile is applied.
const SETTLE_FRAMES: u32 = 30;
/// Frames drawn before measuring, at the script's first view.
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

/// What the CPU keeps of a chunk after the upload.
struct ChunkInfo {
    min: Vec3,
    max: Vec3,
    triangles: usize,
    instances: [usize; 4],
}

/// A frame drawn by the script whose interval is known only at the start of the next one.
struct Pending {
    frame: u32,
    phase: &'static str,
    ui_ms: f64,
    stats: FrameStats,
}

pub struct SpikeApp {
    args: Args,
    chunks: Vec<ChunkInfo>,
    floor_triangles: usize,
    unit_triangles: [usize; 4],
    shadow_triangles: usize,
    light: Mat4,
    script: Script,
    orbit: Orbit,
    header: String,
    state: State,
    last_frame: Option<Instant>,
    pending: Option<Pending>,
    records: Vec<FrameRecord>,
    last_stats: FrameStats,
    last_interval_ms: f64,
}

fn chunk_info(scene: &Scene) -> Vec<ChunkInfo> {
    scene
        .chunks
        .iter()
        .map(|c| ChunkInfo {
            min: c.min,
            max: c.max,
            triangles: c.mesh.triangles(),
            instances: Kind::ALL.map(|k| c.instances[k as usize].len()),
        })
        .collect()
}

impl SpikeApp {
    pub fn new(cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        let mut header = String::new();
        let t0 = Instant::now();
        let layout = layout::generate(args.pieces);
        let options = SceneOptions {
            terrain_grid_mm: args.terrain_grid_mm,
            houses_per_cell: args.houses_per_cell,
            trees_per_cell: args.trees_per_cell,
        };
        let scene = scene::build(&layout, &options);
        let t_build = t0.elapsed();
        let chunks = chunk_info(&scene);
        let total = |k: Kind| {
            chunks
                .iter()
                .map(|c| c.instances[k as usize])
                .sum::<usize>()
        };
        let mesh_triangles: usize = chunks.iter().map(|c| c.triangles).sum();
        let _ = writeln!(header, "Spurwerk 3D view spike, run {:?}", args.run);
        let _ = writeln!(
            header,
            "args: {}",
            std::env::args().skip(1).collect::<Vec<_>>().join(" ")
        );
        let _ = writeln!(
            header,
            "layout: {} pieces ({} turnouts), {} levels, extent {:.0} x {:.0} mm, {} chunks",
            layout.pieces.len(),
            layout.turnouts(),
            layout.levels,
            layout.extent.max[0] - layout.extent.min[0],
            layout.extent.max[1] - layout.extent.min[1],
            chunks.len(),
        );
        let _ = writeln!(
            header,
            "scene: {mesh_triangles} mesh triangles (terrain grid {} mm), sleepers {}, houses {}, trees {}, signals {}; built in {:.0} ms",
            args.terrain_grid_mm,
            total(Kind::Sleeper),
            total(Kind::House),
            total(Kind::Tree),
            total(Kind::Signal),
            t_build.as_secs_f64() * 1e3,
        );
        let mut unit_triangles = [0; 4];
        if let Some(rs) = cc.wgpu_render_state.as_ref() {
            let t1 = Instant::now();
            let up = SceneGpu::install(rs, &scene, args.msaa, args.shadows, args.shadow_size);
            unit_triangles = up.unit_triangles;
            let _ = writeln!(
                header,
                "upload: {:.1} ms, vertices {:.1} MiB, indices {:.1} MiB, instances {:.1} MiB; unit triangles {:?}",
                t1.elapsed().as_secs_f64() * 1e3,
                up.vertex_bytes as f64 / 1048576.0,
                up.index_bytes as f64 / 1048576.0,
                up.instance_bytes as f64 / 1048576.0,
                unit_triangles,
            );
            let _ = writeln!(header, "adapter: {:?}", rs.adapter.get_info());
            let _ = writeln!(
                header,
                "target format {:?}, msaa {}, present {:?}, shadows {:?} at {} px, sleeper range {:?} mm",
                rs.target_format,
                args.msaa,
                args.present_mode,
                args.shadows,
                args.shadow_size,
                args.sleeper_range_mm,
            );
        }
        let shadow_triangles = mesh_triangles
            + [Kind::House, Kind::Tree, Kind::Signal]
                .iter()
                .map(|&k| total(k) * unit_triangles[k as usize])
                .sum::<usize>();
        print!("{header}");
        let script = Script::new(&layout);
        let orbit = script.start_orbit();
        Self {
            light: camera::light_view_proj(scene.min, scene.max),
            floor_triangles: scene.floor.triangles(),
            chunks,
            unit_triangles,
            shadow_triangles,
            script,
            orbit,
            args,
            header,
            state: State::Settling(0),
            last_frame: None,
            pending: None,
            records: Vec::new(),
            last_stats: FrameStats::default(),
            last_interval_ms: 0.0,
        }
    }

    /// The script's first view, shown while settling, warming up and closing.
    fn first_camera(&self) -> Camera {
        self.script
            .at(0)
            .map_or_else(|| self.orbit.camera(), |(c, _)| c)
    }

    /// The camera of this frame and the script frame and phase it measures, if any.
    fn advance(
        &mut self,
        ctx: &egui::Context,
        canvas: egui::Rect,
    ) -> (Camera, Option<(u32, &'static str)>) {
        let first = self.first_camera();
        match self.state {
            State::Settling(n) => {
                if self.args.reference_window {
                    apply_reference_window(ctx, n);
                }
                self.state = if n < SETTLE_FRAMES {
                    State::Settling(n + 1)
                } else {
                    let ppp = ctx.pixels_per_point();
                    let _ = writeln!(self.header, "{}", window_line(ctx));
                    let _ = writeln!(
                        self.header,
                        "view: {:.0} x {:.0} px, script {} frames after {WARMUP_FRAMES} warm-up frames",
                        canvas.width() * ppp,
                        canvas.height() * ppp,
                        Script::total_frames(),
                    );
                    if self.args.run.is_some() {
                        State::Warmup(0)
                    } else {
                        State::Interactive
                    }
                };
                (first, None)
            }
            State::Warmup(n) => {
                self.state = if n < WARMUP_FRAMES {
                    State::Warmup(n + 1)
                } else {
                    State::Running(0)
                };
                (first, None)
            }
            State::Running(n) => match self.script.at(n) {
                Some((camera, phase)) => {
                    if let (Some(dir), Some(name)) = (&self.args.shots, Script::middle_of(n)) {
                        shot(ctx, dir.join(format!("{n:04}-{name}.png")));
                    }
                    self.state = State::Running(n + 1);
                    (camera, Some((n, phase)))
                }
                None => {
                    self.finish();
                    (first, None)
                }
            },
            State::Done(n) => {
                if n >= CLOSE_AFTER_FRAMES {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                self.state = State::Done(n + 1);
                (first, None)
            }
            State::Interactive => (self.orbit.camera(), None),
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

    fn interact(&mut self, ui: &egui::Ui, response: &egui::Response) {
        let drag = response.drag_delta();
        let zoom = ui.input(|i| i.zoom_delta() * (i.smooth_scroll_delta.y / 400.0).exp());
        let axis = |plus: egui::Key, minus: egui::Key| {
            ui.input(|i| {
                f32::from(u8::from(i.key_down(plus))) - f32::from(u8::from(i.key_down(minus)))
            })
        };
        let step = [
            axis(egui::Key::W, egui::Key::S),
            axis(egui::Key::D, egui::Key::A),
            axis(egui::Key::E, egui::Key::Q),
        ];
        self.orbit.apply([drag.x, drag.y], zoom, step);
    }

    /// Culls the chunks, picks the sleepers' level of detail and counts what the frame draws.
    fn frame(&self, camera: &Camera, size_px: [u32; 2]) -> (FrameDraw, FrameStats) {
        let aspect = size_px[0] as f32 / size_px[1].max(1) as f32;
        let view_proj = camera.view_proj(aspect);
        let frustum = Frustum::new(&view_proj);
        let mut stats = FrameStats {
            draws: 1,
            triangles: self.floor_triangles,
            ..Default::default()
        };
        let mut visible = Vec::new();
        for (i, c) in self.chunks.iter().enumerate() {
            if !frustum.intersects(c.min, c.max) {
                continue;
            }
            let sleepers = self
                .args
                .sleeper_range_mm
                .is_none_or(|r| distance_to_box(camera.eye, c.min, c.max) <= r);
            visible.push((i, sleepers));
            stats.chunks += 1;
            stats.draws += 1;
            stats.triangles += c.triangles;
            for kind in Kind::ALL {
                let n = c.instances[kind as usize];
                if n == 0 || (kind == Kind::Sleeper && !sleepers) {
                    continue;
                }
                stats.draws += 1;
                stats.triangles += n * self.unit_triangles[kind as usize];
                if kind == Kind::Sleeper {
                    stats.sleepers += n;
                }
            }
        }
        if self.args.shadows == Shadows::EveryFrame {
            stats.shadow_triangles = self.shadow_triangles;
        }
        let [x, y, z] = camera.eye;
        let [sx, sy, sz] = normalize(camera::SUN);
        let [r, g, b] = camera::SKY;
        let uniform = FrameUniform {
            view_proj: view_proj.0,
            light_view_proj: self.light.0,
            eye: [x, y, z, 1.0],
            sun: [sx, sy, sz, 0.0],
            sky: [r, g, b, camera::FOG_PER_MM],
        };
        (
            FrameDraw {
                uniform,
                size_px,
                visible,
            },
            stats,
        )
    }
}

impl eframe::App for SpikeApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let t0 = Instant::now();
        let interval_ms = self
            .last_frame
            .map_or(0.0, |l| t0.duration_since(l).as_secs_f64() * 1e3);
        self.last_frame = Some(t0);
        if let Some(p) = self.pending.take() {
            self.records.push(FrameRecord {
                frame: p.frame,
                phase: p.phase,
                interval_ms,
                ui_ms: p.ui_ms,
                eframe_cpu_ms: frame.info().cpu_usage.map(|c| f64::from(c) * 1e3),
                stats: p.stats,
            });
        }
        let ctx = ui.ctx().clone();

        egui::Panel::top("stats").show(ui, |ui| {
            let s = &self.last_stats;
            ui.label(format!(
                "{:6.2} ms  chunks {}  draws {}  triangles {}  sleepers {}  shadow triangles {}   drag turns, wheel zooms, W A S D Q E move",
                self.last_interval_ms, s.chunks, s.draws, s.triangles, s.sleepers, s.shadow_triangles,
            ));
        });
        let mut measured = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let (canvas, response) =
                    ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
                let (camera, script_frame) = self.advance(&ctx, canvas);
                if matches!(self.state, State::Interactive) {
                    self.interact(ui, &response);
                }
                let ppp = ctx.pixels_per_point();
                let size_px = [
                    (canvas.width() * ppp).round() as u32,
                    (canvas.height() * ppp).round() as u32,
                ];
                let (draw, stats) = self.frame(&camera, size_px);
                ui.painter_at(canvas)
                    .add(egui_wgpu::Callback::new_paint_callback(
                        canvas,
                        ViewCallback(draw),
                    ));
                self.last_stats = stats;
                measured = script_frame.map(|(n, phase)| (n, phase, stats));
            });
        if let Some((frame, phase, stats)) = measured {
            self.pending = Some(Pending {
                frame,
                phase,
                ui_ms: t0.elapsed().as_secs_f64() * 1e3,
                stats,
            });
        }
        self.last_interval_ms = interval_ms;
        ctx.request_repaint();
    }
}
