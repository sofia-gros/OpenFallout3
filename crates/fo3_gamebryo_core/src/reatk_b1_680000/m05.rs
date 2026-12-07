//! 第一群その5: 統計メニュー列・要素除去・進捗割合・フォーム表示等の本体群。

/// 0x00688020: 項目コードを固定順（0x10,0xc,0x18,0x36,0x14、続いて 0x19..0x20）で出し、
/// 2つのタイル消灯＋束縛を挟み、最後に 0x17 を出す。手順は log seam に記録する。
pub fn stats_menu_sequence(log: &mut dyn FnMut(&'static str)) {
    for name in [
        "code16", "code12", "code24", "code54", "code20", "code25", "code26", "code27", "code28",
        "code29", "code30", "code31",
    ] {
        log(name);
    }
    log("tile1_zero");
    log("bind1");
    log("tile2_zero");
    log("bind2");
    log("code23");
}

/// 鎖要素（対象識別子と除去キーのみ seam 化）。
/// 除去は要素そのものではなくキー (data) で行われる。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub actor: u32,
    /// 除去キー: リスト先頭から最初に一致した要素が除去される
    pub data: u32,
}

/// 0x00691300: リストが空でなければ走査し、対象と一致する要素について
/// 選択一致時の通知（seam 記録）の後に除去し、空になればメニュー呼び出しを行う。
/// 除去は一致要素のキーを先頭から探索して最初に一致した要素に対して行い、
/// 除去後に繰り上がった要素は再検査しない (走査は次の要素へ進む)。
/// 先頭要素が除去対象の場合は次要素の中身が先頭へコピーされるため、
/// 先頭での除去の次は添字 1 から再開する。
pub fn remove_actor_entries(
    entries: &mut Vec<Entry>,
    menu_present: bool,
    actor: u32,
    selected: u32,
    list_non_empty: bool,
    log: &mut dyn FnMut(&'static str),
) {
    if !list_non_empty {
        return;
    }
    let mut i = 0;
    while i < entries.len() {
        if entries[i].actor == actor {
            if selected == actor && menu_present {
                log("v0c_2_0");
            }
            let key = entries[i].data;
            let j = entries.iter().position(|e| e.data == key).unwrap();
            entries.remove(j);
            if entries.is_empty() && menu_present {
                log("menu_call");
            }
            // 走査は次要素へ進む: 先頭除去 (i==0) ではコピーされた要素を飛ばす
            i = if j == 0 && i == 0 { 1 } else { i };
        } else {
            i += 1;
        }
    }
}

/// 進捗項目。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressItem {
    pub current: f32,
    pub start: f32,
    pub end: f32,
}

/// 0x00689f90: リストが無ければ2つの表示 seam を呼んで 0 を返す。あれば
/// 差分の合計／全体の合計から割合を求め、合計が負なら 0 に丸め、1 から引いて返す。
pub fn progress_fraction(
    list: Option<&[ProgressItem]>,
    on_missing_tile: &mut dyn FnMut(),
    on_missing_text: &mut dyn FnMut(),
) -> f32 {
    let Some(items) = list else {
        on_missing_tile();
        on_missing_text();
        return 0.0;
    };
    let mut sum = 0.0f32;
    let mut total = 0.0f32;
    for item in items {
        sum += item.current - item.start;
        total += item.end - item.start;
    }
    if sum < 0.0 {
        sum = 0.0;
    }
    let fraction = sum / total;
    1.0 - fraction
}

/// フォームの表示内容 seam。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormData<'a> {
    pub name: Option<&'a str>,
    pub description: Option<&'a str>,
}

/// どのタイルが存在するか。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormTiles {
    pub name: bool,
    pub desc: bool,
    pub value: bool,
}

/// 0x0068cfd0: フォームが無ければ何もしない。名前（無ければ空文字）、
/// 説明（先頭が '<' かを数値で出し、本文も出す）、現在値 0.0 を順に表示する。
/// 現在値タイルの識別子は動的解決の seam のため 0 で表す。
pub fn fill_form_tiles(
    form: Option<FormData>,
    tiles: FormTiles,
    set_text: &mut dyn FnMut(i32, &str),
    set_value: &mut dyn FnMut(i32, f32),
) {
    let Some(form) = form else {
        return;
    };
    if tiles.name {
        set_text(0xfc4, form.name.unwrap_or(""));
    }
    if tiles.desc {
        if let Some(text) = form.description {
            set_value(0xfbe, if text.starts_with('<') { 1.0 } else { 0.0 });
            set_text(0xfc4, text);
        }
    }
    if tiles.value {
        set_value(0, 0.0);
    }
}

/// 部品鎖の要素（sentinel が番兵、value が照合値、part が部品識別子）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartNode {
    pub sentinel: bool,
    pub value: Option<u32>,
    pub part: u32,
}

/// 0x006911a0: メニューとリストが存在すれば鎖を辿り、値が一致する要素の部品を返す。
pub fn select_part(menu_present: bool, nodes: Option<&[PartNode]>, value: u32) -> Option<u32> {
    if !menu_present {
        return None;
    }
    let nodes = nodes?;
    for node in nodes {
        if node.sentinel {
            return None;
        }
        if node.value == Some(value) {
            return Some(node.part);
        }
    }
    None
}

/// 階層所有者の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TierOwner {
    pub dirty: bool,
    pub tier: i32,
}

/// 0x0068b610: dirty を立て、各要素とリスト自体を再計算し、値の閾値
/// （100/75/50/25）で階層 0..4 を決めて格納し返す。
pub fn refresh_owner_tier(
    owner: &mut TierOwner,
    entries: &[bool],
    value: i32,
    entry_refresh: &mut dyn FnMut(),
    list_refresh: &mut dyn FnMut(),
) -> i32 {
    owner.dirty = true;
    for has_entry in entries {
        if *has_entry {
            entry_refresh();
        }
    }
    list_refresh();
    let result = if value >= 100 {
        0
    } else if value >= 75 {
        1
    } else if value >= 50 {
        2
    } else if value >= 25 {
        3
    } else {
        4
    };
    owner.tier = result;
    result
}

/// 0x0068cef0: 対象が存在すればタイルへ 6002 番に 1.0 を出し、判定 seam の
/// 結果で2つの処理のどちらかを呼び、どちらでも後処理を呼ぶ。
pub fn refresh_cef0(
    present: bool,
    set_tile: &mut dyn FnMut(i32, f32),
    check: &mut dyn FnMut() -> i32,
    call_a: &mut dyn FnMut(),
    call_b: &mut dyn FnMut(),
    finish: &mut dyn FnMut(),
) {
    if present {
        set_tile(0x1772, 1.0);
        if check() != 0 {
            call_a();
            finish();
        } else {
            call_b();
            finish();
        }
    }
}

/// 倍率適用対象の鎖要素。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaleNode {
    pub empty: bool,
    pub value: f32,
}

/// 0x0068a070: リストの各要素へ値×倍率を適用し（empty で打ち切り）、
/// 最後に固定パラメータ（0.0, true, false, false, false, false）で後処理を呼ぶ。
pub fn scale_list_values(
    nodes: Option<&[ScaleNode]>,
    scale: f32,
    apply: &mut dyn FnMut(f32, bool),
    finish: &mut dyn FnMut([f32; 6]),
) {
    if let Some(nodes) = nodes {
        for node in nodes {
            if node.empty {
                break;
            }
            let v = node.value * scale;
            apply(v, true);
        }
    }
    finish([0.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
}
