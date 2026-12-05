//! # パーティクル GPU 描画 (Phase 10c)
//!
//! CPU シミュレーション (particles.rs) の結果をカメラ向きクアッドとして
//! 描画する。頂点は CPU 側で展開し、動的バッファへ毎フレーム書き込む。
//! ブレンドは通常アルファ / 加算の 2 パイプラインを定義側フラグで切替。

use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;
use glam::{Mat4, Vec3};

use crate::particles::{ParticleSim, ParticleSystemDef};
use crate::pipeline::RenderContext;
use crate::scene::mesh::ensure_texture_cached;
use crate::texture::GpuTexture;
use fo3_vfs::VfsManager;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ParticleVertex {
    pos: [f32; 3],
    color: [f32; 4],
    uv: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ParticleUniform {
    view_proj: [[f32; 4]; 4],
}

/// 1 パーティクルシステム分の GPU リソース。
pub struct ParticleGpu {
    pipeline_normal: wgpu::RenderPipeline,
    pipeline_additive: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    capacity: usize,
    additive: bool,
}

const PARTICLE_SHADER: &str = r#"
struct Uniforms { view_proj: mat4x4<f32> }
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) color: vec4<f32>,
    @location(2) uv: vec2<f32>,
}
struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
}
@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    out.clip = uniforms.view_proj * vec4<f32>(in.pos, 1.0);
    out.color = in.color;
    out.uv = in.uv;
    return out;
}
@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let t = textureSample(tex, samp, in.uv);
    return vec4<f32>(t.rgb * in.color.rgb, t.a * in.color.a);
}
"#;

impl ParticleGpu {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        context: &RenderContext,
        vfs: &mut VfsManager,
        texture_cache: &mut HashMap<String, GpuTexture>,
        default_texture: &GpuTexture,
        def: &ParticleSystemDef,
    ) -> Self {
        let capacity = def.capacity.max(1);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Particle Shader"),
            source: wgpu::ShaderSource::Wgsl(PARTICLE_SHADER.into()),
        });
        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Particle Bind Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Particle Pipeline Layout"),
            bind_group_layouts: &[&bind_layout],
            push_constant_ranges: &[],
        });
        let make_pipeline = |blend: wgpu::BlendState| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Particle Pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<ParticleVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32x2],
                    }],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: context.surface_format,
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: context.depth_format,
                    depth_write_enabled: false,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        };
        let pipeline_normal = make_pipeline(wgpu::BlendState::ALPHA_BLENDING);
        let pipeline_additive = make_pipeline(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        });

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Particle Vertices"),
            size: (capacity * 4 * std::mem::size_of::<ParticleVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut indices: Vec<u32> = Vec::with_capacity(capacity * 6);
        for i in 0..capacity {
            let b = (i * 4) as u32;
            indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Particle Indices"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Particle Uniform"),
            size: std::mem::size_of::<ParticleUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // テクスチャ解決 (失敗時はデフォルト白)
        let tex_path = def.texture_path.as_ref().map(|p| {
            crate::scene::mesh::normalize_texture_path(p)
        });
        ensure_texture_cached(&tex_path, vfs, device, queue, texture_cache);
        let texture = tex_path
            .as_ref()
            .and_then(|p| texture_cache.get(p))
            .unwrap_or(default_texture);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Particle Bind Group"),
            layout: &bind_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&texture.sampler),
                },
            ],
        });

        ParticleGpu {
            pipeline_normal,
            pipeline_additive,
            vertex_buffer,
            index_buffer,
            uniform_buffer,
            bind_group,
            capacity,
            additive: def.additive,
        }
    }

    /// シミュレーション結果を頂点バッファへ展開し、描画する。
    pub fn draw(
        &mut self,
        pass: &mut wgpu::RenderPass,
        queue: &wgpu::Queue,
        sim: &ParticleSim,
        view_proj: Mat4,
        cam_right: Vec3,
        cam_up: Vec3,
    ) {
        let alive = sim.particles.len().min(self.capacity);
        if alive == 0 {
            return;
        }
        queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::cast_slice(&[ParticleUniform {
                view_proj: view_proj.to_cols_array_2d(),
            }]),
        );
        let offsets = &sim.def.subtexture_offsets;
        let mut verts: Vec<ParticleVertex> = Vec::with_capacity(alive * 4);
        for p in sim.particles.iter().take(alive) {
            let center = sim.particle_world_pos(p);
            let r = p.draw_radius.max(0.01);
            // フリップブック: 経過割合でセル選択
            let (mut u0, mut v0, mut us, mut vs) = (0.0f32, 0.0f32, 1.0f32, 1.0f32);
            if sim.def.has_texture_indices && !offsets.is_empty() {
                let u = if p.life > 0.0 {
                    (p.age / p.life).clamp(0.0, 0.999)
                } else {
                    0.0
                };
                let idx = ((u * offsets.len() as f32) as usize).min(offsets.len() - 1);
                let o = offsets[idx];
                // 格納順: (u_size, v_offset, v_size, u_offset) — 実データ実測
                us = o[0];
                v0 = o[1];
                vs = o[2];
                u0 = o[3];
            }
            let (sin, cos) = p.angle.sin_cos();
            let corner = |cx: f32, cy: f32, uu: f32, vv: f32| {
                let rx = cx * cos - cy * sin;
                let ry = cx * sin + cy * cos;
                let pos = center + (cam_right * rx + cam_up * ry) * r * 2.0;
                ParticleVertex {
                    pos: pos.to_array(),
                    color: p.draw_color,
                    uv: [u0 + uu * us, v0 + vv * vs],
                }
            };
            verts.push(corner(-0.5, -0.5, 0.0, 1.0));
            verts.push(corner(0.5, -0.5, 1.0, 1.0));
            verts.push(corner(0.5, 0.5, 1.0, 0.0));
            verts.push(corner(-0.5, 0.5, 0.0, 0.0));
        }
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&verts));
        pass.set_pipeline(if self.additive {
            &self.pipeline_additive
        } else {
            &self.pipeline_normal
        });
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..(alive * 6) as u32, 0, 0..1);
    }
}
