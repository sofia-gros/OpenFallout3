//! 出荷フォント DDS のセンサスとフォントセット経路の回帰テスト。
//!
//! 背景 (2026-12-17 実機報告「文字がただの四角になっている」):
//! 出荷フォントアトラスは 8 本全て非圧縮 16bit A4R4G4B4 で、
//! 従来の DDS 読み込みは FourCC 形式しか受け付けず全件失敗していた
//! (実機ログで font 1/2/7 が 6,468 回 "Failed to parse DDS for UI")。
//! 本テストは全フォント DDS が本番デコードを通ること、グリフの
//! 実インクがアトラス内に存在すること、日本語グリフの有無という
//! 出荷データ側の事実を固定する。
//!
//! 日本語について (実測): 出荷フォント 8 本のグリフ表は 256 件の
//! 1 バイト索引で、高位側は Latin-1 補助文字 (¡, À, é 等) が入る。
//! 日本語のグリフは出荷データのどこにも存在しない (4 BSA 全走査で
//! フォントファイルはこの 8 本のみ)。そのため日本語文字列は本番
//! 経路では空白へ落ちる — これはデータ側の欠落であり、描画側で
//! 捏造しない。本テストはその実測を固定し、将来 JP フォントが
//! データへ追加されたら見直しを促す。

use fo3_render::dds_decode::decode_dds;
use fo3_render::menu_tile::fontset::{parse_fnt, FontSet};
use std::collections::HashMap;

const BSA_PATH: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";

fn open_vfs() -> Option<fo3_vfs::VfsManager> {
    if !std::path::Path::new(BSA_PATH).exists() {
        eprintln!("skip: game-data not present");
        return None;
    }
    let archive = fo3_bsa::BsaArchive::open(BSA_PATH).expect("open bsa");
    let mut vfs = fo3_vfs::VfsManager::new();
    vfs.add_bsa(archive);
    Some(vfs)
}

fn font_dds_paths() -> Vec<String> {
    let archive = fo3_bsa::BsaArchive::open(BSA_PATH).expect("open bsa");
    let mut paths: Vec<String> = archive
        .list_files()
        .iter()
        .filter(|f| {
            let l = f.to_lowercase();
            l.starts_with("textures\\fonts\\") && l.ends_with(".dds")
        })
        .cloned()
        .collect();
    paths.sort();
    paths
}

/// タイル描画器が使うフォント (fo3_game::tile_assets の FONT_FILES と同じ割当)。
const TILE_FONT_NAMES: [&str; 5] = [
    "glow_monofonto_medium",
    "baked-in_monofonto_large",
    "glow_futura_caps_large",
    "monofonto_verylarge02_dialogs2",
    "glow_monofonto_large",
];

#[test]
fn census_all_shipped_font_dds_decode() {
    let Some(mut vfs) = open_vfs() else { return };
    let paths = font_dds_paths();
    assert_eq!(paths.len(), 8, "出荷フォント DDS は 8 本: {paths:?}");
    for path in &paths {
        let bytes = vfs.read(path).expect("read font dds");
        let decoded = decode_dds(&bytes)
            .unwrap_or_else(|e| panic!("{path}: 本番デコードが失敗: {e}"));
        // 実測: 全本 A4R4G4B4 非圧縮 → RGBA8 展開、ミップなし単一レベル
        assert_eq!(
            decoded.format,
            wgpu::TextureFormat::Rgba8Unorm,
            "{path}: 非圧縮形式は RGBA8 へ展開される"
        );
        assert_eq!(decoded.levels.len(), 1, "{path}: ミップは 1 段のみ");
        let (w, h, data) = &decoded.levels[0];
        assert_eq!((*w, *h), (decoded.width, decoded.height));
        assert_eq!(data.len(), (w * h * 4) as usize, "{path}: RGBA8 全画素分");
        // グリフのインク (非ゼロ画素) が実在すること
        let ink = data.iter().filter(|&&b| b != 0).count();
        assert!(ink > 10_000, "{path}: インクがほぼ無い ({ink} bytes)");
    }
    // タイル描画器の 5 フォントは全てセンサス内に含まれ、読めること
    for name in TILE_FONT_NAMES {
        let path = format!("textures/fonts/{name}_0_lod_a.dds");
        assert!(
            paths.iter().any(|p| p.eq_ignore_ascii_case(&path.replace('/', "\\")) || p.to_lowercase().ends_with(&format!("{name}_0_lod_a.dds"))),
            "タイル用フォント {name} がセンサスに無い"
        );
        let bytes = vfs.read(&path).expect("read tile font dds");
        assert!(decode_dds(&bytes).is_ok(), "{path}: デコードできること");
    }
}

#[test]
fn gpu_upload_accepts_all_shipped_font_dds() {
    let Some(mut vfs) = open_vfs() else { return };
    let Some((device, queue)) = headless_device() else {
        eprintln!("skip: no wgpu adapter");
        return;
    };
    for path in font_dds_paths() {
        let bytes = vfs.read(&path).expect("read font dds");
        let result = fo3_render::GpuTexture::from_dds_bytes(&device, &queue, &bytes, Some(&path));
        assert!(result.is_ok(), "{path}: GPU アップロードが失敗: {:?}", result.err());
    }
}

fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(
        &wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: true,
            compatible_surface: None,
        },
    ))?;
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("font-dds-census-test"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()?;
    Some((device, queue))
}

/// 本番と同じ組み立て方で FontSet を作る (tile_assets の割当を再現)。
fn build_fontset(vfs: &mut fo3_vfs::VfsManager) -> FontSet {
    let mut fonts = FontSet {
        fonts: HashMap::new(),
        texture_paths: HashMap::new(),
        default_id: 1,
    };
    for (id, name) in [
        (1u32, "glow_monofonto_medium"),
        (2, "baked-in_monofonto_large"),
        (6, "glow_futura_caps_large"),
        (7, "monofonto_verylarge02_dialogs2"),
        (8, "glow_monofonto_large"),
    ] {
        let bytes = vfs
            .read(&format!("textures/fonts/{name}.fnt"))
            .expect("read fnt");
        let font = parse_fnt(&bytes).expect("parse fnt");
        fonts
            .texture_paths
            .insert(id, FontSet::texture_path_for_name(&font.texture_name));
        fonts.fonts.insert(id, font);
    }
    fonts
}

/// グリフの UV 矩形内にインク (非ゼロ画素) があるか。
fn glyph_has_ink(decoded: &fo3_render::dds_decode::DecodedDds, uv: [f32; 4]) -> bool {
    let (w, h, data) = &decoded.levels[0];
    let (w, h) = (*w as f32, *h as f32);
    let x0 = (uv[0] * w).floor() as usize;
    let y0 = (uv[1] * h).floor() as usize;
    let x1 = ((uv[2] * w).ceil() as usize).min(w as usize);
    let y1 = ((uv[3] * h).ceil() as usize).min(h as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            let at = (y * w as usize + x) * 4;
            if data[at] != 0 || data[at + 1] != 0 || data[at + 2] != 0 || data[at + 3] != 0 {
                return true;
            }
        }
    }
    false
}

#[test]
fn fontset_race_name_resolves_to_real_glyphs() {
    let Some(mut vfs) = open_vfs() else { return };
    let fonts = build_fontset(&mut vfs);
    // font 7 = ダイアログ/HUD フォント。RaceSex の種族リスト名
    // (出荷 ESM の RACE FULL 実測値 "Caucasian") を通す。
    let font = fonts.get(7).expect("font 7");
    let layout = font.layout("Caucasian", 0.0);
    assert_eq!(layout.lines.len(), 1);
    let laid = &layout.lines[0];
    assert_eq!(laid.len(), 9, "9 文字全てが実グリフとして配置される");
    assert!(layout.width > 50.0, "実測幅を持つ: {}", layout.width);

    // 配置された全グリフがアトラス内の実インクを指すこと (四角でない証拠)
    let tex_path = fonts.texture_path(7).expect("texture path 7");
    let bytes = vfs.read(tex_path).expect("read font 7 atlas");
    let decoded = decode_dds(&bytes).expect("decode font 7 atlas");
    for g in laid {
        assert!(
            glyph_has_ink(&decoded, g.uv),
            "グリフ UV {:?} にインクが無い",
            g.uv
        );
    }
}

#[test]
fn fontset_latin1_and_japanese_coverage_measured() {
    let Some(mut vfs) = open_vfs() else { return };
    let fonts = build_fontset(&mut vfs);
    let font = fonts.get(7).expect("font 7");

    // Latin-1 補助文字は実グリフを持つ (実測で索引 233 = 'é' が非ゼロ寸法)
    let e_acute = font.glyphs['é' as usize];
    assert!(e_acute.width > 0.0 && e_acute.height > 0.0, "'é' は実グリフ");

    // 日本語: 出荷フォントのグリフ表は 256 件の 1 バイト索引であり、
    // 日本語グリフは存在しない (データ側の欠落)。本番経路では
    // normalize_ui_char が空白へ落とすため、配置グリフは 0 件になる。
    // これは描画側の不具合ではなく出荷データに JP フォントが
    // 含まれていないことの実測結果であり、捏造で埋めない。
    let jp = font.layout("コーカソイド", 0.0);
    assert_eq!(
        jp.lines[0].len(),
        0,
        "出荷フォントに日本語グリフは無い (実測)。JP フォントがデータへ追加されたら本テストを見直すこと"
    );
}
