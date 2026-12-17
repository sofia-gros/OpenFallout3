//! Step 18 残件 (白飛ばし) の実データ回帰 + ヘッドレス描画実測。
//!
//! 検証する 2 件:
//! 1. XCIM を持たないセルでの基礎イメージスペース解決。原典
//!    `Cell::FUN_004d5690` の解決順 (セル XCIM → ワールドスペース側 →
//!    内装 DefaultImageSpaceInterior 0x00000160 / 屋外
//!    DefaultImageSpaceExterior 0x00000161) が本番ローダ
//!    (`load_scene` → `LoadedSceneResult::image_space`) で再現される
//!    こと。実データのセンサス (Fallout3.esm): 内装 421 件中 28 件が
//!    XCIM を持たない (Citadel / Vault92 / VendorChestsCell 等)。
//! 2. 露出の発明式 `strength * 0.18` (監査 A5) の撤去。旧仕様の定常値と
//!    現行仕様 (露出 1.0 固定、シーム S18D-3) で CG00 出産室
//!    (Vault101d) と XCIM の無い内装セル (VendorChestsCell) を
//!    ヘッドレス描画し、平均輝度と白飛び画素率を実測する。
//!
//! 実データ／GPU (ソフトウェア Vulkan で可) の無い環境ではスキップ。

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use fo3_esm::{EsmMasterContext, FormId};
use fo3_render::{
    GpuTexture, ImageSpaceState, LightingUniform, NifCache, OrbitCamera, PostChain, PostParams,
    RenderContext,
};
use fo3_vfs::VfsManager;
use glam::Vec3;

/// 最小ブロッカー (projector_descent_test と同じパターン。fo3_engine の
/// dev-dependencies に pollster が無いため)。
fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Wake};
    struct NopWaker;
    impl Wake for NopWaker {
        fn wake(self: Arc<Self>) {}
        fn wake_by_ref(self: &Arc<Self>) {}
    }
    let waker = std::task::Waker::from(Arc::new(NopWaker));
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

use fo3_engine::loader::{load_scene, LoadedSceneResult};
use fo3_engine::types::GameTarget;

const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
const TEXTURES_BSA_PATH: &str =
    "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";

const W: u32 = 640;
const H: u32 = 360;

/// ソフトウェア Vulkan (lavapipe) を含むヘッドレスデバイス
/// (projector_descent_test と同じ実証済みパターン)。
fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    }))?;
    let features = adapter.features();
    block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("imagespace-fallback-test"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()
}

fn build_vfs() -> VfsManager {
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(Path::new(MESHES_BSA_PATH)).expect("open meshes bsa"));
    vfs.add_bsa(
        fo3_bsa::BsaArchive::open(Path::new(TEXTURES_BSA_PATH)).expect("open textures bsa"),
    );
    vfs
}

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    master: Arc<EsmMasterContext>,
    nif_cache: NifCache,
    texture_cache: HashMap<String, GpuTexture>,
}

fn build_rig() -> Option<Rig> {
    if !Path::new(ESM_PATH).exists() || !Path::new(MESHES_BSA_PATH).exists() {
        eprintln!("実データが無いためスキップ");
        return None;
    }
    let (device, queue) = headless_device()?;
    // 本番 (fo3_game init) と同じ HDR フォーマットで文脈を作る
    // (シーンパイプラインのターゲット形式が PostChain の HDR 対象と一致する)
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba16Float);
    let order = fo3_esm::LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    let master = Arc::new(EsmMasterContext::load_from_load_order(&order).expect("load master"));
    Some(Rig {
        device,
        queue,
        context,
        master,
        nif_cache: NifCache::new(),
        texture_cache: HashMap::new(),
    })
}

impl Rig {
    fn load(&mut self, edid: &str) -> LoadedSceneResult {
        let mut vfs = build_vfs();
        load_scene(
            &self.device,
            &self.queue,
            &self.context,
            ESM_DIR,
            &GameTarget::Cell(edid.to_string()),
            &mut vfs,
            &self.master,
            &mut self.nif_cache,
            &mut self.texture_cache,
            None,
        )
    }
}

/// 注視点と視点から OrbitCamera を作る (forward を yaw/pitch へ換算)。
fn camera_looking(eye: Vec3, target: Vec3) -> OrbitCamera {
    let fwd = (target - eye).normalize();
    OrbitCamera {
        target,
        distance: eye.distance(target),
        pitch: fwd.z.asin(),
        yaw: fwd.y.atan2(fwd.x),
        aspect: W as f32 / H as f32,
        override_eye: Some(eye),
        ..Default::default()
    }
}

struct FrameStats {
    avg_luma: f32,
    blown_frac: f32,
}

/// 本番と同じ面 (シャドウ → HDR メイン → PostChain 合成) で 1 フレーム
/// 描き、出力画素の平均輝度 (sRGB 0..1) と白飛び率 (最大チャンネル
/// 250/255 以上の画素率) を返す。
fn render_frame(
    rig: &Rig,
    loaded: &LoadedSceneResult,
    camera: &OrbitCamera,
    params: &PostParams,
) -> FrameStats {
    let device = &rig.device;
    let queue = &rig.queue;
    let context = &rig.context;
    let chain = PostChain::new(device, wgpu::TextureFormat::Rgba8UnormSrgb, W, H);

    let uniform = camera.build_uniform();
    let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Camera Buffer"),
        size: std::mem::size_of_val(&uniform) as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&camera_buffer, 0, bytemuck::cast_slice(&[uniform]));

    let mut lights = loaded.placed_lights.clone();
    lights.extend(loaded.scene.nif_lights.iter().copied());
    let light_uniform = LightingUniform::from_cell_lighting_with_focus(
        loaded.cell_lighting.as_ref(),
        &lights,
        camera.eye_position(),
        Some(camera.target),
    );
    let lighting_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Lighting Buffer"),
        size: std::mem::size_of_val(&light_uniform) as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&lighting_buffer, 0, bytemuck::cast_slice(&[light_uniform]));

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Camera & Lighting Bind Group"),
        layout: &context.camera_bind_group_layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: lighting_buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&context.shadow_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(&context.shadow_sampler),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: context.shadow_light_buffer.as_entire_binding(),
            },
        ],
    });

    let depth_view = RenderContext::create_depth_texture(device, W, H);
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Measure Encoder"),
    });
    let dir_light_dir = Vec3::new(
        light_uniform.dir_light_dir[0],
        light_uniform.dir_light_dir[1],
        light_uniform.dir_light_dir[2],
    );
    loaded.scene.render_shadow(
        &mut encoder,
        context,
        queue,
        dir_light_dir,
        camera.target,
        2800.0,
    );
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Measure Main Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &chain.hdr_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(loaded.clear_color),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_bind_group(0, &bind_group, &[]);
        loaded
            .scene
            .render_with_camera_pos(&mut pass, context, Some(camera.eye_position()));
    }

    let out_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Measure Output"),
        size: wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let out_view = out_tex.create_view(&Default::default());
    chain.composite(device, &mut encoder, queue, &out_view, params);

    let padded_row = (W * 4).div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Measure Readback"),
        size: (padded_row * H) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &out_tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row),
                rows_per_image: Some(H),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("map channel").expect("map ok");
    let data = slice.get_mapped_range();
    let mut luma_sum = 0.0f64;
    let mut blown = 0u64;
    for y in 0..H as usize {
        let row = &data[y * padded_row as usize..y * padded_row as usize + (W * 4) as usize];
        for px in row.chunks_exact(4) {
            let (r, g, b) = (px[0] as f32, px[1] as f32, px[2] as f32);
            luma_sum += (0.299 * r + 0.587 * g + 0.114 * b) as f64 / 255.0;
            if r.max(g).max(b) >= 250.0 {
                blown += 1;
            }
        }
    }
    let n = (W * H) as f64;
    FrameStats {
        avg_luma: (luma_sum / n) as f32,
        blown_frac: blown as f32 / (W * H) as f32,
    }
}

#[test]
fn no_xcim_interior_resolves_to_default_in_production_load() {
    let Some(mut rig) = build_rig() else { return };

    // XCIM の無い実在内装セル (Fallout3.esm 実測で XCIM なし)
    let loaded = rig.load("VendorChestsCell");
    let primary = loaded.primary_cell.as_ref().expect("主セルがあること");
    assert_eq!(primary.edid, "VendorChestsCell");
    assert!(
        primary.image_space.is_none(),
        "前提: このセルは XCIM を持たない"
    );
    assert_eq!(
        loaded.image_space,
        Some(FormId(0x0000_0160)),
        "XCIM の無い内装は DefaultImageSpaceInterior へ解決されること"
    );
    let rec = rig
        .master
        .imgs_map
        .get(&FormId(0x0000_0160))
        .expect("既定レコードが実在すること");
    assert_eq!(rec.edid, "DefaultImageSpaceInterior");
    // 実測値の固定 (Fallout3.esm): saturation 1.5 / white 2.0 / tint 量 0
    assert_eq!(rec.fields[11], 1.5);
    assert_eq!(rec.fields[6], 2.0);
    assert_eq!(rec.tint().3, 0.0);

    // XCIM のあるセルでは XCIM が勝つ (Vault101d → VaultImageSpace01)
    let loaded = rig.load("Vault101d");
    assert_eq!(
        loaded.image_space,
        Some(FormId(0x0001_4B9F)),
        "XCIM (VaultImageSpace01) が既定より優先されること"
    );
}

#[test]
fn birth_room_luminance_before_after() {
    let Some(mut rig) = build_rig() else { return };
    let loaded = rig.load("Vault101d");
    let imgs = rig
        .master
        .imgs_map
        .get(&loaded.image_space.expect("解決済み"))
        .expect("IMGS 実在")
        .clone();
    assert_eq!(imgs.edid, "VaultImageSpace01");

    // 出産室: 遺伝子プロジェクター配置 (実測 -5382.16, -7282.92,
    // 7740.28) を注視点に、部屋の内側から見る。
    let target = Vec3::new(-5382.16, -7282.92, 7740.28);
    let eye = target + Vec3::new(60.0, 300.0, 55.0);
    let camera = camera_looking(eye, target);

    // 旧仕様: 基礎は同じレコードだが、露出は発明式の定常値
    // strength (DNAM[1] = 3.0) * 0.18 = 0.54 へ収束した状態。
    let mut before_state = ImageSpaceState::new();
    before_state.base = Some(imgs.clone());
    before_state.exposure = (imgs.fields[1] * 0.18).clamp(0.25, 2.5);
    let before_params = before_state.evaluate();
    let before = render_frame(&rig, &loaded, &camera, &before_params);

    // 現行仕様: 本番経路の状態 (基礎 = ローダ解決値、露出は 1.0 のまま
    // update を回しても動かない)。
    let mut after_state = ImageSpaceState::new();
    after_state.base = Some(imgs);
    for _ in 0..60 {
        after_state.update(1.0 / 60.0);
    }
    assert_eq!(after_state.exposure, 1.0);
    let after_params = after_state.evaluate();
    let after = render_frame(&rig, &loaded, &camera, &after_params);

    println!(
        "BIRTH ROOM (Vault101d, exposure only): before avg_luma={:.4} blown={:.4} | after avg_luma={:.4} blown={:.4}",
        before.avg_luma, before.blown_frac, after.avg_luma, after.blown_frac
    );
    assert!(after.avg_luma > 0.01 && after.avg_luma < 0.99, "描画が退化していないこと");
    assert!(after.blown_frac < 0.9, "全面白飛びでないこと");
    assert!(
        (after.avg_luma - before.avg_luma).abs() > 0.001,
        "露出仕様の変更が画素へ届いていること"
    );
}

#[test]
fn no_xcim_cell_luminance_before_after() {
    let Some(mut rig) = build_rig() else { return };
    // 測定対象は XCIM の無い実在内装セル KitMetro (0x0001BB6A、
    // Fallout3.esm 実測で XCIM なし、本ローダで可視メッシュ 460 件)。
    // Vault92 / Citadel 等は本ローダでは REFR 0 件で返り描画対象が
    // 無く、VendorChestsCell は配置光源 0 件で本エンジンでは真っ暗に
    // なるため測定対象から外した (解決そのものの検証は production
    // ロードのテストが担う)。
    let loaded = rig.load("KitMetro");
    assert_eq!(
        loaded.primary_cell.as_ref().map(|c| c.form_id),
        Some(FormId(0x0001_BB6A)),
        "前提: KitMetro 本体がロードされること"
    );
    // シーン境界はセルにより原点のままの場合があるため、可視
    // メッシュのワールド中心の重心と広がりから視点を決める。
    let centers: Vec<Vec3> = loaded
        .scene
        .meshes
        .iter()
        .filter(|m| m.is_visible)
        .map(|m| m.world_center)
        .collect();
    assert!(!centers.is_empty(), "可視メッシュがあること");
    let center =
        centers.iter().fold(Vec3::ZERO, |acc, c| acc + *c) / centers.len() as f32;
    // 広がりで拡縮すると視点が室外へ出て背面カリングで真っ黒になる
    // ため、重心から固定の近距離オフセットに置く (小部屋前提)。
    let radius = 60.0;
    let eye = center + Vec3::new(radius * 0.7, radius * 0.7, radius * 0.45);
    let camera = camera_looking(eye, center);

    // 旧仕様: 基礎なし → PostParams の恒等既定値 + 発明式の定常露出
    // (基礎なし時の仮定 strength 5.0 * 0.18 = 0.9)。
    let before_params = PostParams {
        exposure: 0.9,
        ..Default::default()
    };
    let before = render_frame(&rig, &loaded, &camera, &before_params);

    // 現行仕様: ローダが解決した DefaultImageSpaceInterior を基礎に、
    // 露出 1.0 で評価した本番パラメータ。
    let rec = rig
        .master
        .imgs_map
        .get(&loaded.image_space.expect("解決済み"))
        .expect("IMGS 実在")
        .clone();
    let mut after_state = ImageSpaceState::new();
    after_state.base = Some(rec);
    let after_params = after_state.evaluate();
    let after = render_frame(&rig, &loaded, &camera, &after_params);

    println!(
        "NO-XCIM CELL (KitMetro, fallback): before avg_luma={:.4} blown={:.4} | after avg_luma={:.4} blown={:.4}",
        before.avg_luma, before.blown_frac, after.avg_luma, after.blown_frac
    );
    assert!(after.avg_luma > 0.01 && after.avg_luma < 0.99, "描画が退化していないこと");
    assert!(after.blown_frac < 0.9, "全面白飛びでないこと");
    assert!(
        (after.avg_luma - before.avg_luma).abs() > 0.001
            || (after.blown_frac - before.blown_frac).abs() > 0.001,
        "フォールバックが画素へ届いていること"
    );
}
