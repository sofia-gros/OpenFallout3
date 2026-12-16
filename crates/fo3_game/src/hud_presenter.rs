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

use fo3_engine::hud_state::{HudNotification, PlayerVitals};
use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::hud_message_state::HudMessageDisplay;
use crate::hud_meters::{drive_meter, instantiate_meter, MeterInstances, METER_MARGIN_X, METER_MARGIN_Y};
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
    /// アクティブな字幕の本文 (呼び出し側で決定的順序に整列済み)。
    pub subtitles: &'a [String],
    /// このフレームで中核から届いたコーナー通知 (表示順)。
    pub new_notifications: &'a [HudNotification],
    /// プレイヤーの体力 / AP / 部位状態 (AV ストアの実値)。
    pub vitals: PlayerVitals,
    /// クロスヘアがインタラクト対象を捉えているか
    /// (レティクルの filled 画像切替の駆動)。
    pub interact_focused: bool,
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

        // 実体の確保 (不足分だけ複製する)。
        if self.reticle_instance.is_none() {
            let roots = menu.instantiate("template_reticle_center", "ReticleCenter");
            let Some(&root) = roots.first() else {
                return false;
            };
            self.reticle_instance = Some(root);
        }
        while self.subtitle_instances.len() < frame.subtitles.len() {
            let roots = menu.instantiate("template_justify_center_text", "Subtitles");
            if roots.is_empty() {
                return false;
            }
            self.subtitle_instances.extend(roots);
        }
        if self.message_bracket_instance.is_none() {
            let roots = menu.instantiate("template_message_bracket", "Messages");
            self.message_bracket_instance = roots.first().copied();
        }
        if self.message_icon_instance.is_none() {
            let roots = menu.instantiate("template_message_icon", "Messages");
            self.message_icon_instance = roots.first().copied();
        }
        while self.message_text_instances.len() < self.display.active().len() {
            let roots = menu.instantiate("template_justify_left_text", "Messages");
            if roots.is_empty() {
                break;
            }
            self.message_text_instances.extend(roots);
        }
        if self.hp_instances.is_none() {
            self.hp_instances = instantiate_meter(menu, "HitPoints", true);
        }
        if self.ap_instances.is_none() {
            self.ap_instances = instantiate_meter(menu, "ActionPoints", false);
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
        let reticle = self.reticle_instance.expect("reticle");
        let img_x = (screen_w - reticle_branch_w) / 2.0 + reticle_off.0;
        let img_y = (screen_h - reticle_branch_h) / 2.0 + reticle_off.1;
        menu.set_dynamic_at(reticle, "x", Value::Num(img_x));
        menu.set_dynamic_at(reticle, "y", Value::Num(img_y));
        let cross = if frame.crosshair_visible { 1.0 } else { 0.0 };
        menu.set_dynamic_at(reticle, "visible", Value::Num(cross));
        // filled 切替: テンプレート自身の user0 (通常) / user1
        // (対象あり) を読み、filename へ供給する。
        {
            let (user0, user1) = {
                let mut ev = menu.evaluator(&env);
                (
                    ev.trait_string(reticle, "user0"),
                    ev.trait_string(reticle, "user1"),
                )
            };
            let chosen = if frame.interact_focused && !user1.is_empty() {
                user1
            } else {
                user0
            };
            if !chosen.is_empty() {
                menu.set_dynamic_at(reticle, "filename", Value::Text(chosen.clone()));
                self.reticle_filename = chosen;
            }
        }

        // 字幕実体: 分岐 (画面下部中央) + 中央アンカー + 行積み。
        let sub_x = (screen_w - sub_w) / 2.0;
        let sub_y = screen_h - sub_h - SUBTITLE_BOTTOM_MARGIN;
        let font7_size = fonts.get(7).map(|f| f.size).unwrap_or(0.0);
        let mut y_acc = 0.0f32;
        for (i, &inst) in self.subtitle_instances.iter().enumerate() {
            if let Some(text) = frame.subtitles.get(i) {
                let h = fonts
                    .get(7)
                    .map(|f| f.layout(text, 0.0).height)
                    .unwrap_or(font7_size);
                menu.set_dynamic_at(inst, "string", Value::Text(text.clone()));
                menu.set_dynamic_at(inst, "x", Value::Num(sub_x + sub_w / 2.0));
                menu.set_dynamic_at(inst, "y", Value::Num(sub_y + y_acc));
                menu.set_dynamic_at(inst, "visible", Value::Num(1.0));
                y_acc += h;
            } else {
                menu.set_dynamic_at(inst, "visible", Value::Num(0.0));
            }
        }

        // コーナー通知: Messages 分岐 (locus) へ分岐原点を供給し、
        // 実体は相対座標で積む。表示上限は分岐高さ / 行高から決める。
        let msg_branch_h = menu.tile_trait_num(&env, "Messages", "height").unwrap_or(0.0);
        let line_pitch = if font7_size > 0.0 { font7_size } else { 1.0 };
        let capacity = ((msg_branch_h / line_pitch).floor() as usize).max(1);
        self.display.trim_to_newest(capacity);
        menu.set_dynamic("Messages", "x", Value::Num(MESSAGES_MARGIN_X));
        menu.set_dynamic("Messages", "y", Value::Num(MESSAGES_MARGIN_Y));
        let fade = self.display.fade_secs;
        let mut max_alpha = 0.0f32;
        let mut y_acc = 0.0f32;
        for (i, &inst) in self.message_text_instances.iter().enumerate() {
            if let Some(msg) = self.display.active().get(i) {
                let alpha = msg.alpha(fade);
                max_alpha = max_alpha.max(alpha);
                let h = fonts
                    .get(7)
                    .map(|f| f.layout(&msg.text, 0.0).height)
                    .unwrap_or(font7_size);
                menu.set_dynamic_at(inst, "string", Value::Text(msg.text.clone()));
                menu.set_dynamic_at(inst, "y", Value::Num(y_acc));
                menu.set_dynamic_at(inst, "alpha", Value::Num(alpha * 255.0));
                menu.set_dynamic_at(inst, "visible", Value::Num(1.0));
                y_acc += h;
            } else {
                menu.set_dynamic_at(inst, "visible", Value::Num(0.0));
            }
        }
        if let Some(bracket) = self.message_bracket_instance {
            menu.set_dynamic_at(bracket, "alpha", Value::Num(max_alpha * 255.0));
            let bvis = if max_alpha > 0.0 { 1.0 } else { 0.0 };
            menu.set_dynamic_at(bracket, "visible", Value::Num(bvis));
        }
        if let Some(icon) = self.message_icon_instance {
            // アイコンは供給元のある最新の通知に追随する
            // (現行の生産者はアイコンを持たないため通常は出ない)。
            let icon_msg = self
                .display
                .active()
                .iter()
                .rev()
                .find(|m| m.icon.is_some());
            match icon_msg {
                Some(msg) => {
                    let path = msg.icon.clone().expect("icon");
                    menu.set_dynamic_at(icon, "filename", Value::Text(path));
                    let ialpha = msg.alpha(fade) * 255.0;
                    menu.set_dynamic_at(icon, "alpha", Value::Num(ialpha));
                    menu.set_dynamic_at(icon, "visible", Value::Num(1.0));
                }
                None => {
                    menu.set_dynamic_at(icon, "visible", Value::Num(0.0));
                }
            }
        }

        // 体力 / AP メーター: 分岐を左右の下隅へ置き、帯の幅を
        // 実値の割合で駆動する (幅の規則は template_meter の
        // _TotalWidth が根拠)。
        if let Some(m) = &self.hp_instances {
            let bw = menu.tile_trait_num(&env, "HitPoints", "width").unwrap_or(0.0);
            let bh = menu.tile_trait_num(&env, "HitPoints", "height").unwrap_or(0.0);
            let origin = (METER_MARGIN_X, screen_h - bh - METER_MARGIN_Y);
            drive_meter(menu, &env, m, origin, bw, bh, frame.vitals.hp_fraction());
        }
        if let Some(m) = &self.ap_instances {
            let bw = menu.tile_trait_num(&env, "ActionPoints", "width").unwrap_or(0.0);
            let bh = menu.tile_trait_num(&env, "ActionPoints", "height").unwrap_or(0.0);
            let origin = (screen_w - bw - METER_MARGIN_X, screen_h - bh - METER_MARGIN_Y);
            drive_meter(menu, &env, m, origin, bw, bh, frame.vitals.ap_fraction());
        }

        // メニューフェード (root の menufade 0.25、端点のみ S-GUI-12)。
        let fade_secs = menu.root_trait_num(&env, "menufade");
        let fade = if fade_secs > 0.0 {
            (opened.elapsed().as_secs_f32() / fade_secs).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let items = menu.draw(&env, atlas.as_ref(), fade);
        fo3_render::menu_tile::emit_batch(&items, batch);
        true
    }
}
