// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One frame of the plan inside egui's own drawing.

use std::sync::Arc;

use eframe::egui::PaintCallbackInfo;
use eframe::egui::Rect;
use eframe::egui::Shape;
use eframe::egui_wgpu;
use eframe::egui_wgpu::CallbackResources;
use eframe::egui_wgpu::CallbackTrait;
use eframe::egui_wgpu::ScreenDescriptor;
use eframe::wgpu;
use glam::DVec2;

use crate::bytes::Bytes;
use crate::camera::Camera;
use crate::detail::Detail;
use crate::drawn_plan::DrawnPlan;
use crate::gpu::CanvasKey;
use crate::gpu::PlanGpu;
use crate::gpu::SeenTile;
use crate::gpu::UNIFORM_STRIDE;
use crate::grid::Grid;
use crate::pipelines::GRID_VALUES;
use crate::pipelines::TILE_VALUES;

/// The colours of the ground.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ground {
    pub(crate) background: [u8; 4],
    pub(crate) minor_dots: [u8; 4],
    pub(crate) major_dots: [u8; 4],
}

/// What a frame shows of the plan.
#[derive(Clone, Copy, Debug)]
pub(crate) struct View {
    /// The place on the screen in points.
    pub(crate) rect: Rect,
    pub(crate) camera: Camera,
    pub(crate) pixels_per_point: f32,
}

/// Draws the ground once egui has a pass for it.
struct GroundCallback {
    canvas: CanvasKey,
    grid: Bytes,
}

/// Draws the track once egui has a pass for it.
struct TrackCallback {
    canvas: CanvasKey,
    tiles: Vec<SeenTile>,
    tile_values: Bytes,
}

/// The shape that draws `ground` with its dots in the `view` of `canvas`.
pub(crate) fn ground(canvas: &CanvasKey, ground: Ground, grid: Grid, view: View) -> Shape {
    let grid = view.grid(ground, grid);
    let canvas = CanvasKey::clone(canvas);
    let callback = GroundCallback { canvas, grid };
    Shape::Callback(egui_wgpu::Callback::new_paint_callback(view.rect, callback))
}

/// The shape that draws the track of `plan` in the `view` of `canvas`, over its ground.
pub(crate) fn track(canvas: &CanvasKey, plan: &DrawnPlan, view: View) -> Shape {
    let camera = view.camera;
    let seen = plan.tiles_in(camera.seen(view.rect.size()));
    let tiles: Vec<_> = seen
        .map(|(key, mesh)| SeenTile {
            key,
            mesh: Arc::clone(mesh),
            detail: Detail::of(mesh.gauge, camera.scale),
        })
        .collect();
    let mut tile_values = Bytes::default();
    for tile in &tiles {
        view.push_tile(&mut tile_values, tile.mesh.origin);
    }
    let canvas = CanvasKey::clone(canvas);
    let callback = TrackCallback {
        canvas,
        tiles,
        tile_values,
    };
    Shape::Callback(egui_wgpu::Callback::new_paint_callback(view.rect, callback))
}

impl View {
    fn pixels_per_millimetre(self) -> f64 {
        self.camera.scale * f64::from(self.pixels_per_point)
    }

    /// Adds the values of the struct `Tile` in the shader.
    fn push_tile(self, values: &mut Bytes, origin: DVec2) {
        let scale = self.pixels_per_millimetre();
        let half_view = self.rect.size() * self.pixels_per_point / 2.0;
        let start = values.len();
        values.push_point((origin - self.camera.centre) * scale);
        values.push(half_view.x);
        values.push(half_view.y);
        values.push_point(DVec2::new(scale, f64::from(self.pixels_per_point)));
        values.pad_to(TILE_VALUES);
        debug_assert_eq!(start % UNIFORM_STRIDE as usize, 0);
        values.pad_to(UNIFORM_STRIDE as usize);
    }

    /// The values of the struct `Grid` in the shader.
    fn grid(self, ground: Ground, grid: Grid) -> Bytes {
        let mut values = Bytes::default();
        for colour in [ground.background, ground.minor_dots, ground.major_dots] {
            for part in colour {
                values.push(f32::from(part) / f32::from(u8::MAX));
            }
        }
        let middle = self.rect.center() * self.pixels_per_point;
        values.push(middle.x);
        values.push(middle.y);
        values.push_point(grid.phase);
        let scale = self.pixels_per_millimetre();
        values.push_point(DVec2::new(scale, f64::from(self.pixels_per_point)));
        let step = |step: Option<f64>| step.unwrap_or(0.0);
        values.push_point(DVec2::new(step(grid.minor), step(grid.major)));
        values.pad_to(GRID_VALUES);
        values
    }
}

impl CallbackTrait for GroundCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(gpu) = resources.get_mut::<PlanGpu>() {
            gpu.prepare_ground(device, queue, &self.canvas, &self.grid);
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(gpu) = resources.get::<PlanGpu>() {
            gpu.paint_ground(pass, &self.canvas);
        }
    }
}

impl CallbackTrait for TrackCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(gpu) = resources.get_mut::<PlanGpu>() {
            gpu.prepare_track(
                device,
                queue,
                &self.canvas,
                (&self.tiles, &self.tile_values),
            );
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        if let Some(gpu) = resources.get::<PlanGpu>() {
            gpu.paint_track(pass, &self.canvas, &self.tiles);
        }
    }
}
