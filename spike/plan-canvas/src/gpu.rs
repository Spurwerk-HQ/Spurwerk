// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The canvas's own wgpu pipelines inside an egui paint callback, drawing retained tile buffers.

use std::num::NonZeroU64;

use bytemuck::{Pod, Zeroable};
use eframe::egui_wgpu::{CallbackResources, CallbackTrait, RenderState, ScreenDescriptor};
use eframe::wgpu::{self, util::DeviceExt};

use crate::tess::{LineVertex, Mesh, SleeperInstance, TileMesh};

/// Uniform slots are this far apart, the WebGPU default of `min_uniform_buffer_offset_alignment`.
const SLOT_STRIDE: u64 = 256;

/// One uniform slot; the layout matches `Slot` in `canvas.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
pub struct Slot {
    pub offset_px: [f32; 2],
    pub scale: f32,
    pub srgb_target: f32,
    pub half_viewport: [f32; 2],
    pub sleeper_half: [f32; 2],
    pub grid_phase_mm: [f32; 2],
    pub canvas_centre_px: [f32; 2],
    pub grid_minor_mm: f32,
    pub grid_minor_on: f32,
    pub grid_major_on: f32,
    pub pad: f32,
}

/// Which retained buffers a frame draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lod {
    CentreLines,
    Rails,
    RailsAndSleepers,
}

impl Lod {
    pub fn name(self) -> &'static str {
        match self {
            Lod::CentreLines => "centre",
            Lod::Rails => "rails",
            Lod::RailsAndSleepers => "sleepers",
        }
    }
}

/// What one frame draws: slot 0 is the grid, each tile its own slot after it.
pub struct FrameDraw {
    pub slots: Vec<Slot>,
    /// Tile index and uniform slot of every visible tile.
    pub tiles: Vec<(u32, u32)>,
    pub lod: Lod,
    /// Whether the tracks come from the retained buffers or from egui shapes.
    pub retained_tracks: bool,
}

struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    index_count: u32,
}

struct GpuTile {
    centre: Option<GpuMesh>,
    rails: Option<GpuMesh>,
    symbols: Option<GpuMesh>,
    sleepers: Option<(wgpu::Buffer, u32)>,
}

/// GPU resources of the canvas, kept in egui-wgpu's callback resources.
pub struct CanvasGpu {
    line: wgpu::RenderPipeline,
    sleeper: wgpu::RenderPipeline,
    grid: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    capacity: u64,
    tiles: Vec<GpuTile>,
}

/// Bytes uploaded once at start.
pub struct UploadStats {
    pub vertex_bytes: u64,
    pub index_bytes: u64,
    pub instance_bytes: u64,
}

impl CanvasGpu {
    /// Builds the pipelines and uploads every tile.
    pub fn install(rs: &RenderState, msaa: u32, tiles: &[TileMesh]) -> UploadStats {
        let device = &rs.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("canvas"),
            source: wgpu::ShaderSource::Wgsl(include_str!("canvas.wgsl").into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("canvas slots"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: NonZeroU64::new(size_of::<Slot>() as u64),
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("canvas"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let capacity = tiles.len() as u64 + 1;
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("canvas slots"),
            size: capacity * SLOT_STRIDE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("canvas slots"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniforms,
                    offset: 0,
                    size: NonZeroU64::new(size_of::<Slot>() as u64),
                }),
            }],
        });

        let line_attrs = wgpu::vertex_attr_array![
            0 => Float32x2, 1 => Float32x2, 2 => Float32, 3 => Float32, 4 => Float32,
            5 => Float32, 6 => Unorm8x4
        ];
        let sleeper_attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Unorm8x4];
        let make = |vs: &str, fs: &str, buffers: &[Option<wgpu::VertexBufferLayout>]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vs),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState {
                    count: msaa,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: rs.target_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let line = make(
            "vs_line",
            "fs_line",
            &[Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<LineVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &line_attrs,
            })],
        );
        let sleeper = make(
            "vs_sleeper",
            "fs_flat",
            &[Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<SleeperInstance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &sleeper_attrs,
            })],
        );
        let grid = make("vs_grid", "fs_grid", &[]);

        let mut stats = UploadStats {
            vertex_bytes: 0,
            index_bytes: 0,
            instance_bytes: 0,
        };
        let gpu_tiles = tiles
            .iter()
            .map(|t| GpuTile {
                centre: upload_mesh(device, &t.centre, &mut stats),
                rails: upload_mesh(device, &t.rails, &mut stats),
                symbols: upload_mesh(device, &t.symbols, &mut stats),
                sleepers: (!t.sleepers.is_empty()).then(|| {
                    let bytes: &[u8] = bytemuck::cast_slice(&t.sleepers);
                    stats.instance_bytes += bytes.len() as u64;
                    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("sleepers"),
                        contents: bytes,
                        usage: wgpu::BufferUsages::VERTEX,
                    });
                    (buffer, t.sleepers.len() as u32)
                }),
            })
            .collect();

        let gpu = CanvasGpu {
            line,
            sleeper,
            grid,
            uniforms,
            bind_group,
            capacity,
            tiles: gpu_tiles,
        };
        rs.renderer.write().callback_resources.insert(gpu);
        stats
    }
}

fn upload_mesh(device: &wgpu::Device, mesh: &Mesh, stats: &mut UploadStats) -> Option<GpuMesh> {
    if mesh.indices.is_empty() {
        return None;
    }
    let vbytes: &[u8] = bytemuck::cast_slice(&mesh.vertices);
    let ibytes: &[u8] = bytemuck::cast_slice(&mesh.indices);
    stats.vertex_bytes += vbytes.len() as u64;
    stats.index_bytes += ibytes.len() as u64;
    Some(GpuMesh {
        vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("lines"),
            contents: vbytes,
            usage: wgpu::BufferUsages::VERTEX,
        }),
        indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("line indices"),
            contents: ibytes,
            usage: wgpu::BufferUsages::INDEX,
        }),
        index_count: mesh.indices.len() as u32,
    })
}

/// The paint callback of one frame.
pub struct CanvasCallback(pub FrameDraw);

impl CallbackTrait for CanvasCallback {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(gpu) = resources.get::<CanvasGpu>() else {
            return Vec::new();
        };
        let count = (self.0.slots.len() as u64).min(gpu.capacity);
        let mut bytes = vec![0u8; (count * SLOT_STRIDE) as usize];
        for (i, slot) in self.0.slots.iter().take(count as usize).enumerate() {
            let at = i * SLOT_STRIDE as usize;
            bytes[at..at + size_of::<Slot>()].copy_from_slice(bytemuck::bytes_of(slot));
        }
        queue.write_buffer(&gpu.uniforms, 0, &bytes);
        Vec::new()
    }

    fn paint(
        &self,
        _info: eframe::egui::PaintCallbackInfo,
        rp: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some(gpu) = resources.get::<CanvasGpu>() else {
            return;
        };
        let draw = &self.0;
        let offset = |slot: u32| (slot as u64 * SLOT_STRIDE) as u32;
        rp.set_pipeline(&gpu.grid);
        rp.set_bind_group(0, &gpu.bind_group, &[0]);
        rp.draw(0..3, 0..1);
        if draw.retained_tracks && draw.lod == Lod::RailsAndSleepers {
            rp.set_pipeline(&gpu.sleeper);
            for &(tile, slot) in &draw.tiles {
                if let Some((buffer, count)) = &gpu.tiles[tile as usize].sleepers {
                    rp.set_bind_group(0, &gpu.bind_group, &[offset(slot)]);
                    rp.set_vertex_buffer(0, buffer.slice(..));
                    rp.draw(0..6, 0..*count);
                }
            }
        }
        rp.set_pipeline(&gpu.line);
        for &(tile, slot) in &draw.tiles {
            let t = &gpu.tiles[tile as usize];
            let track = match (draw.retained_tracks, draw.lod) {
                (false, _) => &None,
                (true, Lod::CentreLines) => &t.centre,
                (true, _) => &t.rails,
            };
            rp.set_bind_group(0, &gpu.bind_group, &[offset(slot)]);
            for mesh in [track, &t.symbols].into_iter().flatten() {
                rp.set_vertex_buffer(0, mesh.vertices.slice(..));
                rp.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..mesh.index_count, 0, 0..1);
            }
        }
    }
}
