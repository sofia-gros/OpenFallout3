//! RaceSexMenu のコントロール提示 (出荷 XML のタイル評価)。
//!
//! 顔領域は描画メニュー提示 (`face_presenter`) が担い、本モジュール
//! は残るコントロール類 (選択行と Back / Next ボタン) を出荷
//! `menus/chargen/race_sex_menu.xml` のタイルで提示し、殻の手描き
//! パネル (540×360 の緑枠、シーム S-GUI-4 (d)) を置き換える。
//! 状態と遷移は `fo3_engine::chargen_menu` が正本で、本モジュール
//! は提示と、その状態をタイルへ供給する配線だけを担う。
//!
//! 出荷 XML の枠組み (Fallout - Misc.bsa 実測):
//! - ルート `RaceSexMenu` の user0 = 「active list number」
//!   (XML コメント)。項目は user0 が一致するリストだけが
//!   visible 式で表示される。本提示は単一リスト (user0 = 0)。
//! - 項目の親は `RSM_Background` (pipboy.dds のパネル画像)。
//!   項目の `_position` は親の `_top_bound` (80) / `_bot_bound`
//!   (336) と自 y から表示帯内外を計算するため、親はこの 2
//!   トレイトを持つ RSM_Background でなければならない。
//! - `RSM_slider_option_template`: ラベルは `string`、現在値は
//!   user1、下限 user2、上限 user3、表示値は user5 (コメントが
//!   各 user の意味を定義)。マーカー位置は user1..3 から XML 式
//!   が算出する。矢印グリフは io() の user1 / user2 を読む
//!   (ルートの user1 / user2 コメント「slider bar left /
//!   right」に対応するコード供給値)。
//! - `RSM_back_button` (id 4) / `RSM_next_button` (id 5) は
//!   text_box.xml の取り込みで、表示文字列はコードが `string`
//!   トレイトへ供給する (プレハブの既定は "Button Text")。
//! - ハイライトは各コントロールの `mouseover` トレイトが駆動
//!   する (alpha 式)。キーボードフォーカスを mouseover へ供給
//!   する方式は PauseMenu 提示器と同じ殻の規約。
//!
//! 状態モデルとの対応 (モデルの項目構成が正本):
//! - Sex 行: スライダー (下限 0 = 男性、上限 1 = 女性)。
//!   ラベルは文字列テーブル sRSMSex、表示値は sMale / sFemale。
//! - Race 行: スライダー (0..種族数−1)。ラベル sRSMRace、
//!   表示値は RACE レコードの FULL (EDID 解決、無ければ状態
//!   モデルの表示名)。
//! - Hair 行: スライダー (0..髪型数−1)。ラベル sRSMHairStyle、
//!   表示値は状態モデルの髪型名 (髪の書き戻し自体は
//!   S-GUI-4 (b)、本提示はモデルの現在値を表示するだけ)。
//! - Done: RSM_next_button の文字列へ sDone を供給し、
//!   カーソルが Done 行のとき mouseover でハイライトする。
//!   RSM_back_button には sBack を供給するが、現行の状態
//!   モデルに「戻る」遷移は無いためフォーカスは移らない
//!   (複数リスト遷移は S-GUI-4 (b) の状態モデル側の範囲)。
//!
//! 行の y はコード供給 (テンプレート既定のままでは _position
//! が表示帯外になる)。先頭行は表示帯の上限 (_top_bound = 80)、
//! ピッチはスライダーの height (64、出荷 XML)。

use fo3_engine::chargen_menu::{HAIRS, RACES, RACE_EDIDS};
use fo3_esm::EsmMasterContext;
use fo3_render::menu_tile::{DrawItem, TileBox, Value};
use fo3_render::TextBatch;
use fo3_script::ScriptVm;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// RaceSexMenu の XML 定義 (出荷データ、`face_presenter` と同じ)。
const RACESEX_XML_PATH: &str = "menus/chargen/race_sex_menu.xml";
/// メニュールートと項目の親 (出荷 XML の名前)。
const ROOT: &str = "RaceSexMenu";
const ITEM_PARENT: &str = "RSM_Background";
/// 選択行のテンプレート (出荷 XML の名前)。
const SLIDER_TEMPLATE: &str = "RSM_slider_option_template";
/// 下部ボタン (出荷 XML の名前)。
const BACK_BUTTON: &str = "RSM_back_button";
const NEXT_BUTTON: &str = "RSM_next_button";
/// スライダー行の数 (Sex / Race / Hair)。
const SLIDER_ROWS: usize = 3;
/// 状態モデルの Done 行のカーソル位置。
pub const CURSOR_DONE: usize = 3;
/// 先頭行の y (RSM_Background の _top_bound、出荷 XML 実測)。
const FIRST_ROW_Y: f32 = 80.0;
/// 行ピッチ (スライダーの height、出荷 XML 実測)。
const ROW_PITCH: f32 = 64.0;

/// RaceSexMenu コントロールのタイル提示器。初回表示時に VFS
/// から読み込む。
pub struct RaceSexPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// スライダー実体のルート (Sex / Race / Hair の順、最大 3)。
    slider_instances: Vec<usize>,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
}

impl Default for RaceSexPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl RaceSexPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            slider_instances: Vec::new(),
            last_items: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        // 文字列は正規文字列テーブル (exe 実測の転写) から供給
        // する。sRSMSex 等のキーは XML 参照ではなくコード側の
        // 引きだが、値の出所は同じ正規表。
        let strings = fo3_engine::menu_strings::load_string_table()
            .as_map()
            .clone();
        match load_tile_assets(vfs, RACESEX_XML_PATH, strings) {
            Some(mut assets) => {
                // スライダー矢印のグリフ (io user1 / user2)。
                // 出荷 XML の矢印テキストが io() から読むコード
                // 供給値で、ルート user1 / user2 のコメントが
                // 「slider bar left / right」と対応する。値の
                // 実体は exe 側供給のため表には無く、矢印字形
                // そのものを供給する (報告書に明記)。
                assets.io.insert("user1".to_string(), Value::Text("<".to_string()));
                assets.io.insert("user2".to_string(), Value::Text(">".to_string()));
                self.loaded = Some(assets);
                println!("[MenuTile] RaceSexMenu コントロール提示を初期化しました");
                true
            }
            None => false,
        }
    }

    /// 種族の表示名 (RACE レコード FULL → 状態モデルの表示名)。
    fn race_display_name(
        &self,
        race_index: usize,
        vm: &ScriptVm,
        ctx: &EsmMasterContext,
    ) -> String {
        if let Some(edid) = RACE_EDIDS.get(race_index) {
            if let Ok(id) = vm.resolve_form_id(edid) {
                if let Some(rec) = ctx.race_map.get(&id) {
                    if let Some(full) = &rec.full_name {
                        if !full.is_empty() {
                            return full.clone();
                        }
                    }
                }
            }
        }
        RACES.get(race_index).copied().unwrap_or_default().to_string()
    }

    /// コントロールをタイルで描く。読み込み失敗時は false。
    /// 状態 (カーソル・性別・種族・髪) は毎回タイルへ供給する。
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        cursor: usize,
        is_female: bool,
        race_index: usize,
        hair_index: usize,
        vm: &ScriptVm,
        ctx: &EsmMasterContext,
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
        // 表示文字列はアセット借用前に確定させる (借用の分離)。
        let race_name = self.race_display_name(race_index, vm, ctx);
        let strings = self
            .loaded
            .as_ref()
            .expect("loaded")
            .strings
            .clone();
        let label = |key: &str| strings.get(key).cloned().unwrap_or_default();
        // (ラベル, 現在値, 下限, 上限, 表示値) — モジュール冒頭の対応。
        let rows: [(String, f32, f32, f32, String); SLIDER_ROWS] = [
            (
                label("sRSMSex"),
                if is_female { 1.0 } else { 0.0 },
                0.0,
                1.0,
                label(if is_female { "sFemale" } else { "sMale" }),
            ),
            (
                label("sRSMRace"),
                race_index as f32,
                0.0,
                (RACES.len() - 1) as f32,
                race_name,
            ),
            (
                label("sRSMHairStyle"),
                hair_index as f32,
                0.0,
                (HAIRS.len() - 1) as f32,
                HAIRS.get(hair_index).copied().unwrap_or_default().to_string(),
            ),
        ];
        let done_label = label("sDone");
        let back_label = label("sBack");

        let assets = self.loaded.as_mut().expect("loaded");
        // スライダー実体を確保する (不足分だけ複製)。
        while self.slider_instances.len() < SLIDER_ROWS {
            let roots = assets.menu.instantiate(SLIDER_TEMPLATE, ITEM_PARENT);
            if roots.is_empty() {
                return false;
            }
            self.slider_instances.extend(roots);
        }
        let TileAssets {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);

        menu.clear_dynamics();
        // アクティブリストは単一リスト 0 (モジュール冒頭参照)。
        menu.set_dynamic(ROOT, "user0", Value::Num(0.0));
        for (i, root) in self.slider_instances.iter().enumerate() {
            let (text, cur, low, high, display) = &rows[i];
            menu.set_dynamic_at(*root, "user0", Value::Num(0.0));
            menu.set_dynamic_at(*root, "string", Value::Text(text.clone()));
            menu.set_dynamic_at(*root, "user1", Value::Num(*cur));
            menu.set_dynamic_at(*root, "user2", Value::Num(*low));
            menu.set_dynamic_at(*root, "user3", Value::Num(*high));
            menu.set_dynamic_at(*root, "user5", Value::Text(display.clone()));
            menu.set_dynamic_at(*root, "user6", Value::Num(1.0));
            menu.set_dynamic_at(
                *root,
                "y",
                Value::Num(FIRST_ROW_Y + ROW_PITCH * i as f32),
            );
            menu.set_dynamic_at(
                *root,
                "mouseover",
                Value::Num(if cursor == i { 1.0 } else { 0.0 }),
            );
        }
        // 下部ボタン: Next = Done (確定)、Back = sBack (現行
        // モデルではフォーカス対象外、モジュール冒頭参照)。
        menu.set_dynamic(NEXT_BUTTON, "string", Value::Text(done_label));
        menu.set_dynamic(
            NEXT_BUTTON,
            "mouseover",
            Value::Num(if cursor == CURSOR_DONE { 1.0 } else { 0.0 }),
        );
        menu.set_dynamic(BACK_BUTTON, "string", Value::Text(back_label));
        menu.set_dynamic(BACK_BUTTON, "mouseover", Value::Num(0.0));

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items, batch);
        self.last_items = items;
        true
    }

    /// 直近の描画リスト (測定・検証用)。
    pub fn draw_items(&self) -> &[DrawItem] {
        &self.last_items
    }

    /// 名前指定タイルの矩形 (測定・検証用)。
    pub fn tile_box(&mut self, name: &str, screen_w: f32, screen_h: f32) -> Option<TileBox> {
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
        menu.tile_box(&env, name)
    }

    /// インデックス指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num_at(
        &mut self,
        tile: usize,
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
        menu.tile_trait_num_at(&env, tile, trait_name)
    }

    /// インデックス指定タイルの矩形 (測定・検証用)。
    pub fn tile_box_at(&mut self, tile: usize, screen_w: f32, screen_h: f32) -> Option<TileBox> {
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
        menu.tile_box_at(&env, tile)
    }

    /// インデックス指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string_at(
        &mut self,
        tile: usize,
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
        menu.tile_trait_string_at(&env, tile, trait_name)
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

    /// スライダー実体のルート一覧 (測定・検証用)。
    pub fn slider_instances(&self) -> &[usize] {
        &self.slider_instances
    }
}
