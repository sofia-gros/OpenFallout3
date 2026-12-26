//! Pip-Boy 3 面 (Stats / Items / Data) のタイル提示。
//!
//! 出荷 `menus/main/stats_menu.xml` / `inventory_menu.xml` /
//! `map_menu.xml` を `fo3_render::menu_tile` で評価し、従来の
//! 手描き提示 (`pipboy_render`) を置き換える。データモデルと
//! 状態遷移は `crate::pipboy`、実データ供給は
//! `crate::pipboy_wiring` (スナップショット) と本モジュールの
//! `feed::build_feed` (装備・選択中レコード等の描画時供給) が担い、
//! 本モジュールは提示のみを行う。読み込み失敗時は false を返し、
//! 呼び出し側が手描き提示へフォールバックする。
//!
//! コード供給値の根拠 (全て出荷 XML / レコード / 逆コンパイル):
//! - Stats 見出しカードの _Value は io() の user5..user8 を copy
//!   する (stats_menu.xml のカード定義)。書式は XML コメントの
//!   最長例 (HP 333/333 / AP 99/99 / XP 13333/13333 / LVL 13) に
//!   従い "現在/最大" の組で供給する。XP の次レベル値は供給元の
//!   無い間 (`PipStatsData::xp_next_level` = 0) は現在値のみ。
//! - 部位メーターの _Value は meter.xml の定義域 0.0..=1.0 の割合。
//!   部位 AV (25..31) と図の部位 (頭/胴/左腕/右腕/左脚/右脚) の
//!   対応は AV インデックス表の並び順と XML の部位並びが一致する
//!   ことによる (脳 = 31 は人体図に無い)。
//! - 所持品の個数つき表示名 "%s (%d)" は逆コンパイルの UI 文字列
//!   組立 (hotkeyswheel.cpp の str_FormatCount)。
//! - タブボタンラベルは文字列テーブルの実値が VM 上に無いため
//!   (S-GUI-8)、従来の手描き提示が使ってきたタブ名 (データ
//!   モデルのタブ呼称) をコード供給文字列として渡す。タブの
//!   幾何 (幅・位置・選択) は全て出荷 XML の式が決める。
//!
//! 原典側にしか無い / 供給元の無い項目はシームとして明示する:
//! - 文字列テーブル (`&-sX;` の実値): S-GUI-8。題字・カード名・
//!   タブライン以外のボタン文言は空文字列で解決する。
//! - プレイヤーの放射線量 (StatsMenu user1 / user2): 保持ストアが
//!   エンジンに無いため供給しない。Status 面のサブモード
//!   (CND/RAD/EFF) も状態モデルに無いため XML 既定の CND (0) の
//!   まま (RAD/EFF サブページはサブモードの供給元ができてから)。
//! - アクティブ効果一覧 (stats_effects_container): 効果の保持
//!   ストアが無い (S-MF-1 の効果適用の残件) ため 0 件で供給し、
//!   XML 側の「効果なし」表示がそのまま出る。
//! - カルマの称号・画像 (stats_karma_alignment / _title /
//!   _image): 称号文字列と画像の選択規則は exe / 文字列テーブル
//!   側で未到達のため供給しない (数値自体は General 面の派生行
//!   ではなく見出しにも出ないのが原典の構成)。
//! - ローカル / ワールドマップの画像とマーカー配置: マップ
//!   テクスチャの生成機構と、ワールド座標 → テクスチャ座標
//!   [0,1] の射影 (WRLD の地図範囲) がエンジンに無いため、
//!   ParentImage は XML 既定 (不可視) のままにし、マーカー
//!   テンプレートの実体化も行わない。枠・見出し・タブ・一覧は
//!   全て描く (レポートの S-GUI-6 残件参照)。
//! - アイテムのコンディション (ConditionInfo): 所持品に部位別の
//!   耐久保持が無いため表示しない。ALCH の効果文 (EffectsInfo)
//!   も効果文字列の合成規則が未到達のため表示しない。
//! - フォント ID 対応表・systemcolor・resolutionconverter は
//!   `tile_assets` 側のシーム (S-GUI-9 / 10 / 11)。
//! - mouseover は入力配線が描画経路に届いていないため 0 固定
//!   (他提示器と同じ)。

mod feed;
mod items;
mod map;
mod measure;
mod stats;

use std::collections::HashMap;

use fo3_render::menu_tile::DrawItem;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::pipboy::{PipBoyState, PipPage};
use crate::tile_assets::{load_tile_assets, TileAssets};

pub use feed::{
    build_feed, PipBoyFeed, SelectedAvFeed, SelectedItemFeed, SelectedNoteFeed,
};
pub use measure::PipBoyHit;

/// 1 メニュー分の提示スロット (遅延読み込み + 実体キャッシュ)。
struct MenuSlot {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// リストコンテナ名 → テンプレート実体のルート列。
    instances: HashMap<String, Vec<usize>>,
    /// タブラインのボタン実体ルート列。
    tab_instances: Vec<usize>,
}

impl MenuSlot {
    fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            instances: HashMap::new(),
            tab_instances: Vec::new(),
        }
    }

    /// VFS からメニュー一式を読み込む。失敗時は false。
    fn load(&mut self, vfs: &mut VfsManager, path: &str, strings: HashMap<String, String>) -> bool {
        if self.load_failed {
            return false;
        }
        if self.loaded.is_some() {
            return true;
        }
        match load_tile_assets(vfs, path, strings) {
            Some(assets) => {
                self.loaded = Some(assets);
                println!("[MenuTile] Pip-Boy {path} タイル提示を初期化しました");
                true
            }
            None => {
                self.load_failed = true;
                false
            }
        }
    }
}

/// Pip-Boy 3 面のタイル提示器。初回表示時に VFS から読み込む。
pub struct PipBoyPresenter {
    stats_slot: MenuSlot,
    items_slot: MenuSlot,
    map_slot: MenuSlot,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
}

impl Default for PipBoyPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl PipBoyPresenter {
    pub fn new() -> Self {
        Self {
            stats_slot: MenuSlot::new(),
            items_slot: MenuSlot::new(),
            map_slot: MenuSlot::new(),
            last_items: Vec::new(),
        }
    }

    /// 現在ページをタイルで描く。読み込み失敗時は false を返し、
    /// 呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        state: &PipBoyState,
        feed: &PipBoyFeed,
        batch: &mut TextBatch,
        vfs: &mut VfsManager,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        if !state.open {
            return false;
        }
        match state.page {
            PipPage::Stats => self.render_stats(state, feed, batch, vfs, screen_w, screen_h),
            PipPage::Items => self.render_items(state, feed, batch, vfs, screen_w, screen_h),
            PipPage::Data => self.render_map(state, feed, batch, vfs, screen_w, screen_h),
        }
    }
}

/// Pip-Boy 論理キャンバス寸法 (`menus/globals.xml`: `_pipboy_width` / `_pipboy_height`)。
pub const PIPBOY_LOGICAL_W: f32 = 1024.0;
pub const PIPBOY_LOGICAL_H: f32 = 768.0;

/// 窓寸法 `(screen_w, screen_h)` に対する Pip-Boy 1024×768 キャンバスの
/// 中央配置オフセットと等比スケール `(bx, by, scale)` を返す。
pub fn pipboy_viewport(screen_w: f32, screen_h: f32) -> (f32, f32, f32) {
    let scale = (screen_w / PIPBOY_LOGICAL_W)
        .min(screen_h / PIPBOY_LOGICAL_H)
        .max(0.25);
    let bx = (screen_w - PIPBOY_LOGICAL_W * scale) * 0.5;
    let by = (screen_h - PIPBOY_LOGICAL_H * scale) * 0.5;
    (bx, by, scale)
}

/// Pip-Boy 論理空間 (1024×768) で生成された描画アイテム列を、
/// 窓中央の等比ビューポートへ写像して `TextBatch` へ発行する。
pub(super) fn emit_pipboy_items(
    items: &[DrawItem],
    batch: &mut TextBatch,
    screen_w: f32,
    screen_h: f32,
) {
    let (bx, by, scale) = pipboy_viewport(screen_w, screen_h);
    // Pip-Boy CRT 背景パネル (3D 背景の透けによる視認性低下を防止)
    batch.add_rect(
        bx,
        by,
        PIPBOY_LOGICAL_W * scale,
        PIPBOY_LOGICAL_H * scale,
        [0.01, 0.05, 0.02, 0.94],
    );
    let transformed: Vec<DrawItem> = items
        .iter()
        .map(|item| match item {
            DrawItem::Image {
                tile,
                rect: [rx, ry, rw, rh],
                texture,
                uv,
                color,
            } => DrawItem::Image {
                tile: tile.clone(),
                rect: [bx + rx * scale, by + ry * scale, rw * scale, rh * scale],
                texture: texture.clone(),
                uv: *uv,
                color: *color,
            },
            DrawItem::Text {
                tile,
                texture,
                color,
                glyphs,
            } => DrawItem::Text {
                tile: tile.clone(),
                texture: texture.clone(),
                color: *color,
                glyphs: glyphs
                    .iter()
                    .map(|g| fo3_render::menu_tile::DrawGlyph {
                        rect: [
                            bx + g.rect[0] * scale,
                            by + g.rect[1] * scale,
                            g.rect[2] * scale,
                            g.rect[3] * scale,
                        ],
                        uv: g.uv,
                    })
                    .collect(),
            },
        })
        .collect();
    fo3_render::menu_tile::emit_batch(&transformed, batch);
}

/// 文字列テーブルの空解決表 (S-GUI-8)。未解決参照がそのまま
/// 描画されないよう、対象キーを全て空文字列で解決しておく。
fn empty_strings(keys: &[&str]) -> HashMap<String, String> {
    keys.iter()
        .map(|k| (k.to_string(), String::new()))
        .collect()
}
