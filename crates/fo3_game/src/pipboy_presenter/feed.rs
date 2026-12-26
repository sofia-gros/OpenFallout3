//! PipBoyPresenter のデータ供給 (実ゲーム状態からの供給値の組立と、
//! リスト / タブラインへの動的トレイト供給の共通手順)。
//!
//! 供給規則の根拠は各提示モジュール (stats / items / map) の doc と
//! 親モジュールの doc を参照。ここでは 3 メニュー共通の仕組みだけを
//! 置く:
//! - リスト供給: 行高 = フォント 2 の実測高 + `_VerticalSpacing`
//!   (list_box_template.xml の規約)、`_y` は累積、隠す行は
//!   listindex −1。スクロールは lb_scrollbar の `_current_value`
//!   (行単位) で、選択行が見える最小量だけ送る (項目の y 式
//!   「_y − _current_value × _scroll_delta」が根拠)。
//! - タブライン供給: ボタン幅は評価器の実測 (text_box.xml の
//!   「ボタン幅 = テキスト幅 + _horbuf」) を使い、`_LeftLineLength`
//!   はタブライン幅から均等に割り付ける (RightHoriz の
//!   `_length = _LeftLineLength`・右端 flush の式から、線長が
//!   均一であることが前提になるため)。exe 側の実値は未到達で、
//!   幅の閉じ方だけを XML の幾何から導く。

use std::collections::HashMap;

use fo3_engine::GameState;
use fo3_esm::actor_values::{av_index_of, SKILL_AV_INDICES, SPECIAL_AV_INDICES};
use fo3_esm::records::note::NoteContent;
use fo3_esm::FormId;
use fo3_render::menu_tile::{EvalEnv, FontSet, TileMenu, Value};

use crate::pipboy::{DataTab, PipBoyState, PipPage, StatsTab};

/// 選択中アイテムの情報面への供給値 (レコード由来)。
#[derive(Clone, Debug, Default)]
pub struct SelectedItemFeed {
    /// アイコン画像パス (ICON)。ARMO は ICON をパースしていない
    /// ため防具では None。
    pub icon: Option<String>,
    /// 武器の基礎ダメージ (DAM 表示用)。
    pub damage: Option<u16>,
    /// 防具のダメージ抵抗 (armor_data の DNAM レーティング)。
    pub armor_dr: Option<f32>,
    /// 武器の使用弾薬の表示名。
    pub ammo_name: Option<String>,
    /// アイテムの耐久度割合 (`0.0..=1.0`。武器・防具のみ `Some`)。
    pub condition: Option<f32>,
    /// 現在の所持品と Repair スキルで修理可能か。
    pub can_repair: bool,
}

/// 選択中ノートのデータ面への供給値。
#[derive(Clone, Debug, PartialEq)]
pub enum SelectedNoteFeed {
    /// テキストノート (MM_DataText へ)。
    Text(String),
    /// 画像ノート (MM_DataImage へ)。
    Image(String),
    /// 音声ノート (話者 SNAM を持つもの)。再生進捗の供給元は無い。
    Audio,
}

/// 選択中 AV の説明面への供給値 (AVIF 由来)。
#[derive(Clone, Debug, Default)]
pub struct SelectedAvFeed {
    pub description: String,
    pub icon: Option<String>,
}

/// 提示器が実ゲーム状態から必要とする供給値一式。
/// `GameState` への不変借用で組み立て、描画時の VFS 可変借用と
/// 分離するためにプレーンなデータとして保持する。
#[derive(Clone, Debug, Default)]
pub struct PipBoyFeed {
    /// プレイヤー名 (Stats Status 面の stats_player_name)。
    pub player_name: String,
    /// 装備中防具の DR 合計 (所持品見出しの DR カード)。
    pub dr: f32,
    /// 装備中の FormID (武器 + 防具)。行マーカーの供給に使う。
    pub equipped: Vec<FormId>,
    pub selected_item: SelectedItemFeed,
    pub selected_note: Option<SelectedNoteFeed>,
    /// ノート一覧の表示名 (state.notes と同順。FULL、無ければ EDID)。
    pub note_names: Vec<String>,
    pub selected_av: Option<SelectedAvFeed>,
    /// 現在地名 (Data 見出し。セル FULL、無ければ EDID)。
    pub location_name: String,
    /// 日時テキスト (Data 見出し)。書式は従来の手描き提示と同じ
    /// 組み立て (原典の書式文字列は文字列テーブル側、S-GUI-8)。
    pub time_text: String,
}

/// 実ゲーム状態から供給値を組み立てる。
pub fn build_feed(state: &PipBoyState, game: &GameState) -> PipBoyFeed {
    let ctx = &game.master_context;
    let equipment = game.combat.player_equipment();
    let mut equipped = Vec::new();
    if let Some(w) = equipment.equipped_weapon() {
        equipped.push(w);
    }
    equipped.extend(equipment.equipped_armor().iter().copied());
    let dr = equipment.armor_rating_total(&game.inventory, ctx);

    // 選択中アイテム (Items ページのカテゴリ絞り + selection)。
    let mut selected_item = SelectedItemFeed::default();
    if state.page == PipPage::Items {
        if let Some(row) = state
            .item_rows
            .iter()
            .filter(|r| r.category == state.items_tab)
            .nth(state.selection)
        {
            let fid = row.form_id;
            if let Some(w) = ctx.weapon_map.get(&fid) {
                selected_item.icon = w.icon.clone();
                selected_item.damage = Some(w.damage);
                selected_item.ammo_name = w.ammo_id.and_then(|a| {
                    ctx.ammo_map
                        .get(&a)
                        .and_then(|rec| rec.full_name.clone())
                        .filter(|n| !n.is_empty())
                });
                selected_item.condition = Some(game.inventory.get_condition(fid));
                selected_item.can_repair = game.can_repair_item(fid);
            } else if let Some(a) = ctx.armor_map.get(&fid) {
                let cond = game.inventory.get_condition(fid);
                selected_item.armor_dr = Some(
                    fo3_engine::combat::armor_data::armor_rating_at_condition(
                        a,
                        cond,
                        game.combat.settings(),
                    ),
                );
                selected_item.condition = Some(cond);
                selected_item.can_repair = game.can_repair_item(fid);
            } else if let Some(a) = ctx.alch_map.get(&fid) {
                selected_item.icon = a.icon.clone();
            } else if let Some(a) = ctx.ammo_map.get(&fid) {
                selected_item.icon = a.icon.clone();
            }
        }
    }

    // 選択中 AV の説明・アイコン (Stats の SPECIAL / Skills 面)。
    let selected_av = if state.page == PipPage::Stats {
        let av = match state.stats_tab {
            StatsTab::Special => SPECIAL_AV_INDICES.get(state.selection).copied(),
            StatsTab::Skills => SKILL_AV_INDICES.get(state.selection).copied(),
            _ => None,
        };
        av.and_then(|idx| {
            ctx.actor_value_map
                .values()
                .find(|rec| av_index_of(&rec.edid) == Some(idx))
                .map(|rec| SelectedAvFeed {
                    description: rec.description.clone().unwrap_or_default(),
                    icon: rec.icon.clone(),
                })
        })
    } else {
        None
    };

    // 選択中ノート (Data の Notes 面)。
    let selected_note = if state.page == PipPage::Data && state.data_tab == DataTab::Notes {
        state
            .notes
            .get(state.selection)
            .and_then(|fid| ctx.note_map.get(fid))
            .and_then(|rec| match &rec.content {
                Some(NoteContent::Text(t)) => Some(SelectedNoteFeed::Text(t.clone())),
                _ if rec.image.is_some() => {
                    Some(SelectedNoteFeed::Image(rec.image.clone().unwrap()))
                }
                _ if rec.speaker.is_some() => Some(SelectedNoteFeed::Audio),
                _ => None,
            })
    } else {
        None
    };

    // ノート一覧の表示名 (Data の Notes 面)。
    let note_names: Vec<String> = state
        .notes
        .iter()
        .map(|fid| {
            ctx.note_map
                .get(fid)
                .map(|rec| {
                    rec.full_name
                        .clone()
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| rec.edid.clone())
                })
                .unwrap_or_else(|| format!("{fid:?}"))
        })
        .collect();

    let location_name = game
        .current_cell
        .as_ref()
        .map(|c| {
            c.full_name
                .clone()
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| c.edid.clone())
        })
        .unwrap_or_default();

    // 日時: 従来提示 (pipboy_render) と同じ GameHour /
    // GameDaysPassed グローバルからの組み立て。
    let hour = game.vm.globals.get("GameHour").copied().unwrap_or(0.0);
    let day = game
        .vm
        .globals
        .get("GameDaysPassed")
        .copied()
        .unwrap_or(0.0);
    let time_text = format!("DAY {:.0}  {:02.0}:{:02.0}", day, hour, hour.fract() * 60.0);

    PipBoyFeed {
        player_name: game.chargen_menu.player_name.clone(),
        dr,
        equipped,
        selected_item,
        selected_note,
        note_names,
        selected_av,
        location_name,
        time_text,
    }
}

/// アイテム行の表示名。個数つき書式 "%s (%d)" は逆コンパイルの
/// UI 文字列組立 (hotkeyswheel.cpp の str_FormatCount) が根拠で、
/// 1 個のときは名前のみ (原典の一覧も同様)。
pub fn item_display_name(name: &str, count: u32) -> String {
    if count > 1 {
        format!("{name} ({count})")
    } else {
        name.to_string()
    }
}

/// 数値の表示文字列 (整数は整数表記、それ以外は小数 1 桁)。
/// カード _Value の書式そのものは exe 側の未到達領域であり、
/// ここでは Pip-Boy 見出しコメントの整数表記例 (Wg 333/333 等)
/// に倣う。
pub fn fmt_value(v: f32) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v:.1}")
    }
}

/// 親タイルの直接の子から名前で引く (lb_scrollbar 等、同名タイルが
/// 複数コンテナに存在するものの個別供給に使う)。評価器の構築が
/// 必要なため可変借用を取る。
pub fn child_tile(menu: &mut TileMenu, env: &EvalEnv, parent: usize, name: &str) -> Option<usize> {
    let ev = menu.evaluator(env);
    ev.tree.tiles[parent]
        .children
        .iter()
        .copied()
        .find(|&c| ev.tree.tiles[c].name == name)
}

/// リスト 1 面分のレイアウト結果 (追加供給に使う行位置)。
pub struct ListLayout {
    /// 各行の累積 _y。
    pub row_y: Vec<f32>,
    /// 各行の高さ。
    pub row_heights: Vec<f32>,
    /// スクロール量 (行数)。
    pub scroll_rows: usize,
}

/// リストボックスへの共通供給 (コンテナ・スクロールバー・行実体の
/// 基本トレイト)。行固有の追加トレイト (user1 等) は呼び出し側が
/// 実体ルートへ別途供給する。
///
/// - `visible_items`: 表示可能行数。`override_height` が真なら
///   コンテナ height と _scroll_delta をコード上書きする
///   (list_box.xml の規則: _number_of_visible_items が設定された
///   リストでは height / _scroll_delta はコードが書く)。
///   偽なら XML の固定 height を表示可能行数の算出に使う。
/// - フォント 2 が読めない場合は false。
#[allow(clippy::too_many_arguments)]
pub fn feed_list(
    menu: &mut TileMenu,
    env: &EvalEnv,
    fonts: &FontSet,
    container: &str,
    template_item: &str,
    instances: &[usize],
    names: &[String],
    selection: Option<usize>,
    wrap: f32,
    visible_items: f32,
    override_height: bool,
) -> Option<ListLayout> {
    let font2 = fonts.get(2)?;
    let vspace = menu
        .tile_trait_num(env, template_item, "_VerticalSpacing")
        .unwrap_or(0.0);
    let mut row_heights = Vec::with_capacity(names.len());
    let mut row_y = Vec::with_capacity(names.len());
    let mut acc = 0.0f32;
    for name in names {
        let h = font2.layout(name, wrap).height + vspace;
        row_y.push(acc);
        acc += h;
        row_heights.push(h);
    }
    let row_h = row_heights.iter().copied().fold(0.0f32, f32::max);
    let count = names.len();

    // 表示可能行数: 固定 height のリストは height から逆算する。
    let visible = if override_height {
        visible_items.max(1.0)
    } else {
        let h = menu.tile_trait_num(env, container, "height").unwrap_or(0.0);
        if row_h > 0.0 {
            (h / row_h).floor().max(1.0)
        } else {
            1.0
        }
    };
    let visible_n = visible as usize;

    // スクロール: 選択行が見える最小量 (行単位)。
    let sel = selection.filter(|&s| s < count);
    let scroll_rows = match sel {
        Some(s) if count > visible_n && s >= visible_n => {
            (s + 1 - visible_n).min(count - visible_n)
        }
        _ => 0,
    };

    if override_height {
        menu.set_dynamic(container, "height", Value::Num(visible * row_h));
    }
    if row_h > 0.0 {
        menu.set_dynamic(container, "_scroll_delta", Value::Num(row_h));
    }
    // ハイライト (コードが書く領域。選択が無い面では高さ 0 で隠す)。
    let (hl_y, hl_h) = match sel {
        Some(s) => (row_y[s] - row_y[scroll_rows], row_heights[s]),
        None => (-1.0, 0.0),
    };
    menu.set_dynamic(container, "_highlight_y", Value::Num(hl_y));
    menu.set_dynamic(container, "_selected_height", Value::Num(hl_h));
    // スクロールバー (対象コンテナの子を個別に供給する)。
    if let Some(cidx) = menu.tile_index(container) {
        if let Some(bar) = child_tile(menu, env, cidx, "lb_scrollbar") {
            menu.set_dynamic_at(bar, "_number_of_items", Value::Num(count as f32));
            menu.set_dynamic_at(bar, "_number_of_visible_items", Value::Num(visible));
            menu.set_dynamic_at(bar, "_current_value", Value::Num(scroll_rows as f32));
        }
    }
    // 行実体の基本供給 (余りは listindex −1 で隠す)。
    for (i, &root) in instances.iter().enumerate() {
        if i < count {
            menu.set_dynamic_at(root, "string", Value::Text(names[i].clone()));
            menu.set_dynamic_at(root, "_y", Value::Num(row_y[i]));
            menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
        } else {
            menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
        }
    }
    Some(ListLayout {
        row_y,
        row_heights,
        scroll_rows,
    })
}

/// タブラインへの供給 (ボタン実体の文字列・位置と、タブライン
/// 本体のコード書きトレイト)。ボタン幅は評価器の実測を使うため、
/// 文字列を供給した後に幅を読んで位置を決める 2 段で行う。
pub fn feed_tabline(
    menu: &mut TileMenu,
    env: &EvalEnv,
    tabline: &str,
    buttons: &[usize],
    labels: &[String],
    current: usize,
) {
    for (i, &root) in buttons.iter().enumerate() {
        match labels.get(i) {
            Some(label) => {
                menu.set_dynamic_at(root, "string", Value::Text(label.clone()));
                menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
            }
            None => {
                menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
            }
        }
    }
    let n = labels.len().min(buttons.len());
    let widths: Vec<f32> = buttons
        .iter()
        .take(n)
        .map(|&root| menu.tile_trait_num_at(env, root, "width").unwrap_or(0.0))
        .collect();
    let total: f32 = widths.iter().sum();
    let line_w = menu.tile_trait_num(env, tabline, "width").unwrap_or(0.0);
    let gap = if n > 0 && line_w > total {
        (line_w - total) / (n + 1) as f32
    } else {
        0.0
    };
    menu.set_dynamic(tabline, "_ButtonCount", Value::Num(n as f32));
    menu.set_dynamic(tabline, "_CurrentTab", Value::Num(current as f32));
    menu.set_dynamic(tabline, "_LeftLineLength", Value::Num(gap));
    let mut x = gap;
    for (i, &root) in buttons.iter().take(n).enumerate() {
        menu.set_dynamic_at(root, "_x", Value::Num(x));
        x += widths[i] + gap;
    }
}

/// テンプレート実体を必要数まで確保する (不足分だけ複製)。
/// 親コンテナ単位でキャッシュする。
pub fn ensure_instances(
    menu: &mut TileMenu,
    cache: &mut HashMap<String, Vec<usize>>,
    template: &str,
    parent: &str,
    count: usize,
) -> bool {
    let entry = cache.entry(parent.to_string()).or_default();
    while entry.len() < count {
        let roots = menu.instantiate(template, parent);
        if roots.is_empty() {
            return false;
        }
        entry.extend(roots);
    }
    true
}
