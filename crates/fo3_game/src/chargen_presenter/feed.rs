//! CharGenPresenter のデータ供給 (AVIF 表示情報と行・選択情報の
//! 動的トレイト供給)。供給規則の根拠は親モジュールの doc 参照。

use fo3_engine::chargen_points::TagSelection;
use fo3_esm::actor_values::{av_index_of, AV_INDEX_TABLE};
use fo3_esm::{EsmMasterContext, FormId};
use fo3_render::menu_tile::{EvalEnv, FontSet, TileMenu, Value};
use fo3_script::ScriptVm;

use super::{CharGenPage, CharGenPresenter, ATTR_ROWS, LIST_PARENT};

/// プレイヤー参照 (AV ストアのキー)。
const PLAYER: FormId = FormId(fo3_script::PLAYER_REF_ID);

/// AVIF から引いた表示情報 (項目名・説明・アイコン)。
pub struct AvInfo {
    pub name: String,
    pub description: Option<String>,
    pub icon: Option<String>,
}

impl CharGenPresenter {
    /// AVIF 群から表示情報を構築する (名前は FULL 優先)。
    pub(super) fn build_av_info(&mut self, ctx: &EsmMasterContext) {
        for rec in ctx.actor_value_map.values() {
            let Some(idx) = av_index_of(&rec.edid) else {
                continue;
            };
            let name = match &rec.full_name {
                Some(f) if !f.is_empty() => f.clone(),
                _ => AV_INDEX_TABLE
                    .iter()
                    .find(|(_, i)| *i == idx)
                    .map(|(n, _)| n.to_string())
                    .unwrap_or_default(),
            };
            self.av_info.insert(
                idx,
                AvInfo {
                    name,
                    description: rec.description.clone(),
                    icon: rec.icon.clone(),
                },
            );
        }
    }

    /// AV インデックスの表示名 (AVIF FULL → インデックス表)。
    pub(super) fn av_name(&self, av: u32) -> String {
        self.av_info
            .get(&av)
            .map(|i| i.name.clone())
            .unwrap_or_else(|| {
                AV_INDEX_TABLE
                    .iter()
                    .find(|(_, i)| *i == av)
                    .map(|(n, _)| n.to_string())
                    .unwrap_or_default()
            })
    }
}

/// 行供給の入力 (ページ状態と表示名)。
pub struct RowFeed<'a> {
    pub page: &'a CharGenPage<'a>,
    pub vm: &'a ScriptVm,
    pub row_names: &'a [String],
    /// カーソル行 ([DONE] 行では None)。
    pub cursor_row: Option<usize>,
}

/// リスト寸法・ハイライト・行実体へ動的トレイトを供給する。
/// フォント 2 が読めない場合は false。
pub fn feed_rows(
    menu: &mut TileMenu,
    env: &EvalEnv,
    fonts: &FontSet,
    attr_instances: &[usize],
    select_instances: &[usize],
    feed: &RowFeed,
) -> bool {
    let row_count = feed.row_names.len();
    // 行高: 項目名 (font 2) の実測高 + _VerticalSpacing
    // (list_box_template.xml の規約)。属性行は折り返しなし、
    // スキル行は ListItemText の wrapwidth 390 で測る。
    let Some(font2) = fonts.get(2) else {
        return false;
    };
    let vspace = menu
        .tile_trait_num(env, "CGM_Attribute", "_VerticalSpacing")
        .unwrap_or(0.0);
    let visible_items = menu
        .tile_trait_num(env, LIST_PARENT, "_number_of_visible_items")
        .unwrap_or(0.0);
    let wrap = match feed.page {
        CharGenPage::Special(_) => 0.0,
        CharGenPage::Tags(_) => 390.0,
    };
    let mut row_heights: Vec<f32> = Vec::with_capacity(row_count);
    for name in feed.row_names {
        let layout = font2.layout(name, wrap);
        row_heights.push(layout.height + vspace);
    }
    let row_h = row_heights.iter().copied().fold(0.0f32, f32::max);
    let mut row_y: Vec<f32> = Vec::with_capacity(row_count);
    let mut acc = 0.0f32;
    for h in &row_heights {
        row_y.push(acc);
        acc += h;
    }

    // リスト寸法とスクロールバー (コードが書く領域)。
    menu.set_dynamic(LIST_PARENT, "height", Value::Num(visible_items * row_h));
    menu.set_dynamic(LIST_PARENT, "_scroll_delta", Value::Num(row_h));
    menu.set_dynamic(
        "lb_scrollbar",
        "_number_of_items",
        Value::Num(row_count as f32),
    );
    menu.set_dynamic(
        "lb_scrollbar",
        "_number_of_visible_items",
        Value::Num(visible_items),
    );
    // ハイライト (コードが書く領域。[DONE] 行では高さ 0 で隠す)。
    let (hl_y, hl_h) = match feed.cursor_row {
        Some(r) => (row_y[r], row_heights[r]),
        None => (-1.0, 0.0),
    };
    menu.set_dynamic(LIST_PARENT, "_highlight_y", Value::Num(hl_y));
    menu.set_dynamic(LIST_PARENT, "_selected_height", Value::Num(hl_h));

    // 行実体への供給。反対ページの実体は listindex −1 で隠す。
    for (i, &root) in attr_instances.iter().enumerate() {
        let mut fed_row = false;
        if let CharGenPage::Special(d) = feed.page {
            if i < ATTR_ROWS {
                menu.set_dynamic_at(root, "string", Value::Text(feed.row_names[i].clone()));
                menu.set_dynamic_at(root, "_BaseValue", Value::Num(d.base_values[i] as f32));
                menu.set_dynamic_at(root, "_ExtraValue", Value::Num(0.0));
                menu.set_dynamic_at(
                    root,
                    "_AddedValue",
                    Value::Num((d.values[i] - d.base_values[i]) as f32),
                );
                menu.set_dynamic_at(
                    root,
                    "_ValueString",
                    Value::Text(d.values[i].to_string()),
                );
                menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
                menu.set_dynamic_at(root, "_y", Value::Num(row_y[i]));
                fed_row = true;
            }
        }
        if !fed_row {
            menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
        }
    }
    for (i, &root) in select_instances.iter().enumerate() {
        let mut fed_row = false;
        if let CharGenPage::Tags(t) = feed.page {
            if i < t.skills.len() {
                feed_select_row(menu, root, t, i, feed, row_y[i]);
                fed_row = true;
            }
        }
        if !fed_row {
            menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
        }
    }
    true
}

/// スキル行 1 件への供給 (現在値・指定フラグ・位置)。
fn feed_select_row(
    menu: &mut TileMenu,
    root: usize,
    tags: &TagSelection,
    i: usize,
    feed: &RowFeed,
    y: f32,
) {
    let av = tags.skills[i];
    menu.set_dynamic_at(root, "string", Value::Text(feed.row_names[i].clone()));
    let cur = feed
        .vm
        .actor_values_by_index
        .get(&PLAYER)
        .and_then(|m| m.get(&(av as u16)))
        .copied()
        .unwrap_or(0.0);
    menu.set_dynamic_at(root, "_ValueString", Value::Text(format!("{cur:.0}")));
    menu.set_dynamic_at(
        root,
        "_selected",
        Value::Num(tags.selected.contains(&av) as i32 as f32),
    );
    menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
    menu.set_dynamic_at(root, "_y", Value::Num(y));
}

/// 選択情報 (説明・アイコン)・題字・ポイントカウンタの供給。
pub fn feed_selection(
    menu: &mut TileMenu,
    sel_desc: String,
    sel_icon: Option<String>,
    remaining: i32,
) {
    menu.set_dynamic("CGM_SelectionText", "string", Value::Text(sel_desc));
    match sel_icon {
        Some(path) => {
            menu.set_dynamic("CGM_SelectionIcon", "filename", Value::Text(path));
            menu.set_dynamic("CGM_SelectionIcon", "visible", Value::Num(1.0));
        }
        None => {
            menu.set_dynamic("CGM_SelectionIcon", "visible", Value::Num(0.0));
        }
    }
    // 題字は文字列テーブル依存で未確定 (S-GUI-19): 空で供給。
    menu.set_dynamic("CGM_Headline_Title", "string", Value::Text(String::new()));
    // ポイントカウンタ: 書式は未確定 (S-GUI-19)。残点数の
    // 数字のみを供給する。
    menu.set_dynamic(
        "CGM_PointCounter",
        "string",
        Value::Text(remaining.to_string()),
    );
}
