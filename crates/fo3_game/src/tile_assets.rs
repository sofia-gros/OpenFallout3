//! タイル提示器の共有アセット読み込み。
//!
//! 出荷メニュー XML / globals.xml / プレハブ / 出荷フォント /
//! InterfaceShared アトラスを VFS から読み、`fo3_render::menu_tile`
//! の評価に必要な一式を構築する。TextEditMenu パイロット
//! (`menu_presenter`) の読み込み手順を共通化したもので、各提示器
//! (TextEdit / Message / HUD) がメニューパスと言語文字列だけを
//! 差し替えて使う。
//!
//! 出所が原典 (exe / INI) 側にしか無い項目はシームとして明示する:
//! - フォント ID 対応表 (S-GUI-10)。1 / 2 はパイロットの分離定数を
//!   継承し、本レーンで 6 / 7 / 8 を追加した。いずれも INI
//!   [Fonts] sFontFile_N の確定までの暫定割当であり、割当は
//!   本表 1 箇所の差し替えで是正できる。
//!   - 6 → glow_futura_caps_large: MessageMenu の題字 (MM_Title) 用。
//!     Futura Caps は題字向けの書体名であり、用途と整合する。
//!   - 7 → monofonto_verylarge02_dialogs2: HUD のテキスト
//!     テンプレート (字幕・コーナー通知) と XP ラベル用。
//!   - 8 → glow_monofonto_large: XP 量・放射線量の数値表示用。
//! - systemcolor `hudmain` の RGB: 殻の既存 HUD 緑 [0.2, 1.0, 0.4]
//!   を供給する (S-GUI-9)。
//! - resolutionconverter = 画面幅 / 1024 の仮説値 (S-GUI-11)。
//! - cropx / cropy は 0 (供給規則は S-GUI-11)。

use std::collections::HashMap;

use fo3_render::menu_tile::{EvalEnv, FontSet, ScreenEnv, TileMenu, Value};
use fo3_render::TextureAtlas;
use fo3_vfs::VfsManager;

/// フォント ID → 出荷 .fnt 名の対応表 (S-GUI-10、INI 確定までの分離定数)。
const FONT_FILES: [(u32, &str); 5] = [
    (1, "glow_monofonto_medium"),
    (2, "baked-in_monofonto_large"),
    (6, "glow_futura_caps_large"),
    (7, "monofonto_verylarge02_dialogs2"),
    (8, "glow_monofonto_large"),
];

/// 1 メニュー分の評価アセット。
pub struct TileAssets {
    pub menu: TileMenu,
    pub fonts: FontSet,
    pub atlas: Option<TextureAtlas>,
    pub strings: HashMap<String, String>,
    pub palette: HashMap<String, [f32; 3]>,
    /// io() ソース (コード供給トレイト)。提示器がメニュー毎に埋める。
    pub io: HashMap<String, Value>,
}

/// 分解済みアセットから評価環境を構築する (画面寸法とシーム入力は
/// 本モジュールの doc コメント参照)。提示器は `TileAssets` を
/// フィールド単位に分解してから呼ぶ (menu と fonts 等の借用を
/// 分離するため)。
pub fn eval_env<'a>(
    fonts: &'a FontSet,
    strings: &'a HashMap<String, String>,
    palette: &'a HashMap<String, [f32; 3]>,
    io: &'a HashMap<String, Value>,
    screen_w: f32,
    screen_h: f32,
) -> EvalEnv<'a> {
    EvalEnv {
        screen: ScreenEnv {
            width: screen_w,
            height: screen_h,
            cropx: 0.0,
            cropy: 0.0,
            resolutionconverter: screen_w / 1024.0,
        },
        fonts,
        strings,
        palette,
        io,
    }
}

/// メニュー XML 一式を VFS から読み込む。失敗時は None。
pub fn load_tile_assets(
    vfs: &mut VfsManager,
    menu_path: &str,
    strings: HashMap<String, String>,
) -> Option<TileAssets> {
    // プレハブは menus/prefabs/ 配下を一括で読み、include 解決に使う。
    // all_file_paths はバックスラッシュ区切りの原名を返すため、
    // キーは小文字 + スラッシュへ正規化する。
    let mut prefabs: HashMap<String, String> = HashMap::new();
    for path in vfs.all_file_paths() {
        let norm = path.replace('\\', "/").to_lowercase();
        if norm.starts_with("menus/prefabs/") {
            if let Ok(bytes) = vfs.read(&path) {
                prefabs.insert(norm, String::from_utf8_lossy(&bytes).to_string());
            }
        }
    }
    // include の src は `prefabs\...` 形式と裸のファイル名形式の
    // 両方が出荷 XML に混在する。menus/ 直下で見つからなければ
    // menus/prefabs/ の同名ファイルへ解決する。
    let resolver = |src: &str| -> Option<String> {
        let norm = src.replace('\\', "/").to_lowercase();
        if let Some(s) = prefabs.get(&format!("menus/{norm}")) {
            return Some(s.clone());
        }
        let base = norm.rsplit('/').next().unwrap_or(&norm);
        prefabs.get(&format!("menus/prefabs/{base}")).cloned()
    };
    let menu_xml = match vfs.read(menu_path) {
        Ok(b) => String::from_utf8_lossy(&b).to_string(),
        Err(e) => {
            eprintln!("[MenuTile] {menu_path} 読み込み失敗: {e}");
            return None;
        }
    };
    let globals_xml = match vfs.read("menus/globals.xml") {
        Ok(b) => String::from_utf8_lossy(&b).to_string(),
        Err(e) => {
            eprintln!("[MenuTile] globals.xml 読み込み失敗: {e}");
            return None;
        }
    };
    let menu = match TileMenu::load(&menu_xml, &globals_xml, &resolver) {
        Some(m) => m,
        None => {
            eprintln!("[MenuTile] {menu_path} のパースに失敗");
            return None;
        }
    };

    // 出荷フォント (S-GUI-10 の対応表で読み込む)。
    let mut fonts = FontSet {
        fonts: HashMap::new(),
        texture_paths: HashMap::new(),
        default_id: 1,
    };
    for (id, name) in FONT_FILES {
        let path = format!("textures/fonts/{name}.fnt");
        match vfs.read(&path) {
            Ok(bytes) => match fo3_render::menu_tile::fontset::parse_fnt(&bytes) {
                Some(font) => {
                    fonts
                        .texture_paths
                        .insert(id, FontSet::texture_path_for_name(&font.texture_name));
                    fonts.fonts.insert(id, font);
                }
                None => {
                    eprintln!("[MenuTile] .fnt パース失敗: {path}");
                    return None;
                }
            },
            Err(e) => {
                eprintln!("[MenuTile] フォント読み込み失敗 {path}: {e}");
                return None;
            }
        }
    }

    let atlas = vfs
        .read("textures/interface/interfaceshared.tai")
        .ok()
        .map(|b| TextureAtlas::parse(&String::from_utf8_lossy(&b)));

    let mut palette = HashMap::new();
    // 殻の既存 HUD 緑 (S-GUI-9、実値は INI/exe 側)。
    palette.insert("hudmain".to_string(), [0.2, 1.0, 0.4]);

    Some(TileAssets {
        menu,
        fonts,
        atlas,
        strings,
        palette,
        io: HashMap::new(),
    })
}
