//! ContainerMenu (コンテナ) のタイル提示 (S-GUI-22)。
//!
//! 出荷 `menus/container_menu.xml` (class `&ContainerMenu;`、
//! メニュー種別 1008) を `fo3_render::menu_tile` で評価する。
//! 個数指定中は出荷 `menus/quantity_menu.xml` (種別 1016) を
//! 重ねて描く。状態と受け渡しの意味論は中核
//! (`fo3_engine::ui::ContainerUiState`) が担い、本モジュールは
//! 提示のみを行う。読み込み失敗時は false を返し、呼び出し側が
//! 最小の手描きフォールバックへ切り替える。
//!
//! コード供給値の根拠 (全て出荷 XML / レコードから読む):
//! - CM_ContainerTitle の string は XML が "Set in code" と明記
//!   する。ベース CONT の FULL (無ければ EDID) を供給する。
//! - CM_Items_CapsLabel の string も "Set in code"。プレイヤーの
//!   キャップ所持数 (Caps001) を数値文字列で供給する (Pip-Boy
//!   見出しのキャップ表示と同じ素の数値表記)。
//! - リスト行は CM_list_template を各リストへ複製し、行文字列・
//!   _y 累積・listindex を供給する (list_box_template.xml の規約。
//!   共通手順は `pipboy_presenter::feed::feed_list` を再利用)。
//!   行文字列の個数つき書式 "%s (%d)" は逆コンパイルの UI 文字列
//!   組立 (hotkeyswheel.cpp の str_FormatCount) が根拠で、1 個の
//!   ときは名前のみ。
//! - 行の装備中マーカー (CM_list_template_ItemMarker) は XML が
//!   "Set in code" とする visible を、プレイヤー側ペインの装備中
//!   アイテムにだけ立てる。
//! - CM_ItemData (item_stats_display.xml の取込) の各カードは
//!   _Value と visible が "Set in code"。選択中アイテムについて
//!   重量 (WeightInfo) と価値 (ValueInfo) をレコードから、武器
//!   ダメージ (DPSInfo) と防具 DR (DamageResistInfo) は供給元が
//!   ある場合にだけ供給する。状態 (CND) は個体ごとの保持ストアが
//!   無いため供給しない (カードは XML 既定で非表示のまま)。
//! - CM_ItemIcon の filename は選択中アイテムの ICON (武器 /
//!   薬物 / 弾薬レコードが保持する種別のみ)。
//! - CM_ArrowIcon は XML が "Switch arrow direction based on
//!   item flow" とする。user0 = 1 で右向き (_filename_1)、2 で
//!   左向き (_filename_2)。フォーカスがプレイヤー側なら渡す方向
//!   (右)、コンテナ側なら取る方向 (左) を供給する。
//! - QuantityMenu の QM_AmountMeter は user0 = 最大個数、
//!   user2 = 現在値が XML の規約 ("Max amount" / "value is set
//!   in code")。QM_AmountChosen の文字列は XML の式が
//!   _Value × user0 を `round` 演算子で丸めて導く。
//!
//! シーム:
//! - 文字列テーブル (`&-sInventoryItems;` 等の実値) は S-GUI-8。
//!   未解決の参照がそのまま描画されないよう空文字列で解決する。
//! - フィルタ切替 (XML の矢印 ID 0/1/2/5/6/7、原典
//!   FUN_0063bd00 の case 0/1/2/5/6/7) のカテゴリ分類は
//!   exe 側の FilterFn (FUN_0063aa30) 依存で未実装。矢印は
//!   XML 既定 (表示) のままにする (S-GUI-22 残件)。

mod feed;
mod measure;

use std::collections::HashMap;

use fo3_engine::ui::container::{ContainerPane, ContainerStack, ContainerUiState, CAPS_FORM_ID};
use fo3_engine::GameState;
use fo3_esm::FormId;
use fo3_render::menu_tile::{DrawItem, Value};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

use feed::{child_tile, ensure_instances, feed_list, fmt_value, item_display_name};

pub use feed::item_display_name as format_row_label;
pub use measure::ContainerHit;

/// 描画時に必要な供給値 (実ゲーム状態からのプレーンな写し)。
#[derive(Clone, Debug, Default)]
pub struct ContainerFeed {
    /// コンテナ表示名。
    pub title: String,
    /// コンテナ側の行 (状態の保持順 = 名前順)。
    pub container_rows: Vec<ContainerStack>,
    /// プレイヤー側の行 (名前順)。
    pub player_rows: Vec<ContainerStack>,
    /// フォーカス中ペイン。
    pub pane: ContainerPane,
    /// プレイヤー側の選択行。
    pub player_sel: usize,
    /// コンテナ側の選択行。
    pub container_sel: usize,
    /// プレイヤーのキャップ所持数。
    pub caps: u32,
    /// 装備中の FormID (行マーカー供給用)。
    pub equipped: Vec<FormId>,
    /// 選択中アイテムの情報面供給値。
    pub selected: Option<SelectedFeed>,
    /// 個数指定中なら (最大個数, 現在値)。
    pub pending: Option<(u32, u32)>,
}

/// 選択中アイテムの情報面 (CM_ItemData / CM_ItemIcon) 供給値。
#[derive(Clone, Debug, Default)]
pub struct SelectedFeed {
    /// 重量 (1 個分)。
    pub weight: f32,
    /// 価値 (1 個分、キャップ)。
    pub value: u32,
    /// 武器の基礎ダメージ (DPSInfo)。
    pub damage: Option<u16>,
    /// 防具のダメージ抵抗 (DamageResistInfo)。
    pub armor_dr: Option<f32>,
    /// アイコン画像パス (ICON)。
    pub icon: Option<String>,
}

/// 実ゲーム状態から供給値を組み立てる。
pub fn build_feed(state: &ContainerUiState, game: &GameState) -> ContainerFeed {
    let ctx = &game.master_context;
    let player_rows = ContainerUiState::player_rows(&game.inventory);
    let equipment = game.combat.player_equipment();
    let mut equipped = Vec::new();
    if let Some(w) = equipment.equipped_weapon() {
        equipped.push(w);
    }
    equipped.extend(equipment.equipped_armor().iter().copied());

    let selected_stack = state.selected_stack(&game.inventory);
    let selected = selected_stack.map(|stack| {
        let fid = stack.form_id;
        let mut feed = SelectedFeed {
            weight: fo3_engine::ui::container::item_weight(ctx, fid),
            value: fo3_engine::ui::container::item_value(ctx, fid),
            ..Default::default()
        };
        if let Some(w) = ctx.weapon_map.get(&fid) {
            feed.damage = Some(w.damage);
            feed.icon = w.icon.clone();
        } else if let Some(a) = ctx.armor_map.get(&fid) {
            feed.armor_dr = Some(fo3_engine::combat::armor_data::armor_rating(a));
        } else if let Some(a) = ctx.alch_map.get(&fid) {
            feed.icon = a.icon.clone();
        } else if let Some(a) = ctx.ammo_map.get(&fid) {
            feed.icon = a.icon.clone();
        }
        feed
    });

    ContainerFeed {
        title: state.title.clone(),
        container_rows: state.items.clone(),
        player_rows,
        pane: state.pane,
        player_sel: state.player_sel,
        container_sel: state.container_sel,
        caps: game.inventory.get_count(CAPS_FORM_ID),
        equipped,
        selected,
        pending: state.pending.as_ref().map(|p| (p.max, p.amount)),
    }
}

/// ContainerMenu のタイル提示器。初回表示時に VFS から読み込む。
pub struct ContainerPresenter {
    loaded: Option<TileAssets>,
    quantity_loaded: Option<TileAssets>,
    load_failed: bool,
    instances: HashMap<String, Vec<usize>>,
    last_items: Vec<DrawItem>,
}

impl Default for ContainerPresenter {
    fn default() -> Self {
        Self::new()
    }
}

/// 文字列テーブルの未確定参照を空で解決するためのキー一覧
/// (S-GUI-8。実値が確定したものから差し替える)。
const EMPTY_STRING_KEYS: &[&str] = &[
    "sInventoryItems",
    "sTakeAll",
    "sExit",
    "sHowMany",
    "sOK",
    "sCancel",
    "sPCMenuHintA",
    "sPCMenuHintE",
    "sInventoryDamageResistance",
    "sInventoryDamage",
    "sInventoryWeightUpper",
    "sInventoryValue",
    "sInventoryCondition",
];

fn empty_strings() -> HashMap<String, String> {
    EMPTY_STRING_KEYS
        .iter()
        .map(|k| (k.to_string(), String::new()))
        .collect()
}

impl ContainerPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            quantity_loaded: None,
            load_failed: false,
            instances: HashMap::new(),
            last_items: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        match load_tile_assets(vfs, "menus/container_menu.xml", empty_strings()) {
            Some(assets) => {
                self.loaded = Some(assets);
                println!("[MenuTile] ContainerMenu タイル提示を初期化しました");
                true
            }
            None => false,
        }
    }

    fn load_quantity(&mut self, vfs: &mut VfsManager) -> bool {
        if self.quantity_loaded.is_some() {
            return true;
        }
        match load_tile_assets(vfs, "menus/quantity_menu.xml", empty_strings()) {
            Some(assets) => {
                self.quantity_loaded = Some(assets);
                true
            }
            None => false,
        }
    }

    /// コンテナメニューをタイルで描く。読み込み失敗時は false。
    pub fn render(
        &mut self,
        feed: &ContainerFeed,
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
        if feed.pending.is_some() && !self.load_quantity(vfs) {
            self.load_failed = true;
            return false;
        }
        let mut items = Vec::new();
        if !self.render_container(feed, screen_w, screen_h, &mut items) {
            return false;
        }
        if feed.pending.is_some() {
            if !self.render_quantity(feed, screen_w, screen_h, &mut items) {
                return false;
            }
        }
        fo3_render::menu_tile::emit_batch(&items, batch);
        self.last_items = items;
        true
    }

    fn render_container(
        &mut self,
        feed: &ContainerFeed,
        screen_w: f32,
        screen_h: f32,
        out: &mut Vec<DrawItem>,
    ) -> bool {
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

        // 行実体の確保 (両リスト分)。
        let total = feed.player_rows.len().max(feed.container_rows.len());
        if !ensure_instances(
            menu,
            &mut self.instances,
            "CM_list_template",
            "CM_Items_InventoryList",
            total,
        ) || !ensure_instances(
            menu,
            &mut self.instances,
            "CM_list_template",
            "CM_Container_InventoryList",
            total,
        ) {
            return false;
        }
        let player_instances = self
            .instances
            .get("CM_Items_InventoryList")
            .cloned()
            .unwrap_or_default();
        let container_instances = self
            .instances
            .get("CM_Container_InventoryList")
            .cloned()
            .unwrap_or_default();

        menu.clear_dynamics();
        menu.set_dynamic(
            "CM_ContainerTitle",
            "string",
            Value::Text(feed.title.clone()),
        );
        menu.set_dynamic(
            "CM_Items_CapsLabel",
            "string",
            Value::Text(format!("{}", feed.caps)),
        );

        // 両ペインのリスト供給。ハイライトはフォーカス中ペイン
        // のみ (feed_list の selection = None で隠れる)。
        let player_names: Vec<String> = feed
            .player_rows
            .iter()
            .map(|r| item_display_name(&r.name, r.count))
            .collect();
        let container_names: Vec<String> = feed
            .container_rows
            .iter()
            .map(|r| item_display_name(&r.name, r.count))
            .collect();
        let player_sel = (feed.pane == ContainerPane::Player).then_some(feed.player_sel);
        let container_sel =
            (feed.pane == ContainerPane::Container).then_some(feed.container_sel);
        if !feed_list(
            menu,
            &env,
            fonts,
            "CM_Items_InventoryList",
            "CM_list_template_container",
            &player_instances,
            &player_names,
            player_sel,
            370.0,
        ) || !feed_list(
            menu,
            &env,
            fonts,
            "CM_Container_InventoryList",
            "CM_list_template_container",
            &container_instances,
            &container_names,
            container_sel,
            370.0,
        ) {
            return false;
        }

        // 装備中マーカーはテンプレートの子画像へ供給する
        // (プレイヤー側ペインの装備中アイテムのみ)。
        for (i, &root) in player_instances.iter().enumerate() {
            let Some(row) = feed.player_rows.get(i) else {
                break;
            };
            if feed.equipped.contains(&row.form_id) {
                if let Some(marker) =
                    child_tile(menu, &env, root, "CM_list_template_ItemMarker")
                {
                    menu.set_dynamic_at(marker, "visible", Value::Num(1.0));
                }
            }
        }

        // 流れ方向の矢印 (XML の user0 規約: 1 = 右、2 = 左)。
        menu.set_dynamic("CM_ArrowIcon", "visible", Value::Num(1.0));
        menu.set_dynamic(
            "CM_ArrowIcon",
            "user0",
            Value::Num(match feed.pane {
                ContainerPane::Player => 1.0,
                ContainerPane::Container => 2.0,
            }),
        );

        // 選択中アイテムの情報面とアイコン。
        if let Some(sel) = &feed.selected {
            menu.set_dynamic("WeightInfo", "visible", Value::Num(1.0));
            menu.set_dynamic(
                "WeightInfo",
                "_Value",
                Value::Text(fmt_value(sel.weight)),
            );
            menu.set_dynamic("ValueInfo", "visible", Value::Num(1.0));
            menu.set_dynamic(
                "ValueInfo",
                "_Value",
                Value::Text(format!("{}", sel.value)),
            );
            if let Some(dmg) = sel.damage {
                menu.set_dynamic("DPSInfo", "visible", Value::Num(1.0));
                menu.set_dynamic("DPSInfo", "_Value", Value::Text(format!("{dmg}")));
            }
            if let Some(dr) = sel.armor_dr {
                menu.set_dynamic("DamageResistInfo", "visible", Value::Num(1.0));
                menu.set_dynamic(
                    "DamageResistInfo",
                    "_Value",
                    Value::Text(fmt_value(dr)),
                );
            }
            if let Some(icon) = &sel.icon {
                menu.set_dynamic("CM_ItemIcon", "filename", Value::Text(icon.clone()));
                menu.set_dynamic("CM_ItemIcon", "visible", Value::Num(1.0));
            }
        }

        out.extend(menu.draw(&env, atlas.as_ref(), 1.0));
        true
    }

    fn render_quantity(
        &mut self,
        feed: &ContainerFeed,
        screen_w: f32,
        screen_h: f32,
        out: &mut Vec<DrawItem>,
    ) -> bool {
        let (max, amount) = feed.pending.expect("pending");
        let assets = self.quantity_loaded.as_mut().expect("quantity loaded");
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
        // XML の規約: user0 = 最大個数、user2 = コード設定値。
        // QM_AmountChosen の表示数は XML の式が導く。
        menu.set_dynamic("QM_AmountMeter", "user0", Value::Num(max as f32));
        menu.set_dynamic("QM_AmountMeter", "user2", Value::Num(amount as f32));
        out.extend(menu.draw(&env, atlas.as_ref(), 1.0));
        true
    }
}
