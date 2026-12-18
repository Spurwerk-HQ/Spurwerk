// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One frame of the 3D view: the shadow pass and the main pass into offscreen targets in
//! `prepare`, and the copy of the result into egui's pass in `paint`.

use eframe::egui_wgpu::{CallbackResources, CallbackTrait, ScreenDescriptor};
use eframe::wgpu;

use crate::gpu::{COLOR_FORMAT, DEPTH_FORMAT, FrameUniform, GpuMesh, SceneGpu, Shadows, Targets};
use crate::scene::Kind;

/// What one frame draws.
pub struct FrameDraw {
    pub uniform: FrameUniform,
    /// Size of the view in physical pixels.
    pub size_px: [u32; 2],
    /// Visible chunks, each with whether its sleepers are drawn.
    pub visible: Vec<(usize, bool)>,
}

/// Kinds that cast shadows; sleepers are too small for the shadow map's texels.
const CASTERS: [Kind; 3] = [Kind::House, Kind::Tree, Kind::Signal];

fn set_mesh(rp: &mut wgpu::RenderPass<'_>, mesh: &GpuMesh) {
    rp.set_vertex_buffer(0, mesh.vertices.slice(..));
    rp.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
}

fn target(
    device: &wgpu::Device,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    samples: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("view target"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

impl SceneGpu {
    fn ensure_targets(&mut self, device: &wgpu::Device, size: [u32; 2]) {
        let size = [size[0].max(1), size[1].max(1)];
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let attachment = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let resolve = target(
            device,
            size,
            COLOR_FORMAT,
            1,
            attachment | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let blit_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("blit"),
            layout: &self.blit_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&resolve),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.blit_sampler),
                },
            ],
        });
        self.targets = Some(Targets {
            size,
            msaa: (self.msaa > 1)
                .then(|| target(device, size, COLOR_FORMAT, self.msaa, attachment)),
            depth: target(device, size, DEPTH_FORMAT, self.msaa, attachment),
            resolve,
            blit_group,
        });
    }

    fn encode_shadow(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let due = match self.shadow_mode {
            Shadows::Off => false,
            Shadows::EveryFrame => true,
            Shadows::Once => !self.shadow_drawn,
        };
        let Some(shadow) = self.shadow.as_ref().filter(|_| due) else {
            return;
        };
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shadow"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &shadow.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        rp.set_bind_group(0, &self.frame_group, &[]);
        rp.set_pipeline(&self.shadow_static);
        for mesh in &self.chunks {
            set_mesh(&mut rp, mesh);
            rp.draw_indexed(0..mesh.index_count, 0, 0..1);
        }
        rp.set_pipeline(&self.shadow_instanced);
        for kind in CASTERS {
            let k = kind as usize;
            let Some(buffer) = &self.instances[k] else {
                continue;
            };
            let count = self.ranges.last().map_or(0, |r| r[k].end);
            set_mesh(&mut rp, &self.units[k]);
            rp.set_vertex_buffer(1, buffer.slice(..));
            rp.draw_indexed(0..self.units[k].index_count, 0, 0..count);
        }
        drop(rp);
        self.shadow_drawn = true;
    }

    fn encode_main(&self, encoder: &mut wgpu::CommandEncoder, draw: &FrameDraw) {
        let Some(t) = &self.targets else {
            return;
        };
        let sky = draw.uniform.sky;
        let (view, resolve_target) = match &t.msaa {
            Some(msaa) => (msaa, Some(&t.resolve)),
            None => (&t.resolve, None),
        };
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("view"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: f64::from(sky[0]),
                        g: f64::from(sky[1]),
                        b: f64::from(sky[2]),
                        a: 1.0,
                    }),
                    store: if resolve_target.is_some() {
                        wgpu::StoreOp::Discard
                    } else {
                        wgpu::StoreOp::Store
                    },
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &t.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        rp.set_bind_group(0, &self.frame_group, &[]);
        if let Some(shadow) = &self.shadow {
            rp.set_bind_group(1, &shadow.group, &[]);
        }
        rp.set_pipeline(&self.lit_static);
        for mesh in draw.visible.iter().map(|&(c, _)| &self.chunks[c]) {
            set_mesh(&mut rp, mesh);
            rp.draw_indexed(0..mesh.index_count, 0, 0..1);
        }
        set_mesh(&mut rp, &self.floor);
        rp.draw_indexed(0..self.floor.index_count, 0, 0..1);
        rp.set_pipeline(&self.lit_instanced);
        for kind in Kind::ALL {
            let k = kind as usize;
            let Some(buffer) = &self.instances[k] else {
                continue;
            };
            set_mesh(&mut rp, &self.units[k]);
            rp.set_vertex_buffer(1, buffer.slice(..));
            for &(c, sleepers) in &draw.visible {
                let range = self.ranges[c][k].clone();
                if !range.is_empty() && (kind != Kind::Sleeper || sleepers) {
                    rp.draw_indexed(0..self.units[k].index_count, 0, range);
                }
            }
        }
    }
}

/// The paint callback of one frame.
pub struct ViewCallback(pub FrameDraw);

impl CallbackTrait for ViewCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(gpu) = resources.get_mut::<SceneGpu>() else {
            return Vec::new();
        };
        gpu.ensure_targets(device, self.0.size_px);
        queue.write_buffer(&gpu.frame_buffer, 0, bytemuck::bytes_of(&self.0.uniform));
        gpu.encode_shadow(encoder);
        gpu.encode_main(encoder, &self.0);
        Vec::new()
    }

    fn paint(
        &self,
        _info: eframe::egui::PaintCallbackInfo,
        rp: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some(gpu) = resources.get::<SceneGpu>() else {
            return;
        };
        let Some(t) = &gpu.targets else {
            return;
        };
        rp.set_pipeline(&gpu.blit);
        rp.set_bind_group(0, &t.blit_group, &[]);
        rp.draw(0..3, 0..1);
    }
}
