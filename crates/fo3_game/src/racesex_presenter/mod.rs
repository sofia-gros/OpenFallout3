//! RaceSexMenu のコントロール提示 (出荷 XML のタイル評価、
//! 全リスト対応)。
//!
//! 顔領域は描画メニュー提示 (`face_presenter`) が担い、本モジュール
//! は残るコントロール類を出荷 `menus/chargen/race_sex_menu.xml`
//! のタイルで提示する。状態と遷移は
//! `fo3_engine::chargen_menu::race_sex_state::RaceSexState`
//! (全 20 リスト・全スライダー) が正本で、本モジュールは
//! その項目列をタイルへ供給する配線だけを担う。
//!
//! 出荷 XML の枠組み (Fallout - Misc.bsa 実測):
//! - ルート `RaceSexMenu` の user0 = アクティブリスト番号。
//!   項目は user0 が一致するリストだけが visible 式で表示
//!   される。本提示は毎フレーム現在のリストの項目だけを
//!   実体化し、user0 へその番号を供給する。
//! - 項目の親は `RSM_Background` (表示帯 _top_bound 80 /
//!   _bot_bound 336)。項目の `_position` は自 y と表示帯から
//!   計算され、帯外の項目は visible 式で消える。長いリスト
//!   ではフォーカス項目が帯内に入るよう全項目の y を一様に
//!   ずらす (原典のリストスクロールと同じ観測結果)。
//! - `RSM_list_item_template` (320×36): ラベルは `string`、
//!   `_selected` は 0=N/A / 1=非選択 / 2=選択中。リンク項目
//!   のラベルは原典の書式 `%s %c` ('>') で「名前 >」になる。
//!   リストタイトルは先頭に `_is_header` 項目として置く。
//! - `RSM_slider_option_template` (320×64): 現在値は user1、
//!   下限 user2、上限 user3、表示値は user5。矢印グリフは
//!   io() の user1 / user2 を読む (ルート user1 / user2 の
//!   コメント「slider bar left / right」に対応するコード
//!   供給値で、値の実体は exe 側供給のため字形そのものを
//!   供給する。RACESEX-FULL-REPORT.md に明記)。
//! - `RSM_back_button` (id 4) / `RSM_next_button` (id 5) は
//!   text_box.xml の取り込みで、表示文字列はコードが
//!   `string` トレイトへ供給する。Next には sDone、Back に
//!   は sBack を供給し、存在しないボタンは文字列を空にする。
//! - ハイライトは各コントロールの `mouseover` トレイトが
//!   駆動する。キーボードフォーカスを mouseover へ供給する
//!   方式は PauseMenu 提示器と同じ殻の規約。
//!
//! 行の y はコード供給。先頭 (タイトル) は表示帯の上限 80、
//! ピッチは各テンプレートの height (項目 36 / スライダー 64)。

use fo3_engine::chargen_menu::race_sex_state::{RaceSexState, RsmFocus, RsmItemKind};
use fo3_engine::chargen_menu::{ChargenClickAction, ChargenClickZone};
use fo3_render::menu_tile::{DrawItem, Value};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

mod accessors;

/// RaceSexMenu の XML 定義 (出荷データ、`face_presenter` と同じ)。
const RACESEX_XML_PATH: &str = "menus/chargen/race_sex_menu.xml";
/// メニュールートと項目の親 (出荷 XML の名前)。
const ROOT: &str = "RaceSexMenu";
const ITEM_PARENT: &str = "RSM_Background";
/// 項目テンプレート (出荷 XML の名前)。
const ITEM_TEMPLATE: &str = "RSM_list_item_template";
const SLIDER_TEMPLATE: &str = "RSM_slider_option_template";
/// 下部ボタン (出荷 XML の名前)。
const BACK_BUTTON: &str = "RSM_back_button";
const NEXT_BUTTON: &str = "RSM_next_button";
/// 表示帯 (RSM_Background の _top_bound / _bot_bound、出荷 XML)。
const BAND_TOP: f32 = 80.0;
const BAND_BOTTOM: f32 = 336.0;
/// 項目ピッチ (各テンプレートの height、出荷 XML)。
const ITEM_PITCH: f32 = 36.0;
const SLIDER_PITCH: f32 = 64.0;

/// スライダー種別か (テンプレート振り分け)。
fn is_slider(kind: RsmItemKind) -> bool {
    matches!(
        kind,
        RsmItemKind::FacePresetSlider
            | RsmItemKind::HairColorPresetSlider
            | RsmItemKind::RgbSlider(_)
            | RsmItemKind::ShapeSlider(_)
            | RsmItemKind::ToneSlider(_)
    )
}

/// RaceSexMenu コントロールのタイル提示器。
pub struct RaceSexPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// 項目テンプレートの実体プール。
    item_instances: Vec<usize>,
    /// スライダーテンプレートの実体プール。
    slider_instances: Vec<usize>,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
    /// 直近の描画で登録したマウスクリック領域 (殻が
    /// `ChargenMenu.click_zones` へ写して消費する)。
    zones: Vec<ChargenClickZone>,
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
            item_instances: Vec::new(),
            slider_instances: Vec::new(),
            last_items: Vec::new(),
            zones: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let strings = fo3_engine::menu_strings::load_string_table()
            .as_map()
            .clone();
        match load_tile_assets(vfs, RACESEX_XML_PATH, strings) {
            Some(mut assets) => {
                // systemcolor パレットは正典ローダ (INI 既定値由来、
                // 全スロット) で差し替える。共有ローダ側の既定は
                // hudmain のみの仮値 (S-GUI-9) で、本メニューの
                // RSM_Background が使う `&terminal;` が引けず、
                // パネル背景と文字が白/灰に化けていた (実機所見
                // 2026-12-18、FACE-RENDER 実測)。
                assets.palette = fo3_engine::menu_strings::load_system_palette()
                    .as_map()
                    .clone();
                // スライダー矢印のグリフ (io user1 / user2)。
                // モジュール冒頭の注記参照。
                assets.io.insert("user1".to_string(), Value::Text("<".to_string()));
                assets.io.insert("user2".to_string(), Value::Text(">".to_string()));
                self.loaded = Some(assets);
                println!("[MenuTile] RaceSexMenu コントロール提示を初期化しました");
                true
            }
            None => false,
        }
    }

    /// コントロールをタイルで描く。読み込み失敗時は false。
    /// 状態 (アクティブリスト・フォーカス・全値) は毎回
    /// タイルへ供給する。
    pub fn render(
        &mut self,
        state: &RaceSexState,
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
        let items = state.items();
        let title = state.list_title(state.active_list);
        let done_label = state.label("sDone");
        let back_label = state.label("sBack");
        // レイアウト: 先頭にタイトル (項目テンプレート)、続いて
        // 項目列。y は累積ピッチ。
        let mut ys: Vec<f32> = Vec::with_capacity(items.len() + 1);
        let mut hs: Vec<f32> = Vec::with_capacity(items.len() + 1);
        let mut y = BAND_TOP;
        ys.push(y);
        hs.push(ITEM_PITCH);
        y += ITEM_PITCH;
        for item in &items {
            let h = if is_slider(item.kind) {
                SLIDER_PITCH
            } else {
                ITEM_PITCH
            };
            ys.push(y);
            hs.push(h);
            y += h;
        }
        // スクロール: フォーカス項目が表示帯へ入るよう一様にずらす。
        let mut offset = 0.0f32;
        if let RsmFocus::Item(i) = state.focus {
            let (fy, fh) = (ys[i + 1], hs[i + 1]);
            if fy + fh - offset > BAND_BOTTOM {
                offset = fy + fh - BAND_BOTTOM;
            }
            if fy - offset < BAND_TOP {
                offset = fy - BAND_TOP;
            }
            offset = offset.max(0.0);
        }
        let need_items = items.iter().filter(|i| !is_slider(i.kind)).count() + 1;
        let need_sliders = items.iter().filter(|i| is_slider(i.kind)).count();

        let assets = self.loaded.as_mut().expect("loaded");
        while self.item_instances.len() < need_items {
            let roots = assets.menu.instantiate(ITEM_TEMPLATE, ITEM_PARENT);
            if roots.is_empty() {
                return false;
            }
            self.item_instances.extend(roots);
        }
        while self.slider_instances.len() < need_sliders {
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
        menu.set_dynamic(ROOT, "user0", Value::Num(state.active_list as f32));
        // 未使用の実体は user0 = -1 で不可視にする。
        for &root in &self.item_instances {
            menu.set_dynamic_at(root, "user0", Value::Num(-1.0));
        }
        for &root in &self.slider_instances {
            menu.set_dynamic_at(root, "user0", Value::Num(-1.0));
        }
        let mut item_pool = self.item_instances.iter();
        let mut slider_pool = self.slider_instances.iter();
        // タイトル行 (ヘッダー)。
        let header = *item_pool.next().expect("header instance");
        menu.set_dynamic_at(header, "user0", Value::Num(state.active_list as f32));
        menu.set_dynamic_at(header, "string", Value::Text(title));
        menu.set_dynamic_at(header, "_is_header", Value::Num(1.0));
        menu.set_dynamic_at(header, "_selected", Value::Num(0.0));
        menu.set_dynamic_at(header, "y", Value::Num(ys[0] - offset));
        menu.set_dynamic_at(header, "mouseover", Value::Num(0.0));
        // クリック領域の実体対応 (項目添字 → タイル実体)。
        let mut row_roots: Vec<(usize, usize, bool)> = Vec::with_capacity(items.len());
        for (i, item) in items.iter().enumerate() {
            let focused = state.focus == RsmFocus::Item(i);
            let row_y = ys[i + 1] - offset;
            if is_slider(item.kind) {
                let root = *slider_pool.next().expect("slider instance");
                row_roots.push((i, root, true));
                let (value, low, high, display) = item.slider.clone().unwrap_or_default();
                menu.set_dynamic_at(root, "user0", Value::Num(state.active_list as f32));
                menu.set_dynamic_at(root, "string", Value::Text(item.label.clone()));
                menu.set_dynamic_at(root, "user1", Value::Num(value as f32));
                menu.set_dynamic_at(root, "user2", Value::Num(low as f32));
                menu.set_dynamic_at(root, "user3", Value::Num(high as f32));
                menu.set_dynamic_at(root, "user5", Value::Text(display));
                menu.set_dynamic_at(root, "user6", Value::Num(1.0));
                menu.set_dynamic_at(root, "y", Value::Num(row_y));
                menu.set_dynamic_at(
                    root,
                    "mouseover",
                    Value::Num(if focused { 1.0 } else { 0.0 }),
                );
            } else {
                let root = *item_pool.next().expect("item instance");
                row_roots.push((i, root, false));
                let label = match item.kind {
                    RsmItemKind::Link(_) => format!("{} >", item.label),
                    _ => item.label.clone(),
                };
                let selected = match item.kind {
                    RsmItemKind::SexChoice(_)
                    | RsmItemKind::RaceChoice(_)
                    | RsmItemKind::HairChoice(_)
                    | RsmItemKind::FacialHairChoice(_)
                    | RsmItemKind::EyeChoice(_) => {
                        if item.selected {
                            2.0
                        } else {
                            1.0
                        }
                    }
                    _ => 0.0,
                };
                menu.set_dynamic_at(root, "user0", Value::Num(state.active_list as f32));
                menu.set_dynamic_at(root, "string", Value::Text(label));
                menu.set_dynamic_at(root, "_selected", Value::Num(selected));
                menu.set_dynamic_at(root, "y", Value::Num(row_y));
                menu.set_dynamic_at(
                    root,
                    "mouseover",
                    Value::Num(if focused { 1.0 } else { 0.0 }),
                );
            }
        }
        // 下部ボタン: Next はトップ連鎖のリストでのみ有効、
        // Back は戻り先がある場合のみ (存在しない側は空文字)。
        menu.set_dynamic(
            NEXT_BUTTON,
            "string",
            Value::Text(if state.has_next() {
                done_label
            } else {
                String::new()
            }),
        );
        menu.set_dynamic(
            NEXT_BUTTON,
            "mouseover",
            Value::Num(if state.focus == RsmFocus::Next { 1.0 } else { 0.0 }),
        );
        menu.set_dynamic(
            BACK_BUTTON,
            "string",
            Value::Text(if state.has_back() {
                back_label
            } else {
                String::new()
            }),
        );
        menu.set_dynamic(
            BACK_BUTTON,
            "mouseover",
            Value::Num(if state.focus == RsmFocus::Back { 1.0 } else { 0.0 }),
        );

        // マウスクリック領域の登録: 描画と同じタイル矩形
        // (tile_box_at の実測) をそのまま当たり判定にする。
        // 表示帯の外へスクロールした行 (visible = 0) は
        // 登録しない。選択肢・リンク行は全面で決定、
        // スライダー行は左半分 = 減少 / 右半分 = 増加
        // (矢印グリフの位置に対応)。Back / Next はボタン
        // タイル自身の矩形で、存在するボタンのみ登録する。
        self.zones.clear();
        for &(i, root, slider) in &row_roots {
            let visible = menu
                .tile_trait_num_at(&env, root, "visible")
                .unwrap_or(1.0);
            if visible == 0.0 {
                continue;
            }
            let Some(b) = menu.tile_box_at(&env, root) else {
                continue;
            };
            let [bx, by, bw, bh] = b.rect;
            if slider {
                self.zones.push(ChargenClickZone {
                    rect: [bx, by, bw * 0.5, bh],
                    action: ChargenClickAction::Adjust(i, -1),
                });
                self.zones.push(ChargenClickZone {
                    rect: [bx + bw * 0.5, by, bw * 0.5, bh],
                    action: ChargenClickAction::Adjust(i, 1),
                });
            } else {
                self.zones.push(ChargenClickZone {
                    rect: [bx, by, bw, bh],
                    action: ChargenClickAction::Activate(i),
                });
            }
        }
        if state.has_back() {
            if let Some(b) = menu.tile_box(&env, BACK_BUTTON) {
                self.zones.push(ChargenClickZone {
                    rect: b.rect,
                    action: ChargenClickAction::Back,
                });
            }
        }
        if state.has_next() {
            if let Some(b) = menu.tile_box(&env, NEXT_BUTTON) {
                self.zones.push(ChargenClickZone {
                    rect: b.rect,
                    action: ChargenClickAction::Next,
                });
            }
        }

        let items_draw = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items_draw, batch);
        self.last_items = items_draw;
        true
    }
}
