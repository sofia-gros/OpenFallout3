//! FLICKER-2 probe: inventory of the real DCWorld08 scene around the
//! Pennsylvania Ave spawn (grid 17,-8) used by the owner's desktop shortcut.
//! Dumps the door spawn point and every mesh near it so the building in the
//! owner's screenshots (and any coplanar overlay mesh) can be identified.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::EsmMasterContext;
use fo3_render::{GpuTexture, NifCache, RenderContext, RenderScene};
use fo3_vfs::VfsManager;

use crate::init::{initialize_master_context, initialize_vfs};
use crate::loader::load_scene;
use crate::types::ViewerTarget;

const DATA_DIR: &str = "A:\\SteamLibrary\\steamapps\\common\\Fallout 3 goty\\Data";

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    vfs: VfsManager,
    master_context: Arc<EsmMasterContext>,
    nif_cache: NifCache,
    texture_cache: HashMap<String, GpuTexture>,
}

fn build_rig() -> Option<Rig> {
    if !Path::new(DATA_DIR).join("Fallout3.esm").exists() {
        eprintln!("flicker2 probe skipped: game data not found");
        return None;
    }
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))?;
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("Flicker2ProbeDevice"),
            required_features: wgpu::Features::TEXTURE_COMPRESSION_BC,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()?;
    let context = RenderContext::new(&device, wgpu::TextureFormat::Bgra8UnormSrgb);
    Some(Rig {
        device,
        queue,
        context,
        vfs: initialize_vfs(DATA_DIR),
        master_context: Arc::new(initialize_master_context(DATA_DIR)),
        nif_cache: NifCache::new(),
        texture_cache: HashMap::new(),
    })
}

fn empty_scene() -> RenderScene {
    RenderScene {
        meshes: Vec::new(),
        collision_meshes: Vec::new(),
        bounds_center: glam::Vec3::ZERO,
        bounds_radius: 0.0,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        actors: Vec::new(),
        refr_mesh_ranges: Vec::new(),
        particle_systems: Vec::new(),
        nif_lights: Vec::new(),
        decals: Vec::new(),
        nif_ambient: Vec::new(),
    }
}

use fo3_render::camera::OrbitCamera;
use fo3_render::lighting::LightingUniform;
use fo3_render::pipeline::RenderContext as Rc2;
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

fn build_group0(
    device: &wgpu::Device,
    context: &Rc2,
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    light_dir: Vec3,
) -> wgpu::BindGroup {
    let mut cam = OrbitCamera::new(960.0 / 540.0);
    cam.override_eye = Some(eye);
    cam.target = eye + Vec3::new(yaw.cos() * pitch.cos(), yaw.sin() * pitch.cos(), pitch.sin());
    cam.yaw = yaw;
    cam.pitch = pitch;
    let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("flicker2 camera"),
        contents: bytemuck::bytes_of(&cam.build_uniform()),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let mut lighting = LightingUniform::default();
    lighting.ambient_color = [0.38, 0.38, 0.38, 1.0];
    lighting.dir_light_color = [1.0, 0.98, 0.92, 0.0];
    lighting.dir_light_dir = [light_dir.x, light_dir.y, light_dir.z, 0.0];
    lighting.fog_color_near = [0.0, 0.0, 0.0, 10_000_000.0];
    lighting.fog_far_power = [20_000_000.0, 1.0, 0.0, 0.0];
    let lighting_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("flicker2 lighting"),
        contents: bytemuck::bytes_of(&lighting),
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("flicker2 group0"),
        layout: &context.camera_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: camera_buffer.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: lighting_buffer.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&context.shadow_view) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&context.shadow_sampler) },
            wgpu::BindGroupEntry { binding: 4, resource: context.shadow_light_buffer.as_entire_binding() },
        ],
    })
}

const RW: u32 = 960;
const RH: u32 = 540;

fn render_frame(
    rig: &Rig,
    scene: &RenderScene,
    group0: &wgpu::BindGroup,
    eye: Vec3,
    shadow_center: Vec3,
    light_dir: Vec3,
) -> Vec<u8> {
    let device = &rig.device;
    let queue = &rig.queue;
    let context = &rig.context;
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("flicker2 color"),
        size: wgpu::Extent3d { width: RW, height: RH, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Bgra8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let color_view = color.create_view(&wgpu::TextureViewDescriptor::default());
    let depth_view = Rc2::create_depth_texture(device, RW, RH);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("flicker2 enc") });
    scene.render_shadow(&mut encoder, context, queue, light_dir, shadow_center, 2800.0);
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("flicker2 main"),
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
        scene.render_with_camera_pos(&mut pass, context, Some(eye));
    }
    let row_bytes = RW * 4;
    let padded = row_bytes.div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("flicker2 readback"),
        size: (padded * RH) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: &color, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(RH) } },
        wgpu::Extent3d { width: RW, height: RH, depth_or_array_layers: 1 },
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
    let mut out = Vec::with_capacity((row_bytes * RH) as usize);
    for y in 0..RH {
        let start = (y * padded) as usize;
        out.extend_from_slice(&data[start..start + row_bytes as usize]);
    }
    drop(data);
    buf.unmap();
    out
}

fn diff_stats(a: &[u8], b: &[u8]) -> (usize, (u32, u32, u32, u32)) {
    let mut n = 0usize;
    let (mut x0, mut y0, mut x1, mut y1) = (RW, RH, 0u32, 0u32);
    for y in 0..RH {
        for x in 0..RW {
            let i = ((y * RW + x) * 4) as usize;
            let d = (0..3).map(|c| (a[i + c] as i32 - b[i + c] as i32).abs()).max().unwrap_or(0);
            if d > 8 {
                n += 1;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    (n, (x0, y0, x1, y1))
}

#[test]
fn flicker2_repro_sweep() {
    let Some(mut rig) = build_rig() else {
        return;
    };
    let mut scene = empty_scene();
    for gx in 16..=18 {
        for gy in -9..=-7 {
            let loaded = load_scene(
                &rig.device,
                &rig.queue,
                &rig.context,
                DATA_DIR,
                &ViewerTarget::WorldGrids("DCWorld08".to_string(), vec![(gx, gy)]),
                &mut rig.vfs,
                &rig.master_context,
                &mut rig.nif_cache,
                &mut rig.texture_cache,
                None,
            );
            scene.append(loaded.scene);
        }
    }
    println!("repro scene meshes={}", scene.meshes.len());
    let light_dir = Vec3::new(0.5, 0.5, 0.8).normalize();
    // Spawn fallback point (probe): bounds centre of grid (17,-8) raycast to
    // street level ~12350; feet +65, eye at feet + 124.
    let feet = Vec3::new(71930.0, -30872.0, 12415.0);
    let eye = feet + Vec3::new(0.0, 0.0, 124.0);
    let focal = feet + Vec3::new(0.0, 0.0, 124.0);

    let deg = std::f32::consts::PI / 180.0;
    let mut worst = 0usize;
    for pitch_deg in [0.0f32, 15.0, -10.0] {
        for yaw_step in 0..36 {
            let yaw = yaw_step as f32 * 10.0 * deg;
            let pitch = pitch_deg * deg;
            let g0 = build_group0(&rig.device, &rig.context, eye, yaw, pitch, light_dir);
            scene.update_dynamic_uniforms(&rig.queue, eye);
            let a = render_frame(&rig, &scene, &g0, eye, focal, light_dir);
            // control: identical re-render must be 0
            let a2 = render_frame(&rig, &scene, &g0, eye, focal, light_dir);
            let (ctrl, _) = diff_stats(&a, &a2);
            // delta 1: sub-degree rotation
            let g1 = build_group0(&rig.device, &rig.context, eye, yaw + 0.05 * deg, pitch, light_dir);
            let b = render_frame(&rig, &scene, &g1, eye, focal, light_dir);
            let (drot, bbox_rot) = diff_stats(&a, &b);
            // delta 2: small translation (eye and focal move together)
            let eye2 = eye + Vec3::new(0.5, 0.3, 0.0);
            let focal2 = focal + Vec3::new(0.5, 0.3, 0.0);
            let g2 = build_group0(&rig.device, &rig.context, eye2, yaw, pitch, light_dir);
            scene.update_dynamic_uniforms(&rig.queue, eye2);
            let c = render_frame(&rig, &scene, &g2, eye2, focal2, light_dir);
            let (dmove, bbox_move) = diff_stats(&a, &c);
            if ctrl > 0 || drot > 200 || dmove > 200 {
                println!(
                    "SWEEP yaw={:.0} pitch={:.0}: ctrl={} rot0.05deg={} bbox={:?} move0.58u={} bbox={:?}",
                    yaw / deg, pitch_deg, ctrl, drot, bbox_rot, dmove, bbox_move
                );
            }
            worst = worst.max(drot).max(dmove);
        }
    }
    println!("SWEEP DONE worst diff = {}", worst);
    let _ = Mat4::IDENTITY;
}

fn write_bmp(path: &str, bgra: &[u8], w: u32, h: u32) {
    let row = (w * 3) as usize;
    let padded = row.div_ceil(4) * 4;
    let img_size = padded * h as usize;
    let file_size = 54 + img_size;
    let mut out: Vec<u8> = Vec::with_capacity(file_size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(img_size as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for y in (0..h).rev() {
        let base = (y * w * 4) as usize;
        for x in 0..w as usize {
            let i = base + x * 4;
            out.push(bgra[i + 2]);
            out.push(bgra[i + 1]);
            out.push(bgra[i]);
        }
        for _ in row..padded {
            out.push(0);
        }
    }
    std::fs::write(path, out).expect("write bmp");
}

#[test]
fn flicker2_focus() {
    let Some(mut rig) = build_rig() else {
        return;
    };
    let mut scene = empty_scene();
    for gx in 16..=18 {
        for gy in -9..=-7 {
            let loaded = load_scene(
                &rig.device,
                &rig.queue,
                &rig.context,
                DATA_DIR,
                &ViewerTarget::WorldGrids("DCWorld08".to_string(), vec![(gx, gy)]),
                &mut rig.vfs,
                &rig.master_context,
                &mut rig.nif_cache,
                &mut rig.texture_cache,
                None,
            );
            scene.append(loaded.scene);
        }
    }
    let light_dir = Vec3::new(0.5, 0.5, 0.8).normalize();
    let feet = Vec3::new(71930.0, -30872.0, 12415.0);
    let eye = feet + Vec3::new(0.0, 0.0, 124.0);
    let focal = eye;
    let deg = std::f32::consts::PI / 180.0;
    let yaw = 280.0 * deg;
    let pitch = 15.0 * deg;
    scene.update_dynamic_uniforms(&rig.queue, eye);
    let ga = build_group0(&rig.device, &rig.context, eye, yaw, pitch, light_dir);
    let gb = build_group0(&rig.device, &rig.context, eye, yaw + 0.05 * deg, pitch, light_dir);
    let a = render_frame(&rig, &scene, &ga, eye, focal, light_dir);
    let b = render_frame(&rig, &scene, &gb, eye, focal, light_dir);
    let (n, bbox) = diff_stats(&a, &b);
    println!("FOCUS full-scene diff = {} bbox={:?}", n, bbox);
    write_bmp("A:\\Project\\openfo3-re\\staging\\f2_a.bmp", &a, RW, RH);
    write_bmp("A:\\Project\\openfo3-re\\staging\\f2_b.bmp", &b, RW, RH);
    assert!(n > 1000, "focus case must reproduce the flip");

    // Visibility bisection: find the mesh(es) whose A/B diff survives alone.
    let total = scene.meshes.len();
    let mut leaves: Vec<usize> = Vec::new();
    let mut stack: Vec<Vec<usize>> = vec![(0..total).collect()];
    while let Some(set) = stack.pop() {
        if set.is_empty() {
            continue;
        }
        let inset: std::collections::HashSet<usize> = set.iter().copied().collect();
        for (i, m) in scene.meshes.iter_mut().enumerate() {
            m.is_visible = inset.contains(&i);
        }
        let a2 = render_frame(&rig, &scene, &ga, eye, focal, light_dir);
        let b2 = render_frame(&rig, &scene, &gb, eye, focal, light_dir);
        let (d, _) = diff_stats(&a2, &b2);
        if d <= 500 {
            continue;
        }
        if set.len() == 1 {
            println!("FLIP LEAF mesh idx={} diff_alone={}", set[0], d);
            leaves.push(set[0]);
            continue;
        }
        let mid = set.len() / 2;
        stack.push(set[..mid].to_vec());
        stack.push(set[mid..].to_vec());
    }
    for m in scene.meshes.iter_mut() {
        m.is_visible = true;
    }
    println!("FLIP LEAVES: {:?}", leaves);
    for i in &leaves {
        let m = &scene.meshes[*i];
        println!(
            "LEAF idx={} name={:?} center={:?} radius={:.1} transparent={} alpha_sort={} lod_fade={:?} cell={:?}",
            i, m.name, m.world_center, m.world_bound.radius, m.is_transparent, m.alpha_sort, m.lod_fade, m.cell_id
        );
    }
    // Confirmation: hide each leaf in the full scene; the flip must shrink.
    for i in &leaves {
        scene.meshes[*i].is_visible = false;
        let a3 = render_frame(&rig, &scene, &ga, eye, focal, light_dir);
        let b3 = render_frame(&rig, &scene, &gb, eye, focal, light_dir);
        let (d, _) = diff_stats(&a3, &b3);
        println!("CONFIRM hide leaf {} -> full-scene diff = {}", i, d);
        scene.meshes[*i].is_visible = true;
    }
}

#[test]
fn flicker2_mip_toggle() {
    let Some(mut rig) = build_rig() else {
        return;
    };
    let mut scene = empty_scene();
    for gx in 16..=18 {
        for gy in -9..=-7 {
            let loaded = load_scene(
                &rig.device,
                &rig.queue,
                &rig.context,
                DATA_DIR,
                &ViewerTarget::WorldGrids("DCWorld08".to_string(), vec![(gx, gy)]),
                &mut rig.vfs,
                &rig.master_context,
                &mut rig.nif_cache,
                &mut rig.texture_cache,
                None,
            );
            scene.append(loaded.scene);
        }
    }
    let light_dir = Vec3::new(0.5, 0.5, 0.8).normalize();
    let feet = Vec3::new(71930.0, -30872.0, 12415.0);
    let eye = feet + Vec3::new(0.0, 0.0, 124.0);
    let focal = eye;
    let deg = std::f32::consts::PI / 180.0;
    let yaw = 280.0 * deg;
    let pitch = 15.0 * deg;
    scene.update_dynamic_uniforms(&rig.queue, eye);
    let ga = build_group0(&rig.device, &rig.context, eye, yaw, pitch, light_dir);
    let gb = build_group0(&rig.device, &rig.context, eye, yaw + 0.05 * deg, pitch, light_dir);
    let a = render_frame(&rig, &scene, &ga, eye, focal, light_dir);
    let b = render_frame(&rig, &scene, &gb, eye, focal, light_dir);
    let (n, bbox) = diff_stats(&a, &b);
    println!("MIP-TOGGLE focus diff = {} bbox={:?}", n, bbox);
    write_bmp("A:\\Project\\openfo3-re\\staging\\f2m_a.bmp", &a, RW, RH);
    write_bmp("A:\\Project\\openfo3-re\\staging\\f2m_b.bmp", &b, RW, RH);
}

#[test]
fn flicker2_cam_matrix_check() {
    let deg = std::f32::consts::PI / 180.0;
    let eye = Vec3::new(71930.0, -30872.0, 12539.0);
    let yaw = 280.0 * deg;
    let pitch = 15.0 * deg;
    let p = Vec3::new(71795.9, -32226.8, 13458.8); // BLD07MidCorner04 centre (in view at yaw 280)
    // Textbook look-at + perspective, built by hand.
    let build_manual = |yaw: f32, pitch: f32| -> Mat4 {
        let fwd = Vec3::new(
            pitch.cos() * yaw.cos(),
            pitch.cos() * yaw.sin(),
            pitch.sin(),
        )
        .normalize();
        let zaxis = -fwd;
        let xaxis = Vec3::Z.cross(zaxis).normalize();
        let yaxis = zaxis.cross(xaxis);
        let view = Mat4::from_cols(
            glam::Vec4::new(xaxis.x, yaxis.x, zaxis.x, 0.0),
            glam::Vec4::new(xaxis.y, yaxis.y, zaxis.y, 0.0),
            glam::Vec4::new(xaxis.z, yaxis.z, zaxis.z, 0.0),
            glam::Vec4::new(-xaxis.dot(eye), -yaxis.dot(eye), -zaxis.dot(eye), 1.0),
        );
        let f = 1.0 / (60.0f32.to_radians() * 0.5).tan();
        let aspect = 960.0f32 / 540.0;
        let (n, fa) = (1.0f32, 100000.0f32);
        let proj = Mat4::from_cols(
            glam::Vec4::new(f / aspect, 0.0, 0.0, 0.0),
            glam::Vec4::new(0.0, f, 0.0, 0.0),
            glam::Vec4::new(0.0, 0.0, (fa + n) / (n - fa), -1.0),
            glam::Vec4::new(0.0, 0.0, 2.0 * fa * n / (n - fa), 0.0),
        );
        proj * view
    };
    for dyaw in [0.0f32, 0.05] {
        let mut cam = OrbitCamera::new(960.0 / 540.0);
        cam.override_eye = Some(eye);
        cam.yaw = yaw + dyaw * deg;
        cam.pitch = pitch;
        let u = cam.build_uniform();
        let vp = Mat4::from_cols_array(&u.view_proj);
        let clip = vp * p.extend(1.0);
        let ndc = clip.truncate() / clip.w;
        let px = (ndc.x * 0.5 + 0.5) * 960.0;
        let py = (0.5 - ndc.y * 0.5) * 540.0;
        let vm = build_manual(yaw + dyaw * deg, pitch);
        let clipm = vm * p.extend(1.0);
        let ndcm = clipm.truncate() / clipm.w;
        let pxm = (ndcm.x * 0.5 + 0.5) * 960.0;
        let pym = (0.5 - ndcm.y * 0.5) * 540.0;
        println!(
            "CAMCHECK dyaw={}: glam px=({:.2},{:.2}) manual px=({:.2},{:.2})",
            dyaw, px, py, pxm, pym
        );
        if dyaw == 0.0 || dyaw == 0.05 {
            let view = cam.view_matrix();
            println!("GLAMVIEW dyaw={} cols: {:?}", dyaw, view.to_cols_array());
            let fwd2 = Vec3::new(pitch.cos() * (yaw + dyaw * deg).cos(), pitch.cos() * (yaw + dyaw * deg).sin(), pitch.sin()).normalize();
            let direct = Mat4::look_at_rh(eye, eye + fwd2, Vec3::Z);
            println!("DIRECTLOOKAT dyaw={} cols: {:?}", dyaw, direct.to_cols_array());
            let fwd = Vec3::new(pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), pitch.sin()).normalize();
            let zaxis = -fwd;
            let xaxis = Vec3::Z.cross(zaxis).normalize();
            let yaxis = zaxis.cross(xaxis);
            let man_view = Mat4::from_cols(
                glam::Vec4::new(xaxis.x, yaxis.x, zaxis.x, 0.0),
                glam::Vec4::new(xaxis.y, yaxis.y, zaxis.y, 0.0),
                glam::Vec4::new(xaxis.z, yaxis.z, zaxis.z, 0.0),
                glam::Vec4::new(-xaxis.dot(eye), -yaxis.dot(eye), -zaxis.dot(eye), 1.0),
            );
            println!("MANVIEW cols: {:?}", man_view.to_cols_array());
            println!("GLAMPROJ cols: {:?}", cam.projection_matrix().to_cols_array());
        }
    }
}

#[test]
fn flicker2_compass() {
    let Some(mut rig) = build_rig() else {
        return;
    };
    let mut scene = empty_scene();
    for gx in 16..=18 {
        for gy in -9..=-7 {
            let loaded = load_scene(
                &rig.device,
                &rig.queue,
                &rig.context,
                DATA_DIR,
                &ViewerTarget::WorldGrids("DCWorld08".to_string(), vec![(gx, gy)]),
                &mut rig.vfs,
                &rig.master_context,
                &mut rig.nif_cache,
                &mut rig.texture_cache,
                None,
            );
            scene.append(loaded.scene);
        }
    }
    let light_dir = Vec3::new(0.5, 0.5, 0.8).normalize();
    let feet = Vec3::new(71930.0, -30872.0, 12415.0);
    let eye = feet + Vec3::new(0.0, 0.0, 124.0);
    let deg = std::f32::consts::PI / 180.0;
    scene.update_dynamic_uniforms(&rig.queue, eye);
    for yaw_deg in [0.0f32, 90.0, 180.0, 270.0] {
        let g = build_group0(&rig.device, &rig.context, eye, yaw_deg * deg, 0.0, light_dir);
        let f = render_frame(&rig, &scene, &g, eye, eye, light_dir);
        write_bmp(
            &format!("A:\\Project\\openfo3-re\\staging\\f2_compass_{}.bmp", yaw_deg as i32),
            &f,
            RW,
            RH,
        );
        println!("COMPASS yaw {} rendered", yaw_deg);
    }
}

#[test]
fn flicker2_scene_inventory() {
    let Some(mut rig) = build_rig() else {
        return;
    };
    let mut scene = empty_scene();
    let mut spawn: Option<glam::Vec3> = None;
    for gx in 16..=18 {
        for gy in -9..=-7 {
            let loaded = load_scene(
                &rig.device,
                &rig.queue,
                &rig.context,
                DATA_DIR,
                &ViewerTarget::WorldGrids("DCWorld08".to_string(), vec![(gx, gy)]),
                &mut rig.vfs,
                &rig.master_context,
                &mut rig.nif_cache,
                &mut rig.texture_cache,
                None,
            );
            if (gx, gy) == (17, -8) {
                if let Some((pos, yaw)) = loaded.door_spawn_point {
                    println!("DOOR_SPAWN grid(17,-8): pos={:?} yaw={}", pos, yaw);
                    spawn = Some(pos);
                } else {
                    println!(
                        "DOOR_SPAWN grid(17,-8): NONE (viewer falls back to bounds-centre raycast); bounds_center={:?} bounds_radius={:.1}",
                        loaded.scene.bounds_center, loaded.scene.bounds_radius
                    );
                    // Viewer fallback (app/init.rs): ray down from bounds
                    // centre; approximate the reference point with the grid
                    // centre at street level for inventory purposes.
                    spawn = Some(glam::Vec3::new(17.0 * 4096.0 + 2048.0, -8.0 * 4096.0 + 2048.0, 0.0));
                }
            }
            println!(
                "grid ({},{}): meshes={} decals={} cells={:?}",
                gx,
                gy,
                loaded.scene.meshes.len(),
                loaded.scene.decals.len(),
                loaded.cell_ids
            );
            scene.append(loaded.scene);
        }
    }
    let Some(spawn) = spawn else {
        println!("no spawn point; inventory aborted");
        return;
    };
    println!("TOTAL meshes={}", scene.meshes.len());
    println!("--- ALL transparent / alpha_sort meshes in the 9 grids ---");
    for (i, m) in scene.meshes.iter().enumerate() {
        if m.is_transparent || m.alpha_sort {
            println!(
                "TRANSP idx={} name={:?} center={:?} radius={:.1} alpha_sort={} visible={} lod_fade={:?} fade_alpha={} cell={:?}",
                i, m.name, m.world_center, m.world_bound.radius, m.alpha_sort, m.is_visible, m.lod_fade, m.fade_alpha, m.cell_id
            );
        }
    }
    println!("--- meshes within 2000 units (XY) of reference point ---");
    let mut rows: Vec<(i32, usize)> = scene
        .meshes
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let dx = m.world_center.x - spawn.x;
            let dy = m.world_center.y - spawn.y;
            ((dx * dx + dy * dy).sqrt() as i32, i)
        })
        .collect();
    rows.sort();
    for (dist, i) in rows.iter().filter(|(d, _)| *d < 2000) {
        let m = &scene.meshes[*i];
        println!(
            "MESH dist={} idx={} name={:?} center={:?} radius={:.1} transparent={} alpha_sort={} visible={} lod_fade={:?} fade_alpha={} cell={:?}",
            dist,
            i,
            m.name,
            m.world_center,
            m.world_bound.radius,
            m.is_transparent,
            m.alpha_sort,
            m.is_visible,
            m.lod_fade,
            m.fade_alpha,
            m.cell_id
        );
    }
}
