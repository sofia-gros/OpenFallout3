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

use crate::test_data_paths::{data_dir, dump_dir, esm_path};
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

struct Rig {
    device: wgpu::Device,
    queue: wgpu::Queue,
    context: RenderContext,
    vfs: VfsManager,
    ui: UiRenderer,
}

fn build_rig() -> Option<Rig> {
    let data_dir = data_dir();
    let meshes = format!("{data_dir}/Fallout - Meshes.bsa");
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
        let path = format!("{data_dir}/{name}");
        vfs.add_bsa(fo3_bsa::BsaArchive::open(Path::new(&path)).ok()?);
    }
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        force_fallback_adapter: false,
        compatible_surface: None,
    }))
    .or_else(|| {
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: true,
            compatible_surface: None,
        }))
    })?;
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
    if !Path::new(&esm_path()).exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {}", esm_path());
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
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
    if !Path::new(&esm_path()).exists() {
        eprintln!("Fallout3.esm が無いためスキップ: {}", esm_path());
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");

    let tag = std::env::var("FACE_CHECK_TAG").unwrap_or_else(|_| "before".to_string());
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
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
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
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
/// 720p / 1080p 両方の装置画像を保存する (FACE-RENDER レーン)。
/// 保存寸法は原典 RT 0x2F の寸法 (幅 1280 へ正規化、D4) で、
/// 窓寸法とは限らない。
#[test]
fn projector_check_dump_images() {
    use crate::face_presenter::ProjectorPresenter;
    use crate::racesex_presenter::RaceSexPresenter;

    let Some(mut rig) = build_rig() else { return };
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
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
            let (dw, dh) = (dev.size().width, dev.size().height);
            let px = readback(&rig.device, &rig.queue, dev, dw, dh);
            save(&format!("proj-{w}x{h}-device"), &px, dw, dh);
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
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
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

/// Screen:0 の頂点/UV 散布ダンプ (FACE-RENDER 後継レーン):
/// 装置前面のうち丸窓領域と右画面領域がメニューテクスチャの
/// どの UV 範囲を引くかを実測する。領域の定義はグレア
/// ジオメトリ (BigScreenGlare / SmallScreenGlare) の位置範囲。
#[test]
fn screen_uv_scatter_dump() {
    use fo3_nif::{NifBlock, NifFile};
    use std::io::Cursor;

    let Some(mut rig) = build_rig() else { return };
    let bytes = rig
        .vfs
        .read("meshes\\terminals\\racesexinterface01.nif")
        .expect("device nif");
    let nif = NifFile::read(&mut Cursor::new(&bytes[..])).expect("parse");

    // 全ジオメトリの (名前, 頂点位置, UV) をローカル空間で集める。
    // 装置 NIF は素の階層 (回転なしの並進のみ) と仮定せず、
    // device_uv_dump と同じ走査で世界変換を適用する。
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
        out: &mut Vec<(String, [f32; 3], [f32; 2])>,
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
                wr[i][j] = r[i][0] * lrot[0][j] + r[i][1] * lrot[1][j] + r[i][2] * lrot[2][j];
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
                if let Some(uvs) = common.uv_sets.first() {
                    for (v, uv) in common.vertices.iter().zip(uvs.iter()) {
                        let q = apply(&wr, [v.x * ws, v.y * ws, v.z * ws]);
                        out.push((
                            name.clone(),
                            [wt[0] + q[0], wt[1] + q[1], wt[2] + q[2]],
                            [uv.u, uv.v],
                        ));
                    }
                }
            }
        }
        for c in children {
            if c >= 0 {
                walk(nif, c as usize, wt, wr, ws, out);
            }
        }
    }
    let mut verts: Vec<(String, [f32; 3], [f32; 2])> = Vec::new();
    let ident = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    walk(&nif, 0, [0.0, 0.0, 0.0], ident, 1.0, &mut verts);

    let range = |sel: &dyn Fn(&[f32; 3]) -> bool, label: &str, pool: &[(String, [f32; 3], [f32; 2])]| {
        let (mut umn, mut umx, mut vmn, mut vmx) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        let mut n = 0;
        for (_, p, uv) in pool {
            if sel(p) {
                n += 1;
                umn = umn.min(uv[0]);
                umx = umx.max(uv[0]);
                vmn = vmn.min(uv[1]);
                vmx = vmx.max(uv[1]);
            }
        }
        println!("RANGE {label}: n={n} u[{umn:.3},{umx:.3}] v[{vmn:.3},{vmx:.3}]");
    };
    // グレアの位置範囲を先に確定する。
    for gname in ["BigScreenGlare", "SmallScreenGlare", "Screen:0"] {
        let pool: Vec<_> = verts.iter().filter(|(n, _, _)| n == gname).cloned().collect();
        let (mut xmn, mut xmx, mut zmn, mut zmx) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for (_, p, _) in &pool {
            xmn = xmn.min(p[0]);
            xmx = xmx.max(p[0]);
            zmn = zmn.min(p[2]);
            zmx = zmx.max(p[2]);
        }
        println!("GEO {gname}: n={} x[{xmn:.2},{xmx:.2}] z[{zmn:.2},{zmx:.2}]", pool.len());
        range(&|_| true, gname, &pool);
    }
    // Screen:0 を位置で 4 分割して UV を見る (x 中央と z 中央)。
    let screen: Vec<_> = verts.iter().filter(|(n, _, _)| n == "Screen:0").cloned().collect();
    let (mut xmn, mut xmx, mut zmn, mut zmx) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for (_, p, _) in &screen {
        xmn = xmn.min(p[0]);
        xmx = xmx.max(p[0]);
        zmn = zmn.min(p[2]);
        zmx = zmx.max(p[2]);
    }
    let xmid = (xmn + xmx) / 2.0;
    let zmid = (zmn + zmx) / 2.0;
    range(&|p| p[0] < xmid && p[2] > zmid, "Screen:0 left-top", &screen);
    range(&|p| p[0] < xmid && p[2] <= zmid, "Screen:0 left-bottom", &screen);
    range(&|p| p[0] >= xmid && p[2] > zmid, "Screen:0 right-top", &screen);
    range(&|p| p[0] >= xmid && p[2] <= zmid, "Screen:0 right-bottom", &screen);
    // 全ジオメトリ名と位置範囲を列挙する (グレア等の正確な名前)。
    {
        let mut names: std::collections::BTreeMap<String, (usize, [f32; 3], [f32; 3])> =
            std::collections::BTreeMap::new();
        for (n, p, _) in &verts {
            let e = names.entry(n.clone()).or_insert((0, [f32::MAX; 3], [f32::MIN; 3]));
            e.0 += 1;
            for k in 0..3 {
                e.1[k] = e.1[k].min(p[k]);
                e.2[k] = e.2[k].max(p[k]);
            }
        }
        for (n, (cnt, mn, mx)) in &names {
            println!(
                "NAME {n}: n={cnt} x[{:.2},{:.2}] y[{:.2},{:.2}] z[{:.2},{:.2}]",
                mn[0], mx[0], mn[1], mx[1], mn[2], mx[2]
            );
        }
    }
    // 丸窓 (BigScreenGlare の円) と右画面 (SmallScreenGlare の矩形)
    // の内側にある Screen:0 頂点の UV 範囲。
    range(
        &|p| {
            let dx = p[0] - (-4.68);
            let dz = p[2] - 2.19;
            dx * dx + dz * dz < 7.6 * 7.6
        },
        "Screen:0 in round window",
        &screen,
    );
    range(
        &|p| p[0] > 4.56 && p[0] < 12.55 && p[2] > -5.27 && p[2] < 7.26,
        "Screen:0 in right screen",
        &screen,
    );
    // UV の単調性: x に対する u、z に対する v の相関を粗く見る。
    let mut pts: Vec<_> = screen.iter().map(|(_, p, uv)| (p[0], p[2], uv[0], uv[1])).collect();
    pts.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let step = (pts.len() / 8).max(1);
    for p in pts.iter().step_by(step) {
        println!("PT x={:.2} z={:.2} u={:.3} v={:.3}", p.0, p.1, p.2, p.3);
    }
}

/// タイル→装置ビューの写像グリッドダンプ (FACE-RENDER 後継
/// レーン): タイル空間に 100px 間隔の帯と Face_Grab /
/// RSM_Background の輪郭を描いたバッチを装置へ重ね、
/// タイルがフレーム全面へ平たく落ちること (D5) を目視する。
#[test]
fn canvas_grid_dump() {
    use crate::face_presenter::ProjectorPresenter;

    let Some(mut rig) = build_rig() else { return };
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
    std::fs::create_dir_all(dir).expect("dir");

    let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
    st.begin_session(&ctx, false, fo3_esm::FormId(0x00000019));

    // 色帯: 縦帯は x/100 の添字で色相を回し、横帯は y/100 で
    // 明度を変える。帯は 6px 幅。
    let mut menu_batch = TextBatch::default();
    let palette: [[f32; 4]; 13] = [
        [1.0, 0.0, 0.0, 1.0],
        [1.0, 0.5, 0.0, 1.0],
        [1.0, 1.0, 0.0, 1.0],
        [0.5, 1.0, 0.0, 1.0],
        [0.0, 1.0, 0.0, 1.0],
        [0.0, 1.0, 0.5, 1.0],
        [0.0, 1.0, 1.0, 1.0],
        [0.0, 0.5, 1.0, 1.0],
        [0.0, 0.0, 1.0, 1.0],
        [0.5, 0.0, 1.0, 1.0],
        [1.0, 0.0, 1.0, 1.0],
        [1.0, 0.0, 0.5, 1.0],
        [1.0, 1.0, 1.0, 1.0],
    ];
    for i in 0..13 {
        let x = i as f32 * 100.0;
        menu_batch.add_rect(x, 0.0, 6.0, 960.0, palette[i]);
    }
    for j in 0..10 {
        let y = j as f32 * 100.0;
        let v = 0.25 + 0.07 * j as f32;
        menu_batch.add_rect(0.0, y, 1280.0, 6.0, [v, v, v, 1.0]);
    }
    // Face_Grab [150,50,680,620] と RSM_Background
    // [930,550,340,500] の輪郭 (白 3px)。
    let outline = |batch: &mut TextBatch, x: f32, y: f32, w: f32, h: f32| {
        let c = [1.0, 1.0, 1.0, 1.0];
        batch.add_rect(x, y, w, 3.0, c);
        batch.add_rect(x, y + h - 3.0, w, 3.0, c);
        batch.add_rect(x, y, 3.0, h, c);
        batch.add_rect(x + w - 3.0, y, 3.0, h, c);
    };
    outline(&mut menu_batch, 150.0, 50.0, 680.0, 620.0);
    outline(&mut menu_batch, 930.0, 550.0, 340.0, 500.0);

    let mut projector = ProjectorPresenter::new();
    let mut screen_batch = TextBatch::default();
    let (w, h) = (1280u32, 720u32);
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
    println!("grid projector: ok={ok}");
    if let Some(dev) = projector.present_texture() {
        let (dw, dh) = (dev.size().width, dev.size().height);
        let px = readback(&rig.device, &rig.queue, dev, dw, dh);
        let mut out = format!("P6\n{dw} {dh}\n255\n").into_bytes();
        for p in px.chunks_exact(4) {
            out.extend_from_slice(&p[0..3]);
        }
        let path = format!("{dir}/grid-device.ppm");
        std::fs::write(&path, out).expect("write ppm");
        println!("saved {path}");
    }
}

/// 装置ピッキング検証 (項目 4): 提示済み提示器へ窓ピクセルを
/// 渡し、タイル空間座標へ戻ることを実測する。原典ではタイルが
/// 装置ビューの全面へ平たく描かれるため、逆写像は全面の線形
/// スケール (D5)。測定点は顔領域とパネル領域の内側。
#[test]
fn projector_pick_dump() {
    use crate::face_presenter::ProjectorPresenter;

    let Some(mut rig) = build_rig() else { return };
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");

    let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
    st.begin_session(&ctx, false, fo3_esm::FormId(0x00000019));

    let mut projector = ProjectorPresenter::new();
    let mut menu_batch = TextBatch::default();
    let mut screen_batch = TextBatch::default();
    let (w, h) = (1280.0f32, 720.0f32);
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
        w,
        h,
    );
    println!("pick projector: ok={ok}");
    assert!(ok, "装置提示が成功する");

    // 顔領域の点: (490,300) -> タイル空間 (490, 400) で
    // Face_Grab [150..830]x[50..670] の内側。
    let face = projector.canvas_from_window(490.0, 300.0, w, h);
    println!("pick face (490,300) -> {face:?}");
    let (fx, fy) = face.expect("提示中は写像が返る");
    assert!(
        (150.0..830.0).contains(&fx) && (50.0..670.0).contains(&fy),
        "Face_Grab 内であること: ({fx}, {fy})"
    );
    // パネル領域の点: (950, 350) は 1280×720 時の右 CRT ガラス中央付近で
    // Screen:0 逆投影後に RSM_Background [930..1270]x[550..1050] の内側へ戻る。
    let list = projector.canvas_from_window(950.0, 350.0, w, h);
    println!("pick list (950,350) -> {list:?}");
    let (lx, ly) = list.expect("提示中は写像が返る");
    assert!(
        (930.0..1270.0).contains(&lx) && (550.0..1050.0).contains(&ly),
        "RSM_Background 内であること: ({lx}, {ly})"
    );
    // 左上隅は Screen:0 ジオメトリ外のため UV 逆投影は None を返す。
    let corner = projector.canvas_from_window(5.0, 5.0, w, h);
    println!("pick corner (5,5) -> {corner:?}");
    assert!(corner.is_none(), "Screen:0 外の隅は None であること: {corner:?}");

    // 項目 7 の実測: 装置 NIF 自身の点光源の有無。
    let bytes = rig
        .vfs
        .read("meshes\\terminals\\racesexinterface01.nif")
        .expect("device nif");
    let nif = fo3_nif::NifFile::read(&mut std::io::Cursor::new(&bytes[..])).expect("parse nif");
    let scene = fo3_render::RenderScene::from_nif(
        &rig.device,
        &rig.queue,
        &rig.context,
        &nif,
        &mut rig.vfs,
    );
    println!("device nif_lights: {:?}", scene.nif_lights);

    // 項目 8 の実測: 女性セッションの髪シードと選択肢。
    {
        let mut st8 = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
        st8.begin_session(&ctx, true, fo3_esm::FormId(0x00000019));
        println!(
            "female session hair seed: {:?}",
            st8.hair_choice().map(|h| (h.form_id, h.flags))
        );
        for h in &ctx.hair_map {
            let _ = h;
        }
        for c in st8.hair_style_choices() {
            println!("FEMCHOICE {:?} flags={}", c.form_id, c.flags);
        }
        if let Some(r) = st8.current_race() {
            println!("race default_hair: {:?}", r.default_hair);
        }
    }

    // 項目 8 の実測: Caucasian の性別別頭部パーツ一覧。
    if let Some(race) = ctx.race_map.get(&fo3_esm::FormId(0x00000019)) {
        for (label, list) in [
            ("male", &race.head_parts.male),
            ("female", &race.head_parts.female),
        ] {
            for e in list {
                println!("RACEHP {label} idx={} model={:?}", e.index, e.model);
            }
        }
    }
}

/// 頭部シーンのメッシュ分類ダンプ: 髪・眉メッシュが
/// is_transparent として分類されているかを実測する (FACE-RENDER)。
#[test]
fn head_mesh_classification_dump() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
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
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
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
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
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
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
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
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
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
            primitive: None,
            lod_data: None,
            linked_ref: None,
            encounter_zone: None,
            leveled_seed: None,
            unknown_subrecords: Vec::new(),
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
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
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
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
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

/// 選択反映の実証ダンプ (FACE-RENDER 後継レーン、オーナー
/// 2026-12-18 09:20 の問い): 本番の状態遷移 API (adjust) で
/// 性別 / 種族 / 髪型 / 形状スライダーを実際に変更し、
/// 変更前後の顔描画を face-check/refl-*.ppm へ保存する。
/// 判定は画素差分ではなく目視で行う。
#[test]
fn selection_reflection_dump() {
    use fo3_engine::chargen_menu::race_sex::list;
    use fo3_engine::chargen_menu::race_sex_state::{RaceSexState, RsmFocus, RsmItemKind};

    let Some(mut rig) = build_rig() else { return };
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = dump_dir("face-check");
    let dir = dir.as_str();
    std::fs::create_dir_all(dir).expect("dir");

    let mut presenter = FacePresenter::new();
    let render = |presenter: &mut FacePresenter, rig: &mut Rig, state: &RaceSexState, name: &str| {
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
        let px = readback(&rig.device, &rig.queue, tex, 680, 620);
        let mut out = format!("P6\n680 620\n255\n").into_bytes();
        for p in px.chunks_exact(4) {
            out.extend_from_slice(&p[0..3]);
        }
        let path = format!("{dir}/refl-{name}.ppm");
        std::fs::write(&path, out).expect("write ppm");
        println!("saved {path}");
    };
    let begin = |is_female: bool| {
        let mut st = RaceSexState::default();
        st.begin_session(&ctx, is_female, fo3_esm::FormId(0x00000019));
        st
    };
    // 指定リストで述語に合う項目へフォーカスを移す。
    let focus_kind = |st: &mut RaceSexState, list_id: usize, pred: fn(&RsmItemKind) -> bool| {
        st.active_list = list_id;
        let items = st.items();
        let pos = items
            .iter()
            .position(|it| pred(&it.kind))
            .expect("対象項目がある");
        st.focus = RsmFocus::Item(pos);
    };

    // 0) 基準: 男性 Caucasian 既定。
    let mut st = begin(false);
    render(&mut presenter, &mut rig, &st, "0-base-male");

    // 1) 性別: SEX リストの SexChoice を adjust(+1) で女性へ。
    focus_kind(&mut st, list::SEX, |k| matches!(k, RsmItemKind::SexChoice(_)));
    st.adjust(1);
    println!(
        "sex after adjust: is_female={} hair={:?}",
        st.is_female,
        st.hair_choice().map(|h| h.form_id)
    );
    render(&mut presenter, &mut rig, &st, "1-sex-female");

    // 2) 種族: 男性セッションで RACE を +2 (Caucasian -> Asian)。
    let mut st = begin(false);
    focus_kind(&mut st, list::RACE, |k| matches!(k, RsmItemKind::RaceChoice(_)));
    st.adjust(1);
    st.adjust(1);
    println!(
        "race after adjust x2: race={:?}",
        st.current_race().map(|r| r.form_id)
    );
    render(&mut presenter, &mut rig, &st, "2-race-asian");

    // 3) 髪型: HAIR_STYLE を +2 巡回。
    let mut st = begin(false);
    focus_kind(&mut st, list::HAIR_STYLE, |k| {
        matches!(k, RsmItemKind::HairChoice(_))
    });
    let before = st.hair_choice().map(|h| h.form_id);
    st.adjust(1);
    st.adjust(1);
    println!(
        "hair after adjust x2: {before:?} -> {:?}",
        st.hair_choice().map(|h| h.form_id)
    );
    render(&mut presenter, &mut rig, &st, "3-hair-style");

    // 4) 形状スライダー: NOSE リストの先頭スライダーを + 方向へ
    // 20 目盛り (係数 2.0) 動かす。
    let mut st = begin(false);
    focus_kind(&mut st, list::NOSE, |k| {
        matches!(k, RsmItemKind::ShapeSlider(_))
    });
    for _ in 0..20 {
        st.adjust(1);
    }
    render(&mut presenter, &mut rig, &st, "4-nose-slider");

    // 4b) 同スライダーを逆端 (-3.0) へ。両端で差が出なければ
    // モーファー適用自体が死んでいる。
    let mut st = begin(false);
    focus_kind(&mut st, list::NOSE, |k| {
        matches!(k, RsmItemKind::ShapeSlider(_))
    });
    for _ in 0..60 {
        st.adjust(-1);
    }
    render(&mut presenter, &mut rig, &st, "4b-nose-slider-min");

    // 4c) GENERAL の先頭スライダー (FGGS 21、全頭系) を + 側へ。
    let mut st = begin(false);
    focus_kind(&mut st, list::GENERAL, |k| {
        matches!(k, RsmItemKind::ShapeSlider(_))
    });
    for _ in 0..20 {
        st.adjust(1);
    }
    render(&mut presenter, &mut rig, &st, "4c-general-slider");
}

/// 顔土台センサス (FACE-FOUNDATION レーン): パーツ NIF の頂点数、
/// EGM 頂点数、TRI コア頂点数・モーフ名、当方パーサの FaceGen
/// 配列を実データで突き合わせる計測ダンプ。
#[test]
fn face_foundation_census_dump() {
    use fo3_nif::{NifBlock, NifFile};
    use std::io::Cursor;

    let Some(mut rig) = build_rig() else { return };
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");

    let dump_nif_counts = |vfs: &mut VfsManager, path: &str| {
        let Ok(bytes) = vfs.read(path) else {
            println!("NIF {path}: READ FAILED");
            return;
        };
        let Ok(nif) = NifFile::read(&mut Cursor::new(&bytes[..])) else {
            println!("NIF {path}: PARSE FAILED");
            return;
        };
        for block in &nif.blocks {
            let geom = match block {
                NifBlock::NiTriShape(s) => &s.geom,
                NifBlock::NiTriStrips(s) => &s.geom,
                _ => continue,
            };
            let name = nif.get_string(geom.av.net.name_index).unwrap_or("").to_string();
            let (nv, nt) = if geom.data >= 0 && (geom.data as usize) < nif.blocks.len() {
                match &nif.blocks[geom.data as usize] {
                    NifBlock::NiTriShapeData(d) => (d.common.vertices.len(), d.triangles.len()),
                    NifBlock::NiTriStripsData(d) => (d.common.vertices.len(), 0),
                    _ => (0, 0),
                }
            } else {
                (0, 0)
            };
            println!("  GEOM {path} '{name}': verts={nv} tris={nt}");
        }
    };
    for p in [
        "meshes\\characters\\head\\HeadHuman.NIF",
        "meshes\\characters\\head\\HeadFemale.NIF",
        "meshes\\characters\\hair\\HairDefaultFacegen.NIF",
        "meshes\\characters\\hair\\HairMessy03F.NIF",
        "meshes\\characters\\hair\\HairWavy.NIF",
        "meshes\\characters\\hair\\EyebrowM.NIF",
        "meshes\\characters\\head\\EyeLeftHuman.NIF",
    ] {
        dump_nif_counts(&mut rig.vfs, p);
    }
    for p in [
        "meshes\\characters\\head\\headhuman.egm",
        "meshes\\characters\\head\\headfemale.egm",
        "meshes\\characters\\hair\\hairdefaultfacegennohat.egm",
        "meshes\\characters\\hair\\hairdefaultfacegenhat.egm",
        "meshes\\characters\\hair\\hairmessy03fnohat.egm",
        "meshes\\characters\\hair\\hairmessy03fhat.egm",
        "meshes\\characters\\hair\\hairwavynohat.egm",
    ] {
        match rig.vfs.read(p) {
            Ok(bytes) => match fo3_render::parse_geometry_morph(&bytes) {
                Ok(m) => println!(
                    "  EGM {p}: verts={} sym={} asym={}",
                    m.vertex_count, m.symmetric_count, m.asymmetric_count
                ),
                Err(e) => println!("  EGM {p}: PARSE FAILED {e}"),
            },
            Err(_) => println!("  EGM {p}: READ FAILED"),
        }
    }
    for p in [
        "meshes\\characters\\head\\headhuman.tri",
        "meshes\\characters\\head\\headfemale.tri",
        "meshes\\characters\\hair\\eyebrowm.tri",
        "meshes\\characters\\head\\eyelefthuman.tri",
        "meshes\\characters\\head\\mouthhuman.tri",
    ] {
        match rig.vfs.read(p) {
            Ok(bytes) => match fo3_render::parse_tri_model(&bytes) {
                Ok(t) => {
                    let names: Vec<&str> = t.morphs.iter().map(|m| m.name.as_str()).collect();
                    println!(
                        "  TRI {p}: core={} morphs={} modifiers={} names={names:?}",
                        t.core_count,
                        t.morphs.len(),
                        t.modifiers.len()
                    );
                }
                Err(e) => println!("  TRI {p}: PARSE FAILED {e}"),
            },
            Err(_) => println!("  TRI {p}: READ FAILED"),
        }
    }
    // 当方パーサの値 (Python 生ダンプとの照合用)。
    if let Some(npc) = ctx.npc_map.get(&fo3_esm::FormId(0x00000007)) {
        println!(
            "  PLAYER fggs={:?}",
            npc.facegen_geometry_symmetric.as_ref().map(|v| &v[..8])
        );
        println!(
            "  PLAYER fgga={:?}",
            npc.facegen_geometry_asymmetric.as_ref().map(|v| &v[..8])
        );
        println!(
            "  PLAYER fgts={:?}",
            npc.facegen_texture_symmetric.as_ref().map(|v| &v[..8])
        );
    }
    if let Some(race) = ctx.race_map.get(&fo3_esm::FormId(0x00000019)) {
        println!(
            "  CAUC-M fggs={:?}",
            race.facegen_male.geometry_symmetric.as_ref().map(|v| &v[..8])
        );
        println!(
            "  CAUC-F fggs={:?}",
            race.facegen_female.geometry_symmetric.as_ref().map(|v| &v[..8])
        );
    }
}

/// 顔土台センサス描画実験: 係数 3 水準 (ゼロ / 種族基礎のみ /
/// フル作業値) で男性顔を描き分ける。モーフ起因か土台起因かの
/// 切り分け用。
#[test]
fn face_foundation_levels_dump() {
    let Some(mut rig) = build_rig() else { return };
    if !Path::new(&esm_path()).exists() {
        return;
    }
    let mut reader = EsmReader::open(Path::new(&esm_path())).expect("open esm");
    let ctx = EsmMasterContext::load_from_reader(&mut reader).expect("load ctx");
    let dir = dump_dir("face-check");
    let dir = dir.as_str();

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
        let mut out = format!("P6\\n680 620\\n255\\n").into_bytes();
        for p in px.chunks_exact(4) {
            out.extend_from_slice(&p[0..3]);
        }
        let path = format!("{dir}/{name}.ppm");
        std::fs::write(&path, out).expect("write ppm");
        println!("saved {path}");
    };
    let begin = || {
        let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
        st.begin_session(&ctx, false, fo3_esm::FormId(0x00000019));
        st
    };

    // フル作業値 (現行)。
    let mut presenter = FacePresenter::new();
    let st = begin();
    save("levels-full", &render(&mut presenter, &mut rig, &st));

    // 種族基礎のみ (差分ゼロ)。
    let mut presenter = FacePresenter::new();
    let mut st = begin();
    st.delta_shape.iter_mut().for_each(|v| *v = 0.0);
    st.delta_asym.iter_mut().for_each(|v| *v = 0.0);
    st.delta_tone.iter_mut().for_each(|v| *v = 0.0);
    st.face_revision += 1;
    save("levels-base", &render(&mut presenter, &mut rig, &st));

    // 保存値単独 (世界経路の NPC 合成 = 記録の絶対値そのまま)。
    // delta := stored − 男性基礎 と置くと作業値 = stored になる。
    let npc = ctx.npc_map.get(&fo3_esm::FormId(0x00000007)).expect("npc");
    let race0 = ctx.race_map.get(&fo3_esm::FormId(0x00000019)).expect("race");
    let rebased = |stored: &Option<Vec<f32>>,
                   base: &Option<Vec<f32>>,
                   len: usize|
     -> Vec<f32> {
        let s = stored.clone().unwrap_or_default();
        let b = base.clone().unwrap_or_default();
        (0..len)
            .map(|i| {
                s.get(i).copied().unwrap_or(0.0) - b.get(i).copied().unwrap_or(0.0)
            })
            .collect()
    };
    let mut presenter = FacePresenter::new();
    let mut st = begin();
    st.delta_shape = rebased(
        &npc.facegen_geometry_symmetric,
        &race0.facegen_male.geometry_symmetric,
        50,
    );
    st.delta_asym = rebased(
        &npc.facegen_geometry_asymmetric,
        &race0.facegen_male.geometry_asymmetric,
        30,
    );
    st.delta_tone = rebased(
        &npc.facegen_texture_symmetric,
        &race0.facegen_male.texture_symmetric,
        50,
    );
    st.face_revision += 1;
    save("levels-stored", &render(&mut presenter, &mut rig, &st));

    // 女性セッション: 現行シード (delta = stored、作業値 =
    // 女性基礎 + stored) と再基礎づけ (作業値 = 女性基礎 +
    // (stored − 男性基礎)) を描き分ける。
    let begin_f = || {
        let mut st = fo3_engine::chargen_menu::race_sex_state::RaceSexState::default();
        st.begin_session(&ctx, true, fo3_esm::FormId(0x00000019));
        st
    };
    let mut presenter = FacePresenter::new();
    let st = begin_f();
    save("levels-female-current", &render(&mut presenter, &mut rig, &st));
    let mut presenter = FacePresenter::new();
    let mut st = begin_f();
    st.delta_shape = rebased(
        &npc.facegen_geometry_symmetric,
        &race0.facegen_male.geometry_symmetric,
        50,
    );
    st.delta_asym = rebased(
        &npc.facegen_geometry_asymmetric,
        &race0.facegen_male.geometry_asymmetric,
        30,
    );
    st.delta_tone = rebased(
        &npc.facegen_texture_symmetric,
        &race0.facegen_male.texture_symmetric,
        50,
    );
    st.face_revision += 1;
    save("levels-female-rebased", &render(&mut presenter, &mut rig, &st));

    // 係数ゼロ (モーフ無しの中立頭)。
    let race = ctx.race_map.get(&fo3_esm::FormId(0x00000019)).expect("race");
    let neg = |base: &Option<Vec<f32>>, len: usize| -> Vec<f32> {
        let b = base.clone().unwrap_or_default();
        (0..len).map(|i| -b.get(i).copied().unwrap_or(0.0)).collect()
    };
    let mut presenter = FacePresenter::new();
    let mut st = begin();
    st.delta_shape = neg(&race.facegen_male.geometry_symmetric, 50);
    st.delta_asym = neg(&race.facegen_male.geometry_asymmetric, 30);
    st.delta_tone = neg(&race.facegen_male.texture_symmetric, 50);
    st.face_revision += 1;
    save("levels-zero", &render(&mut presenter, &mut rig, &st));
}
