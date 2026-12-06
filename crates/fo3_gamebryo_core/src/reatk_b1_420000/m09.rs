//! m09: 破棄判定・リスト絞り込み・タスク更新計算・値コンストラクタなどの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m09.rs

use crate::reatk_b1_420000::m07::{counted_notify, CountedNotify};

#[cfg(test)]
#[path = "m09_tests.rs"]
mod tests;

// ================= 0x00427280 =================

/// 破棄判定対象（+0x04 と +0x08）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ObjP {
    /// +0x04。
    pub f04: i32,
    /// +0x08。
    pub f08: i32,
}

/// 破棄所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DestroyOwner {
    /// +0x2C のバイト。
    pub unk2c: u8,
}

/// 条件付き破棄（0x00427280）。
///
/// トレース: 対象の +0x08 と +0x04 の合計が 0 でなければ即戻る。
/// 大域（シーム）が存在しそのビットが立っていれば +0x2C へ 1 を
/// 書いて戻る。保持オブジェクトの仮想スロット（シーム、arg）を
/// 呼び、対象を破棄（シーム）して解放（シーム）する。
pub fn maybe_destroy(
    owner: &mut DestroyOwner,
    p: ObjP,
    arg: i32,
    global_bit: Option<u8>,
    event: &mut dyn FnMut(&'static str, i32),
) {
    if p.f08 + p.f04 != 0 {
        return;
    }
    if let Some(bit) = global_bit {
        if bit != 0 {
            owner.unk2c = 1;
            return;
        }
    }
    event("v14", arg);
    event("destroy", 0);
    event("dealloc", 0);
}

// ================= 0x004276f0 =================

/// 絞り込み用ノード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FilterNode {
    /// アイテム id。
    pub item: u32,
    /// 次ノード id。
    pub next: u32,
}

/// 絞り込み所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FilterOwner {
    /// 先頭ノード id。
    pub head: u32,
    /// 個数。
    pub count: u32,
}

/// リストの絞り込み（0x004276f0）。
///
/// トレース: ガード（シーム相当は呼び出し側）のもと、ソースの
/// エントリ表（個数×3 件、複写はシーム済みで引数として渡る）に
/// 載っているノードだけを残す。先頭からノードを取り外しながら
/// 走査し、載っていないノードは next を 0 にして通知（シーム）
/// してから削除（シーム）し、載っているノードは新しい先頭へ
/// 繋ぎ直す（残ったノードは逆順になる）。最後に head と count を
/// 書き換える。
pub fn filter_list(
    owner: &mut FilterOwner,
    nodes: &mut Vec<FilterNode>,
    entries: &[u32],
    event: &mut dyn FnMut(&'static str, u32),
) {
    let mut new_head = 0u32;
    let mut new_count = 0u32;
    while owner.head != 0 {
        let node = owner.head;
        let ni = (node - 1) as usize;
        owner.head = nodes[ni].next;
        if entries.contains(&node) {
            nodes[ni].next = new_head;
            new_count += 1;
            new_head = node;
        } else {
            nodes[ni].next = 0;
            let item = nodes[ni].item;
            event("v24", item);
            event("delete", node);
        }
    }
    owner.head = new_head;
    owner.count = new_count;
}

// ================= 0x004278c0 =================

/// 値の書き出し（0x004278c0）。
///
/// トレース: 変換（シーム）した値を 4 バイトでストリームへ書く（シーム）。
pub fn write_value(a: i32, convert: &mut dyn FnMut(i32) -> i32, write: &mut dyn FnMut(i32)) {
    let v = convert(a);
    write(v);
}

// ================= 0x00427930 =================

/// 再読み込み所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReloadOwner {
    /// 参照 id。
    pub refr: u32,
}

/// 所有者の再読み込み（0x00427930）。
///
/// トレース: ガード（シーム）を張り、参照を 0 にする。その直後に
/// old として読むため old は常に 0 で、参照数の減算は起きない。
/// 読み込み本体（シーム、a,b,c,d）を呼ぶ。
pub fn reload_owner(
    owner: &mut ReloadOwner,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    event: &mut dyn FnMut(&'static str, i32, i32, i32, i32),
) {
    event("guard", 0, 0, 0, 0);
    owner.refr = 0;
    let old = owner.refr;
    if old != 0 {
        event("dec_ref", old as i32, 0, 0, 0);
        owner.refr = 0;
    }
    event("load", a, b, c, d);
}

// ================= 0x00427da0 =================

/// タスク更新対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaskUpdate {
    /// +0x18（文脈 id）。
    pub f18: u32,
    /// +0x28。
    pub f28: u32,
    /// +0x30 のオブジェクト id。
    pub f30: u32,
    /// +0x38。
    pub f38: u32,
    /// +0x3C のフラグ群。
    pub f3c: u32,
}

/// タスク更新の大域定数（シーム）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaskGlobals {
    /// シフト基数（<<12 して使う）。
    pub shift_base: i32,
    /// 係数 1。
    pub factor1: f32,
    /// 係数 2。
    pub factor2: f32,
}

/// タスク更新（0x00427da0）。
///
/// トレース: 範囲（シーム）を張る。対象があれば、フラグ 2 で参照数を
/// 増やす（シーム）。フラグ 8 が無ければ、内部のコントローラ（シーム）
/// を得て、キー値（シーム、無ければ既定キーの定数シーム）を読み、
/// 0.001 未満なら z 由来（シーム）の半分へ切り替える。
/// a = (基数<<12)*0.5 - (r+2048)、t = 係数1*r、v = (r!=0 かつ t<a) ? t : a、
/// b = v*係数2 を計算し、適用 1（シーム、b と v）、適用 2（シーム、
/// +0x38）の順に呼ぶ。その後、管理者の所持確認（シーム）が偽なら
/// 登録（シーム）する。最後に仮想スロット（シーム）を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn task_update(
    obj: &mut TaskUpdate,
    globals: TaskGlobals,
    default_keys_r: f32,
    event: &mut dyn FnMut(&'static str, f32),
    inner_of: &mut dyn FnMut(u32) -> u32,
    ctrl_of: &mut dyn FnMut(u32) -> Option<u32>,
    keys_r: &mut dyn FnMut(u32) -> Option<f32>,
    z_of: &mut dyn FnMut(u32) -> f32,
    mgr_has: &mut dyn FnMut(u32) -> bool,
) {
    event("scope", 0.0);
    if obj.f30 != 0 {
        if obj.f3c & 2 != 0 {
            event("inc", 0.0);
        }
        if obj.f3c & 8 == 0 {
            let inner = inner_of(obj.f30);
            if inner != 0 {
                if let Some(ctrl) = ctrl_of(inner) {
                let mut r = keys_r(ctrl).unwrap_or(default_keys_r);
                if r < 0.001 {
                    r = z_of(inner) * 0.5;
                }
                let a = ((globals.shift_base << 12) as f32) * 0.5 - (r + 2048.0);
                let t = globals.factor1 * r;
                let v = if r != 0.0 && t < a { t } else { a };
                let b = v * globals.factor2;
                event("apply1_b", b);
                event("apply1_v", v);
                event("apply2", obj.f38 as f32);
                }
            if !mgr_has(obj.f28) {
                event("register", 0.0);
            }
            }
        }
    }
    event("v28", 0.0);
}

// ================= 0x00428060 =================

/// 第 1 対象への送出（0x00428060）。
///
/// トレース: 状態が 6 でなければ第 1 対象へ値で呼び（シーム）、
/// 第 2 対象があればその計数通知（0x004262f0 の下書き）を回す。
pub fn dispatch_first(
    state: i32,
    value30: u32,
    second: Option<&mut CountedNotify>,
    loader_finished: Option<bool>,
    call_first: &mut dyn FnMut(u32),
    notify: &mut dyn FnMut(u32),
) {
    if state != 6 {
        call_first(value30);
        if let Some(s) = second {
            counted_notify(s, loader_finished, notify);
        }
    }
}

// ================= 0x004280c0 =================

/// 値コンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ValueCtor {
    /// 仮想テーブルタグ。
    pub vtable_tag: u32,
    /// +0x28（第 1 引数）。
    pub value28: i32,
    /// +0x2C。
    pub value2c: i32,
    /// +0x30。
    pub value30: i32,
    /// +0x34。
    pub value34: i32,
    /// +0x38。
    pub value38: i32,
}

impl ValueCtor {
    /// 疑似コンストラクタ（0x004280c0）。
    ///
    /// トレース: 基底初期化（シーム、第 2 引数）、仮想テーブル設定
    /// （タグは定数シーム）、+0x28 へ第 1 引数、+0x2C..+0x38 へ 0。
    pub fn new(first: i32, second: i32, vtable_tag: u32, base_init: &mut dyn FnMut(i32)) -> Self {
        base_init(second);
        ValueCtor {
            vtable_tag,
            value28: first,
            value2c: 0,
            value30: 0,
            value34: 0,
            value38: 0,
        }
    }
}

// ================= 0x00428330 =================

/// 値コンストラクタ対象 2。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ValueCtor2 {
    /// テーブルタグ（0xDB7E8C）。
    pub table_tag: u32,
    /// +0x28（第 1 引数）。
    pub value28: i32,
    /// +0x2C。
    pub value2c: i32,
    /// +0x30。
    pub value30: i32,
    /// +0x34。
    pub value34: i32,
    /// +0x38。
    pub value38: i32,
    /// +0x40。
    pub field_40: i32,
    /// +0x44。
    pub field_44: i32,
}

impl ValueCtor2 {
    /// 疑似コンストラクタ（0x00428330）。
    ///
    /// トレース: 基底初期化（シーム、第 2 引数）、+0x28 へ第 1 引数、
    /// +0x2C..+0x38 へ 0、+0x00 へテーブルタグ、+0x40 と +0x44 へ 0。
    pub fn new(value1: i32, value2: i32, base_init: &mut dyn FnMut(i32)) -> Self {
        base_init(value2);
        ValueCtor2 {
            table_tag: 0xDB7E8C,
            value28: value1,
            value2c: 0,
            value30: 0,
            value34: 0,
            value38: 0,
            field_40: 0,
            field_44: 0,
        }
    }
}

// ================= 0x004280f0 =================

/// 仮想スロット 15 の呼び出し（0x004280f0）。呼び先はシーム。
pub fn call_v15(slot: &mut dyn FnMut()) {
    slot();
}

// ================= 0x004281d0 =================

/// 参照の保証（0x004281d0）。
///
/// トレース: 名前からパスを作り（シーム）、管理者へ問い合わせる
/// （シーム）。エントリがあれば、そのソース（シーム）からオブジェ
/// クトを生成（シーム）し、参照を取り出す（シーム）。参照が無けれ
/// ば保持者を作って初期化（シーム）し、参照の確認（シーム）が真
/// なら適用（シーム、6）する。参照が最終的にあれば v34（シーム）。
#[allow(clippy::too_many_arguments)]
pub fn ensure_ref(
    name: &str,
    event: &mut dyn FnMut(&'static str, u32),
    build_path: &mut dyn FnMut(&str) -> String,
    lookup: &mut dyn FnMut(&str) -> u32,
    entry_source: &mut dyn FnMut(u32) -> u32,
    source_create: &mut dyn FnMut(u32) -> u32,
    obj_ref: &mut dyn FnMut(u32) -> u32,
    ref_check: &mut dyn FnMut(u32) -> bool,
) {
    let path = build_path(name);
    let entry = lookup(&path);
    if entry != 0 {
        let mut refr = 0u32;
        let s = entry_source(entry);
        if s != 0 {
            let obj = source_create(s);
            if obj != 0 {
                refr = obj_ref(obj);
                if refr == 0 {
                    event("holder", obj);
                    event("holder_init", obj);
                } else if ref_check(refr) {
                    event("apply", 6);
                }
            }
        }
        if refr != 0 {
            event("v34", refr);
        }
    }
}
