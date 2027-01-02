// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The buffers and pipelines of the graphics device, kept from frame to frame (04 §7.2).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Weak;

use eframe::egui_wgpu::RenderState;
use eframe::wgpu;
use eframe::wgpu::util::DeviceExt;

use crate::bytes::Bytes;
use crate::detail::Detail;
use crate::line_mesh;
use crate::line_mesh::LineMesh;
use crate::piece_mesh::PieceMesh;
use crate::pipelines::Pipelines;
use crate::tile::TileKey;
use crate::tile::TileMesh;

/// The distance of the uniform values of two tiles, which every device can address.
pub(crate) const UNIFORM_STRIDE: u32 = 256;
/// The tiles for which the first uniform buffer has room.
const FIRST_CAPACITY: u32 = 64;
/// The corners of a sleeper.
const CORNERS: u32 = 4;

/// Everything of the canvas on the graphics device.
pub(crate) struct PlanGpu {
    pipelines: Pipelines,
    grid: Uniforms,
    tiles: Uniforms,
    meshes: BTreeMap<TileKey, TileBuffers>,
}

/// A uniform buffer that grows with what it holds.
struct Uniforms {
    buffer: wgpu::Buffer,
    group: wgpu::BindGroup,
    capacity: u32,
}

/// One tile on the device.
struct TileBuffers {
    /// The triangles that the buffers hold; they go with the tile.
    source: Weak<TileMesh>,
    parts: Vec<PartBuffers>,
}

/// A part of the pieces of a tile.
struct PartBuffers {
    centre_lines: Option<LineBuffers>,
    rails: Option<LineBuffers>,
    sleepers: Option<wgpu::Buffer>,
    sleeper_count: u32,
}

struct LineBuffers {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
}

/// A tile to draw and how closely it is seen.
#[derive(Clone, Debug)]
pub(crate) struct SeenTile {
    pub(crate) key: TileKey,
    pub(crate) mesh: Arc<TileMesh>,
    pub(crate) detail: Detail,
}

impl PlanGpu {
    pub(crate) fn new(state: &RenderState) -> Self {
        let device = &state.device;
        let pipelines = Pipelines::new(device, state.target_format);
        Self {
            grid: Uniforms::new(device, &pipelines, 1),
            tiles: Uniforms::new(device, &pipelines, FIRST_CAPACITY),
            pipelines,
            meshes: BTreeMap::new(),
        }
    }

    /// Uploads the uniform values of the ground.
    pub(crate) fn prepare_ground(&self, queue: &wgpu::Queue, grid: &Bytes) {
        queue.write_buffer(&self.grid.buffer, 0, grid.as_slice());
    }

    /// Uploads what changed; `tile_values` holds the uniform values of each of `tiles`.
    pub(crate) fn prepare_track(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        tiles: &[SeenTile],
        tile_values: &Bytes,
    ) {
        let count = u32::try_from(tiles.len()).unwrap_or(u32::MAX);
        if count > self.tiles.capacity {
            self.tiles = Uniforms::new(device, &self.pipelines, count.next_power_of_two());
        }
        queue.write_buffer(&self.tiles.buffer, 0, tile_values.as_slice());
        self.meshes.retain(|_, held| held.source.strong_count() > 0);
        for tile in tiles {
            let held = self.meshes.get(&tile.key);
            let is_held = held.is_some_and(|held| held.source.ptr_eq(&Arc::downgrade(&tile.mesh)));
            if !is_held {
                self.meshes
                    .insert(tile.key, TileBuffers::new(device, &tile.mesh));
            }
        }
    }

    /// Draws the background and the dots.
    pub(crate) fn paint_ground(&self, pass: &mut wgpu::RenderPass<'static>) {
        pass.set_pipeline(&self.pipelines.grid);
        pass.set_bind_group(0, &self.grid.group, &[0]);
        pass.draw(0..3, 0..1);
    }

    /// Draws the track, all sleepers below all rails.
    pub(crate) fn paint_track(&self, pass: &mut wgpu::RenderPass<'static>, tiles: &[SeenTile]) {
        let offsets = (0..).step_by(UNIFORM_STRIDE as usize);
        let held = offsets.zip(tiles).flat_map(|(offset, tile): (u32, _)| {
            let buffers = self.meshes.get(&tile.key).into_iter();
            let parts = buffers.flat_map(|buffers| &buffers.parts);
            parts.map(move |part| (offset, tile.detail, part))
        });
        let held: Vec<_> = held.collect();
        pass.set_pipeline(&self.pipelines.sleepers);
        for (offset, detail, part) in &held {
            if let (Detail::Sleepers, Some(sleepers)) = (detail, &part.sleepers) {
                pass.set_bind_group(0, &self.tiles.group, &[*offset]);
                pass.set_vertex_buffer(0, sleepers.slice(..));
                pass.draw(0..CORNERS, 0..part.sleeper_count);
            }
        }
        pass.set_pipeline(&self.pipelines.lines);
        for (offset, detail, part) in &held {
            let lines = match detail {
                Detail::CentreLine => &part.centre_lines,
                Detail::Rails | Detail::Sleepers => &part.rails,
            };
            if let Some(lines) = lines {
                pass.set_bind_group(0, &self.tiles.group, &[*offset]);
                pass.set_vertex_buffer(0, lines.vertices.slice(..));
                pass.set_index_buffer(lines.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..lines.index_count, 0, 0..1);
            }
        }
    }
}

impl Uniforms {
    fn new(device: &wgpu::Device, pipelines: &Pipelines, capacity: u32) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("plan-uniforms"),
            size: u64::from(capacity) * u64::from(UNIFORM_STRIDE),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = pipelines.bind(device, &buffer);
        Self {
            buffer,
            group,
            capacity,
        }
    }
}

impl TileBuffers {
    fn new(device: &wgpu::Device, mesh: &Arc<TileMesh>) -> Self {
        Self {
            source: Arc::downgrade(mesh),
            parts: mesh
                .track
                .iter()
                .map(|part| PartBuffers::new(device, part))
                .collect(),
        }
    }
}

impl PartBuffers {
    fn new(device: &wgpu::Device, part: &PieceMesh) -> Self {
        Self {
            centre_lines: LineBuffers::new(device, &part.centre_lines),
            rails: LineBuffers::new(device, &part.rails),
            sleepers: filled(device, &part.sleepers, wgpu::BufferUsages::VERTEX),
            sleeper_count: part.sleeper_count,
        }
    }
}

impl LineBuffers {
    fn new(device: &wgpu::Device, mesh: &LineMesh) -> Option<Self> {
        debug_assert_eq!(
            mesh.vertices.len() % usize::try_from(line_mesh::VERTEX_BYTES).unwrap_or(1),
            0
        );
        let mut indices = Bytes::default();
        for index in &mesh.indices {
            indices.push_index(*index);
        }
        Some(Self {
            vertices: filled(device, &mesh.vertices, wgpu::BufferUsages::VERTEX)?,
            indices: filled(device, &indices, wgpu::BufferUsages::INDEX)?,
            index_count: u32::try_from(mesh.indices.len()).ok()?,
        })
    }
}

/// A buffer with this content, or `None` without any or with more than the device takes.
fn filled(
    device: &wgpu::Device,
    content: &Bytes,
    usage: wgpu::BufferUsages,
) -> Option<wgpu::Buffer> {
    let size = u64::try_from(content.len()).ok()?;
    if size == 0 || size > device.limits().max_buffer_size {
        return None;
    }
    let descriptor = wgpu::util::BufferInitDescriptor {
        label: Some("plan-tile"),
        contents: content.as_slice(),
        usage,
    };
    Some(device.create_buffer_init(&descriptor))
}
