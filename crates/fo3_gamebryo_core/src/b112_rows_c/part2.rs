//! B112 行グループ C（台帳 G019、アドレス 0x0074dxxx–0x00753xxx 帯）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::Events;

// ---- G019:124 — b が無いか検証シームが偽なら false。
// 真ならテーブルスロット 35 / 36 / 206 を順に呼び true。
pub fn row124_dispatch(
    b: Option<usize>,
    validate: &mut dyn FnMut(usize) -> bool,
    events: &mut Events,
) -> bool {
    let b = match b {
        None => return false,
        Some(v) => v,
    };
    if !validate(b) {
        return false;
    }
    events.record0("table[35](this,a)");
    events.record0("table[36](this,a,0)");
    events.record0("table[206](this,a,0,0,0,0,0,0,0,0,0,0,0,b)");
    true
}

// ---- G019:105 — パッケージ手続きのインデックス進行:
// Increment 後、負なら 0、手続き種別件数以上なら count-1、
// テーブル値が 53 で未完了なら終了通知シーム群を呼んで完了にする。
pub struct ProcedureState {
    pub index: i32,
    pub done: bool,
}
pub fn row105_advance_procedure(
    state: &mut ProcedureState,
    increment: i32,
    package: Option<(usize, usize)>, // (procedure_type, count)
    table: &dyn Fn(usize, usize) -> u8,
    events: &mut Events,
) {
    state.index += increment;
    if state.index < 0 {
        state.index = 0;
    }
    if let Some((ptype, count)) = package {
        if state.index >= count as i32 {
            state.index = count as i32 - 1;
        }
        if table(ptype, state.index as usize) == 53 && !state.done {
            events.record0("on_procedure_end(0x400)");
            events.record0("OnPackageEnd");
            state.done = true;
        }
    }
}

// ---- G019:184 — G019:105 の姉妹エントリ: 先に ResetState(false)、
// モードで SelectPrimary/SelectSecondary を選び、その後同形の進行処理。
pub fn row184_advance_procedure(
    state: &mut ProcedureState,
    increment: i32,
    mode: bool,
    package: Option<(usize, usize)>,
    table: &dyn Fn(usize, usize) -> u8,
    events: &mut Events,
) {
    events.record0("ResetState(false)");
    if mode {
        events.record(format!("SelectPrimary:{increment}"));
    } else {
        events.record(format!("SelectSecondary:{increment}"));
    }
    row105_advance_procedure(state, 0, package, table, events);
}

// ---- G019:44 — コンストラクタ: 参照配列は count 個、座標配列は 3*vertices 個、
// インデックスマップは vertices で生成（生成はシーム、サイズだけ確定）。
#[derive(Debug, PartialEq)]
pub struct Row44 {
    pub field_18: i32,
    pub reference_count: usize,
    pub references_len: usize,
    pub coordinates_len: usize,
    pub type_: u32,
    pub index_map_vertices: usize,
}
pub fn row44_construct(vertices: usize, count: usize, kind: u32) -> Row44 {
    Row44 {
        field_18: 0,
        reference_count: count,
        references_len: count,
        coordinates_len: 3 * vertices,
        type_: kind,
        index_map_vertices: vertices,
    }
}

// ---- G019:228 — data が無ければ 0。weapon フラグ 0x20 があれば
// compute シームで再計算、定数（引数シーム）で縮尺し floor、
// 1 より大きければ 1 引いて返す。
pub fn row228_weapon_value(
    data: Option<(f32, Option<u32>)>, // (base value, weapon flags)
    arg_value: f32,
    weapon_arg_value: &mut dyn FnMut() -> f32,
    compute: &mut dyn FnMut(f32, f32) -> f32,
    scale_constant: f32,
) -> i32 {
    let (base, weapon_flags) = match data {
        None => return 0,
        Some(d) => d,
    };
    let mut value = base;
    if let Some(flags) = weapon_flags {
        if flags & 0x20 != 0 {
            value = compute(arg_value, weapon_arg_value());
        }
    }
    let scaled = value * scale_constant;
    let mut result = scaled.floor() as i32;
    if result > 1 {
        result -= 1;
    }
    result
}

// ---- G019:282 — エントリ生成: 既存チェックシームが偽なら Entry を作り
// 引数を各フィールドへ（arg3→00、arg2→0c、arg4→08、arg5→04、arg6→0d、
// arg7→0e、arg9→10、arg10→11、arg11→0f）、初期化シーム(arg1)、
// リストが無ければ生成して追加、あれば return。
#[derive(Debug, PartialEq)]
pub struct Entry282 {
    pub f00: i32,
    pub f0c: bool,
    pub f08: i32,
    pub f04: i32,
    pub f0d: bool,
    pub f0e: bool,
    pub f10: bool,
    pub f11: bool,
    pub f0f: bool,
    pub init_arg: i32,
}
pub fn row282_add_entry(
    exists: bool,
    list_present: bool,
    args: (i32, bool, i32, i32, i32, bool, bool, bool, bool, bool, bool),
    events: &mut Events,
) -> Option<Entry282> {
    let (arg1, arg2, arg3, arg4, arg5, arg6, arg7, _arg8, arg9, arg10, arg11) = args;
    events.record0("TlsGuard(0x32)");
    if exists {
        return None;
    }
    let entry = Entry282 {
        f00: arg3,
        f0c: arg2,
        f08: arg4,
        f04: arg5,
        f0d: arg6,
        f0e: arg7,
        f10: arg9,
        f11: arg10,
        f0f: arg11,
        init_arg: arg1,
    };
    if !list_present {
        events.record0("list.create");
        events.record0("list.push(entry)");
    }
    Some(entry)
}

// ---- G019:199 — special なら換算値を述語シームへ、そうでなければ適用シームへ。
// notify は special 経路では述語結果==0、通常経路では Notify(4) シーム。
pub fn row199_notify(
    special: bool,
    scaled: f32,
    predicate: &mut dyn FnMut(f32) -> i32,
    apply: &mut dyn FnMut(f32),
    notify4: &mut dyn FnMut() -> bool,
) -> bool {
    let mut notify = true;
    if special {
        notify = predicate(scaled) == 0;
    } else {
        apply(scaled);
    }
    if notify {
        notify = notify4();
    }
    notify
}

// ---- G019:32 — プール確保が成功し head が無ければ末尾へ連結して true。
pub struct Node32 {
    pub id: usize,
    pub next: Option<Box<Node32>>,
}
pub struct List32 {
    pub head: Option<Box<Node32>>,
    pub tail_link_empty: bool,
}
pub fn row32_append(
    list: &mut List32,
    pool_ok: bool,
    node: Node32,
) -> bool {
    if pool_ok {
        if list.head.is_none() {
            // tail = &head; *tail = item; item->next = 0; tail = &item->next
            list.head = Some(Box::new(Node32 { next: None, ..node }));
            list.tail_link_empty = true;
            return true;
        }
    }
    false
}

// ---- G019:13 — リスト走査で item の無いノードに当たれば打ち切り、
// id が一致したら除去シーム＋解放シームを呼んで打ち切る。
pub struct Node13 {
    pub item: Option<(usize, i32)>, // (key id holder, id)
    pub next: Option<Box<Node13>>,
}
pub fn row13_remove_by_id(head: &Node13, id: i32, events: &mut Events) {
    let mut n = Some(head);
    while let Some(node) = n {
        let (key, item_id) = match node.item {
            None => return,
            Some(v) => v,
        };
        if item_id == id {
            events.record(format!("list.remove:{key}"));
            events.record(format!("global_free:{key}"));
            return;
        }
        n = node.next.as_deref();
    }
}

// ---- G019:86 — コントローラがあればそのシーム結果、無ければ定数シーム値。
pub fn row86_controller_point(
    controller: Option<&mut dyn FnMut(i32) -> i32>,
    fallback_constant: i32,
    arg: i32,
) -> i32 {
    match controller {
        Some(c) => c(arg),
        None => fallback_constant,
    }
}

