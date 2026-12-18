//! レンダリング済みメニュー提示器 (SPECIAL ブック / RaceSex 顔領域)
//! の実データ検証。
//!
//! 実 BSA / 実 ESM を使い、本番の提示器をそのまま駆動して
//! 提示テクスチャを読み戻す:
//! - ブック: 開けること、ページ送り (選択変更) と値変更が
//!   描画へ反映されること。
//! - 顔領域: XML の RSM_Face_Grab 矩形が実測どおりであること、
//!   頭部が描かれること、種族変更が描画へ反映されること。
//!
//! GPU アダプタ / 実データが無い環境ではスキップする
//! (既存の実データテストと同じ方式)。

use std::collections::HashMap;
use std::path::Path;

use fo3_engine::chargen_points::SpecialDistribution;
use fo3_esm::master::EsmMasterContext;
use fo3_esm::reader::EsmReader;
use fo3_render::{RenderContext, TextBatch, UiRenderer};
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;

use crate::book_presenter::BookPresenter;
use crate::face_presenter::FacePresenter;

const DATA_DIR: &str = "/home/hatch/workspace/openfallout3/game-data";
const ESM_PATH: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm/Fallout3.esm";
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    vfs: VfsManager,
    ui: UiRenderer,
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
            label: Some("rendered-menu-test"),
            required_features: features,
            required_limits: wgpu::Limits::downlevel_defaults(),
            memory_hints: wgpu::MemoryHints::Performance,
        },
        None,
    ))
    .ok()?;
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba16Float);
    let ui = UiRenderer::new(&device, &queue, FORMAT);
    Some(Rig {
        device,
        queue,
        context,
        vfs,
        ui,
    })
}

fn readback(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
    let row_bytes = w * 4;
    let padded = row_bytes.div_ceil(256) * 256;
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("rendered-menu readback"),
        size: (padded * h) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("rendered-menu readback encoder"),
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

fn bright_fraction(pixels: &[u8]) -> f32 {
    let total = pixels.len() / 4;
    let mut n = 0usize;
    for p in pixels.chunks_exact(4) {
        let lum = (p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000;
        if lum > 80 {
            n += 1;
        }
    }
    n as f32 / total as f32
}

fn diff_fraction(a: &[u8], b: &[u8]) -> f32 {
    let total = a.len() / 4;
    let mut n = 0usize;
    for (pa, pb) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        if (0..3).any(|i| (pa[i] as i32 - pb[i] as i32).abs() > 8) {
            n += 1;
        }
    }
    n as f32 / total as f32
}

fn ascii_map(pixels: &[u8], w: u32, h: u32) -> String {
    let chars = " .:-=+*#%@";
    let (gw, gh) = (64usize, 24usize);
    let mut map = String::new();
    for gy in 0..gh {
        map.push('|');
        for gx in 0..gw {
            let x = (gx * w as usize / gw).min(w as usize - 1);
            let y = (gy * h as usize / gh).min(h as usize - 1);
            let i = (y * w as usize + x) * 4;
            let lum =
                (pixels[i] as u32 * 299 + pixels[i + 1] as u32 * 587 + pixels[i + 2] as u32 * 114)
                    / 1000;
            let idx = (lum as usize * (chars.len() - 1)) / 255;
            map.push(chars.chars().nth(idx).unwrap_or(' '));
        }
        map.push_str("|\n");
    }
    map
}

fn dist(values: [i32; 7], selected: usize, target_total: i32) -> SpecialDistribution {
    SpecialDistribution {
        values,
        target_total,
        selected,
        base_values: [5; 7],
        only_add: false,
    }
}


mod projector;

/// ブック提示: 開ける / ページ送りと値変更が描画へ反映される。
#[test]
fn special_book_presenter_renders_and_reacts() {
    let Some(mut rig) = build_rig() else { return };
    let mut presenter = BookPresenter::new();
    let (w, h) = (512u32, 384u32);
    let render = |presenter: &mut BookPresenter,
                  rig: &mut Rig,
                  d: &SpecialDistribution|
     -> Vec<u8> {
        let mut batch = TextBatch::default();
        let ok = presenter.render(
            d,
            &rig.device,
            &rig.queue,
            &rig.context,
            &mut rig.vfs,
            FORMAT,
            &mut rig.ui,
            &mut batch,
            w as f32,
            h as f32,
        );
        assert!(ok, "ブック提示が成功する");
        assert!(
            rig.ui.has_dynamic_texture(fo3_render::SPECIAL_BOOK_VIEW_KEY),
            "ビューテクスチャが UI へ登録される"
        );
        let tex = presenter.present_texture().expect("present texture");
        readback(&rig.device, &rig.queue, tex, w, h)
    };

    // S ページ (全値 5、残 5 点)。
    let a = render(&mut presenter, &mut rig, &dist([5; 7], 0, 40));
    let fa = bright_fraction(&a);
    println!("book S page bright={fa:.3}\n{}", ascii_map(&a, w, h));
    assert!(fa > 0.08, "ブックの見開きが描かれる (明部率 {fa:.3})");

    // C ページへ送り + 値を 9 へ: 葉姿勢と見開きが変わる。
    let mut v = [5; 7];
    v[3] = 9;
    let b = render(&mut presenter, &mut rig, &dist(v, 3, 44));
    let dab = diff_fraction(&a, &b);
    println!("book page-turn diff={dab:.3}\n{}", ascii_map(&b, w, h));
    assert!(dab > 0.01, "ページ送りで描画が変わる (差分率 {dab:.3})");

    // S ページへ戻り値だけ 7 へ: ディジット差し替えが描画へ出る。
    let mut v2 = [5; 7];
    v2[0] = 7;
    let c = render(&mut presenter, &mut rig, &dist(v2, 0, 42));
    let dac = diff_fraction(&a, &c);
    println!("book value-change diff={dac:.4}");
    assert!(dac > 0.0005, "値変更で描画が変わる (差分率 {dac:.4})");
}

/// 顔領域提示: 矩形の実測一致と頭部描画、種族変更の反映。
#[test]
fn racesex_face_presenter_renders_head() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {ESM_PATH}");
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let mut vm = ScriptVm::new();
    vm.initialize_from_master(&ctx);

    // XML 矩形の実測 (CHARGEN-TILES 実測と一致すること)。
    {
        let mut assets = crate::tile_assets::load_tile_assets(
            &mut rig.vfs,
            "menus/chargen/race_sex_menu.xml",
            HashMap::new(),
        )
        .expect("tile assets");
        let env = crate::tile_assets::eval_env(
            &assets.fonts,
            &assets.strings,
            &assets.palette,
            &assets.io,
            1280.0,
            720.0,
        );
        let rect = assets
            .menu
            .tile_box(&env, "RSM_Face_Grab")
            .expect("RSM_Face_Grab")
            .rect;
        println!("RSM_Face_Grab rect={rect:?}");
        assert_eq!(rect, [150.0, 50.0, 680.0, 620.0], "顔領域の実測矩形");
    }

    let mut presenter = FacePresenter::new();
    let render = |presenter: &mut FacePresenter,
                  rig: &mut Rig,
                  state: &fo3_engine::chargen_menu::race_sex_state::RaceSexState|
     -> Vec<u8> {
        let mut batch = TextBatch::default();
        let ok = presenter.render(
            state,
            &ctx,
            &rig.device,
            &rig.queue,
            &rig.context,
            &mut rig.vfs,
            FORMAT,
            &mut rig.ui,
            &mut batch,
            1280.0,
            720.0,
        );
        assert!(ok, "顔提示が成功する");
        let tex = presenter.present_texture().expect("present texture");
        readback(&rig.device, &rig.queue, tex, 680, 620)
    };
    let begin = |is_female: bool, race: fo3_esm::FormId| {
        let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
        st.begin_session(&ctx, is_female, race);
        st
    };

    let caucasian = fo3_esm::FormId(0x00000019);
    let a = render(&mut presenter, &mut rig, &begin(false, caucasian));
    let fa = bright_fraction(&a);
    println!("face Caucasian bright={fa:.3}\n{}", ascii_map(&a, 680, 620));
    assert!(fa > 0.03, "頭部が描かれる (明部率 {fa:.3})");

    // 性別変更で頭部が変わる (女性は頭部パーツが別実測)。
    let b = render(&mut presenter, &mut rig, &begin(true, caucasian));
    let dab = diff_fraction(&a, &b);
    println!("face sex-change diff={dab:.3}");
    assert!(dab > 0.005, "性別変更で描画が変わる (差分率 {dab:.3})");

    // 種族変更で頭部が変わる (種族基礎 FaceGen の合成が効く。
    // S-GUI-4 (b) の完全状態で初めて効く経路)。
    let african = fo3_esm::FormId(0x0000424A);
    let c = render(&mut presenter, &mut rig, &begin(false, african));
    let dac = diff_fraction(&a, &c);
    println!("face race-change diff={dac:.4}");
    assert!(dac > 0.0005, "種族変更で描画が変わる (差分率 {dac:.4})");

    // 形状スライダー (FGGS 16: 目 Small/Large) を +2.0 へ
    // 振ると頭部描画が変わる (差分書き戻しの実効確認)。
    let mut st = begin(false, caucasian);
    st.delta_shape[16] = 2.0;
    st.face_revision += 1;
    let d = render(&mut presenter, &mut rig, &st);
    let dad = diff_fraction(&a, &d);
    println!("face morph-change diff={dad:.4}");
    assert!(dad > 0.0005, "形状変更で描画が変わる (差分率 {dad:.4})");

    // 髪型変更でも描画が変わる (HNAM の部品差し替え)。
    let mut st = begin(false, caucasian);
    let choices = st.hair_style_choices();
    if choices.len() > 1 {
        st.hair = Some(choices[1].form_id);
        st.face_revision += 1;
        let e = render(&mut presenter, &mut rig, &st);
        let dae = diff_fraction(&a, &e);
        println!("face hair-change diff={dae:.4}");
        assert!(dae > 0.0005, "髪型変更で描画が変わる (差分率 {dae:.4})");
    }
}
