// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the graphics device draws the dots, the sleepers and the lines.

use std::num::NonZeroU64;

use eframe::wgpu;

use crate::line_mesh;
use crate::piece_mesh;

/// The bytes that a shader reads of the uniform values of a tile and of the grid, as multiples
/// of 16.
pub(crate) const TILE_VALUES: usize = 32;
pub(crate) const GRID_VALUES: usize = 80;

/// The pipelines of the canvas.
pub(crate) struct Pipelines {
    pub(crate) grid: wgpu::RenderPipeline,
    pub(crate) sleepers: wgpu::RenderPipeline,
    pub(crate) lines: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

/// What the pipelines have in common.
struct Shared<'a> {
    device: &'a wgpu::Device,
    shader: wgpu::ShaderModule,
    layout: wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
}

impl Pipelines {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("plan-uniforms"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let shared = Shared {
            device,
            shader: device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("plan"),
                source: wgpu::ShaderSource::Wgsl(include_str!("canvas.wgsl").into()),
            }),
            layout: device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("plan"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            }),
            format,
        };
        let line = wgpu::vertex_attr_array![
            0 => Float32x2, 1 => Float32x2, 2 => Float32, 3 => Float32, 4 => Float32, 5 => Unorm8x4
        ];
        let sleeper =
            wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32, 3 => Unorm8x4];
        let triangles = wgpu::PrimitiveTopology::TriangleList;
        Self {
            grid: shared.pipeline(["grid_vertex", "grid_fragment"], triangles, None),
            sleepers: shared.pipeline(
                ["sleeper_vertex", "sleeper_fragment"],
                wgpu::PrimitiveTopology::TriangleStrip,
                Some(wgpu::VertexBufferLayout {
                    array_stride: piece_mesh::SLEEPER_BYTES,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &sleeper,
                }),
            ),
            lines: shared.pipeline(
                ["line_vertex", "line_fragment"],
                triangles,
                Some(wgpu::VertexBufferLayout {
                    array_stride: line_mesh::VERTEX_BYTES,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &line,
                }),
            ),
            layout,
        }
    }

    /// Lets the shaders read the uniform values in `buffer`.
    pub(crate) fn bind(&self, device: &wgpu::Device, buffer: &wgpu::Buffer) -> wgpu::BindGroup {
        let values = u64::try_from(TILE_VALUES.max(GRID_VALUES)).ok();
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("plan-uniforms"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer,
                    offset: 0,
                    size: values.and_then(NonZeroU64::new),
                }),
            }],
        })
    }
}

impl Shared<'_> {
    fn pipeline(
        &self,
        [vertex, fragment]: [&str; 2],
        topology: wgpu::PrimitiveTopology,
        buffer: Option<wgpu::VertexBufferLayout<'_>>,
    ) -> wgpu::RenderPipeline {
        let is_linear = f64::from(u8::from(self.format.is_srgb()));
        let options = wgpu::PipelineCompilationOptions {
            constants: &[("is_linear", is_linear)],
            ..wgpu::PipelineCompilationOptions::default()
        };
        let buffers = buffer.map(Some);
        let descriptor = wgpu::RenderPipelineDescriptor {
            label: Some(vertex),
            layout: Some(&self.layout),
            vertex: wgpu::VertexState {
                module: &self.shader,
                entry_point: Some(vertex),
                compilation_options: options.clone(),
                buffers: buffers.as_slice(),
            },
            primitive: wgpu::PrimitiveState {
                topology,
                ..wgpu::PrimitiveState::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &self.shader,
                entry_point: Some(fragment),
                compilation_options: options,
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        };
        self.device.create_render_pipeline(&descriptor)
    }
}
