//! TextEditMenu (名前入力) のタイル提示。
//!
//! 出荷 `menus/dialog/texteditmenu.xml` を `fo3_render::menu_tile` で
//! 評価し、従来の手描き提示 (480×220 の緑枠) を置き換える。
//! 状態モデル (入力・確定) は `fo3_engine::chargen_menu` が正本で、
//! 本モジュールは提示のみを担う。
//!
//! 出所が原典 (exe / INI) 側にしか無い項目はシームとして明示する:
//! - 文字列 `&-sEnterName;` / `&-sOk;`: 実機写真で確定した値
//!   ("Enter character name." / "OK") を供給する (S-GUI-8)。
//! - systemcolor `hudmain` の RGB: 殻の既存 HUD 緑 [0.2, 1.0, 0.4]
//!   を供給する (S-GUI-9)。
//! - フォント ID 対応表 (1 → glow_monofonto_medium、
//!   2 → baked-in_monofonto_large) と未指定時の既定 ID 1 (S-GUI-10)。
//! - resolutionconverter = 画面幅 / 1024 の仮説値 (S-GUI-11)。
//! - キャレットは従来提示と同じ "_" を常時表示する (点滅は S-GUI-13)。
//! - mouseover は入力配線が描画経路に届いていないため 0 固定
//!   (box は hover 時のみ表示されるのが出荷プレハブの規則であり、
//!   静止状態の見た目がこれに一致する)。

use std::collections::HashMap;
use std::time::Instant;

use fo3_render::menu_tile::{EvalEnv, FontSet, ScreenEnv, TileMenu, Value};
use fo3_render::{TextBatch, TextureAtlas};
use fo3_vfs::VfsManager;

/// フォント ID → 出荷 .fnt 名の対応表 (S-GUI-10、INI 確定までの分離定数)。
const FONT_FILES: [(u32, &str); 2] = [
    (1, "glow_monofonto_medium"),
    (2, "baked-in_monofonto_large"),
];

/// TextEditMenu のタイル提示器。初回表示時に VFS から読み込む。
pub struct TextEditPresenter {
    loaded: Option<Loaded>,
    load_failed: bool,
    opened_at: Option<Instant>,
}

struct Loaded {
    menu: TileMenu,
    fonts: FontSet,
    atlas: Option<TextureAtlas>,
    strings: HashMap<String, String>,
    palette: HashMap<String, [f32; 3]>,
    io: HashMap<String, Value>,
}

impl Default for TextEditPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEditPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            opened_at: None,
        }
    }

    /// メニューが閉じられたときに呼ぶ (フェード時計をリセット)。
    pub fn deactivate(&mut self) {
        self.opened_at = None;
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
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
        // 両方が出荷 XML に混在する (texteditmenu は後者)。menus/ 直下で
        // 見つからなければ menus/prefabs/ の同名ファイルへ解決する。
        let resolver = |src: &str| -> Option<String> {
            let norm = src.replace('\\', "/").to_lowercase();
            if let Some(s) = prefabs.get(&format!("menus/{norm}")) {
                return Some(s.clone());
            }
            let base = norm.rsplit('/').next().unwrap_or(&norm);
            prefabs.get(&format!("menus/prefabs/{base}")).cloned()
        };
        let menu_xml = match vfs.read("menus/dialog/texteditmenu.xml") {
            Ok(b) => String::from_utf8_lossy(&b).to_string(),
            Err(e) => {
                eprintln!("[MenuTile] texteditmenu.xml 読み込み失敗: {e}");
                return false;
            }
        };
        let globals_xml = match vfs.read("menus/globals.xml") {
            Ok(b) => String::from_utf8_lossy(&b).to_string(),
            Err(e) => {
                eprintln!("[MenuTile] globals.xml 読み込み失敗: {e}");
                return false;
            }
        };
        let menu = match TileMenu::load(&menu_xml, &globals_xml, &resolver) {
            Some(m) => m,
            None => {
                eprintln!("[MenuTile] texteditmenu.xml のパースに失敗");
                return false;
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
                        fonts.texture_paths.insert(
                            id,
                            FontSet::texture_path_for_name(&font.texture_name),
                        );
                        fonts.fonts.insert(id, font);
                    }
                    None => {
                        eprintln!("[MenuTile] .fnt パース失敗: {path}");
                        return false;
                    }
                },
                Err(e) => {
                    eprintln!("[MenuTile] フォント読み込み失敗 {path}: {e}");
                    return false;
                }
            }
        }

        let atlas = vfs
            .read("textures/interface/interfaceshared.tai")
            .ok()
            .map(|b| TextureAtlas::parse(&String::from_utf8_lossy(&b)));

        let mut strings = HashMap::new();
        // 実機写真で確定した値 (S-GUI-8)。
        strings.insert("sEnterName".to_string(), "Enter character name.".to_string());
        strings.insert("sOk".to_string(), "OK".to_string());

        let mut palette = HashMap::new();
        // 殻の既存 HUD 緑 (S-GUI-9、実値は INI/exe 側)。
        palette.insert("hudmain".to_string(), [0.2, 1.0, 0.4]);

        self.loaded = Some(Loaded {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io: HashMap::new(),
        });
        println!("[MenuTile] TextEditMenu タイル提示を初期化しました");
        true
    }

    /// 名前入力画面をタイルで描く。読み込み失敗時は false を返し、
    /// 呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        name: &str,
        batch: &mut TextBatch,
        vfs: &mut VfsManager,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        if self.load_failed {
            return false;
        }
        if self.loaded.is_none() && !self.load(vfs) {
            self.load_failed = true;
            return false;
        }
        let opened = *self.opened_at.get_or_insert_with(Instant::now);
        let loaded = self.loaded.as_mut().expect("loaded");
        let Loaded {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = loaded;
        let env = EvalEnv {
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
        };
        let fade_secs = menu.root_trait_num(&env, "explorefade");
        let fade = if fade_secs > 0.0 {
            (opened.elapsed().as_secs_f32() / fade_secs).clamp(0.0, 1.0)
        } else {
            1.0
        };
        menu.clear_dynamics();
        // 編集テキスト (id 0 のタイル) へ現在の入力を供給する。
        // キャレットは従来提示と同じ "_" (S-GUI-13)。
        menu.set_dynamic(
            "textedit_text",
            "string",
            Value::Text(format!("{name}_")),
        );
        let items = menu.draw(&env, atlas.as_ref(), fade);
        fo3_render::menu_tile::emit_batch(&items, batch);
        true
    }
}
