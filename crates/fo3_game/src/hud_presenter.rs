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
//! - 字幕: template_justify_center_text を Subtitles 分岐へ
//!   実体化し、アクティブな字幕文字列を供給する。従来の手描き
//!   字幕 (接頭辞なし本文のみ・画面下部) は置き換え済み。
//! - コーナー通知 (Messages 分岐): 殻へ渡る通知キューが現状
//!   存在しない (クエスト通知は fo3_engine 内でログへ drain される
//!   のみ、S-HUD-1 (a)) ため、本提示器では描かない。分岐と
//!   テンプレート (template_message_bracket / _icon /
//!   template_justify_left_text) は実体化の受け皿として XML 側に
//!   揃っている。
//!
//! 配置のシーム (S-GUI-16): 分岐の画面位置は原典ではコードが
//! 決める (XML の分岐 rect に x/y が無い)。ReticleCenter は
//! 画面中央 (クロスヘアの定義そのもの) とし、分岐寸法 (63×75) と
//! テンプレート内のオフセット (+2, +9) から合成する。Subtitles
//! 分岐 (800×110) は画面下部中央・下端マージン 20 で置く。
//! いずれも exe 側の実値は未到達であり、本モジュールの定数として
//! 分離する。なお ReticleCenter / Subtitles は XML 上 locus で
//! ないため、子タイルは分岐原点を受け継がない。提示器は実体側へ
//! 絶対座標を供給し、分岐位置との合成を提示器内で閉じる。

use std::collections::HashMap;
use std::time::Instant;

use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// Subtitles 分岐の下端マージン (S-GUI-16)。
const SUBTITLE_BOTTOM_MARGIN: f32 = 20.0;

/// 1 フレーム分の HUD 入力 (状態は呼び出し側が持つ)。
pub struct HudFrame<'a> {
    /// クロスヘア表示可否 (hud::crosshair_visible の結果)。
    pub crosshair_visible: bool,
    /// アクティブな字幕の本文 (呼び出し側で決定的順序に整列済み)。
    pub subtitles: &'a [String],
}

/// HUD のタイル提示器。初回表示時に VFS から読み込む。
pub struct HudPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    opened_at: Option<Instant>,
    /// template_reticle_center の実体 (reticle_center image) の index。
    reticle_instance: Option<usize>,
    /// template_justify_center_text の実体 (text) の index 列。
    subtitle_instances: Vec<usize>,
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
            subtitle_instances: Vec::new(),
        }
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

        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);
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
        menu.set_dynamic_at(
            reticle,
            "visible",
            Value::Num(if frame.crosshair_visible { 1.0 } else { 0.0 }),
        );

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
