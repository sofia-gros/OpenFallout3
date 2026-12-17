//! Headless repro for the owner playtest bug (2026-12-04): surface detail
//! (grime/shadow patterns) visibly changes when the camera barely moves.
//!
//! Mechanism under test: the viewer re-centres the directional shadow
//! camera on the player every frame (fo3_viewer/src/app/render.rs) and
//! RenderScene::render_shadow renders the shadow map around that centre.
//! If the shadow sampling of a fixed world point depends on the centre's
//! sub-texel position, the whole shadow pattern swims. This test renders a
//! fixed scene from a fixed camera several times, varying ONLY the shadow
//! centre, and counts differing pixels. With texel snapping the renders
//! must be (near-)identical; without it they are not.

use fo3_gamebryo_core::NiBound;
use fo3_render::camera::OrbitCamera;
use fo3_render::lighting::LightingUniform;
use fo3_render::pipeline::{ModelUniform, RenderContext};
use fo3_render::scene::{RenderMesh, RenderScene};
use fo3_render::texture::GpuTexture;
use fo3_render::vertex::Vertex;
use fo3_render::GpuMesh;
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

const W: u32 = 512;
const H: u32 = 288;
const EXTENT: f32 = 2800.0;

fn vtx(p: [f32; 3], n: [f32; 3]) -> Vertex {
    let nrm = Vec3::from(n);
    let t = if nrm.z.abs() < 0.9 {
        Vec3::Z.cross(nrm).normalize()
    } else {
        Vec3::X
    };
    let b = nrm.cross(t);
    Vertex {
        position: p,
        normal: n,
        uv: [p[0] * 0.01, p[1] * 0.01],
        color: [1.0, 1.0, 1.0, 1.0],
        tangent: t.to_array(),
        bitangent: b.to_array(),
    }
}

fn quad(verts: &mut Vec<Vertex>, idx: &mut Vec<u16>, corners: [[f32; 3]; 4], n: [f32; 3]) {
    let base = verts.len() as u16;
    for c in corners {
        verts.push(vtx(c, n));
    }
    idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn add_box(verts: &mut Vec<Vertex>, idx: &mut Vec<u16>, min: [f32; 3], max: [f32; 3]) {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    // top (+Z)
    quad(verts, idx, [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0.0, 0.0, 1.0]);
    // bottom (-Z)
    quad(verts, idx, [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]], [0.0, 0.0, -1.0]);
    // +X side
    quad(verts, idx, [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]], [1.0, 0.0, 0.0]);
    // -X side
    quad(verts, idx, [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], [-1.0, 0.0, 0.0]);
    // +Y side
    quad(verts, idx, [[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, 1.0, 0.0]);
    // -Y side
    quad(verts, idx, [[x0, y0, z0], [x0, y0, z1], [x1, y0, z1], [x1, y0, z0]], [0.0, -1.0, 0.0]);
}

fn make_mesh(
    device: &wgpu::Device,
    context: &RenderContext,
    name: &str,
    verts: &[Vertex],
    indices: &[u16],
    white: &GpuTexture,
    normal: &GpuTexture,
    black: &GpuTexture,
) -> RenderMesh {
    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(name),
        contents: bytemuck::cast_slice(verts),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(name),
        contents: bytemuck::cast_slice(indices),
        usage: wgpu::BufferUsages::INDEX,
    });
    let mut center = Vec3::ZERO;
    for v in verts {
        center += Vec3::from(v.position);
    }
    center /= verts.len() as f32;
    let mut radius = 0.0f32;
    for v in verts {
        radius = radius.max(Vec3::from(v.position).distance(center));
    }
    let bound = NiBound { center, radius };
    let model_uniform = ModelUniform::new(Mat4::IDENTITY, None, None, false);
    let model_uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(name),
        contents: bytemuck::bytes_of(&model_uniform),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let model_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(name),
        layout: &context.model_bind_group_layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: model_uniform_buffer.as_entire_binding(),
        }],
    });
    let texture_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(name),
        layout: &context.texture_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&white.view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&white.sampler) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&normal.view) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&black.view) },
        ],
    });
    RenderMesh {
        name: name.to_string(),
        mesh: GpuMesh { vertex_buffer, index_buffer, num_elements: indices.len() as u32, bound },
        model_bind_group,
        model_uniform_buffer,
        texture_bind_group,
        is_transparent: false,
        blend_funcs: None,
        alpha_sort: false,
        world_center: center,
        world_bound: bound,
        bone_palette: None,
        is_visible: true,
        cell_id: None,
        billboard: None,
        lod_fade: None,
        base_world: Mat4::IDENTITY,
        fade_alpha: 1.0,
    }
}

fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))?;
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("shadow-stability-test"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()?;
    Some((device, queue))
}

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    scene: RenderScene,
    group0: wgpu::BindGroup,
    eye: Vec3,
    light_dir: Vec3,
}

fn build_rig() -> Option<Rig> {
    let (device, queue) = headless_device()?;
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);
    let white = GpuTexture::create_default_white(&device, &queue);
    let normal = GpuTexture::create_default_normal(&device, &queue);
    let black = GpuTexture::create_default_black(&device, &queue);

    // Ground plane.
    let (mut gv, mut gi) = (Vec::new(), Vec::new());
    quad(&mut gv, &mut gi, [[-600.0, -600.0, 0.0], [600.0, -600.0, 0.0], [600.0, 600.0, 0.0], [-600.0, 600.0, 0.0]], [0.0, 0.0, 1.0]);
    let ground = make_mesh(&device, &context, "ground", &gv, &gi, &white, &normal, &black);
    // Planter-like body.
    let (mut bv, mut bi) = (Vec::new(), Vec::new());
    add_box(&mut bv, &mut bi, [-60.0, -60.0, 0.0], [60.0, 60.0, 55.0]);
    let body = make_mesh(&device, &context, "planter", &bv, &bi, &white, &normal, &black);
    // Overhanging rim slab -> casts a shadow band on the body and ground.
    let (mut rv, mut ri) = (Vec::new(), Vec::new());
    add_box(&mut rv, &mut ri, [-78.0, -78.0, 55.0], [78.0, 78.0, 72.0]);
    let rim = make_mesh(&device, &context, "rim", &rv, &ri, &white, &normal, &black);

    let scene = RenderScene {
        meshes: vec![ground, body, rim],
        collision_meshes: Vec::new(),
        bounds_center: Vec3::ZERO,
        bounds_radius: 2000.0,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        actors: Vec::new(),
        refr_mesh_ranges: Vec::new(),
        particle_systems: Vec::new(),
        nif_lights: Vec::new(),
        decals: Vec::new(),
        nif_ambient: Vec::new(),
    };

    let eye = Vec3::new(300.0, -340.0, 215.0);
    let target = Vec3::new(0.0, 0.0, 35.0);
    let mut cam = OrbitCamera::new(W as f32 / H as f32);
    let fwd = (target - eye).normalize();
    cam.pitch = fwd.z.asin();
    cam.yaw = fwd.y.atan2(fwd.x);
    cam.override_eye = Some(eye);
    cam.target = target;

    let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("test camera"),
        contents: bytemuck::bytes_of(&cam.build_uniform()),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let light_dir = Vec3::new(-0.45, -0.35, 0.82).normalize();
    let mut lighting = LightingUniform::default();
    lighting.ambient_color = [0.38, 0.38, 0.38, 1.0];
    lighting.dir_light_color = [1.0, 0.98, 0.92, 0.0];
    lighting.dir_light_dir = [light_dir.x, light_dir.y, light_dir.z, 0.0];
    lighting.fog_color_near = [0.0, 0.0, 0.0, 10_000_000.0];
    lighting.fog_far_power = [20_000_000.0, 1.0, 0.0, 0.0];
    let lighting_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("test lighting"),
        contents: bytemuck::bytes_of(&lighting),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let group0 = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("test group0"),
        layout: &context.camera_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: camera_buffer.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: lighting_buffer.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&context.shadow_view) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&context.shadow_sampler) },
            wgpu::BindGroupEntry { binding: 4, resource: context.shadow_light_buffer.as_entire_binding() },
        ],
    });

    Some(Rig { device, queue, context, scene, group0, eye, light_dir })
}

fn render(rig: &Rig, center: Vec3) -> Vec<u8> {
    let Rig { device, queue, context, scene, group0, eye, light_dir } = rig;
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("test color"),
        size: wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let color_view = color.create_view(&wgpu::TextureViewDescriptor::default());
    let depth_view = RenderContext::create_depth_texture(device, W, H);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("test encoder") });
    scene.render_shadow(&mut encoder, context, queue, *light_dir, center, EXTENT);
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("test main pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.4, g: 0.45, b: 0.5, a: 1.0 }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_bind_group(0, group0, &[]);
        scene.render_with_camera_pos(&mut pass, context, Some(*eye));
    }
    let row_bytes = W * 4;
    let padded = row_bytes.div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("test readback"),
        size: (padded * H) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: &color, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(H) },
        },
        wgpu::Extent3d { width: W, height: H, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("map callback").expect("map ok");
    let data = slice.get_mapped_range();
    let mut out = Vec::with_capacity((row_bytes * H) as usize);
    for y in 0..H {
        let start = (y * padded) as usize;
        out.extend_from_slice(&data[start..start + row_bytes as usize]);
    }
    drop(data);
    buf.unmap();
    out
}

fn diff_count(a: &[u8], b: &[u8]) -> usize {
    let mut n = 0;
    for (pa, pb) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let d = (0..3).map(|i| (pa[i] as i32 - pb[i] as i32).abs()).max().unwrap_or(0);
        if d > 8 {
            n += 1;
        }
    }
    n
}

#[test]
fn shadow_sampling_is_stable_under_centre_motion() {
    let Some(rig) = build_rig() else {
        eprintln!("no GPU adapter available; skipping");
        return;
    };
    let total = (W * H) as usize;
    let c0 = Vec3::new(0.0, 0.0, 90.0);
    let a = render(&rig, c0);
    let b = render(&rig, c0 + Vec3::new(0.37, 0.21, 0.0)); // sub-texel shift
    let c = render(&rig, c0 + Vec3::new(1.9, -1.3, 0.0)); // ~1 texel shift
    let d = render(&rig, c0 + Vec3::new(37.5, -12.25, 0.0)); // many-texel shift
    let (db, dc, dd) = (diff_count(&a, &b), diff_count(&a, &c), diff_count(&a, &d));
    println!("shadow stability: sub-texel {db}/{total}, ~1texel {dc}/{total}, large {dd}/{total} pixels differ");
    let budget = total / 1000; // 0.1%
    assert!(db < budget, "sub-texel centre motion changed {db} pixels (shadow swimming)");
    assert!(dc < budget, "~1-texel centre motion changed {dc} pixels (shadow swimming)");
    assert!(dd < budget, "large centre motion changed {dd} pixels (shadow swimming)");
}
