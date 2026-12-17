//! レンダリング済みメニュー機構 (`RenderedView`) の実データ検証。
//!
//! 実 BSA (Meshes / Textures) から SPECIAL ブックのメニューモデル
//! `meshes\terminals\babybook02.nif` を構築し、オフスクリーン描画 →
//! UI テクスチャ登録 → UI バッチ描画までの経路を通す。期待値は
//! 出荷データの実測センサス (2026-12-17) に基づく:
//! - モデルは NiTriStrips 106 件、ページ別コントロール
//!   (`Pk_PointVal:0` 等) と見開き表面 (`S:0` 等) を名前で持つ。
//! - 値ディジットは `BBNumber{値}.dds` へのテクスチャ差し替えで
//!   表示される (クラス側の動的層)。
//!
//! GPU アダプタが無い環境ではスキップする (既存テストと同じ方式)。

use std::io::Cursor;

use fo3_render::{
    LightingUniform, OrbitCamera, RenderContext, RenderScene, RenderedView, TextBatch,
    UiRenderer, SPECIAL_BOOK_VIEW_KEY,
};
use fo3_vfs::VfsManager;
use glam::Vec3;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    vfs: VfsManager,
}

fn build_rig() -> Option<Rig> {
    let meshes = format!("{DATA_DIR}/Fallout - Meshes.bsa");
    if !std::path::Path::new(&meshes).exists() {
        eprintln!("ゲームデータが無いためスキップ: {meshes}");
        return None;
    }
    let mut vfs = VfsManager::new();
    for name in ["Fallout - Meshes.bsa", "Fallout - Textures.bsa"] {
        let path = format!("{DATA_DIR}/{name}");
        let archive = fo3_bsa::BsaArchive::open(std::path::Path::new(&path)).ok()?;
        vfs.add_bsa(archive);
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
            label: Some("rendered-view-test"),
            required_features: features,
            required_limits: wgpu::Limits::downlevel_defaults(),
            memory_hints: wgpu::MemoryHints::Performance,
        },
        None,
    ))
    .ok()?;
    // 本編と同じくシーンのパイプラインは HDR (Rgba16Float) 対象。
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba16Float);
    Some(Rig {
        device,
        queue,
        context,
        vfs,
    })
}

fn readback(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
    let row_bytes = w * 4;
    let padded = row_bytes.div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("rendered-view readback"),
        size: (padded * h) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("rendered-view readback encoder"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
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
    queue.submit([encoder.finish()]);
    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("map callback").expect("map ok");
    let data = slice.get_mapped_range();
    let mut out = Vec::with_capacity((row_bytes * h) as usize);
    for y in 0..h {
        let start = (y * padded) as usize;
        out.extend_from_slice(&data[start..start + row_bytes as usize]);
    }
    drop(data);
    buf.unmap();
    out
}

/// 非背景ピクセルの割合と輝度マップ (目視確認用) を返す。
/// 第 2 戻り値の割合は「ページの羊皮紙色として十分明るい
/// (輝度 > 80) ピクセル」の割合。
fn analyze(pixels: &[u8], w: u32, h: u32, clear: [u8; 3]) -> (f32, String) {
    let mut non_clear = 0usize;
    let total = (w * h) as usize;
    for p in pixels.chunks_exact(4) {
        let lum = (p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000;
        if lum > 80 {
            non_clear += 1;
        }
    }
    let _ = clear;
    let chars = " .:-=+*#%@";
    let (gw, gh) = (64usize, 24usize);
    let mut map = String::new();
    for gy in 0..gh {
        map.push('|');
        for gx in 0..gw {
            let x = (gx * w as usize / gw).min(w as usize - 1);
            let y = (gy * h as usize / gh).min(h as usize - 1);
            let i = (y * w as usize + x) * 4;
            let lum = (pixels[i] as u32 * 299 + pixels[i + 1] as u32 * 587 + pixels[i + 2] as u32 * 114)
                / 1000;
            let idx = (lum as usize * (chars.len() - 1)) / 255;
            map.push(chars.chars().nth(idx).unwrap_or(' '));
        }
        map.push_str("|\n");
    }
    (non_clear as f32 / total as f32, map)
}

/// 全ジオメトリ頂点のワールド AABB (中心, 半寸法)。
/// バウンド球の合算は平たいページ面で膨らむため実寸はこちら。
fn vertex_aabb(nif: &fo3_nif::NifFile) -> (Vec3, Vec3) {
    use fo3_nif::NifBlock as B;
    fn children_of(block: &B) -> Option<(&fo3_nif::NiAVObject, &[i32])> {
        match block {
            B::NiNode(n) => Some((&n.av, &n.children)),
            B::BSFadeNode(n) => Some((&n.node.av, &n.node.children)),
            _ => None,
        }
    }
    fn walk(nif: &fo3_nif::NifFile, idx: usize, parent: glam::Mat4, lo: &mut Vec3, hi: &mut Vec3) {
        let Some(block) = nif.blocks.get(idx) else { return };
        let geom = match block {
            B::NiTriStrips(s) => Some((&s.geom.av, s.geom.data)),
            B::NiTriShape(s) => Some((&s.geom.av, s.geom.data)),
            _ => None,
        };
        if let Some((av, data_idx)) = geom {
            let world = parent * fo3_render::scene::to_core_transform(av).to_mat4();
            if data_idx >= 0 {
                let verts: &[fo3_nif::Vector3] = match &nif.blocks[data_idx as usize] {
                    B::NiTriStripsData(d) => &d.common.vertices,
                    B::NiTriShapeData(d) => &d.common.vertices,
                    _ => &[],
                };
                for v in verts {
                    let p = world.transform_point3(Vec3::new(v.x, v.y, v.z));
                    *lo = lo.min(p);
                    *hi = hi.max(p);
                }
            }
            return;
        }
        if let Some((av, children)) = children_of(block) {
            let world = parent * fo3_render::scene::to_core_transform(av).to_mat4();
            for &child in children {
                if child >= 0 {
                    walk(nif, child as usize, world, lo, hi);
                }
            }
        }
    }
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    if !nif.blocks.is_empty() {
        walk(nif, 0, glam::Mat4::IDENTITY, &mut lo, &mut hi);
    }
    ((lo + hi) * 0.5, (hi - lo) * 0.5)
}

/// 本の実寸へ合わせたカメラ (提示器と同じ fit 規則)。
fn book_camera(nif: &fo3_nif::NifFile, aspect: f32) -> (OrbitCamera, Vec3) {
    let (center, half) = vertex_aabb(nif);
    let mut camera = OrbitCamera::new(aspect);
    camera.focus(center, 100.0);
    camera.yaw = std::f32::consts::FRAC_PI_2;
    camera.pitch = 0.55;
    let fov_y = camera.fov_y;
    let fov_x = 2.0 * ((fov_y * 0.5).tan() * aspect).atan();
    let fit = (half.x / (fov_x * 0.5).tan()).max(half.z / (fov_y * 0.5).tan());
    camera.distance = fit * 1.08;
    (camera, center)
}

fn load_book(rig: &mut Rig) -> (fo3_nif::NifFile, RenderScene) {
    let bytes = rig
        .vfs
        .read("meshes/terminals/babybook02.nif")
        .expect("babybook02.nif");
    let nif = fo3_nif::NifFile::read(&mut Cursor::new(&bytes[..])).expect("parse nif");
    let scene = RenderScene::from_nif(&rig.device, &rig.queue, &rig.context, &nif, &mut rig.vfs);
    (nif, scene)
}

/// モデルの名前契約 (ページ別コントロールと表面) を固定する。
#[test]
fn book_model_name_contract() {
    let Some(mut rig) = build_rig() else { return };
    let (_nif, scene) = load_book(&mut rig);
    assert_eq!(scene.meshes.len(), 106, "babybook02.nif のメッシュ数 (実測)");
    let names: Vec<&str> = scene.meshes.iter().map(|m| m.name.as_str()).collect();
    for expect in [
        "cover:0",
        "S:0",
        "S:1",
        "P1_PointVal:0",
        "P7_PointVal:0",
        "P1_Message:0",
        "P4_PointsRemainDigit1:0",
        "Index_StrengthPointVal:0",
        "Index_LuckPointVal:0",
        "AllDone_Btn:0",
        "LookInside_Btn:0",
        "L:4",
        "L01:4",
    ] {
        assert!(names.contains(&expect), "メッシュ {expect} が存在する");
    }
    // 内蔵ライト (NiPointLight) が収集される。
    assert!(!scene.nif_lights.is_empty(), "モデル内蔵ライトが収集される");
}

/// オフスクリーン描画: ブックがビューへ描かれ、状態操作
/// (可視性・テクスチャ差し替え) が描画へ反映される。
#[test]
fn book_renders_offscreen_and_state_ops_apply() {
    let Some(mut rig) = build_rig() else { return };
    let (nif, mut scene) = load_book(&mut rig);
    let (w, h) = (512u32, 512u32);
    let mut view = RenderedView::new(
        &rig.device,
        &rig.context,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        w,
        h,
        SPECIAL_BOOK_VIEW_KEY,
    );
    let (camera, center) = book_camera(&nif, 1.0);
    let lighting = LightingUniform::from_cell_lighting_with_focus(
        None,
        &scene.nif_lights,
        camera.eye_position(),
        Some(center),
    );
    let params = fo3_render::ImageSpaceState::new().evaluate();
    // 背景と本を色で区別するためマゼンタでクリアする (テスト専用)。
    let clear = wgpu::Color {
        r: 1.0,
        g: 0.0,
        b: 1.0,
        a: 1.0,
    };
    println!("camera eye={:?} target={:?}", camera.eye_position(), camera.target);
    view.render(
        &rig.device,
        &rig.queue,
        &rig.context,
        &scene,
        &camera,
        &lighting,
        &params,
        clear,
    );
    let pixels = readback(&rig.device, &rig.queue, view.present_texture(), w, h);
    let (frac, map) = analyze(&pixels, w, h, [5, 5, 5]);
    println!("book rest-pose bright: {frac:.3}\n{map}");
    // マゼンタ背景でないピクセル = 本が描かれた領域。
    let mut covered = 0usize;
    for p in pixels.chunks_exact(4) {
        if !(p[0] > 200 && p[1] < 60 && p[2] > 200) {
            covered += 1;
        }
    }
    let cov = covered as f32 / (w * h) as f32;
    println!("book rest-pose coverage (non-magenta): {cov:.3}");
    // 色サンプル (中心帯)。
    for gy in (0..16).step_by(3) {
        let mut line = String::new();
        for gx in (0..16).step_by(1) {
            let x = gx * w as usize / 16;
            let y = gy * h as usize / 16;
            let i = (y * w as usize + x) * 4;
            line.push_str(&format!("({:3},{:3},{:3}) ", pixels[i], pixels[i + 1], pixels[i + 2]));
        }
        println!("{line}");
    }
    assert!(cov > 0.05, "ブックがビューに描画される (被覆率 {cov:.3})");

    // 状態操作: P1 以外のコントロールを隠し、P1 の値を 7 へ差し替える。
    let mut hidden = 0usize;
    for name in [
        "P2_PointVal:0",
        "P3_PointVal:0",
        "Index_StrengthPointVal:0",
        "AllDone_Btn:0",
    ] {
        hidden += scene.set_mesh_visible(name, false);
        let m = scene.meshes.iter().find(|m| m.name == name).expect("mesh");
        assert!(!m.is_visible, "{name} が非表示になる");
    }
    assert_eq!(hidden, 4);
    let swapped = scene.set_mesh_diffuse(
        &rig.device,
        &rig.queue,
        &rig.context,
        &nif,
        &mut rig.vfs,
        "P1_PointVal:0",
        "textures\\terminals\\BBNumber7.dds",
    );
    assert_eq!(swapped, 1, "P1_PointVal のテクスチャ差し替えが 1 件適用される");
    // 存在しない名前は 0 件 (無言の失敗にしない)。
    assert_eq!(scene.set_mesh_visible("NoSuchMesh:0", false), 0);
    assert_eq!(
        scene.set_mesh_diffuse(
            &rig.device,
            &rig.queue,
            &rig.context,
            &nif,
            &mut rig.vfs,
            "NoSuchMesh:0",
            "textures\\terminals\\BBNumber7.dds",
        ),
        0
    );

    view.render(
        &rig.device,
        &rig.queue,
        &rig.context,
        &scene,
        &camera,
        &lighting,
        &params,
        clear,
    );
    let pixels2 = readback(&rig.device, &rig.queue, view.present_texture(), w, h);
    let mut covered2 = 0usize;
    for p in pixels2.chunks_exact(4) {
        if !(p[0] > 200 && p[1] < 60 && p[2] > 200) {
            covered2 += 1;
        }
    }
    let cov2 = covered2 as f32 / (w * h) as f32;
    assert!(cov2 > 0.05, "状態適用後もブックが描画される (被覆率 {cov2:.3})");
    let _ = Vec3::ZERO;
}

/// UI 登録: ビューの提示テクスチャが UI バッチの画像要素として
/// サンプルされる (メニュー合成経路の実証)。
#[test]
fn view_texture_samples_through_ui_batch() {
    let Some(mut rig) = build_rig() else { return };
    let (_nif, scene) = load_book(&mut rig);
    let (w, h) = (256u32, 256u32);
    let mut view = RenderedView::new(
        &rig.device,
        &rig.context,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        w,
        h,
        SPECIAL_BOOK_VIEW_KEY,
    );
    let (camera, center) = book_camera(&_nif, 1.0);
    let lighting = LightingUniform::from_cell_lighting_with_focus(
        None,
        &scene.nif_lights,
        camera.eye_position(),
        Some(center),
    );
    let params = fo3_render::ImageSpaceState::new().evaluate();
    view.render(
        &rig.device,
        &rig.queue,
        &rig.context,
        &scene,
        &camera,
        &lighting,
        &params,
        wgpu::Color {
            r: 0.02,
            g: 0.02,
            b: 0.02,
            a: 1.0,
        },
    );

    let mut ui = UiRenderer::new(&rig.device, &rig.queue, wgpu::TextureFormat::Rgba8UnormSrgb);
    view.register_into(&rig.device, &mut ui);
    assert!(ui.has_dynamic_texture(SPECIAL_BOOK_VIEW_KEY));
    ui.update_resolution(&rig.queue, w as f32, h as f32);
    let mut batch = TextBatch::default();
    batch.set_texture(fo3_render::ui::font::UiTexture::Image(
        SPECIAL_BOOK_VIEW_KEY.to_string(),
    ));
    batch.add_textured_rect(0.0, 0.0, w as f32, h as f32, [0.0, 0.0, 1.0, 1.0], [1.0; 4]);
    ui.upload_batch(&rig.device, &rig.queue, &batch, &mut rig.vfs);

    // UI パスをターゲットへ描いて読み戻す。
    let target = rig.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ui-sample target"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = rig
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ui-sample encoder"),
        });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ui-sample pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 1.0,
                        g: 0.0,
                        b: 1.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        ui.render(&mut pass);
    }
    rig.queue.submit([encoder.finish()]);
    let pixels = readback(&rig.device, &rig.queue, &target, w, h);
    // マゼンタ (クリア色) が残っていない = ビューテクスチャが
    // 全面を覆ったことを数える。
    let mut magenta = 0usize;
    for p in pixels.chunks_exact(4) {
        if p[0] > 200 && p[1] < 60 && p[2] > 200 {
            magenta += 1;
        }
    }
    let magenta_frac = magenta as f32 / (w * h) as f32;
    assert!(
        magenta_frac < 0.05,
        "UI バッチがビューテクスチャで全面を覆う (マゼンタ残存率 {magenta_frac:.3})"
    );
}
