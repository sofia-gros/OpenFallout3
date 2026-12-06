//! m11: 二源送出・状態報告・面生成キュー・木走査などの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m11.rs

#[cfg(test)]
#[path = "m11_tests.rs"]
mod tests;

// ================= 0x004297f0 =================

/// 二つのソースから送出する（0x004297f0）。
///
/// トレース: 第 1 ソースへ照会（シーム、値と出力）し、ヒットすれば
/// 送出（シーム、対象と 0）して第 1 対象へ通知（シーム、値）する。
/// 第 2 ソースへ照会（シーム）し、ヒットすれば送出（シーム）する。
pub fn dispatch_two_sources(
    value: i32,
    event: &mut dyn FnMut(&'static str, u32),
    query_first: &mut dyn FnMut(i32, &mut u32) -> bool,
    query_second: &mut dyn FnMut(i32, &mut u32) -> bool,
) {
    let mut first = 0u32;
    if query_first(value, &mut first) {
        event("dispatch", first);
        event("vf14", value as u32);
    }
    let mut second = 0u32;
    if query_second(value, &mut second) {
        event("dispatch", second);
    }
}

// ================= 0x004298f0 =================

/// 表検索の転送（0x004298f0）: 表の検索（シーム）の結果をそのまま返す。
pub fn find_in_table(key: u32, find: &mut dyn FnMut(u32) -> bool) -> bool {
    find(key)
}

// ================= 0x00429db0 =================

/// 状態報告（0x00429db0）。
///
/// トレース: 抑止フラグ（シームの値）があれば何もしない。投稿数・
/// 参照数・背景数・タスク数（各シーム）を数え、1 つでも非ゼロなら
/// 書式化（シーム）して大域フラグ（シームのセル）を立てる。全て 0
/// でフラグが立っていれば、フラグを下ろしてウィンドウへ通知
/// （シーム）する。
pub fn status_report(
    global_flag: &mut bool,
    suppressed: bool,
    event: &mut dyn FnMut(&'static str, i32),
    count: &mut dyn FnMut(&'static str) -> i32,
) {
    if suppressed {
        return;
    }
    let post = count("post");
    let refs = count("refs");
    let background = count("bg");
    let tasks = count("tasks");
    if background != 0 || refs != 0 || post != 0 || tasks != 0 {
        event("format", post + refs + background + tasks);
        *global_flag = true;
    } else if *global_flag {
        *global_flag = false;
        event("notify_window", 0);
    }
}

// ================= 0x0042a100 =================

/// 生成して開始する（0x0042a100）。
///
/// トレース: オブジェクトを生成（シーム、名前と値）し、その仮想
/// スロット（シーム）を呼ぶ。
pub fn create_and_start(
    name: &str,
    value: i32,
    event: &mut dyn FnMut(&'static str, u32),
    create: &mut dyn FnMut(&str, i32) -> u32,
) {
    let obj = create(name, value);
    event("v20", obj);
}

// ================= 0x0042a1c0 =================

/// 面生成タスクのキュー投入（0x0042a1c0）。
///
/// トレース: 保持値（シーム、ファイル名）があり、親があれば値版
/// タスクを生成（シーム）して初期化（シーム、親）→v28（シーム）
/// し、親が無ければ何もしない。保持値が無ければ名前版タスクを
/// 生成（シーム、ファイル名・優先度・ファイル添字）して初期化
/// （シーム、親）→v20（シーム）する。
#[allow(clippy::too_many_arguments)]
pub fn queue_facegen(
    file_name: &str,
    priority: i32,
    parent: u32,
    file_index: i32,
    event: &mut dyn FnMut(&'static str, u32),
    holder_value: &mut dyn FnMut(&str) -> u32,
    create_loaded: &mut dyn FnMut(u32, i32) -> u32,
    create_named: &mut dyn FnMut(&str, i32, i32) -> u32,
) {
    let loaded = holder_value(file_name);
    if loaded != 0 {
        if parent != 0 {
            let task = create_loaded(loaded, priority);
            event("new_loaded", loaded);
            event("init", parent);
            event("v28", task);
        }
        return;
    }
    let task = create_named(file_name, priority, file_index);
    event("new_named", file_index as u32);
    event("init", parent);
    event("v20", task);
}

// ================= 0x0042a490 =================

/// ハンドルの登録（0x0042a490）。
///
/// トレース: オブジェクトをスマートポインタで包み（参照数の増減は
/// シームの内側）、表の仮想スロット（シーム、ハンドルと対象）の
/// 結果を返す。
pub fn register_handle(handle: u32, obj: u32, call: &mut dyn FnMut(u32, u32) -> bool) -> bool {
    call(handle, obj)
}

// ================= 0x0042a530 =================

/// 共有エントリの検索（0x0042a530）。
///
/// トレース: 表を引いて（シーム、キー）、ヒットすればそのエントリを、
/// 無ければ 0 を返す。
pub fn lookup_shared(key: u32, lookup: &mut dyn FnMut(u32) -> Option<u32>) -> u32 {
    lookup(key).unwrap_or(0)
}

// ================= 0x0042a370 =================

/// 木ノード。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeNode {
    /// フォーム添字。
    pub form_index: i32,
    /// 子オブジェクト id の並び。
    pub children: Vec<u32>,
}

/// 木エントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TreeEntry {
    /// +0x5A のフラグ群。
    pub flags: u8,
    /// サブ要素の照会キー。
    pub sub_key: i32,
}

/// 木の走査（0x0042a370、再帰）。
///
/// トレース: ノードが無ければ戻る。種別確認（シーム）が真なら、
/// エントリを引き（シーム、フォーム添字）、あり、フラグ 1 が無け
/// れば、サブ要素のキーで確認表（シーム）を引く。引けなければ
/// 読み込み（シーム）を行い、成功して再確認で引ければ対象を呼ぶ
/// （シーム）。その後、子を順に辿り、ノードである子（シーム）に
/// ついて再帰する。
#[allow(clippy::too_many_arguments)]
pub fn walk_tree(
    node: Option<u32>,
    nodes: &[TreeNode],
    event: &mut dyn FnMut(&'static str, i32),
    is_kind: &mut dyn FnMut(u32) -> bool,
    entry_of: &mut dyn FnMut(i32) -> Option<TreeEntry>,
    checker: &mut dyn FnMut(i32) -> Option<u32>,
    load: &mut dyn FnMut(i32, i32, bool, bool, bool, bool) -> bool,
    child_node: &mut dyn FnMut(u32) -> Option<u32>,
) {
    let node_id = match node {
        Some(id) => id,
        None => return,
    };
    let current = &nodes[(node_id - 1) as usize];
    if is_kind(node_id) {
        if let Some(entry) = entry_of(current.form_index) {
            if entry.flags & 1 == 0 {
                if checker(entry.sub_key).is_none() {
                    event("load", entry.sub_key);
                    if load(entry.sub_key, 0, true, false, false, false) {
                        if let Some(counter) = checker(entry.sub_key) {
                            event("call", counter as i32);
                        }
                    }
                }
            }
        }
    }
    let children = current.children.clone();
    for child in children {
        if child != 0 {
            if let Some(child_id) = child_node(child) {
                walk_tree(Some(child_id), nodes, event, is_kind, entry_of, checker, load, child_node);
            }
        }
    }
}
