//! CG00 一人称ビュー欠陥プローブ (一時計測用、CG00-FPVIEW-REPORT 用)。
//!
//! 本番組み立て経路 (build_player_actor / build_player_actor_with_form_parts)
//! でプレイヤーを構築し、本番 update を回して posed Camera1st から
//! 実描画し、パーツ・バウンド・画素を実測する。

use std::path::Path;

use fo3_engine::player_age;
use fo3_engine::renderer_backend::RendererBackend;
use fo3_esm::master::EsmMasterContext;
use fo3_esm::reader::EsmReader;
use fo3_render::{LightingUniform, OrbitCamera, PostParams, RenderContext, RenderScene, RenderedView};
use fo3_vfs::VfsManager;
use glam::Vec3;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const OUT_DIR: &str = "/home/hatch/workspace/openfallout3/fpview-check";

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    vfs: VfsManager,
}

fn build_rig() -> Option<Rig> {
    let meshes = format!("{DATA_DIR}/Fallout - Meshes.bsa");
    if !Path::new(&meshes).exists() {
        eprintln!("ゲームデータが無いためスキップ: {meshes}");
        return None;
    }
    let mut vfs = VfsManager::new();
    for name in [
        "Fallout - Meshes.bsa",
        "Fallout - Textures.bsa",
        "Fallout - Misc.bsa",
    ] {
        let path = format!("{DATA_DIR}/{name}");
        vfs.add_bsa(fo3_bsa::BsaArchive::open(Path::new(&path)).ok()?);
    }
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    }))?;
    let features = adapter
        .features()
        .intersection(wgpu::Features::TEXTURE_COMPRESSION_BC);
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("fpview-probe"),
            required_features: features,
            required_limits: wgpu::Limits::downlevel_defaults(),
            memory_hints: wgpu::MemoryHints::Performance,
        },
        None,
    ))
    .ok()?;
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba16Float);
    Some(Rig {
        device,
        queue,
        context,
        vfs,
    })
}

fn empty_scene() -> RenderScene {
    RenderScene {
        meshes: Vec::new(),
        collision_meshes: Vec::new(),
        bounds_center: Vec3::ZERO,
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

fn readback(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
    let row_bytes = w * 4;
    let padded = row_bytes.div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fpview readback"),
        size: (padded * h) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("fpview readback encoder"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::ImageCopyTexture {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::ImageCopyBuffer {
            buffer: &buf,
            layout: wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(std::iter::once(encoder.finish()));
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("map").expect("map ok");
    let data = slice.get_mapped_range();
    let mut out = Vec::with_capacity((row_bytes * h) as usize);
    for row in 0..h {
        let start = (row * padded) as usize;
        out.extend_from_slice(&data[start..start + row_bytes as usize]);
    }
    drop(data);
    buf.unmap();
    out
}

fn save_ppm(path: &str, px: &[u8], w: u32, h: u32) {
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    for p in px.chunks_exact(4) {
        out.extend_from_slice(&p[0..3]);
    }
    std::fs::write(path, out).expect("write ppm");
    println!("SAVED {path}");
}

/// 中央領域 (x 35%..65%, y 35%..75%) の平均色。
fn center_avg(px: &[u8], w: u32, h: u32) -> [u32; 3] {
    let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
    for y in (h * 35 / 100)..(h * 75 / 100) {
        for x in (w * 35 / 100)..(w * 65 / 100) {
            let i = ((y * w + x) * 4) as usize;
            r += px[i] as u64;
            g += px[i + 1] as u64;
            b += px[i + 2] as u64;
            n += 1;
        }
    }
    [
        (r / n.max(1)) as u32,
        (g / n.max(1)) as u32,
        (b / n.max(1)) as u32,
    ]
}

/// 構築済みプレイヤーを本番 update で回し、FP メッシュ実測と
/// posed Camera1st からの描画 (水平 / 俯角 -0.7) を行う。
/// 戻り値: 可視 FP メッシュ名一覧 (回帰アサート用)。
fn probe_player(
    rig: &mut Rig,
    scene: &mut RenderScene,
    player: &mut fo3_engine::player::PlayerActor,
    label: &str,
) -> Vec<String> {
    println!("== {label}: TP parts = {:?}", player.model_part_paths);
    println!("== {label}: FP parts = {:?}", player.model_first_person_part_paths);
    let pos = player.position;
    let cam_yaw = player.yaw;
    for _ in 0..30 {
        let eye = pos + Vec3::new(0.0, 0.0, player.camera_height);
        player.update(
            1.0 / 60.0,
            pos,
            cam_yaw,
            0.0,
            eye,
            false,
            None,
            &rig.device,
            &rig.queue,
            &mut scene.actors,
            &mut scene.meshes,
        );
    }
    let posed = player.posed_camera_first;
    println!(
        "== {label}: camera_height={:.2} bind={:.2} scale={:.3} posed={:?}",
        player.camera_height, player.camera_bind_height, player.scale,
        posed.map(|p| p.world_position)
    );
    let mut visible_fp_names = Vec::new();
    for &mi in &player.first_person_mesh_indices {
        let m = &scene.meshes[mi];
        if m.is_visible {
            visible_fp_names.push(m.name.clone());
        }
        println!(
            "FP MESH {label} [{}] {}: visible={} center=[{:.1},{:.1},{:.1}] r={:.1}",
            mi, m.name, m.is_visible,
            m.world_bound.center.x, m.world_bound.center.y, m.world_bound.center.z,
            m.world_bound.radius
        );
    }
    for &mi in &player.third_person_mesh_indices {
        let m = &scene.meshes[mi];
        if m.is_visible {
            println!("TP MESH VISIBLE-IN-FP {label} [{}] {}", mi, m.name);
        }
    }
    let Some(posed) = posed else {
        println!("== {label}: posed Camera1st 無し");
        return visible_fp_names;
    };
    std::fs::create_dir_all(OUT_DIR).expect("mkdir");
    for (tag, pitch) in [("level", 0.0f32), ("down", -0.7f32)] {
        let mut view = RenderedView::new(&rig.device, &rig.context, FORMAT, 640, 480, "rtt://fpview-probe");
        let camera = OrbitCamera {
            target: posed.world_position,
            distance: 1.0,
            pitch,
            yaw: cam_yaw,
            fov_y: 75.0_f32.to_radians(),
            aspect: 640.0 / 480.0,
            z_near: 5.0,
            z_far: 100000.0,
            override_eye: Some(posed.world_position),
        };
        view.render(
            &rig.device,
            &rig.queue,
            &rig.context,
            scene,
            &camera,
            &LightingUniform::default(),
            &PostParams::default(),
            wgpu::Color { r: 0.02, g: 0.02, b: 0.02, a: 1.0 },
        );
        let px = readback(&rig.device, &rig.queue, view.present_texture(), 640, 480);
        let avg = center_avg(&px, 640, 480);
        println!("== {label}/{tag}: center avg RGB = {avg:?}");
        save_ppm(&format!("{OUT_DIR}/{label}-{tag}.ppm"), &px, 640, 480);
    }
    visible_fp_names
}

/// 項目1: 新規ゲーム既定 (成人・衣装込み) の一人称。
#[test]
fn probe_newgame_adult_fp() {
    let Some(mut rig) = build_rig() else { return };
    let mut scene = empty_scene();
    let pos = Vec3::new(-5275.8867, -7148.175, 7542.536 + 64.0);
    let yaw = std::f32::consts::FRAC_PI_2 - std::f32::consts::PI;
    let mut nif_cache = fo3_render::NifCache::new();
    let mut texture_cache = std::collections::HashMap::new();
    let mut player = {
        let backend: &mut dyn RendererBackend = &mut scene;
        fo3_engine::player_build::build_player_actor(
            &rig.device,
            &rig.queue,
            &rig.context,
            &mut rig.vfs,
            &mut nif_cache,
            &mut texture_cache,
            backend,
            pos,
            yaw,
        )
        .expect("player build")
    };
    let visible = probe_player(&mut rig, &mut scene, &mut player, "adult");
    // 原典の一人称アタッチ規則 (FUN_00473360 + "UpperBody" 接頭辞):
    // 一人称では胴体ジオメトリは描かれず、袖と手と Pip-Boy だけが残る。
    assert!(
        !visible.iter().any(|n| n.starts_with("UpperBody")),
        "一人称に UpperBody が残っている: {visible:?}"
    );
    assert!(
        visible.iter().any(|n| n == "Arms"),
        "一人称の袖 (Arms) が無い: {visible:?}"
    );
}

/// 項目1: 幼児形態の三人称 (背後カメラ) — 実機写真が「背中」を
/// 映しているため、三人称視点なら再現するかを切り分ける。
#[test]
fn probe_toddler_tp() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let tp = player_age::resolve_player_third_person_parts(
        &master,
        fo3_esm::FormId(0x000042C2),
        false,
        Some(fo3_esm::FormId(0x00000019)),
    )
    .expect("tp parts");
    let fp = player_age::resolve_player_first_person_parts(
        &master,
        fo3_esm::FormId(0x000042C2),
        false,
        Some(fo3_esm::FormId(0x00000019)),
        None,
    );
    let mut scene = empty_scene();
    let pos = Vec3::new(-5275.8867, -7148.175, 7542.536 + 64.0);
    let yaw = std::f32::consts::FRAC_PI_2 - std::f32::consts::PI;
    let mut nif_cache = fo3_render::NifCache::new();
    let mut texture_cache = std::collections::HashMap::new();
    let mut player = {
        let backend: &mut dyn RendererBackend = &mut scene;
        fo3_engine::player_build::build_player_actor_with_form_parts(
            &rig.device,
            &rig.queue,
            &rig.context,
            &mut rig.vfs,
            &mut nif_cache,
            &mut texture_cache,
            backend,
            pos,
            yaw,
            &tp,
            &fp,
        )
        .expect("toddler build")
    };
    player.set_scale(0.4);
    player.set_race_scale(0.8);
    player.set_view_mode(
        fo3_engine::camera::CameraViewMode::ThirdPerson,
        &mut scene.meshes,
    );
    for _ in 0..30 {
        let eye = pos + Vec3::new(0.0, 0.0, player.camera_height);
        player.update(
            1.0 / 60.0,
            pos,
            yaw,
            0.0,
            eye,
            false,
            None,
            &rig.device,
            &rig.queue,
            &mut scene.actors,
            &mut scene.meshes,
        );
    }
    let posed3 = player.posed_camera_third;
    println!("TP posed Camera3rd = {:?}", posed3.map(|p| p.world_position));
    // 三人称カメラ: プレイヤー背後 (向きの逆方向) へ dist 離し、
    // 俯角 -0.6 でプレイヤーを見る (殻の三人称既定に相当する構図)。
    let cam_yaw = yaw;
    let fwd = Vec3::new(cam_yaw.cos(), cam_yaw.sin(), 0.0);
    let target = pos + Vec3::new(0.0, 0.0, 30.0);
    for (tag, dist, pitch) in [("tp100", 100.0f32, -0.6f32), ("tp60", 60.0, -0.9)] {
        let eye = target - fwd * dist * pitch.cos() + Vec3::new(0.0, 0.0, -dist * pitch.sin());
        let mut view = RenderedView::new(&rig.device, &rig.context, FORMAT, 640, 480, "rtt://fpview-probe");
        let camera = OrbitCamera {
            target,
            distance: dist,
            pitch,
            yaw: cam_yaw,
            fov_y: 75.0_f32.to_radians(),
            aspect: 640.0 / 480.0,
            z_near: 5.0,
            z_far: 100000.0,
            override_eye: Some(eye),
        };
        view.render(
            &rig.device,
            &rig.queue,
            &rig.context,
            &scene,
            &camera,
            &LightingUniform::default(),
            &PostParams::default(),
            wgpu::Color { r: 0.02, g: 0.02, b: 0.02, a: 1.0 },
        );
        let px = readback(&rig.device, &rig.queue, view.present_texture(), 640, 480);
        save_ppm(&format!("{OUT_DIR}/toddler-{tag}.ppm"), &px, 640, 480);
    }
}

/// 項目1: 幼児形態 (CG01) の一人称。
#[test]
fn probe_toddler_fp() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let tp = player_age::resolve_player_third_person_parts(
        &master,
        fo3_esm::FormId(0x000042C2),
        false,
        Some(fo3_esm::FormId(0x00000019)),
    )
    .expect("tp parts");
    let fp = player_age::resolve_player_first_person_parts(
        &master,
        fo3_esm::FormId(0x000042C2),
        false,
        Some(fo3_esm::FormId(0x00000019)),
        None,
    );
    println!("TODDLER TP resolved = {tp:?}");
    println!("TODDLER FP resolved = {fp:?}");
    let mut scene = empty_scene();
    let pos = Vec3::new(-5275.8867, -7148.175, 7542.536 + 64.0);
    let yaw = std::f32::consts::FRAC_PI_2 - std::f32::consts::PI;
    let mut nif_cache = fo3_render::NifCache::new();
    let mut texture_cache = std::collections::HashMap::new();
    let mut player = {
        let backend: &mut dyn RendererBackend = &mut scene;
        fo3_engine::player_build::build_player_actor_with_form_parts(
            &rig.device,
            &rig.queue,
            &rig.context,
            &mut rig.vfs,
            &mut nif_cache,
            &mut texture_cache,
            backend,
            pos,
            yaw,
            &tp,
            &fp,
        )
        .expect("toddler build")
    };
    player.set_scale(0.4);
    player.set_race_scale(0.8);
    let visible = probe_player(&mut rig, &mut scene, &mut player, "toddler");
    // 幼児の上半身ジオメトリは名前が "Arms:0" で原典の接頭辞
    // フィルタ対象外のため、一人称にも残るのが原典の機構どおり。
    assert!(
        visible.iter().any(|n| n == "Arms:0"),
        "幼児一人称の Arms:0 が無い: {visible:?}"
    );
}

/// 項目2: HUD 提示器の実描画クワッドを 1280x720 / 1280x1024 で
/// 実測し、実機写真の「浮いた横線」の正体を特定する。
#[test]
fn probe_hud_quads() {
    use fo3_engine::hud_state::{
        HudCompass, HudInfoPrompt, HudSneak, PlayerVitals,
    };
    use fo3_render::TextBatch;

    let misc = format!("{DATA_DIR}/Fallout - Misc.bsa");
    let textures = format!("{DATA_DIR}/Fallout - Textures.bsa");
    if !Path::new(&misc).exists() || !Path::new(&textures).exists() {
        return;
    }
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&misc).expect("misc bsa"));
    vfs.add_bsa(fo3_bsa::BsaArchive::open(&textures).expect("textures bsa"));

    let compass = HudCompass {
        heading_deg: 0.0,
        marks: Vec::new(),
    };
    let sneak = HudSneak {
        sneaking: false,
        level: 0.0,
    };
    let vitals = PlayerVitals {
        hp_current: 50.0,
        hp_max: 100.0,
        ap_current: 20.0,
        ap_max: 40.0,
        limb_condition: [100.0; 7],
    };
    let info = HudInfoPrompt {
        label: "Open Gate Door".to_string(),
        is_locked: false,
    };
    let enemy = fo3_engine::hud_state::HudEnemyHealth {
        name: "Radroach".to_string(),
        fraction: 0.3,
    };
    let sneak_on = HudSneak {
        sneaking: true,
        level: 0.5,
    };
    for (w, h) in [(1280.0f32, 720.0f32), (1280.0, 1024.0)] {
        let mut presenter = crate::hud_presenter::HudPresenter::new();
        let mut batch = TextBatch::default();
        let frame = crate::hud_presenter::HudFrame {
            crosshair_visible: true,
            subtitles_visible: true,
            notifications_visible: true,
            meters_visible: true,
            subtitles: &[],
            new_notifications: &[],
            vitals,
            interact_focused: true,
            compass: &compass,
            info: Some(&info),
            enemy_health: Some(&enemy),
            sneak: &sneak_on,
            branches_visible: true,
            activate_key_label: "E",
            weapon: None,
        };
        assert!(presenter.render(&frame, &mut batch, &mut vfs, w, h));
        println!("== HUD quads at {w}x{h}: {} verts", batch.vertices.len());
        // クワッド (6 index) ごとに bbox を復元し、横長の線と
        // 画面中段 (y 0.6h..0.9h) のものを全て出す。
        let mut quads = Vec::new();
        for chunk in batch.indices.chunks_exact(6) {
            let mut bb = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
            for &idx in chunk {
                let v = &batch.vertices[idx as usize];
                bb[0] = bb[0].min(v.position[0]);
                bb[1] = bb[1].min(v.position[1]);
                bb[2] = bb[2].max(v.position[0]);
                bb[3] = bb[3].max(v.position[1]);
            }
            quads.push(bb);
        }
        for bb in &quads {
            let qw = bb[2] - bb[0];
            let qh = bb[3] - bb[1];
            if qw > 30.0 || qh > 30.0 {
                println!(
                    "QUAD x={:.0}..{:.0} y={:.0}..{:.0} (w={:.0} h={:.0})",
                    bb[0], bb[2], bb[1], bb[3], qw, qh
                );
            }
        }
        println!("-- tiles: {:?}", presenter.last_draw_tiles());
    }
}

/// 項目1(c): 成人男性右手 NIF の diffuse テクスチャ平均色 (素材側の色)。
#[test]
fn probe_hand_texture_color() {
    let Some(mut rig) = build_rig() else { return };
    for path in [
        "textures\\characters\\male\\HandMale.dds",
        "textures\\characters\\male\\HandMale_n.dds",
    ] {
        match rig.vfs.read(path) {
            Ok(bytes) => match fo3_render::decode_dds_to_rgba8(&bytes) {
                Ok((w, h, rgba)) => {
                    let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
                    for p in rgba.chunks_exact(4) {
                        r += p[0] as u64;
                        g += p[1] as u64;
                        b += p[2] as u64;
                        n += 1;
                    }
                    println!(
                        "TEXAVG {path}: {w}x{h} avg RGB = [{}, {}, {}]",
                        r / n.max(1),
                        g / n.max(1),
                        b / n.max(1)
                    );
                }
                Err(e) => println!("TEXAVG {path}: DECODE FAILED {e:?}"),
            },
            Err(e) => println!("TEXAVG {path}: READ FAILED {e:?}"),
        }
    }
}
