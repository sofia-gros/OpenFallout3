//! ロックピック画面 (LockPickMenu) のタイル提示。
//!
//! 出荷 `menus/lockpick_menu.xml` を `fo3_render::menu_tile` で
//! 評価し、殻の手描き近似 (`ui/lockpick.rs` の固定文字列 +
//! フォールバックフォント) を置き換える。セッション状態と
//! ピック移動ドライブ (VDD-1 解消) は
//! `fo3_engine::ui::lockpick::LockpickUiState` が正本で、
//! 本モジュールは提示のみを担う。
//!
//! コード供給値の根拠 (原典の生成手続き FUN_0065be50 と
//! 出荷 XML から読む):
//! - 情報表示 3 件 (tiles[0/1/2] = LPM_SkillDisplay /
//!   LPM_PickCountDisplay / LPM_LevelDisplay) の `_Value`
//!   ユーザートレイトへ、原典と同じ値を書く: スキル表示 =
//!   プレイヤーの Lockpick スキル ("%d")、ピック数表示 =
//!   ボビーピン所持数、レベル表示 = バンド名
//!   (exe の StringSetting 表 DAT_00f47c7c = "Very Easy" ..
//!   "Very Hard"、文字列テーブルの sLockLevelName* と同値)。
//!   値テキスト側は XML 自身が親の `_Value` を写す式を持つ。
//! - LPM_ForceLockButton (tiles[9]) の string は原典の書式
//!   `"%s [%d%%]"` (スキル名, Force Lock 成功率)。スキル名は
//!   AV 0x24 (Lockpick) の AVIF FULL "Lockpick"。
//! - LPM_PickHealthText (tiles[12]) の string は
//!   `"PICK HEALTH: %d%%"` (生成時は 100% 固定。以後は
//!   セッションの体力 % を毎フレーム供給する)。
//! - `_DebugMode` は出荷既定の false を供給する。検出メーター
//!   (LPM_DetectMeter、tiles[14]) と区間タイル、検出矢印は
//!   原典でも通常プレイでは不可視 (デバッグ表示) であり、
//!   可視のピック/ドライバーは 3D モデル側 (FUN_0065a920 が
//!   ロックとピックの NIF をシーンへ載せる) の担当。本提示器は
//!   区間タイル実体を原典の生成手続き (FUN_0065b860) どおり
//!   DetectMeter 配下へ複製し、幅・開始位置・色を供給する
//!   (不可視でも実体と供給値は原典と一致させる)。
//! - 区間タイルの色はセグメント色 (0..=255 スケール) を
//!   red / green / blue トレイトへそのまま書く。
//! - フォントは出荷 8 種の正規表 (S-GUI-10) を
//!   FontSet::from_vfs で読み直す (font 7 が本メニューの
//!   全テキスト)。systemcolor は INI 既定値の正規パレット
//!   (&hudmain;) を使う。

use fo3_engine::ui::lockpick::LockpickUiState;
use fo3_render::menu_tile::{DrawItem, FontSet, StringTable, Value};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// 区間タイルのテンプレートと親 (出荷 XML の名前)。
const SEGMENT_TEMPLATE: &str = "LPM_SweetSpotTemplate";
const SEGMENT_PARENT: &str = "LPM_DetectMeter";
/// バンド接尾辞 (メニューバンド 0..=4 の順)。レベル名は
/// 文字列テーブルの `sLockLevelName*` から引く。
const BAND_SUFFIXES: [&str; 5] = ["VeryEasy", "Easy", "Average", "Hard", "VeryHard"];

/// ロックピック画面のタイル提示器。初回表示時に VFS から読み込む。
pub struct LockpickPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// LPM_SweetSpotTemplate から複製済みの区間実体のルート index。
    segment_instances: Vec<usize>,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
}

impl Default for LockpickPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl LockpickPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            segment_instances: Vec::new(),
            last_items: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let strings = StringTable::canonical().as_map().clone();
        let mut assets = match load_tile_assets(vfs, "menus/lockpick_menu.xml", strings) {
            Some(a) => a,
            None => return false,
        };
        // フォントと systemcolor は正規の供給源へ差し替える
        // (モジュール doc 参照)。
        if let Some(fonts) = FontSet::from_vfs(vfs) {
            assets.fonts = fonts;
        }
        assets.palette = fo3_engine::menu_strings::load_system_palette()
            .as_map()
            .clone();
        // _DebugMode は XML 自身が &false; を定義するが、io()
        // 経由の参照 (visible 式) のため root から評価して写す。
        {
            let TileAssets {
                menu,
                fonts,
                strings,
                palette,
                ..
            } = &mut assets;
            let empty_io = std::collections::HashMap::new();
            let env = eval_env(fonts, strings, palette, &empty_io, 0.0, 0.0);
            let debug = menu.root_trait_num(&env, "_DebugMode");
            assets.io.insert("_DebugMode".to_string(), Value::Num(debug));
        }
        self.loaded = Some(assets);
        println!("[MenuTile] LockPickMenu タイル提示を初期化しました");
        true
    }

    /// ロックピック画面をタイルで描く。読み込み失敗時は false を
    /// 返し、呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        state: &LockpickUiState,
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

        // 区間実体の確保 (セッションの区間タイル数だけ複製)。
        let segments = &state.session.segments;
        while self.segment_instances.len() < segments.len() {
            let roots = menu.instantiate(SEGMENT_TEMPLATE, SEGMENT_PARENT);
            if roots.is_empty() {
                return false;
            }
            self.segment_instances.extend(roots);
        }

        menu.clear_dynamics();
        // 情報表示 3 件の _Value (原典 FUN_0065be50 の供給値)。
        menu.set_dynamic(
            "LPM_SkillDisplay",
            "_Value",
            Value::Text(format!("{}", state.player_skill)),
        );
        menu.set_dynamic(
            "LPM_PickCountDisplay",
            "_Value",
            Value::Text(format!("{}", state.pins_remaining)),
        );
        let band = fo3_ui::lock_band(state.lock_level as i32, &state.settings);
        let mb = fo3_ui::menu_band(band) as usize;
        let level_key = format!("sLockLevelName{}", BAND_SUFFIXES[mb]);
        if let Some(name) = strings.get(&level_key) {
            menu.set_dynamic(
                "LPM_LevelDisplay",
                "_Value",
                Value::Text(name.clone()),
            );
        }
        // Force Lock ボタンの string (原典の書式 "%s [%d%%]")。
        menu.set_dynamic(
            "LPM_ForceLockButton",
            "string",
            Value::Text(format!(
                "Lockpick [{}%]",
                state.force_lock_chance_percent()
            )),
        );
        // ピック体力 (原典の書式 "PICK HEALTH: %d%%")。
        menu.set_dynamic(
            "LPM_PickHealthText",
            "string",
            Value::Text(format!(
                "PICK HEALTH: {}%",
                state.session.pick_health_percent()
            )),
        );
        // 検出矢印の位置 (ピック位置 x メーター幅)。
        menu.set_dynamic(
            "LPM_DetectArrow",
            "_x",
            Value::Num(state.session.pick_tile_value),
        );
        // 区間タイル実体への供給 (幅・開始位置・色)。
        for (i, &root) in self.segment_instances.iter().enumerate() {
            if let Some(seg) = segments.get(i) {
                menu.set_dynamic_at(root, "width", Value::Num(seg.width));
                menu.set_dynamic_at(root, "x", Value::Num(seg.start_pos));
                menu.set_dynamic_at(root, "red", Value::Num(seg.color[0]));
                menu.set_dynamic_at(root, "green", Value::Num(seg.color[1]));
                menu.set_dynamic_at(root, "blue", Value::Num(seg.color[2]));
                menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
            } else {
                menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
            }
        }

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items, batch);
        self.last_items = items;
        true
    }
}

impl LockpickPresenter {
    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
    }

    /// 区間実体のルート index 群 (測定・検証用)。
    pub fn segment_roots(&self) -> &[usize] {
        &self.segment_instances
    }

    /// 名前指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num(
        &mut self,
        name: &str,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<f32> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_num(&env, name, trait_name)
    }

    /// 名前指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string(
        &mut self,
        name: &str,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<String> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_string(&env, name, trait_name)
    }

    /// インデックス指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num_at(
        &mut self,
        idx: usize,
        trait_name: &str,
        screen_w: f32,
        screen_h: f32,
    ) -> Option<f32> {
        let assets = self.loaded.as_mut()?;
        let TileAssets {
            menu,
            fonts,
            strings,
            palette,
            io,
            ..
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        menu.tile_trait_num_at(&env, idx, trait_name)
    }
}
