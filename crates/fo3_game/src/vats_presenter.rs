//! V.A.T.S. メニュー (VATSMenu) のタイル提示。
//!
//! 出荷 `menus/vats_menu.xml` (15,925 B、Misc BSA から実測) を
//! `fo3_render::menu_tile` で評価する。状態機械は中核
//! (`fo3_engine::vats`) が持ち、本提示器は表示専任:
//!
//! - 部位ブラケット: テンプレート `body_part_percent` を部位ごとに
//!   `GlowBranch` へ実体化し、実体ルート (`limb_percent`, locus) の
//!   x/y を部位ノードの画面投影点へ供給する。トレイト供給は
//!   XML の契約どおり: `string` = 命中率文字列 (chance_to_hit が
//!   parent の string を引く)、`_LimbName` / `_LimbNameVisible`、
//!   `_MeterPercent` = 部位コンディション、`justify` = ブラケット
//!   向き (下記の合成規則)。
//! - ブラケット向きの合成規則 (提示側の合成、S-GUI-25 残件):
//!   XML の `_chanceToHitType` は justify から決まる
//!   (left→左デバイダ / right→右デバイダ / down→胸デバイダ /
//!   up→頭デバイダ)。割り当ては、頭ノード (ノード名に Head を
//!   含む) は up、それ以外は画面中心より左の部位は left、
//!   右は right、中心付近は down (テンプレート既定) とする。
//!   `_LimbNameVisible` はフォーカス部位のみ 1 (原典は選択中の
//!   部位名だけを出す)。
//! - AP / 体力メーター: HUD と同じく分岐 (ActionPoints /
//!   HitPoints) は XML では空の rect で、原典クラスが
//!   HUDTemplates のメーター実体を内側へ生成する。本提示器も
//!   `crate::hud_meters` の同じ実体化・駆動を再利用し、AP は
//!   選択中の仮想プール (予約で減る) の割合で駆動する。
//!   分岐の画面位置は HUD と同じ合成 (S-GUI-16)。
//! - 敵体力: EnemyHealth 分岐 (locus) へ同じメーター実体を
//!   生成し、対象の頭部投影点の上へ配置して体力割合で駆動する。
//! - 予約列: テンプレート `queued_action` を `queued_actions`
//!   へ実体化し、`string` トレイトへ予約ラベルを供給する
//!   (ListItemText が parent の string を引く)。
//! - 対象切替矢印 (left_arrow / right_arrow) は対象が 2 体以上
//!   のときだけ表示する。
//! - フェードは root の explorefade (0.25) で、開いてからの
//!   経過で供給する (TextEditPresenter と同じ方式)。

use std::collections::HashMap;
use std::time::Instant;

use fo3_engine::vats::{QueuedVatsAction, VatsTargetInfo};
use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::hud_meters::{drive_meter, hide_meter, instantiate_meter, MeterInstances, METER_MARGIN_X, METER_MARGIN_Y};
use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// 提示器へ渡す 1 フレーム分の V.A.T.S. 表示状態。
/// 投影点は殻 (render) がカメラとシーンから算出して供給する。
pub struct VatsView<'a> {
    /// 対象一覧 (中核の選択状態)。
    pub targets: &'a [VatsTargetInfo],
    /// フォーカス対象の index。
    pub current_target: usize,
    /// フォーカス部位の index。
    pub current_part: usize,
    /// 予約列。
    pub queue: &'a [QueuedVatsAction],
    /// 仮想 AP プールの割合 (予約分を差し引いた残り / 最大)。
    pub ap_fraction: f32,
    /// プレイヤー体力の割合。
    pub hp_fraction: f32,
    /// フォーカス対象の部位ごとの画面投影点 (部位 index と同順)。
    /// 解決できない部位は None (中心へ落とす)。
    pub limb_anchors: &'a [Option<(f32, f32)>],
    /// フォーカス対象の頭部投影点 (EnemyHealth の配置用)。
    pub target_head_anchor: Option<(f32, f32)>,
    /// 再生中か (照準中テキストの表示条件)。
    pub playing: bool,
}

/// V.A.T.S. メニューのタイル提示器。初回表示時に VFS から読み込む。
pub struct VatsPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// body_part_percent の実体ルート index 群。
    limb_instances: Vec<usize>,
    /// queued_action の実体ルート index 群。
    queue_instances: Vec<usize>,
    /// template_aiming_text の実体ルート index。
    aiming_instance: Option<usize>,
    hp_instances: Option<MeterInstances>,
    ap_instances: Option<MeterInstances>,
    enemy_instances: Option<MeterInstances>,
    /// 開いた時刻 (explorefade 用)。閉じたら None へ戻す。
    opened_at: Option<Instant>,
    /// マウス判定用: 直近フレームで描いた部位ブラケットの
    /// 画面矩形 (部位 index と同順、x/y/幅/高さ)。
    pub limb_screen_rects: Vec<(f32, f32, f32, f32)>,
}

impl Default for VatsPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl VatsPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            limb_instances: Vec::new(),
            queue_instances: Vec::new(),
            aiming_instance: None,
            hp_instances: None,
            ap_instances: None,
            enemy_instances: None,
            opened_at: None,
            limb_screen_rects: Vec::new(),
        }
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let assets = match load_tile_assets(vfs, "menus/vats_menu.xml", HashMap::new()) {
            Some(a) => a,
            None => return false,
        };
        self.loaded = Some(assets);
        println!("[MenuTile] VATSMenu タイル提示を初期化しました");
        true
    }

    /// メーター実体 (HP / AP / 敵体力) を分岐へ生成する (初回のみ)。
    fn ensure_meters(&mut self) {
        if self.hp_instances.is_some() {
            return;
        }
        let assets = self.loaded.as_mut().expect("loaded");
        let menu = &mut assets.menu;
        self.hp_instances = instantiate_meter(menu, "HitPoints", true);
        self.ap_instances = instantiate_meter(menu, "ActionPoints", false);
        self.enemy_instances = instantiate_meter(menu, "EnemyHealth", false);
        let roots = menu.instantiate("template_aiming_text", "GlowBranch");
        self.aiming_instance = roots.first().copied();
    }

    /// V.A.T.S. メニューをタイルで描く。読み込み失敗時は false。
    pub fn render(
        &mut self,
        view: &VatsView,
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
        if self.opened_at.is_none() {
            self.opened_at = Some(Instant::now());
        }
        self.ensure_meters();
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

        menu.clear_dynamics();

        // --- 部位ブラケット ---
        let target = view.targets.get(view.current_target);
        let part_count = target.map(|t| t.parts.len()).unwrap_or(0);
        while self.limb_instances.len() < part_count {
            let roots = menu.instantiate("body_part_percent", "GlowBranch");
            if roots.is_empty() {
                return false;
            }
            self.limb_instances.extend(roots);
        }
        self.limb_screen_rects.clear();
        if let Some(target) = target {
            for (i, part) in target.parts.iter().enumerate() {
                let root = self.limb_instances[i];
                let anchor = view
                    .limb_anchors
                    .get(i)
                    .copied()
                    .flatten()
                    .unwrap_or((screen_w * 0.5, screen_h * 0.5));
                // ブラケット向き (モジュール冒頭の合成規則)。
                let justify = if part.node_name.to_ascii_lowercase().contains("head") {
                    "up"
                } else if anchor.0 < screen_w * 0.42 {
                    "left"
                } else if anchor.0 > screen_w * 0.58 {
                    "right"
                } else {
                    "down"
                };
                menu.set_dynamic_at(root, "x", Value::Num(anchor.0));
                menu.set_dynamic_at(root, "y", Value::Num(anchor.1));
                menu.set_dynamic_at(root, "alpha", Value::Num(255.0));
                menu.set_dynamic_at(root, "justify", Value::Entity(justify.to_string()));
                menu.set_dynamic_at(
                    root,
                    "_LimbName",
                    Value::Text(part.name.clone()),
                );
                menu.set_dynamic_at(
                    root,
                    "_LimbNameVisible",
                    Value::Num(if i == view.current_part { 1.0 } else { 0.0 }),
                );
                menu.set_dynamic_at(
                    root,
                    "string",
                    Value::Text(format!("{}%", (part.chance * 100.0).round() as i32)),
                );
                menu.set_dynamic_at(
                    root,
                    "_MeterPercent",
                    Value::Num(part.condition_percent),
                );
                // chance_bracket は 256x128 で、実体の x/y は
                // ブラケットの基準点 (XML の x/y 式が内側で引く)。
                self.limb_screen_rects
                    .push((anchor.0 - 128.0, anchor.1 - 64.0, 256.0, 128.0));
            }
        }
        for i in part_count..self.limb_instances.len() {
            let root = self.limb_instances[i];
            menu.set_dynamic_at(root, "alpha", Value::Num(0.0));
        }

        // --- 対象切替矢印 ---
        let arrows = if view.targets.len() > 1 { 1.0 } else { 0.0 };
        menu.set_dynamic("left_arrow", "visible", Value::Num(arrows));
        menu.set_dynamic("right_arrow", "visible", Value::Num(arrows));

        // --- HP / AP メーター (HUD と同じ分岐合成、S-GUI-16) ---
        if let Some(m) = &self.hp_instances {
            let bw = menu.tile_trait_num(&env, "HitPoints", "width").unwrap_or(0.0);
            let bh = menu.tile_trait_num(&env, "HitPoints", "height").unwrap_or(0.0);
            let origin = (METER_MARGIN_X, screen_h - bh - METER_MARGIN_Y);
            drive_meter(menu, &env, m, origin, bw, bh, view.hp_fraction);
        }
        if let Some(m) = &self.ap_instances {
            let bw = menu.tile_trait_num(&env, "ActionPoints", "width").unwrap_or(0.0);
            let bh = menu.tile_trait_num(&env, "ActionPoints", "height").unwrap_or(0.0);
            let origin = (screen_w - bw - METER_MARGIN_X, screen_h - bh - METER_MARGIN_Y);
            drive_meter(menu, &env, m, origin, bw, bh, view.ap_fraction);
        }

        // --- 敵体力 (対象の頭部上) ---
        if let Some(m) = &self.enemy_instances {
            match (target, view.target_head_anchor) {
                (Some(t), Some((hx, hy))) => {
                    let bw = menu.tile_trait_num(&env, "EnemyHealth", "width").unwrap_or(0.0);
                    let bh = menu.tile_trait_num(&env, "EnemyHealth", "height").unwrap_or(0.0);
                    let origin = (hx - bw * 0.5, hy - bh - 12.0);
                    drive_meter(menu, &env, m, origin, bw, bh, t.health_ratio);
                }
                _ => hide_meter(menu, m),
            }
        }

        // --- 予約列 ---
        while self.queue_instances.len() < view.queue.len() {
            let roots = menu.instantiate("queued_action", "queued_actions");
            if roots.is_empty() {
                break;
            }
            self.queue_instances.extend(roots);
        }
        for (i, &root) in self.queue_instances.iter().enumerate() {
            if i < view.queue.len() {
                menu.set_dynamic_at(root, "string", Value::Text(view.queue[i].label.clone()));
                menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
                menu.set_dynamic_at(root, "visible", Value::Num(1.0));
            } else {
                menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
                menu.set_dynamic_at(root, "visible", Value::Num(0.0));
            }
        }

        // --- 照準中テキスト (再生中のみ) ---
        if let Some(inst) = self.aiming_instance {
            menu.set_dynamic_at(inst, "visible", Value::Num(if view.playing { 1.0 } else { 0.0 }));
            menu.set_dynamic_at(inst, "x", Value::Num(screen_w * 0.5));
            menu.set_dynamic_at(inst, "y", Value::Num(screen_h * 0.25));
        }

        // フェード (root の explorefade)。
        let fade_secs = menu.root_trait_num(&env, "explorefade");
        let fade = match self.opened_at {
            Some(opened) if fade_secs > 0.0 => {
                (opened.elapsed().as_secs_f32() / fade_secs).clamp(0.0, 1.0)
            }
            _ => 1.0,
        };
        let items = menu.draw(&env, atlas.as_ref(), fade);
        fo3_render::menu_tile::emit_batch(&items, batch);
        true
    }

    /// 閉じられたことを提示器へ知らせる (フェードの再初期化)。
    pub fn notify_closed(&mut self) {
        self.opened_at = None;
        self.limb_screen_rects.clear();
    }

    /// 生成済みの部位ブラケット実体の数 (測定用)。
    pub fn limb_instance_count(&self) -> usize {
        self.limb_instances.len()
    }

    /// 生成済みの予約列実体の数 (測定用)。
    pub fn queue_instance_count(&self) -> usize {
        self.queue_instances.len()
    }
}
