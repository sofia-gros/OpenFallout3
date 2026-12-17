//! LoadingMenu (ロード画面) のタイル提示。
//!
//! 出荷 `menus/loading_menu.xml` を `fo3_render::menu_tile` で評価する。
//! コード側が供給する値 (出荷 XML の "set in code" 注記とタイル id):
//! - `loading_world_image` (id 12): ファイル名なしで宣言され、
//!   LSCR の ICON をコードが供給する。本提示器が動的トレイト
//!   `filename` で供給する。
//! - 豆知識テキスト (LSCR の DESC): 表示先は XML の構造から
//!   `loading_info_text` (id 2) と同定した。根拠: (a) wrapwidth を
//!   持ち 100 字超の文章を折り返せるのはこのタイルだけ、
//!   (b) 親 rect が画面下端帯 (レベル進行バーの下端) に位置し
//!   テキストが上方向へ伸びる形であり、実機の豆知識表示位置
//!   (左下の段落) と一致する。`loading_plateno_text2` (id 1) は
//!   wrapwidth を持たず VDSG プレートラベルの直下にある短文用で、
//!   実機ではプレート番号が入る (生成規則は未同定 = シーム、
//!   既定の不可視のままにする)。
//! - `loading_levelprog_meter` (id 10): user0 = レベル進行率、
//!   user1 = 現在レベル。供給元はプレイヤーレベルの保存層
//!   (PLAYER_LEVEL シーム) のため、当面はレベル 1 / 進行 0 を
//!   供給し、ラベルごと XML 既定の表示規則に従う。
//! - 現在目標 `loading_currobj_text` (id 3) と統計 3 件 (id 4〜9)
//!   は供給元 (クエスト目標・統計ストア) が提示層へ届いていない
//!   ため空のまま (XML 既定で不可視になるものはそのまま、
//!   ラベルだけの表示は行わない)。
//! - NIF タイル (`loading_nif` / `loading_pinwheel`) はタイル
//!   レンダラーの描画対象外 (エンジン描画の継ぎ目)。
//!
//! フェードはルートの `menufade` (0.75 秒) に従う。

use std::collections::HashMap;
use std::time::Instant;

use fo3_render::menu_tile::{DrawItem, Value};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::load_screen_data::{pick_load_screen, LoadScreen};
use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// ロード画面の表示間隔 (INI [Loading] の
/// `fLoadingBkgdUpdateInterval` / `fLoadingTextUpdateInterval`、
/// どちらも原典既定 10.0 秒)。背景と豆知識はこの間隔で切り替わる。
const SCREEN_ROTATE_SECS: f32 = 10.0;

/// LoadingMenu のタイル提示器。初回表示時に VFS から読み込む。
pub struct LoadingPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    shown_at: Option<Instant>,
    /// 現在表示中の画面の選択カウンタ (回転のたびに進める)。
    rotation: usize,
    /// 現在の画面を選んだ時刻と遷移先 (切り替え判定用)。
    picked: Option<(Instant, Option<u32>)>,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
}

impl Default for LoadingPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl LoadingPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            shown_at: None,
            rotation: 0,
            picked: None,
            last_items: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let mut strings = HashMap::new();
        // 文字列テーブル供給 (S-GUI-8)。VDSG プレートのラベルと
        // 見出し 2 件は出荷英語版の表示文字列。
        strings.insert(
            "sVDSGPlate".to_string(),
            "Vault Dweller's Survival Guide".to_string(),
        );
        strings.insert("sCurrentObjective".to_string(), "Current Objective".to_string());
        strings.insert("sLevelProgress".to_string(), "Level Progress".to_string());
        match load_tile_assets(vfs, "menus/loading_menu.xml", strings) {
            Some(assets) => {
                self.loaded = Some(assets);
                println!("[MenuTile] LoadingMenu タイル提示を初期化しました");
                true
            }
            None => false,
        }
    }

    /// ロード画面をタイルで描く。`dest_form_id` は遷移先セルの
    /// 全体空間 FormID (場所固有画面の照合用)。読み込み失敗時は
    /// false (呼び出し側は黒画面のまま遷移を続ける)。
    pub fn render(
        &mut self,
        screens: &[LoadScreen],
        dest_form_id: Option<u32>,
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
        // 画面の選択: 初回・遷移先の変化・表示間隔 (10 秒) の
        // 経過時にだけ選び直す (原典の更新間隔。コメント冒頭参照)。
        let now = Instant::now();
        let repick = match &self.picked {
            None => true,
            Some((at, dest)) => {
                *dest != dest_form_id || at.elapsed().as_secs_f32() >= SCREEN_ROTATE_SECS
            }
        };
        if repick {
            self.rotation = self.rotation.wrapping_add(1);
            self.picked = Some((now, dest_form_id));
        }
        let screen = pick_load_screen(screens, dest_form_id, self.rotation);
        let shown = *self.shown_at.get_or_insert(now);
        let assets = self.loaded.as_mut().expect("loaded");
        let TileAssets {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        let fade_secs = menu.root_trait_num(&env, "menufade");
        let fade = if fade_secs > 0.0 {
            (shown.elapsed().as_secs_f32() / fade_secs).clamp(0.0, 1.0)
        } else {
            1.0
        };
        menu.clear_dynamics();
        if let Some(screen) = screen {
            // 全面アート (id 12): LSCR の ICON を供給する。
            menu.set_dynamic(
                "loading_world_image",
                "filename",
                Value::Text(screen.image.clone()),
            );
            // 豆知識 (id 2): DESC を供給し、表示を有効化する
            // (XML 既定は visible=false で、コードが文字列と
            // 共に表示へ切り替える)。
            menu.set_dynamic(
                "loading_info_text",
                "string",
                Value::Text(screen.text.clone()),
            );
            menu.set_dynamic("loading_info_text", "visible", Value::Num(1.0));
            // レベル進行 (id 10): 保存層の PLAYER_LEVEL シームの
            // ため当面レベル 1 / 進行 0 (コメント冒頭参照)。
            menu.set_dynamic("loading_levelprog_meter", "user0", Value::Num(0.0));
            menu.set_dynamic("loading_levelprog_meter", "user1", Value::Num(1.0));
        }
        let items = menu.draw(&env, atlas.as_ref(), fade);
        self.last_items = items.clone();
        fo3_render::menu_tile::emit_batch(&items, batch);
        true
    }

    /// 表示が終わったら呼ぶ (フェード時計と選択のリセット)。
    pub fn deactivate(&mut self) {
        self.shown_at = None;
        self.picked = None;
    }

    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
    }
}
