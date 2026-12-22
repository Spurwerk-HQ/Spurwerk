// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The GPU side of the camera view: three `R8Unorm` textures per camera, uploaded in egui's
//! prepare step, and a shader that converts YCbCr to RGB while drawing (`yuv.wgsl`).

use std::sync::Mutex;
use std::sync::mpsc::Sender;
use std::time::Instant;

use eframe::egui_wgpu::{CallbackResources, CallbackTrait, RenderState, ScreenDescriptor};
use eframe::wgpu;

use crate::frame::{Picture, Planes};

/// A picture whose planes were handed to the GPU queue, for the run's results.
pub struct Uploaded {
    pub camera: usize,
    pub arrival: Instant,
    /// When `write_texture` for its planes had returned, in egui's prepare step.
    pub uploaded: Instant,
    pub decode_us: u32,
    pub convert_us: u32,
}

struct Slot {
    size: [u32; 4],
    textures: [wgpu::Texture; 3],
    params: wgpu::Buffer,
    group: wgpu::BindGroup,
}

/// Pipeline and per-camera textures, kept in egui-wgpu's callback resources.
pub struct VideoGpu {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    slots: Vec<Option<Slot>>,
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
    )
}

impl VideoGpu {
    /// Builds the pipeline for `cameras` cameras and stores it in `rs`.
    pub fn install(rs: &RenderState, cameras: usize) {
        let device = &rs.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("yuv"),
            source: wgpu::ShaderSource::Wgsl(include_str!("yuv.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("yuv"),
            entries: &[
                texture_entry(0),
                texture_entry(1),
                texture_entry(2),
                entry(
                    3,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
                entry(
                    4,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("yuv"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(rs.target_format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let gpu = Self {
            pipeline,
            layout,
            sampler,
            slots: (0..cameras).map(|_| None).collect(),
        };
        rs.renderer.write().callback_resources.insert(gpu);
    }

    fn slot(&mut self, device: &wgpu::Device, camera: usize, p: &Planes) -> Option<&Slot> {
        let size = [p.width, p.height, p.chroma_width, p.chroma_height];
        let entry = self.slots.get_mut(camera)?;
        if entry.as_ref().is_none_or(|s| s.size != size) {
            let tex = |w: u32, h: u32| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("plane"),
                    size: wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::R8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                })
            };
            let textures = [
                tex(p.width, p.height),
                tex(p.chroma_width, p.chroma_height),
                tex(p.chroma_width, p.chroma_height),
            ];
            let params = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("yuv params"),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let views: Vec<wgpu::TextureView> = textures
                .iter()
                .map(|t| t.create_view(&wgpu::TextureViewDescriptor::default()))
                .collect();
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("yuv"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&views[0]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&views[1]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&views[2]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: params.as_entire_binding(),
                    },
                ],
            });
            *entry = Some(Slot {
                size,
                textures,
                params,
                group,
            });
        }
        entry.as_ref()
    }
}

fn upload(queue: &wgpu::Queue, tex: &wgpu::Texture, data: &[u8], stride: u32) {
    let size = tex.size();
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(stride),
            rows_per_image: None,
        },
        size,
    );
}

/// Draws one camera's latest picture, uploading it first if it is new in this frame.
pub struct CameraCallback {
    pub camera: usize,
    pub picture: Mutex<Option<Picture>>,
    pub uploaded: Sender<Uploaded>,
}

impl CallbackTrait for CameraCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let picture = self.picture.lock().ok().and_then(|mut p| p.take());
        let (Some(pic), Some(gpu)) = (picture, resources.get_mut::<VideoGpu>()) else {
            return Vec::new();
        };
        let p = &pic.planes;
        if let Some(slot) = gpu.slot(device, self.camera, p) {
            upload(queue, &slot.textures[0], &p.y, p.y_stride);
            upload(queue, &slot.textures[1], &p.u, p.chroma_stride);
            upload(queue, &slot.textures[2], &p.v, p.chroma_stride);
            let mode: [f32; 4] = [if p.full_range { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0];
            let bytes: Vec<u8> = mode.iter().flat_map(|f| f.to_le_bytes()).collect();
            queue.write_buffer(&slot.params, 0, &bytes);
            let _ = self.uploaded.send(Uploaded {
                camera: self.camera,
                arrival: pic.arrival,
                uploaded: Instant::now(),
                decode_us: pic.decode_us,
                convert_us: pic.convert_us,
            });
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: eframe::egui::PaintCallbackInfo,
        rp: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some(gpu) = resources.get::<VideoGpu>() else {
            return;
        };
        if let Some(Some(slot)) = gpu.slots.get(self.camera) {
            rp.set_pipeline(&gpu.pipeline);
            rp.set_bind_group(0, &slot.group, &[]);
            rp.draw(0..3, 0..1);
        }
    }
}
