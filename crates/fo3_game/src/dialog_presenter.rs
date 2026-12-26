//! 会話メニュー (DialogMenu) のタイル提示。
//!
//! 出荷 `menus/dialog/dialog_menu.xml` を `fo3_render::menu_tile`
//! で評価し、殻の手描き近似 (画面幅 72% 等の手置き定数 +
//! フォールバックフォント、`ui/dialog/render.rs`) を置き換える。
//! 状態と遷移 (begin/end スクリプトの分離 S-PD-1 を含む) は
//! `fo3_engine::ui::dialog` が正本で、本モジュールは提示のみを
//! 担う。CG03 の GOAT 質問も本メニューのトピック選択で提示
//! される (専用の試験メニューは出荷コーパスに存在しない)。
//!
//! コード供給値の根拠 (全て出荷 XML / レコードから読む):
//! - io() = メニュー root のユーザートレイト。`_MinListHeight`
//!   (110) は XML 自身が定義するため root から評価して写す。
//!   `_DialogVisible` / `_ShowingText` は会話状態 (開いている /
//!   セリフ表示フェーズか) から供給する。`_ShowSubtitles` は
//!   ゲーム設定 (Dialogue Subtitles) が出所だが、本ポートに
//!   設定ストアはまだ無いため出荷既定値 true を供給する。
//! - DM_SpeakerNameLabel (font 7、右寄せ) の string = 話者名、
//!   DM_SpeakerText (font 6) の string = 現在のセリフ。本文は
//!   字幕と違い話者名を伴うのが本メニューの提示である。
//! - トピックの表示文字列はプロンプトそのもの。スピーチ
//!   チャレンジの選択肢では、原典メニューが成功率を
//!   "[Speech, NN%]" の形で末尾に表示する (成功率の算出は
//!   interact 側が原典 `FUN_00585330` で行い、表示と
//!   MenuTopicManager のロール判定が同じ値を引く)。
//! - トピック行は DM_TopicTemplate の実体として DM_TopicList
//!   へ複製する。行高 = ListItemText (font 6) の実測高 +
//!   `_VerticalSpacing` (list_box_template.xml の規約: height 0
//!   の項目はテキスト高 + 余白をコードが与える)。`_y` は累積、
//!   listindex は行番号、隠す行は listindex −1。
//! - DM_TopicList の height はコードが書く (list_box.xml の
//!   規約)。提示器の合成規則: 表示窓に入る行の高さ合計を種と
//!   し、XML の max 式が `_MinListHeight` で下限を掛ける。
//!   表示窓の上限は画面高 − 80 (XML の y クランプが使う
//!   上下 40 の余白と対)。この合成規則そのものは exe 側の
//!   未到達領域であり、S-GUI-15 と同種の提示器側規則として
//!   明示する。
//! - スクロール: `_current_value` はコードが突く値
//!   (scrollbar_vert.xml の `_SetInCode` の説明が根拠)。
//!   先頭表示行は「選択行が窓内に入る最小の行」として毎回
//!   決定的に求める (状態を持たない)。`_scroll_delta` は
//!   スクロール済み行の平均高とし、`_y − _current_value ×
//!   _scroll_delta` が先頭表示行の累積高と一致する。
//! - ハイライト: `_highlight_y` / `_selected_height` は
//!   「Automatically set in code」(list_box.xml)。選択行の
//!   リスト内 y と行高を供給する。
//! - `_line_alpha` (DM_Topic のユーザートレイト「The text's
//!   alpha」) は選択行 255 / 非選択行 128 を供給する
//!   (手描き提示時代に実機準拠として記録された値)。
//! - フォント ID 対応表・systemcolor・resolutionconverter は
//!   `tile_assets` 側のシーム (S-GUI-9 / 10 / 11)。
//! - mouseover は入力配線が描画経路に届いていないため供給
//!   しない (パイロットと同じ)。

mod measure;

use fo3_engine::ui::dialog::{DialogChoice, DialogPhase, DialogState};
use fo3_render::menu_tile::{DrawItem, Value};
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// トピックのテンプレートとリスト親 (出荷 XML の名前)。
const TOPIC_TEMPLATE: &str = "DM_TopicTemplate";
const TOPIC_LIST: &str = "DM_TopicList";
/// トピック行のテンプレート内タイル名 (トレイト読み用)。
const TOPIC_TILE: &str = "DM_Topic";
/// 話者テキスト / トピック本文のフォント (出荷 XML の font 6)。
const TEXT_FONT: u32 = 6;
/// 非選択トピックの `_line_alpha` (手描き提示時代の実機準拠値)。
const UNSELECTED_LINE_ALPHA: f32 = 128.0;
/// 選択トピックの `_line_alpha`。
const SELECTED_LINE_ALPHA: f32 = 255.0;

/// トピックの表示文字列を合成する。スピーチチャレンジでは
/// 原典メニューの "[Speech, NN%]" 表示を末尾に付ける
/// (モジュール doc 参照)。
pub fn display_prompt(choice: &DialogChoice) -> String {
    match choice.challenge_chance {
        Some(chance) => format!("{} [Speech, {:.0}%]", choice.prompt, chance),
        None => choice.prompt.clone(),
    }
}

/// 会話メニューのタイル提示器。初回表示時に VFS から読み込む。
pub struct DialogPresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// DM_TopicTemplate から複製済みのトピック実体のルート index。
    topic_instances: Vec<usize>,
    /// 直近の描画リスト (測定・検証用)。
    last_items: Vec<DrawItem>,
    /// 直近の描画で表示窓に入ったトピック行の当たり判定
    /// (選択肢 index, [左, 上, 幅, 高さ])。マウスのホバー /
    /// クリック供給用 (殻のマウス経路が消費する)。
    topic_boxes: Vec<(usize, [f32; 4])>,
}

impl Default for DialogPresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl DialogPresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            topic_instances: Vec::new(),
            last_items: Vec::new(),
            topic_boxes: Vec::new(),
        }
    }

    /// 点 (x, y) に重なる表示中トピックの選択肢 index。
    /// 無ければ None (セリフ表示中・リスト外)。
    pub fn topic_at(&self, x: f32, y: f32) -> Option<usize> {
        self.topic_boxes.iter().find_map(|&(i, r)| {
            if x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3] {
                Some(i)
            } else {
                None
            }
        })
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let mut assets = match load_tile_assets(
            vfs,
            "menus/dialog/dialog_menu.xml",
            std::collections::HashMap::new(),
        ) {
            Some(a) => a,
            None => return false,
        };
        // io() のうち XML 自身が定義する _MinListHeight を
        // root から評価して io 表へ写す (MessageMenu と同じ
        // bootstrap 手順。状態依存の 3 件は描画時に供給する)。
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
            let min_h = menu.root_trait_num(&env, "_MinListHeight");
            assets
                .io
                .insert("_MinListHeight".to_string(), Value::Num(min_h));
        }
        self.loaded = Some(assets);
        println!("[MenuTile] DialogMenu タイル提示を初期化しました");
        true
    }

    /// 会話画面をタイルで描く。読み込み失敗時は false を返し、
    /// 呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        state: &DialogState,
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
        // io() の状態依存トレイト (モジュール doc 参照)。
        {
            let io = &mut self.loaded.as_mut().expect("loaded").io;
            io.insert("_DialogVisible".to_string(), Value::Num(1.0));
            io.insert(
                "_ShowingText".to_string(),
                Value::Num(match state.phase {
                    DialogPhase::ShowingSpeech => 1.0,
                    DialogPhase::ShowingTopics => 0.0,
                }),
            );
            // 設定ストアが無いため出荷既定値 true (doc 参照)。
            io.insert("_ShowSubtitles".to_string(), Value::Num(1.0));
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

        let Some(font) = fonts.get(TEXT_FONT) else {
            return false;
        };
        // リスト幅は XML の式 (背景幅 1080 − 70) で評価する。
        // 本文の wrapwidth は ListItemText の式 (親幅 − 40) に
        // 合わせ、リスト幅 − 40 で実測する。
        let list_w = menu
            .tile_trait_num(&env, TOPIC_LIST, "width")
            .unwrap_or(0.0);
        if list_w <= 0.0 {
            return false;
        }
        let wrap = list_w - 40.0;
        let vspace = menu
            .tile_trait_num(&env, TOPIC_TILE, "_VerticalSpacing")
            .unwrap_or(20.0);

        // 表示文字列と行高 (実測)。借用分離のため数値だけ先に確定。
        let prompts: Vec<String> = state.choices.iter().map(display_prompt).collect();
        let heights: Vec<f32> = prompts
            .iter()
            .map(|p| font.layout(p, wrap).height + vspace)
            .collect();
        let mut prefix: Vec<f32> = Vec::with_capacity(heights.len() + 1);
        prefix.push(0.0);
        for h in &heights {
            prefix.push(prefix.last().copied().unwrap_or(0.0) + h);
        }
        let count = heights.len();
        let selected = state.selected_index.min(count.saturating_sub(1));

        // 表示窓: 上限は画面高 − 80 (doc の合成規則)。収まる
        // 行数を先頭から数える (最低 1 行)。
        let max_item_h = heights.iter().copied().fold(0.0f32, f32::max);
        let cap_h = (screen_h - 80.0).max(max_item_h);
        let mut visible_count = 0usize;
        while visible_count < count && prefix[visible_count + 1] <= cap_h {
            visible_count += 1;
        }
        let visible_count = visible_count.max(if count > 0 { 1 } else { 0 });
        // 先頭表示行: 選択行が窓内に入る最小の行 (決定的規則)。
        let first_visible = if count == 0 || selected < visible_count {
            0
        } else {
            (selected + 1 - visible_count).min(count - visible_count)
        };
        let window_end = (first_visible + visible_count).min(count);
        let list_h = prefix[window_end] - prefix[first_visible];
        let scroll_delta = if first_visible > 0 {
            prefix[first_visible] / first_visible as f32
        } else {
            heights.first().copied().unwrap_or(0.0)
        };
        let (hl_y, hl_h) = if count > 0 {
            (
                prefix[selected] - prefix[first_visible],
                heights[selected],
            )
        } else {
            (-1.0, 0.0)
        };

        // トピック実体の確保 (不足分だけ複製)。
        while self.topic_instances.len() < count {
            let roots = menu.instantiate(TOPIC_TEMPLATE, TOPIC_LIST);
            if roots.is_empty() {
                return false;
            }
            self.topic_instances.extend(roots);
        }

        menu.clear_dynamics();
        menu.set_dynamic(
            "DM_SpeakerNameLabel",
            "string",
            Value::Text(state.npc_name.clone()),
        );
        menu.set_dynamic(
            "DM_SpeakerText",
            "string",
            Value::Text(state.current_speech.clone()),
        );
        menu.set_dynamic(TOPIC_LIST, "height", Value::Num(list_h));
        menu.set_dynamic(TOPIC_LIST, "_scroll_delta", Value::Num(scroll_delta));
        menu.set_dynamic(TOPIC_LIST, "_highlight_y", Value::Num(hl_y));
        menu.set_dynamic(TOPIC_LIST, "_selected_height", Value::Num(hl_h));
        menu.set_dynamic(
            "lb_scrollbar",
            "_number_of_items",
            Value::Num(count as f32),
        );
        menu.set_dynamic(
            "lb_scrollbar",
            "_number_of_visible_items",
            Value::Num(visible_count as f32),
        );
        menu.set_dynamic(
            "lb_scrollbar",
            "_current_value",
            Value::Num(first_visible as f32),
        );
        for (i, &root) in self.topic_instances.iter().enumerate() {
            if i < count {
                menu.set_dynamic_at(root, "string", Value::Text(prompts[i].clone()));
                menu.set_dynamic_at(root, "_y", Value::Num(prefix[i]));
                menu.set_dynamic_at(root, "height", Value::Num(heights[i]));
                menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
                menu.set_dynamic_at(
                    root,
                    "_line_alpha",
                    Value::Num(if i == selected {
                        SELECTED_LINE_ALPHA
                    } else {
                        UNSELECTED_LINE_ALPHA
                    }),
                );
            } else {
                menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
            }
        }

        // マウス当たり判定: 各トピック実体の評価済み TileBox を正とし、
        // 取得できない場合のみリスト原点 + prefix の窓相対へフォールバックする。
        self.topic_boxes.clear();
        if matches!(state.phase, DialogPhase::ShowingTopics) && count > 0 {
            let list_rect = menu.tile_box(&env, TOPIC_LIST).map(|b| b.rect);
            for (slot, i) in (first_visible..window_end).enumerate() {
                let rect = self
                    .topic_instances
                    .get(slot)
                    .and_then(|&root| menu.tile_box_at(&env, root))
                    .map(|b| b.rect)
                    .filter(|r| r[2] > 1.0 && r[3] > 1.0)
                    .or_else(|| {
                        list_rect.map(|[lx, ly, lw, _]| {
                            let w = if lw > 1.0 { lw } else { list_w };
                            [lx, ly + (prefix[i] - prefix[first_visible]), w, heights[i]]
                        })
                    });
                if let Some(r) = rect {
                    self.topic_boxes.push((i, r));
                }
            }
        }

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items, batch);
        self.last_items = items;
        true
    }
}
