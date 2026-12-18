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
use fo3_render::{RenderContext, RenderScene, TextBatch, UiRenderer};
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

/// 顔チェック用: 本番 FacePresenter の描画を PPM で保存する
/// (目視検証専用ハーネス、FACE-RENDER レーン)。
/// 環境変数 FACE_CHECK_TAG でファイル名接頭辞を切り替える
/// (before / after 等)。
#[test]
fn face_check_dump_images() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {ESM_PATH}");
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");

    let tag = std::env::var("FACE_CHECK_TAG").unwrap_or_else(|_| "before".to_string());
    let dir = "/home/hatch/workspace/openfallout3/face-check";
    std::fs::create_dir_all(dir).expect("face-check dir");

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
    let save = |name: &str, px: &[u8]| {
        let mut out = format!("P6\n680 620\n255\n").into_bytes();
        for p in px.chunks_exact(4) {
            out.extend_from_slice(&p[0..3]);
        }
        let path = format!("{dir}/{tag}-{name}.ppm");
        std::fs::write(&path, out).expect("write ppm");
        println!("saved {path}");
    };
    let begin = |is_female: bool| {
        let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
        st.begin_session(&ctx, is_female, fo3_esm::FormId(0x00000019));
        st
    };

    let male = begin(false);
    println!(
        "male: head_parts={:?} hair={:?} eye={:?} hair_color={:?}",
        male.head_parts,
        male.hair_choice().map(|h| h.form_id),
        male.eye_choice().map(|e| e.form_id),
        male.hair_color
    );
    let px = render(&mut presenter, &mut rig, &male);
    save("male", &px);

    let female = begin(true);
    println!(
        "female: head_parts={:?} hair={:?} eye={:?}",
        female.head_parts,
        female.hair_choice().map(|h| h.form_id),
        female.eye_choice().map(|e| e.form_id)
    );
    let px = render(&mut presenter, &mut rig, &female);
    save("female", &px);
}

/// 顔センサス: NPC 走査 + パーツ NIF のジオメトリ/テクスチャ/
/// アルファ/シェーダ実測ダンプ (FACE-RENDER レーン)。
#[test]
fn face_census_dump() {
    use fo3_nif::{NifBlock, NifFile};
    use fo3_render::scene::mesh::{find_alpha_property, find_texture_paths};
    use std::io::Cursor;

    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = "/home/hatch/workspace/openfallout3/face-check";
    std::fs::create_dir_all(dir).expect("dir");

    // RaceSex XML の生テキストを保存 (背景要素の確認用)。
    if let Ok(xml) = rig.vfs.read("menus\\chargen\\race_sex_menu.xml") {
        std::fs::write(format!("{dir}/race_sex_menu.xml"), &xml).expect("xml");
        println!("race_sex_menu.xml saved ({} bytes)", xml.len());
    }

    // Dad 系 NPC の走査。
    for (fid, npc) in ctx.npc_map.iter() {
        if npc.edid.to_ascii_lowercase().contains("dad") {
            let hair_model = npc
                .hair
                .and_then(|h| ctx.hair_map.get(&h))
                .map(|h| h.model.clone());
            println!(
                "NPC {fid:?} edid={} race={:?} female={} hair={:?} model={:?} head_parts={:?} eyes={:?} hair_color={:?}",
                npc.edid, npc.race, npc.is_female, npc.hair, hair_model, npc.head_parts, npc.eyes, npc.hair_color
            );
        }
    }
    // プレイヤー NPC。
    if let Some(npc) = ctx.npc_map.get(&fo3_esm::FormId(0x00000007)) {
        let hair_model = npc
            .hair
            .and_then(|h| ctx.hair_map.get(&h))
            .map(|h| h.model.clone());
        println!(
            "NPC player edid={} race={:?} female={} hair={:?} model={:?} head_parts={:?} eyes={:?}",
            npc.edid, npc.race, npc.is_female, npc.hair, hair_model, npc.head_parts, npc.eyes
        );
    }
    // EYES 0x00004253 の ICON。
    if let Some(e) = ctx.eyes_map.get(&fo3_esm::FormId(0x00004253)) {
        println!("EYES 0x00004253 icon={:?}", e.icon);
    }

    let dump_nif = |vfs: &mut VfsManager, path: &str| {
        let Ok(bytes) = vfs.read(path) else {
            println!("NIF {path}: READ FAILED");
            return;
        };
        let Ok(nif) = NifFile::read(&mut Cursor::new(&bytes[..])) else {
            println!("NIF {path}: PARSE FAILED");
            return;
        };
        println!("NIF {path}: {} blocks", nif.blocks.len());
        for block in &nif.blocks {
            let geom = match block {
                NifBlock::NiTriShape(s) => &s.geom,
                NifBlock::NiTriStrips(s) => &s.geom,
                _ => continue,
            };
            let name = nif
                .get_string(geom.av.net.name_index)
                .unwrap_or("")
                .to_string();
            let (diff, norm, glow) = find_texture_paths(&geom.av.properties, &nif);
            let alpha = find_alpha_property(&geom.av.properties, &nif)
                .map(|a| format!("flags=0x{:04x} thr={}", a.flags, a.threshold))
                .unwrap_or_else(|| "none".to_string());
            let mut shader = String::new();
            for &pi in &geom.av.properties {
                if pi >= 0 && (pi as usize) < nif.blocks.len() {
                    if let NifBlock::BSShaderPPLightingProperty(sp) = &nif.blocks[pi as usize] {
                        shader = format!(
                            "PPLighting type={} f1=0x{:08x} f2=0x{:08x}",
                            sp.shader_type, sp.shader_flags, sp.shader_flags2
                        );
                    }
                    if let NifBlock::BSShaderNoLightingProperty(sp) = &nif.blocks[pi as usize] {
                        shader = format!("NoLighting file={}", sp.file_name);
                    }
                }
            }
            println!(
                "  geom '{name}' skin={} diff={diff:?} norm={norm:?} glow={glow:?} alpha=[{alpha}] shader=[{shader}]",
                geom.skin_instance
            );
        }
    };

    // Caucasian 男女の頭部パーツ。
    let cauc = ctx
        .race_map
        .get(&fo3_esm::FormId(0x00000019))
        .expect("caucasian");
    for female in [false, true] {
        for p in fo3_engine::types::race_head_part_models(cauc, female) {
            dump_nif(&mut rig.vfs, &p);
        }
    }
    // 髪 0x00014B90 と眉 0x000B5BEA。
    if let Some(h) = ctx.hair_map.get(&fo3_esm::FormId(0x00014B90)) {
        println!("HAIR 0x00014B90 edid={} model={}", h.edid, h.model);
        dump_nif(&mut rig.vfs, &format!("meshes\\{}", h.model));
    }
    if let Some(hp) = ctx.head_part_map.get(&fo3_esm::FormId(0x000B5BEA)) {
        println!("HDPT 0x000B5BEA edid={} model={:?}", hp.edid, hp.model);
        if let Some(m) = &hp.model {
            dump_nif(&mut rig.vfs, &format!("meshes\\{m}"));
        }
    }
}

/// プロジェクター提示の再現ダンプ: 殻と同じ呼び出し順で
/// 720p / 1080p 両方の装置画像とメニューテクスチャを保存する
/// (FACE-RENDER レーン)。
#[test]
fn projector_check_dump_images() {
    use crate::face_presenter::ProjectorPresenter;
    use crate::racesex_presenter::RaceSexPresenter;

    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = "/home/hatch/workspace/openfallout3/face-check";
    std::fs::create_dir_all(dir).expect("dir");

    let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
    st.begin_session(&ctx, false, fo3_esm::FormId(0x00000019));

    let save = |name: &str, px: &[u8], w: u32, h: u32| {
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        for p in px.chunks_exact(4) {
            out.extend_from_slice(&p[0..3]);
        }
        let path = format!("{dir}/{name}.ppm");
        std::fs::write(&path, out).expect("write ppm");
        println!("saved {path}");
    };

    for (w, h) in [(1280u32, 720u32), (1920u32, 1080u32)] {
        let mut tiles = RaceSexPresenter::new();
        let mut projector = ProjectorPresenter::new();
        let mut menu_batch = TextBatch::default();
        assert!(
            tiles.render(&st, &mut menu_batch, &mut rig.vfs, w as f32, h as f32),
            "タイル提示"
        );
        let mut screen_batch = TextBatch::default();
        let ok = projector.render(
            &st,
            &ctx,
            &rig.device,
            &rig.queue,
            &rig.context,
            &mut rig.vfs,
            FORMAT,
            &mut rig.ui,
            &mut menu_batch,
            &mut screen_batch,
            w as f32,
            h as f32,
        );
        println!("projector {w}x{h}: ok={ok}");
        if let Some(dev) = projector.present_texture() {
            let px = readback(&rig.device, &rig.queue, dev, w, h);
            save(&format!("proj-{w}x{h}-device"), &px, w, h);
        }
        if let Some(menu) = projector.menu_texture() {
            let (cw, ch) = (
                crate::face_presenter::MENU_CANVAS_W as u32,
                crate::face_presenter::MENU_CANVAS_H as u32,
            );
            let px = readback(&rig.device, &rig.queue, menu, cw, ch);
            save(&format!("proj-{w}x{h}-menu"), &px, cw, ch);
        }
    }
}

/// NIF ブロック全列挙 (プロパティの付着位置確認用、FACE-RENDER)。
#[test]
fn nif_block_dump() {
    use fo3_nif::{NifBlock, NifFile};
    use std::io::Cursor;

    let Some(mut rig) = build_rig() else { return };
    let dump = |vfs: &mut VfsManager, path: &str| {
        let Ok(bytes) = vfs.read(path) else {
            println!("NIF {path}: READ FAILED");
            return;
        };
        let Ok(nif) = NifFile::read(&mut Cursor::new(&bytes[..])) else {
            println!("NIF {path}: PARSE FAILED");
            return;
        };
        println!("=== {path}");
        for (i, block) in nif.blocks.iter().enumerate() {
            let desc = match block {
                NifBlock::NiNode(n) => format!(
                    "NiNode name={:?} props={:?} children={:?}",
                    nif.get_string(n.av.net.name_index).unwrap_or(""),
                    n.av.properties,
                    n.children
                ),
                NifBlock::NiTriShape(s) => format!(
                    "NiTriShape name={:?} props={:?} skin={}",
                    nif.get_string(s.geom.av.net.name_index).unwrap_or(""),
                    s.geom.av.properties,
                    s.geom.skin_instance
                ),
                NifBlock::NiTriStrips(s) => format!(
                    "NiTriStrips name={:?} props={:?} skin={}",
                    nif.get_string(s.geom.av.net.name_index).unwrap_or(""),
                    s.geom.av.properties,
                    s.geom.skin_instance
                ),
                NifBlock::NiAlphaProperty(a) => {
                    format!("NiAlphaProperty flags=0x{:04x} thr={}", a.flags, a.threshold)
                }
                NifBlock::NiMaterialProperty(m) => format!(
                    "NiMaterialProperty name={:?} alpha={} emissive={:?}",
                    nif.get_string(m.net.name_index).unwrap_or(""),
                    m.alpha,
                    m.emissive_color
                ),
                NifBlock::BSShaderPPLightingProperty(sp) => format!(
                    "BSShaderPPLighting type={} f=0x{:08x} f2=0x{:08x} texset={}",
                    sp.shader_type, sp.shader_flags, sp.shader_flags2, sp.texture_set
                ),
                NifBlock::NiTexturingProperty(tp) => format!(
                    "NiTexturingProperty base={:?}",
                    tp.base_texture.as_ref().map(|d| d.source)
                ),
                NifBlock::NiSourceTexture(st) => format!(
                    "NiSourceTexture file={:?}",
                    nif.get_string(st.file_name_index).unwrap_or("")
                ),
                NifBlock::BSShaderTextureSet(ts) => {
                    format!("BSShaderTextureSet textures={:?}", ts.textures)
                }
                other => format!("{other:?}").chars().take(60).collect::<String>(),
            };
            println!("  [{i}] {desc}");
        }
    };
    for p in [
        "meshes\\Characters\\Hair\\EyebrowM.NIF",
        "meshes\\Characters\\Hair\\HairDefaultFacegen.NIF",
        "meshes\\Characters\\Hair\\HairWavy.NIF",
        "meshes\\Characters\\Head\\EyeLeftHuman.NIF",
    ] {
        dump(&mut rig.vfs, p);
    }
}

/// テクスチャのアルファ実測: 髪・眉テクスチャを本番デコーダで
/// 展開し、アルファ統計と PNG を保存する (FACE-RENDER)。
#[test]
fn texture_alpha_dump() {
    let Some(mut rig) = build_rig() else { return };
    let dir = "/home/hatch/workspace/openfallout3/face-check";
    std::fs::create_dir_all(dir).expect("dir");
    for path in [
        "textures\\characters\\hair\\Hair.dds",
        "textures\\characters\\hair\\HairWavy.dds",
        "textures\\characters\\hair\\Eyebrow.dds",
        "textures\\characters\\eyes\\EyeDefault.dds",
        "textures\\characters\\eyes\\EyeBlue.dds",
    ] {
        let Ok(bytes) = rig.vfs.read(path) else {
            println!("TEX {path}: READ FAILED");
            continue;
        };
        match fo3_render::decode_dds_to_rgba8(&bytes) {
            Ok((w, h, rgba)) => {
                let n = (w * h) as usize;
                let mut amin = 255u8;
                let mut amax = 0u8;
                let mut sum = 0u64;
                let mut low = 0usize;
                for px in rgba.chunks_exact(4) {
                    let a = px[3];
                    amin = amin.min(a);
                    amax = amax.max(a);
                    sum += a as u64;
                    if a < 128 {
                        low += 1;
                    }
                }
                println!(
                    "TEX {path}: {w}x{h} alpha min={amin} max={amax} mean={:.1} frac<128={:.3}",
                    sum as f64 / n as f64,
                    low as f64 / n as f64
                );
                // RGB をそのまま、別途アルファをグレースケールで保存。
                let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                let mut outa = format!("P6\n{w} {h}\n255\n").into_bytes();
                for px in rgba.chunks_exact(4) {
                    out.extend_from_slice(&px[0..3]);
                    outa.extend_from_slice(&[px[3], px[3], px[3]]);
                }
                let base = path
                    .rsplit('\\')
                    .next()
                    .unwrap_or(path)
                    .replace(".dds", "")
                    .replace(".DDS", "");
                std::fs::write(format!("{dir}/tex-{base}-rgb.ppm"), out).expect("rgb");
                std::fs::write(format!("{dir}/tex-{base}-alpha.ppm"), outa).expect("alpha");
            }
            Err(e) => println!("TEX {path}: DECODE FAILED {e:?}"),
        }
    }
}

/// 装置 NIF の各ジオメトリの頂点範囲と UV 範囲を実測する
/// (Screen / Glare がテクスチャのどの矩形を表示するかの確定用)。
#[test]
fn device_uv_dump() {
    use fo3_nif::{NifBlock, NifFile};
    use std::io::Cursor;

    let Some(mut rig) = build_rig() else { return };
    let bytes = rig
        .vfs
        .read("meshes\\terminals\\racesexinterface01.nif")
        .expect("device nif");
    let nif = NifFile::read(&mut Cursor::new(&bytes[..])).expect("parse");

    fn apply(m: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
        [
            m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
            m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
            m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
        ]
    }
    fn walk(
        nif: &fo3_nif::NifFile,
        idx: usize,
        t: [f32; 3],
        r: [[f32; 3]; 3],
        s: f32,
    ) {
        let Some(block) = nif.blocks.get(idx) else { return };
        let (av, children) = match block {
            NifBlock::NiNode(n) => (&n.av, n.children.clone()),
            NifBlock::BSFadeNode(n) => (&n.node.av, n.node.children.clone()),
            NifBlock::NiTriShape(g) => (&g.geom.av, Vec::new()),
            NifBlock::NiTriStrips(g) => (&g.geom.av, Vec::new()),
            _ => return,
        };
        let name = nif.get_string(av.net.name_index).unwrap_or("").to_string();
        let lrot = av.rotation.m;
        let lt = [av.translation.x * s, av.translation.y * s, av.translation.z * s];
        let rp = apply(&r, lt);
        let wt = [t[0] + rp[0], t[1] + rp[1], t[2] + rp[2]];
        let mut wr = [[0.0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                wr[i][j] =
                    r[i][0] * lrot[0][j] + r[i][1] * lrot[1][j] + r[i][2] * lrot[2][j];
            }
        }
        let ws = s * av.scale;
        let data_idx = match block {
            NifBlock::NiTriShape(g) => g.geom.data,
            NifBlock::NiTriStrips(g) => g.geom.data,
            _ => -1,
        };
        if data_idx >= 0 {
            let common = match nif.blocks.get(data_idx as usize) {
                Some(NifBlock::NiTriShapeData(d)) => Some(&d.common),
                Some(NifBlock::NiTriStripsData(d)) => Some(&d.common),
                _ => None,
            };
            if let Some(common) = common {
                let mut mn = [f32::MAX; 3];
                let mut mx = [f32::MIN; 3];
                for v in &common.vertices {
                    let q = apply(&wr, [v.x * ws, v.y * ws, v.z * ws]);
                    for k in 0..3 {
                        mn[k] = mn[k].min(wt[k] + q[k]);
                        mx[k] = mx[k].max(wt[k] + q[k]);
                    }
                }
                let (mut umn, mut umx, mut vmn, mut vmx) =
                    (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
                if let Some(uvs) = common.uv_sets.first() {
                    for uv in uvs {
                        umn = umn.min(uv.u);
                        umx = umx.max(uv.u);
                        vmn = vmn.min(uv.v);
                        vmx = vmx.max(uv.v);
                    }
                }
                println!(
                    "GEO {name}: pos x[{:.2},{:.2}] y[{:.2},{:.2}] z[{:.2},{:.2}] uv u[{:.3},{:.3}] v[{:.3},{:.3}]",
                    mn[0], mx[0], mn[1], mx[1], mn[2], mx[2], umn, umx, vmn, vmx
                );
            }
        }
        for c in children {
            if c >= 0 {
                walk(nif, c as usize, wt, wr, ws);
            }
        }
    }
    println!("ROOT: {:?}", nif.blocks.first().map(|b| format!("{b:?}").chars().take(80).collect::<String>()));
    println!("NBLOCKS: {}", nif.blocks.len());
    let ident = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    walk(&nif, 0, [0.0, 0.0, 0.0], ident, 1.0);
}

/// 頭部シーンのメッシュ分類ダンプ: 髪・眉メッシュが
/// is_transparent として分類されているかを実測する (FACE-RENDER)。
#[test]
fn head_mesh_classification_dump() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let mut presenter = FacePresenter::new();
    let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
    st.begin_session(&ctx, false, fo3_esm::FormId(0x00000019));
    let mut batch = TextBatch::default();
    let ok = presenter.render(
        &st,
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
    println!("render ok={ok}");
    for (name, transparent, visible, blend) in presenter.debug_mesh_flags() {
        println!("MESH {name}: transparent={transparent} visible={visible} blend={blend:?}");
    }
    for (name, center, radius) in presenter.debug_mesh_bounds() {
        println!("BOUND {name}: center={center:?} radius={radius:.2}");
    }
    let (worlds, skins, rigids) = presenter.debug_base_worlds();
    for (name, t) in &worlds {
        println!("BASEW {name}: t={t:?}");
    }
    println!("SKINS: {skins:?} RIGIDS: {rigids:?}");
}

/// 眉テクスチャ3スロット (diffuse/normal/glow) の RGB を保存する。
#[test]
fn eyebrow_slots_dump() {
    let Some(mut rig) = build_rig() else { return };
    let dir = "/home/hatch/workspace/openfallout3/face-check";
    for path in [
        "textures\\characters\\hair\\Eyebrow_n.dds",
        "textures\\characters\\hair\\Eyebrow_hl.dds",
        "textures\\characters\\hair\\Hair_n.dds",
        "textures\\characters\\hair\\Hair_hl.dds",
    ] {
        let Ok(bytes) = rig.vfs.read(path) else {
            println!("SLOT {path}: READ FAILED");
            continue;
        };
        match fo3_render::decode_dds_to_rgba8(&bytes) {
            Ok((w, h, rgba)) => {
                let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                for px in rgba.chunks_exact(4) {
                    out.extend_from_slice(&px[0..3]);
                }
                let base = path
                    .rsplit('\\')
                    .next()
                    .unwrap_or(path)
                    .replace(".dds", "");
                let p = format!("{dir}/tex-{base}-rgb.ppm");
                std::fs::write(&p, out).expect("write");
                println!("SLOT {path}: saved {p}");
            }
            Err(e) => println!("SLOT {path}: DECODE FAILED {e:?}"),
        }
    }
}

/// 単独パーツ描画: 眉だけ / 髪だけを表示して保存する
/// (どのテクスチャが実際にサンプルされているかの切り分け用)。
#[test]
fn single_part_dump() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = "/home/hatch/workspace/openfallout3/face-check";
    let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
    st.begin_session(&ctx, false, fo3_esm::FormId(0x00000019));
    for keep in ["Eyebrow", "NoHat", "Eye"] {
        let mut presenter = FacePresenter::new();
        let mut batch = TextBatch::default();
        let ok = presenter.render(
            &st, &ctx, &rig.device, &rig.queue, &rig.context, &mut rig.vfs, FORMAT,
            &mut rig.ui, &mut batch, 1280.0, 720.0,
        );
        assert!(ok);
        presenter.debug_show_only(keep);
        let mut batch2 = TextBatch::default();
        let ok2 = presenter.render(
            &st, &ctx, &rig.device, &rig.queue, &rig.context, &mut rig.vfs, FORMAT,
            &mut rig.ui, &mut batch2, 1280.0, 720.0,
        );
        assert!(ok2);
        let tex = presenter.present_texture().expect("tex");
        let px = readback(&rig.device, &rig.queue, tex, 680, 620);
        let mut out = format!("P6\n680 620\n255\n").into_bytes();
        for p in px.chunks_exact(4) {
            out.extend_from_slice(&p[0..3]);
        }
        let path = format!("{dir}/single-{keep}.ppm");
        std::fs::write(&path, out).expect("write");
        println!("saved {path}");
    }
}

/// 頭テクスチャ保存 (眉バンドの正体照合用)。
#[test]
fn head_texture_dump() {
    let Some(mut rig) = build_rig() else { return };
    let dir = "/home/hatch/workspace/openfallout3/face-check";
    for path in [
        "textures\\characters\\male\\HeadHuman.dds",
        "textures\\characters\\female\\HeadHuman.dds",
    ] {
        let Ok(bytes) = rig.vfs.read(path) else {
            println!("HEADTEX {path}: READ FAILED");
            continue;
        };
        match fo3_render::decode_dds_to_rgba8(&bytes) {
            Ok((w, h, rgba)) => {
                let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
                for px in rgba.chunks_exact(4) {
                    out.extend_from_slice(&px[0..3]);
                }
                let sex = if path.contains("female") { "female" } else { "male" };
                let p = format!("{dir}/tex-HeadHuman-{sex}.ppm");
                std::fs::write(&p, out).expect("write");
                println!("HEADTEX {path}: {w}x{h} saved {p}");
            }
            Err(e) => println!("HEADTEX {path}: DECODE FAILED {e:?}"),
        }
    }
}

/// ワールド経路の Dad 構築: 本番 try_resolve_actor +
/// build_scene_actors で CG00Dad を構築し、メッシュ一覧と
/// 頭部クローズアップを保存する (全キャラ髪消失の切り分け用)。
#[test]
fn dad_world_dump() {
    use fo3_engine::loader::{build_scene_actors, try_resolve_actor};
    use fo3_engine::renderer_backend::RendererBackend;
    use fo3_esm::FourCC;

    let Some(mut rig) = build_rig() else { return };
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = "/home/hatch/workspace/openfallout3/face-check";
    let mut nif_cache = fo3_render::NifCache::new();

    for (label, base) in [("cg00dad", 0x000290A6u32), ("cg01dad", 0x0002EA46), ("cg00mom", 0x0005EDDF), ("cg02dad", 0x0002FDCF)] {
        let refr = fo3_esm::RefrRecord {
            record_type: FourCC(*b"ACHR"),
            form_id: fo3_esm::FormId(base + 1),
            record_flags: 0,
            edid: String::new(),
            base_object: fo3_esm::FormId(base),
            position: [0.0; 3],
            rotation: [0.0; 3],
            scale: 1.0,
            teleport: None,
            lock: None,
            enable_parent: None,
            is_map_marker: false,
            map_marker_type: None,
            owner: None,
            faction_rank: None,
            count: 1,
            script: None,
            lod_data: None,
            linked_ref: None,
        };
        let spawn = try_resolve_actor(
            &refr,
            &ctx,
            fo3_gamebryo_core::NiTransform::default(),
            0,
        )
        .expect("spawn");
        println!(
            "SPAWN {label}: hair_model={:?} hide_hair={} has_hat={} head_gear={:?}",
            spawn.hair_model, spawn.hide_hair, spawn.has_hat, spawn.head_gear_model
        );
        let mut scene = RenderScene {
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
        };
        {
            let backend: &mut dyn RendererBackend = &mut scene;
            build_scene_actors(
                &rig.device,
                &rig.queue,
                &rig.context,
                backend,
                &[spawn],
                &mut rig.vfs,
                &ctx,
                &mut nif_cache,
            );
        }
        for m in &scene.meshes {
            println!(
                "DMESH {label} {}: transparent={} visible={} center=[{:.1},{:.1},{:.1}] r={:.1}",
                m.name, m.is_transparent, m.is_visible,
                m.world_bound.center.x, m.world_bound.center.y, m.world_bound.center.z,
                m.world_bound.radius
            );
        }
        // 本番の毎フレーム更新 (アニメーション+剛体追従) を回してから
        // 描く: 静的構築では出る髪が実機で消えるなら、剛体更新で
        // 飛んでいるはず (FACE-RENDER 切り分け)。
        for _ in 0..10 {
            scene.update_actors(0.1, &rig.device, &rig.queue);
        }
        if let Some(hair) = scene.meshes.iter().find(|m| m.name.contains("NoHat")) {
            println!(
                "DHAIR {label} after update: visible={}",
                hair.is_visible
            );
        }
        // 頭部メッシュ (HeadMale 等) のバウンド中心へカメラを向ける。
        let head = scene
            .meshes
            .iter()
            .find(|m| m.name.contains("Head"))
            .expect("head mesh");
        let c = head.world_bound.center;
        let center = glam::Vec3::new(c.x, c.y, c.z);
        println!("DCAM {label}: head center={center:?} r={}", head.world_bound.radius);
        for (suffix, yaw) in [("front", std::f32::consts::FRAC_PI_2), ("back", -std::f32::consts::FRAC_PI_2)] {
            let mut view = fo3_render::RenderedView::new(
                &rig.device,
                &rig.context,
                FORMAT,
                680,
                620,
                "dad-dump",
            );
            let mut camera = fo3_render::OrbitCamera::new(680.0 / 620.0);
            camera.focus(center, 100.0);
            camera.yaw = yaw;
            camera.pitch = 0.05;
            camera.distance = 34.0;
            let lighting = fo3_render::LightingUniform::from_cell_lighting_with_focus(
                None,
                &scene.nif_lights,
                camera.eye_position(),
                Some(center),
            );
            let post = fo3_render::ImageSpaceState::new().evaluate();
            view.render(
                &rig.device,
                &rig.queue,
                &rig.context,
                &scene,
                &camera,
                &lighting,
                &post,
                wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 },
            );
            let px = readback(&rig.device, &rig.queue, view.present_texture(), 680, 620);
            let mut out = format!("P6\n680 620\n255\n").into_bytes();
            for p in px.chunks_exact(4) {
                out.extend_from_slice(&p[0..3]);
            }
            let path = format!("{dir}/dad-{label}-{suffix}.ppm");
            std::fs::write(&path, out).expect("write");
            println!("saved {path}");
        }
    }
}

/// NPC EDID 検索 (Mom 等の FormID 特定用)。
#[test]
fn npc_edid_search() {
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    for (id, npc) in &ctx.npc_map {
        let edid = npc.edid.to_ascii_lowercase();
        if edid.contains("cg00mom") || edid.contains("cg00li") || edid.contains("catherine") {
            println!(
                "NPC {:08X} edid={} female={} race={:08X} hair={:?} head_parts={:?}",
                id.0, npc.edid, npc.is_female, npc.race.0, npc.hair, npc.head_parts
            );
        }
    }
}

/// HDPT レコード照会 (Dad の head_parts 0x0002F21F の正体確認用)。
#[test]
fn headpart_lookup() {
    if !Path::new(ESM_PATH).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(ESM_PATH)).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    for id in [0x0002F21Fu32, 0x000B5BEA] {
        match ctx.head_part_map.get(&fo3_esm::FormId(id)) {
            Some(rec) => println!("HDPT {id:08X}: {rec:?}"),
            None => println!("HDPT {id:08X}: NOT IN MAP"),
        }
    }
}

/// 眉・髪 NIF の著述バウンディングスフィアと実頂点範囲の乖離実測。
#[test]
fn bound_census_dump() {
    use fo3_nif::{NifBlock, NifFile};
    use std::io::Cursor;

    let Some(mut rig) = build_rig() else { return };
    for path in [
        "meshes\\characters\\hair\\eyebrowm.nif",
        "meshes\\characters\\hair\\hairwavy.nif",
        "meshes\\characters\\hair\\hairdefaultfacegen.nif",
        "meshes\\characters\\head\\eyelefthuman.nif",
        "meshes\\characters\\head\\headhuman.nif",
    ] {
        let Ok(bytes) = rig.vfs.read(path) else {
            println!("BOUND {path}: READ FAILED");
            continue;
        };
        let Ok(nif) = NifFile::read(&mut Cursor::new(&bytes[..])) else {
            println!("BOUND {path}: PARSE FAILED");
            continue;
        };
        for block in &nif.blocks {
            let (name, data_idx, tr) = match block {
                NifBlock::NiTriShape(s) => (
                    nif.get_string(s.geom.av.net.name_index).unwrap_or("").to_string(),
                    s.geom.data,
                    s.geom.av.translation,
                ),
                NifBlock::NiTriStrips(s) => (
                    nif.get_string(s.geom.av.net.name_index).unwrap_or("").to_string(),
                    s.geom.data,
                    s.geom.av.translation,
                ),
                _ => continue,
            };
            let common = match nif.blocks.get(data_idx as usize) {
                Some(NifBlock::NiTriShapeData(d)) => &d.common,
                Some(NifBlock::NiTriStripsData(d)) => &d.common,
                _ => continue,
            };
            let (mut mn, mut mx) = ([f32::MAX; 3], [f32::MIN; 3]);
            for v in &common.vertices {
                let p = [v.x, v.y, v.z];
                for k in 0..3 {
                    mn[k] = mn[k].min(p[k]);
                    mx[k] = mx[k].max(p[k]);
                }
            }
            let bs = &common.bounding_sphere;
            println!(
                "BOUND {path} {name}: node_t=[{:.2},{:.2},{:.2}] sphere_c=[{:.2},{:.2},{:.2}] r={:.2} verts x[{:.2},{:.2}] y[{:.2},{:.2}] z[{:.2},{:.2}]",
                tr.x, tr.y, tr.z, bs.center.x, bs.center.y, bs.center.z, bs.radius,
                mn[0], mx[0], mn[1], mx[1], mn[2], mx[2]
            );
        }
    }
}
