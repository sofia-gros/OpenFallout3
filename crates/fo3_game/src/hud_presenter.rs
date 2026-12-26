//! HUD (hud_main_menu.xml) のタイル提示。
//!
//! 出荷 `menus/main/hud_main_menu.xml` を `fo3_render::menu_tile` で
//! 評価する。HUD の各分岐 (ReticleCenter / Subtitles / Messages 等)
//! は原典でもコードがタイルを生成・配置する構造であり、本提示器は
//! そのコード側の役割を担う:
//! - クロスヘア: hudtemplates.xml の template_reticle_center を
//!   ReticleCenter 分岐へ実体化する。表示可否の規則は
//!   `hud::crosshair_visible` (HUD 忠実度レーンの正典ルール) が
//!   決め、本提示器は描画機構のみを持つ。従来の手描き
//!   (hud/crosshair.rs のパルス付き矩形) は置き換え済み。
//!   対象を捉えている間は画像が user1 (glow_crosshair_filled.dds)
//!   へ切り替わる — 切替先はテンプレート自身の user0 / user1
//!   トレイトから読む (パスを埋め込まない)。
//! - 字幕: template_justify_center_text を Subtitles 分岐へ
//!   実体化し、アクティブな字幕文字列を供給する。従来の手描き
//!   字幕 (接頭辞なし本文のみ・画面下部) は置き換え済み。
//! - コーナー通知 (Messages 分岐): 中核から継ぎ目経由で届く
//!   通知キュー (S-HUD-1 (a)、状態管理は
//!   [`crate::hud_message_state`]) を表示順に実体化する。
//!   受け皿は template_message_bracket / _icon /
//!   template_justify_left_text (alpha 0・不可視の定義で、
//!   コードがフェードインさせる前提)。
//! - 体力 / AP メーター: [`crate::hud_meters`] が HitPoints /
//!   ActionPoints 分岐へ実体化し、AV ストアの実値
//!   (`fo3_engine::hud_state::player_vitals`) で幅を駆動する。
//! - Compass / Info / EnemyHealth / SneakMeter: `branches`
//!   サブモジュールが出荷テンプレートを実体化し、中核の供給値
//!   (`fo3_engine::hud_state` の branches) で駆動する。
//! - 表示可否: 各分岐の出し分けは呼び出し側が正典ルール
//!   (`crate::hud::hud_chrome_visible` / `hud_subtitles_visible`)
//!   で決めて HudFrame へ渡す。本提示器は機構のみを持ち、隠れる
//!   フレームでは対象分岐の実体を全て visible=0 にする。
//!
//! 配置のシーム (S-GUI-16): 分岐の画面位置は原典ではコードが
//! 決める (XML の分岐 rect に x/y が無い)。ReticleCenter は
//! 画面中央とし、分岐寸法 (63×75) とテンプレート内オフセット
//! (+2, +9) から合成する。Subtitles (800×110) は画面下部中央・
//! 下端マージン 20、Messages は左上、メーター分岐は左右の下隅。
//! いずれも exe 側の実値は未到達で、本モジュール群の定数として
//! 分離する。ReticleCenter / Subtitles / メーター分岐は locus
//! でないため実体へ絶対座標を供給し、Messages は locus のため
//! 分岐原点を供給すれば子が相対座標で付いてくる。

use std::collections::HashMap;
use std::time::Instant;

use fo3_engine::hud_state::{
    HudCompass, HudEnemyHealth, HudInfoPrompt, HudNotification, HudSneak, HudWeaponStatus,
    PlayerVitals,
};
use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

mod branches;
mod ensure;
mod messages;
mod reticle;
mod subtitles;
mod weapon;

use crate::hud_message_state::HudMessageDisplay;
use crate::hud_meters::{
    drive_meter, hide_meter, MeterInstances, METER_MARGIN_X, METER_MARGIN_Y,
};
use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// Subtitles 分岐の下端マージン (S-GUI-16)。
const SUBTITLE_BOTTOM_MARGIN: f32 = 20.0;
/// Messages 分岐の画面左・上マージン (S-GUI-16)。
const MESSAGES_MARGIN_X: f32 = 24.0;
const MESSAGES_MARGIN_Y: f32 = 24.0;

/// 1 フレーム分の HUD 入力 (状態は呼び出し側が持つ)。
pub struct HudFrame<'a> {
    /// クロスヘア表示可否 (hud::crosshair_visible の結果)。
    pub crosshair_visible: bool,
    /// 字幕分岐の表示可否 (hud::hud_subtitles_visible の結果)。
    /// false の間は字幕実体を全て隠す (状態自体は呼び出し側が保持)。
    pub subtitles_visible: bool,
    /// コーナー通知 (Messages 分岐) の表示可否
    /// (hud::hud_chrome_visible の結果)。false の間も通知の取り込みと
    /// 経過は進めるが、描画はしない。
    pub notifications_visible: bool,
    /// 体力 / AP メーター分岐の表示可否
    /// (hud::hud_chrome_visible の結果)。
    pub meters_visible: bool,
    /// アクティブな字幕の本文 (呼び出し側で決定的順序に整列済み)。
    pub subtitles: &'a [String],
    /// このフレームで中核から届いたコーナー通知 (表示順)。
    pub new_notifications: &'a [HudNotification],
    /// プレイヤーの体力 / AP / 部位状態 (AV ストアの実値)。
    pub vitals: PlayerVitals,
    /// クロスヘアがインタラクト対象を捉えているか
    /// (レティクルの filled 画像切替の駆動)。
    pub interact_focused: bool,
    /// Compass 分岐の供給値 (方位とアイコン列)。
    pub compass: &'a HudCompass,
    /// Info 分岐のプロンプト (対象が無ければ None)。
    pub info: Option<&'a HudInfoPrompt>,
    /// EnemyHealth 分岐の供給値 (対象が無ければ None)。
    pub enemy_health: Option<&'a HudEnemyHealth>,
    /// SneakMeter 分岐の供給値。
    pub sneak: &'a HudSneak,
    /// 分岐群の表示可否 (hud::hud_chrome_visible の結果)。
    pub branches_visible: bool,
    /// Info 分岐の `_PCButtonText` (起動キーの表示名)。
    pub activate_key_label: &'a str,
    /// 装備武器の残弾・耐久度 (CND) スナップショット (未装備時は None)。
    pub weapon: Option<&'a HudWeaponStatus>,
}

/// HUD のタイル提示器。初回表示時に VFS から読み込む。
pub struct HudPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    opened_at: Option<Instant>,
    /// template_reticle_center の実体 (reticle_center image) の index。
    reticle_instance: Option<usize>,
    /// 現在レティクルへ供給している filename (user0 / user1 の選択結果)。
    reticle_filename: String,
    /// template_justify_center_text の実体 (text) の index 列。
    subtitle_instances: Vec<usize>,
    /// コーナー通知の表示状態 (順序・経過・不透明度)。
    display: HudMessageDisplay,
    /// 前回 render 呼び出し時刻 (通知の経過時間を進めるため)。
    last_tick: Option<Instant>,
    /// template_justify_left_text の実体 (text) の index 列。
    message_text_instances: Vec<usize>,
    /// template_message_bracket の実体 (image) の index。
    message_bracket_instance: Option<usize>,
    /// template_message_icon の実体 (image) の index。
    message_icon_instance: Option<usize>,
    /// HitPoints 側の実体 (bracket / background / meter) の index。
    hp_instances: Option<MeterInstances>,
    /// ActionPoints 側の実体 (同上)。
    ap_instances: Option<MeterInstances>,
    /// 装備武器の残弾・CND 実体 (`ActionPoints` 分岐内)。
    weapon_hud: Option<weapon::WeaponHudInstances>,
    /// 分岐群の実体 (Compass / Info / EnemyHealth / SneakMeter)。
    branches: branches::BranchInstances,
    /// 直近の描画リストのタイル名列。検証・診断用
    /// (active_messages / reticle_filename と同じ位置付け)。
    last_draw_tiles: Vec<String>,
}

impl Default for HudPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl HudPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            opened_at: None,
            reticle_instance: None,
            reticle_filename: String::new(),
            subtitle_instances: Vec::new(),
            display: HudMessageDisplay::new(),
            last_tick: None,
            message_text_instances: Vec::new(),
            message_bracket_instance: None,
            message_icon_instance: None,
            hp_instances: None,
            ap_instances: None,
            weapon_hud: None,
            branches: branches::BranchInstances::default(),
            last_draw_tiles: Vec::new(),
        }
    }

    /// 表示中のコーナー通知 (表示順)。検証・診断用。
    pub fn active_messages(&self) -> &[crate::hud_message_state::ActiveHudMessage] {
        self.display.active()
    }

    /// 現在レティクルへ供給している画像パス (user0 / user1 の選択結果)。
    pub fn reticle_filename(&self) -> &str {
        &self.reticle_filename
    }

    /// 直近の描画リストに含まれたタイル名列。検証・診断用。
    pub fn last_draw_tiles(&self) -> &[String] {
        &self.last_draw_tiles
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        match load_tile_assets(vfs, "menus/main/hud_main_menu.xml", HashMap::new()) {
            Some(assets) => {
                self.loaded = Some(assets);
                println!("[MenuTile] HUD タイル提示を初期化しました");
                true
            }
            None => false,
        }
    }

    /// HUD をタイルで描く。読み込み失敗時は false を返し、
    /// 呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        frame: &HudFrame,
        batch: &mut TextBatch,
        vfs: &mut VfsManager,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        // 通知の取り込みと経過は読み込み成否によらず進める
        // (失敗時に通知が滞留しないため)。
        self.display.ingest(frame.new_notifications);
        let now = Instant::now();
        let dt = self
            .last_tick
            .map(|t| now.duration_since(t).as_secs_f32())
            .unwrap_or(0.0);
        self.last_tick = Some(now);
        self.display.advance(dt);

        if self.load_failed {
            return false;
        }
        if self.loaded.is_none() && !self.load(vfs) {
            self.load_failed = true;
            return false;
        }
        let opened = *self.opened_at.get_or_insert_with(Instant::now);
        let assets = self.loaded.as_mut().expect("loaded");
        let TileAssets {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = assets;

        // 実体の確保は ensure サブモジュール (不足分だけ複製)。
        if !ensure::ensure_instances(
            menu,
            &mut self.reticle_instance,
            &mut self.subtitle_instances,
            &mut self.message_bracket_instance,
            &mut self.message_icon_instance,
            &mut self.message_text_instances,
            &mut self.hp_instances,
            &mut self.ap_instances,
            &mut self.weapon_hud,
            &mut self.branches,
            frame.subtitles.len(),
            self.display.active().len(),
        ) {
            return false;
        }

        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
        // フェード所要時間はルートトレイト _FadeSpeed から読む
        // (通知の不透明度ランプ。解釈は hud_message_state の doc)。
        let fade_speed = menu.root_trait_num(&env, "_FadeSpeed");
        if fade_speed > 0.0 {
            self.display.fade_secs = fade_speed;
        }
        // 分岐寸法は XML から読む (埋め込まない)。
        let reticle_branch_w = menu
            .tile_trait_num(&env, "ReticleCenter", "width")
            .unwrap_or(0.0);
        let reticle_branch_h = menu
            .tile_trait_num(&env, "ReticleCenter", "height")
            .unwrap_or(0.0);
        let sub_w = menu
            .tile_trait_num(&env, "Subtitles", "width")
            .unwrap_or(0.0);
        let sub_h = menu
            .tile_trait_num(&env, "Subtitles", "height")
            .unwrap_or(0.0);
        // テンプレート内のオフセット (reticle_center の x/y)。
        let reticle_off = menu
            .tile_index("reticle_center")
            .map(|idx| {
                let mut ev = menu.evaluator(&env);
                (
                    ev.trait_num(idx, "x"),
                    ev.trait_num(idx, "y"),
                    ev.trait_num(idx, "width"),
                    ev.trait_num(idx, "height"),
                )
            })
            .unwrap_or((0.0, 0.0, 0.0, 0.0));

        menu.clear_dynamics();
        // HUD ルートは XML 既定で不可視 (&false;)。コードが有効化する。
        menu.set_dynamic("HUDMainMenu", "visible", Value::Num(1.0));

        // クロスヘア実体: 分岐を画面中央へ置く合成 (S-GUI-16)。
        // 駆動は reticle サブモジュール。
        let reticle = self.reticle_instance.expect("reticle");
        if let Some(chosen) = reticle::drive_reticle(
            menu,
            &env,
            reticle,
            reticle_branch_w,
            reticle_branch_h,
            (reticle_off.0, reticle_off.1),
            frame.crosshair_visible,
            frame.interact_focused,
            screen_w,
            screen_h,
        ) {
            self.reticle_filename = chosen;
        }

        // 字幕実体: 分岐 (画面下部中央) + 中央アンカー + 行積み。
        // 駆動は subtitles サブモジュール。分岐が隠れるフレーム
        // (hud::hud_subtitles_visible が false) では空列を渡す。
        let shown_subtitles: &[String] = if frame.subtitles_visible {
            frame.subtitles
        } else {
            &[]
        };
        let sub_x = (screen_w - sub_w) / 2.0;
        let sub_y = screen_h - sub_h - SUBTITLE_BOTTOM_MARGIN;
        let font7_size = fonts.get(7).map(|f| f.size).unwrap_or(0.0);
        subtitles::drive_subtitles(
            menu,
            fonts,
            font7_size,
            &self.subtitle_instances,
            shown_subtitles,
            sub_x,
            sub_y,
            sub_w,
        );

        // コーナー通知 (Messages 分岐) の駆動は messages サブモジュール。
        messages::drive_messages(
            &mut self.display,
            &self.message_text_instances,
            self.message_bracket_instance,
            self.message_icon_instance,
            menu,
            &env,
            fonts,
            font7_size,
            frame.notifications_visible,
        );

        // 体力 / AP メーター: 分岐を左右の下隅へ置き、帯の幅を
        // 実値の割合で駆動する (幅の規則は template_meter の
        // _TotalWidth が根拠)。分岐が隠れるフレーム
        // (hud::hud_chrome_visible が false) では実体を明示的に
        // 隠す —— テンプレートに visible 既定が無いため、駆動を
        // 止めるだけでは既定位置に描かれてしまう。
        if let Some(m) = &self.hp_instances {
            if frame.meters_visible {
                let bw = menu.tile_trait_num(&env, "HitPoints", "width").unwrap_or(0.0);
                let bh = menu.tile_trait_num(&env, "HitPoints", "height").unwrap_or(0.0);
                let origin = (METER_MARGIN_X, screen_h - bh - METER_MARGIN_Y);
                drive_meter(menu, &env, m, origin, bw, bh, frame.vitals.hp_fraction());
            } else {
                hide_meter(menu, m);
            }
        }
        if let Some(m) = &self.ap_instances {
            let bw = menu.tile_trait_num(&env, "ActionPoints", "width").unwrap_or(0.0);
            let bh = menu.tile_trait_num(&env, "ActionPoints", "height").unwrap_or(0.0);
            let origin = (screen_w - bw - METER_MARGIN_X, screen_h - bh - METER_MARGIN_Y);
            if frame.meters_visible {
                drive_meter(menu, &env, m, origin, bw, bh, frame.vitals.ap_fraction());
            } else {
                hide_meter(menu, m);
            }
            if let Some(w) = &self.weapon_hud {
                weapon::drive_weapon_hud(
                    menu,
                    &env,
                    w,
                    origin,
                    bw,
                    bh,
                    frame.weapon,
                    frame.meters_visible,
                );
            }
        }

        // 分岐群の駆動は branches サブモジュール。
        branches::drive_branches(
            menu, &env, &mut self.branches, frame.compass, frame.info, frame.enemy_health,
            frame.sneak, frame.activate_key_label, frame.branches_visible, screen_w, screen_h,
        );

        // メニューフェード (root の menufade 0.25、端点のみ S-GUI-12)。
        let fade_secs = menu.root_trait_num(&env, "menufade");
        let fade = if fade_secs > 0.0 {
            (opened.elapsed().as_secs_f32() / fade_secs).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let items = menu.draw(&env, atlas.as_ref(), fade);
        self.last_draw_tiles = items
            .iter()
            .map(|item| match item {
                fo3_render::menu_tile::DrawItem::Image { tile, .. } => tile.clone(),
                fo3_render::menu_tile::DrawItem::Text { tile, .. } => tile.clone(),
            })
            .collect();
        fo3_render::menu_tile::emit_batch(&items, batch);
        true
    }
}
