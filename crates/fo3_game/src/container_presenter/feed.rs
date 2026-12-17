//! ContainerPresenter のリスト供給手順。
//!
//! 出荷 list_box.xml / list_box_template.xml の規約 (行高 =
//! フォント 2 の実測高 + `_VerticalSpacing`、`_y` は累積、隠す行は
//! listindex −1、スクロールは lb_scrollbar の `_current_value`
//! (行単位)、ハイライトはコードが書く `_highlight_y` /
//! `_selected_height`) に従う供給で、Pip-Boy 提示器の
//! `pipboy_presenter::feed` が同じ規約で実装している手順の
//! コンテナ版。あちらのモジュールは PipBoyPresenter 私有のため
//! 再利用できず、本モジュールに同手順を置く (共通化は両提示器の
//! 管轄を越えるため別途。手順の意味論は同一に保つ)。

use std::collections::HashMap;

use fo3_render::menu_tile::{EvalEnv, FontSet, TileMenu, Value};

/// アイテム行の表示名。個数つき書式 "%s (%d)" は逆コンパイルの
/// UI 文字列組立 (hotkeyswheel.cpp の str_FormatCount) が根拠で、
/// 1 個のときは名前のみ。
pub fn item_display_name(name: &str, count: u32) -> String {
    if count > 1 {
        format!("{name} ({count})")
    } else {
        name.to_string()
    }
}

/// 数値の表示文字列 (整数は整数表記、それ以外は小数 1 桁)。
pub fn fmt_value(v: f32) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v:.1}")
    }
}

/// 親タイルの直接の子から名前で引く (lb_scrollbar 等、同名タイルが
/// 複数コンテナに存在するものの個別供給に使う)。
/// 評価器の構築が `&mut` を要するため引数も `&mut` で受ける。
pub fn child_tile(menu: &mut TileMenu, env: &EvalEnv, parent: usize, name: &str) -> Option<usize> {
    let ev = menu.evaluator(env);
    ev.tree
        .tiles[parent]
        .children
        .iter()
        .copied()
        .find(|&c| ev.tree.tiles[c].name == name)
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

/// リスト 1 面分への共通供給。行文字列はテンプレートの子テキスト
/// (ListItemText) へ供給する (CM_list_template の構造)。
/// フォント 2 が読めない場合は false。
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
) -> bool {
    let Some(font2) = fonts.get(2) else {
        return false;
    };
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

    // 表示可能行数: XML の固定 height から逆算する。
    let visible = {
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

    if row_h > 0.0 {
        menu.set_dynamic(container, "_scroll_delta", Value::Num(row_h));
    }
    // ハイライト (コードが書く領域。選択が無い面では高さ 0 で隠す)。
    let (hl_y, hl_h) = match sel {
        Some(s) => (row_y[s] - row_y[scroll_rows.min(s)], row_heights[s]),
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
            menu.set_dynamic_at(root, "_y", Value::Num(row_y[i]));
            menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
            if let Some(text_tile) = child_tile(menu, env, root, "ListItemText") {
                menu.set_dynamic_at(text_tile, "string", Value::Text(names[i].clone()));
            }
        } else {
            menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
        }
    }
    true
}
