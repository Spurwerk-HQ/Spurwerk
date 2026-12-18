// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! GPU resources of the 3D view, kept in egui-wgpu's callback resources: the pipelines, one
//! retained mesh per chunk, one instance buffer per kind and the shadow map.

use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use eframe::egui_wgpu::RenderState;
use eframe::wgpu::{self, util::DeviceExt};

use crate::mesh::{self, Instance, Mesh, Vertex};
use crate::scene::{Kind, Scene};

/// Format of the offscreen colour targets; the shaders write linear colour.
pub const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// When the shadow map is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shadows {
    Off,
    /// Every frame, as moving trains would need.
    EveryFrame,
    /// Once, for a scene that does not change.
    Once,
}

/// The per-frame uniform; the layout matches `Frame` in `scene.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable)]
pub struct FrameUniform {
    pub view_proj: [[f32; 4]; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub eye: [f32; 4],
    /// Unit vector towards the sun.
    pub sun: [f32; 4],
    /// Linear sky colour and, in `w`, the fog density per millimetre.
    pub sky: [f32; 4],
}

pub(crate) struct GpuMesh {
    pub vertices: wgpu::Buffer,
    pub indices: wgpu::Buffer,
    pub index_count: u32,
}

/// The shadow map and the bind group that samples it.
pub(crate) struct ShadowMap {
    pub view: wgpu::TextureView,
    pub group: wgpu::BindGroup,
}

/// Offscreen targets of the size of the view.
pub(crate) struct Targets {
    pub size: [u32; 2],
    pub msaa: Option<wgpu::TextureView>,
    pub depth: wgpu::TextureView,
    pub resolve: wgpu::TextureView,
    pub blit_group: wgpu::BindGroup,
}

pub struct SceneGpu {
    pub(crate) lit_static: wgpu::RenderPipeline,
    pub(crate) lit_instanced: wgpu::RenderPipeline,
    pub(crate) shadow_static: wgpu::RenderPipeline,
    pub(crate) shadow_instanced: wgpu::RenderPipeline,
    pub(crate) blit: wgpu::RenderPipeline,
    pub(crate) blit_layout: wgpu::BindGroupLayout,
    pub(crate) blit_sampler: wgpu::Sampler,
    pub(crate) frame_buffer: wgpu::Buffer,
    pub(crate) frame_group: wgpu::BindGroup,
    pub(crate) shadow: Option<ShadowMap>,
    pub(crate) shadow_mode: Shadows,
    pub(crate) shadow_drawn: bool,
    pub(crate) targets: Option<Targets>,
    pub(crate) msaa: u32,
    pub(crate) chunks: Vec<GpuMesh>,
    pub(crate) floor: GpuMesh,
    /// Unit mesh per `Kind`.
    pub(crate) units: Vec<GpuMesh>,
    /// Instance buffer per `Kind`, `None` when there are no instances of it.
    pub(crate) instances: Vec<Option<wgpu::Buffer>>,
    /// Instance range per chunk and `Kind`.
    pub(crate) ranges: Vec<[Range<u32>; 4]>,
}

/// What the upload cost and how many triangles a unit mesh has.
pub struct UploadStats {
    pub vertex_bytes: u64,
    pub index_bytes: u64,
    pub instance_bytes: u64,
    pub unit_triangles: [usize; 4],
}

/// The unit mesh of an instance kind.
pub fn unit_mesh(kind: Kind) -> Mesh {
    match kind {
        Kind::Sleeper => mesh::unit_box([255, 255, 255]),
        Kind::House => mesh::house(),
        Kind::Tree => mesh::tree(),
        Kind::Signal => mesh::signal(),
    }
}

fn upload(device: &wgpu::Device, m: &Mesh, stats: &mut UploadStats) -> GpuMesh {
    let vertices: &[u8] = bytemuck::cast_slice(&m.vertices);
    let indices: &[u8] = bytemuck::cast_slice(&m.indices);
    stats.vertex_bytes += vertices.len() as u64;
    stats.index_bytes += indices.len() as u64;
    GpuMesh {
        vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("vertices"),
            contents: vertices,
            usage: wgpu::BufferUsages::VERTEX,
        }),
        indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("indices"),
            contents: indices,
            usage: wgpu::BufferUsages::INDEX,
        }),
        index_count: m.indices.len() as u32,
    }
}

fn layout_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    }
}

impl SceneGpu {
    /// Builds the pipelines, uploads the scene and stores the resources in `rs`.
    pub fn install(
        rs: &RenderState,
        scene: &Scene,
        msaa: u32,
        shadows: Shadows,
        shadow_size: u32,
    ) -> UploadStats {
        let device = &rs.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene"),
            source: wgpu::ShaderSource::Wgsl(include_str!("scene.wgsl").into()),
        });
        let blit_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("blit"),
            source: wgpu::ShaderSource::Wgsl(include_str!("blit.wgsl").into()),
        });
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame"),
            entries: &[layout_entry(
                0,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            )],
        });
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow map"),
            entries: &[
                layout_entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                layout_entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                ),
            ],
        });
        let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blit"),
            entries: &[
                layout_entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                layout_entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let pipeline_layout = |groups: &[&wgpu::BindGroupLayout]| {
            let groups: Vec<Option<&wgpu::BindGroupLayout>> =
                groups.iter().map(|g| Some(*g)).collect();
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &groups,
                immediate_size: 0,
            })
        };
        let shadows_on = shadows != Shadows::Off;
        let lit_layout = if shadows_on {
            pipeline_layout(&[&frame_layout, &shadow_layout])
        } else {
            pipeline_layout(&[&frame_layout])
        };
        let shadow_pipeline_layout = pipeline_layout(&[&frame_layout]);
        let blit_pipeline_layout = pipeline_layout(&[&blit_layout]);

        let mesh_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm8x4];
        let instance_attrs =
            wgpu::vertex_attr_array![3 => Float32x3, 4 => Float32, 5 => Float32x3, 6 => Unorm8x4];
        let mesh_buffer = wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &mesh_attrs,
        };
        let instance_buffer = wgpu::VertexBufferLayout {
            array_stride: size_of::<Instance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &instance_attrs,
        };
        let lit_depth = wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        };
        let shadow_depth = wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState {
                constant: 0,
                slope_scale: 2.0,
                clamp: 0.0,
            },
        };
        let fs_lit = if shadows_on {
            "fs_lit_shadowed"
        } else {
            "fs_lit"
        };
        let make = |spec: PipelineSpec| {
            let targets = spec.fs.map(|(_, format)| {
                [Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })]
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(spec.vs),
                layout: Some(spec.layout),
                vertex: wgpu::VertexState {
                    module: spec.module,
                    entry_point: Some(spec.vs),
                    compilation_options: Default::default(),
                    buffers: spec.buffers,
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: spec.cull.then_some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: spec.depth,
                multisample: wgpu::MultisampleState {
                    count: spec.samples,
                    ..Default::default()
                },
                fragment: spec.fs.zip(targets.as_ref()).map(|((fs, _), targets)| {
                    wgpu::FragmentState {
                        module: spec.module,
                        entry_point: Some(fs),
                        compilation_options: Default::default(),
                        targets,
                    }
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let lit = |vs, buffers| PipelineSpec {
            layout: &lit_layout,
            module: &module,
            vs,
            fs: Some((fs_lit, COLOR_FORMAT)),
            buffers,
            depth: Some(lit_depth.clone()),
            samples: msaa,
            cull: true,
        };
        let shadow = |vs, buffers| PipelineSpec {
            layout: &shadow_pipeline_layout,
            module: &module,
            vs,
            fs: None,
            buffers,
            depth: Some(shadow_depth.clone()),
            samples: 1,
            cull: false,
        };
        let one = [Some(mesh_buffer.clone())];
        let two = [Some(mesh_buffer), Some(instance_buffer)];
        let blit_fs = if rs.target_format.is_srgb() {
            "fs_blit"
        } else {
            "fs_blit_encode"
        };
        let blit = make(PipelineSpec {
            layout: &blit_pipeline_layout,
            module: &blit_module,
            vs: "vs_blit",
            fs: Some((blit_fs, rs.target_format)),
            buffers: &[],
            depth: None,
            samples: 1,
            cull: false,
        });

        let frame_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame"),
            size: size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame"),
            layout: &frame_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame_buffer.as_entire_binding(),
            }],
        });
        let shadow_map = shadows_on.then(|| shadow_map(device, &shadow_layout, shadow_size));

        let mut stats = UploadStats {
            vertex_bytes: 0,
            index_bytes: 0,
            instance_bytes: 0,
            unit_triangles: [0; 4],
        };
        let chunks = scene
            .chunks
            .iter()
            .map(|c| upload(device, &c.mesh, &mut stats))
            .collect();
        let floor = upload(device, &scene.floor, &mut stats);
        let mut units = Vec::new();
        let mut instances = Vec::new();
        let mut ranges = vec![[0..0, 0..0, 0..0, 0..0]; scene.chunks.len()];
        for kind in Kind::ALL {
            let k = kind as usize;
            let unit = unit_mesh(kind);
            stats.unit_triangles[k] = unit.triangles();
            units.push(upload(device, &unit, &mut stats));
            let mut all: Vec<Instance> = Vec::new();
            for (c, chunk) in scene.chunks.iter().enumerate() {
                let start = all.len() as u32;
                all.extend_from_slice(&chunk.instances[k]);
                ranges[c][k] = start..all.len() as u32;
            }
            let bytes: &[u8] = bytemuck::cast_slice(&all);
            stats.instance_bytes += bytes.len() as u64;
            instances.push((!all.is_empty()).then(|| {
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("instances"),
                    contents: bytes,
                    usage: wgpu::BufferUsages::VERTEX,
                })
            }));
        }

        let gpu = SceneGpu {
            lit_static: make(lit("vs_static", &one)),
            lit_instanced: make(lit("vs_instanced", &two)),
            shadow_static: make(shadow("vs_shadow_static", &one)),
            shadow_instanced: make(shadow("vs_shadow_instanced", &two)),
            blit,
            blit_sampler: device.create_sampler(&wgpu::SamplerDescriptor::default()),
            blit_layout,
            frame_buffer,
            frame_group,
            shadow: shadow_map,
            shadow_mode: shadows,
            shadow_drawn: false,
            targets: None,
            msaa,
            chunks,
            floor,
            units,
            instances,
            ranges,
        };
        rs.renderer.write().callback_resources.insert(gpu);
        stats
    }
}

struct PipelineSpec<'a> {
    layout: &'a wgpu::PipelineLayout,
    module: &'a wgpu::ShaderModule,
    vs: &'a str,
    fs: Option<(&'a str, wgpu::TextureFormat)>,
    buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    depth: Option<wgpu::DepthStencilState>,
    samples: u32,
    cull: bool,
}

fn shadow_map(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, size: u32) -> ShadowMap {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("shadow map"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("shadow"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        compare: Some(wgpu::CompareFunction::LessEqual),
        ..Default::default()
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("shadow map"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    ShadowMap { view, group }
}
