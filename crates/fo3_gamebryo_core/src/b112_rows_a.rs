//! B112 行グループ A（台帳 G019、アドレス 0x00742xxx–0x00745xxx 帯）。
//! 各関数は台帳トレースの文順どおりに書く。未モデル化 callee は
//! クロージャ引数または Events シームとして分離し、本体は発明しない。

use crate::b112_seams::Events;

// ---- G019:248 — リストをソートするだけの行。
pub struct SortableList {
    pub sorted: bool,
}
pub fn row248_sort_list(list: &mut SortableList) {
    list.sorted = true; // list.Sort()
}

// ---- G019:190 — 仮想スロットへ (x, 0) を渡す行。
pub fn row190_forward_zero(x: i32, slot: &mut dyn FnMut(i32, i32)) {
    slot(x, 0);
}

// ---- G019:150 — 新規オブジェクトを生成して返す行（生成はシーム）。
pub struct FreshObject;
pub fn row150_create_object(make: &mut dyn FnMut() -> FreshObject) -> FreshObject {
    make()
}

// ---- G019:66 — フィールドからグローバルの経過量を引く行。
// 経過量の実値は未モデル化グローバルなので引数シーム。
pub struct TickField {
    pub field_a4: f32,
}
pub fn row66_subtract_elapsed(obj: &mut TickField, elapsed: f32) {
    obj.field_a4 -= elapsed;
}

// ---- G019:236 — ポインタがあればその解放系スロットを呼ぶ行。
pub fn row236_release_if_present(p: Option<&mut dyn FnMut()>) {
    if let Some(f) = p {
        f();
    }
}

// ---- G019:182 — スロット208が真ならスロット26cの結果、偽なら field_a8。
pub struct SlotPair {
    pub field_a8: i32,
}
pub fn row182_pick(
    obj: &SlotPair,
    slot208: &mut dyn FnMut() -> bool,
    slot26c: &mut dyn FnMut() -> i32,
) -> i32 {
    if slot208() {
        return slot26c();
    }
    obj.field_a8
}

// ---- G019:78 — テーブルへ (this, value, 1) を登録する行。
pub fn row78_table_set(
    this_id: usize,
    value: i32,
    table_set: &mut dyn FnMut(usize, i32, i32),
) {
    table_set(this_id, value, 1);
}

// ---- G019:183 — スロット208の真偽で参照先フィールドを選ぶ行。
pub struct TwoFields {
    pub field_e4: i32,
    pub field_04: i32,
}
pub fn row183_pick_ref<'a>(obj: &'a TwoFields, slot208: &mut dyn FnMut() -> bool) -> &'a i32 {
    if slot208() {
        &obj.field_e4
    } else {
        &obj.field_04
    }
}

// ---- G019:244 — (actor, 3600.0, 1) で内部関数を呼ぶ行。
pub fn row244_start_timed<A>(actor: &A, inner: &mut dyn FnMut(&A, f32, i32)) {
    inner(actor, 3600.0f32, 1);
}

// ---- G019:186 — スロット130があればその結果、なければスロット138。
pub fn row186_pick(
    slot130: &mut dyn FnMut() -> Option<usize>,
    slot138: &mut dyn FnMut() -> usize,
) -> usize {
    if let Some(v) = slot130() {
        return v;
    }
    slot138()
}

// ---- G019:171 — stdcall: a のメソッド M(b, c) を呼ぶ行。
pub fn row171_call_m(a: &mut dyn FnMut(usize, usize), b: usize, c: usize) {
    a(b, c);
}

// ---- G019:181 — 条件で first/second を選ぶ行。
pub fn row181_pick(
    condition: &mut dyn FnMut() -> bool,
    first: &mut dyn FnMut() -> i32,
    second: &mut dyn FnMut() -> i32,
) -> i32 {
    if condition() {
        first()
    } else {
        second()
    }
}

// ---- G019:81 — テーブルへ (this, argument, 1, 0x101, 0) を適用する行。
pub fn row81_table_apply(
    this_id: usize,
    argument: usize,
    apply: &mut dyn FnMut(usize, usize, i32, i32, i32),
) {
    apply(this_id, argument, 1, 0x101, 0);
}

// ---- G019:172 — x の内部関数へ (a, b, c) をそのまま委譲する行。
pub fn row172_delegate(x: &mut dyn FnMut(i32, i32, i32) -> i32, a: i32, b: i32, c: i32) -> i32 {
    x(a, b, c)
}

// ---- G019:229 — 入力のリセットスロットを呼び、Reset(0)、state=0。
pub struct ResettableProcess {
    pub state: i32,
}
pub fn row229_reset(
    proc_: &mut ResettableProcess,
    events: &mut Events,
    input_reset: &mut dyn FnMut(),
) {
    input_reset();
    events.record0("Reset(0)");
    proc_.state = 0;
}

// ---- G019:225 — state 配列をゼロクリアし value218/value21c を 0 にする行。
pub struct StateBlock {
    pub state: [u8; 16],
    pub value218: i32,
    pub value21c: i32,
}
pub fn row225_clear_state(obj: &mut StateBlock) {
    obj.state = [0; 16]; // memset(state, 0, sizeof(state))
    obj.value218 = 0;
    obj.value21c = 0;
}

// ---- G019:233 — hit が無ければ新規作成、あればその初期化スロットを呼ぶ行。
pub struct HitHolder {
    pub hit: Option<Box<HitData>>,
}
pub struct HitData {
    pub reinitialised: bool,
}
pub fn row233_ensure_hit(obj: &mut HitHolder) {
    match &mut obj.hit {
        None => obj.hit = Some(Box::new(HitData { reinitialised: false })),
        Some(h) => h.reinitialised = true,
    }
}

// ---- G019:203 — arg==0 なら field_12c、そうでなければ 0。
pub struct ResetHolder {
    pub field_12c: usize,
}
pub fn row203_arg_value(obj: &ResetHolder, arg: i32) -> usize {
    if arg == 0 {
        return obj.field_12c;
    }
    0
}

// ---- G019:56 — 内部生成関数 (10, 0x25, 0x0C) を呼び this を返す行。
pub struct ProcResetTargetRow {
    pub constructed_with: (i32, i32, i32),
}
pub fn row56_construct(events: &mut Events) -> ProcResetTargetRow {
    events.record("make(10,37,12)".to_string());
    ProcResetTargetRow {
        constructed_with: (10, 0x25, 0x0c),
    }
}

// ---- G019:188 — object があればその解放系スロットを呼ぶ行。
pub fn row188_release_object(object: Option<&mut dyn FnMut()>) {
    if let Some(f) = object {
        f();
    }
}

// ---- G019:62 — テーブルへ (this, first, second, (float)value) を呼ぶ行。
pub fn row62_table_invoke(
    this_id: usize,
    first: i32,
    second: i32,
    value: i32,
    invoke: &mut dyn FnMut(usize, i32, i32, f32),
) {
    invoke(this_id, first, second, value as f32);
}

// ---- G019:202 — node が無ければ field_12c、あれば node のスロット(1)。
pub struct NodeHolder {
    pub field_12c: usize,
}
pub fn row202_node_value(
    obj: &NodeHolder,
    node: Option<&mut dyn FnMut(i32) -> usize>,
) -> usize {
    match node {
        None => obj.field_12c,
        Some(f) => f(1),
    }
}

// ---- G019:211 — dirty を立て、3つの真偽を各フィールドへ OR する行。
pub struct ProcessFlags {
    pub dirty: bool,
    pub body: bool,
    pub weapon: bool,
    pub loading: bool,
}
pub fn row211_set_flags(obj: &mut ProcessFlags, w: bool, b: bool, l: bool) {
    obj.dirty = true;
    obj.body |= b;
    obj.weapon |= w;
    obj.loading |= l;
}

// ---- G019:58 — コンストラクタの初期値並び（h だけ -1、f だけ 0x7fffffff）。
#[derive(Debug, PartialEq)]
pub struct Defaults58 {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
    pub h: i32,
    pub e: i32,
    pub f: i32,
    pub g: i32,
}
pub fn row58_construct() -> Defaults58 {
    Defaults58 {
        a: 0,
        b: 0,
        c: 0,
        d: 0,
        h: -1,
        e: 0,
        f: 0x7fff_ffff,
        g: 0,
    }
}

// ---- G019:153 — src の 4 float を field_2d0..field_2dc へコピーする行。
#[derive(Debug, PartialEq)]
pub struct Vec4Fields {
    pub field_2d0: f32,
    pub field_2d4: f32,
    pub field_2d8: f32,
    pub field_2dc: f32,
}
pub fn row153_copy_vec4(obj: &mut Vec4Fields, src: &[f32; 4]) {
    obj.field_2d0 = src[0];
    obj.field_2d4 = src[1];
    obj.field_2d8 = src[2];
    obj.field_2dc = src[3];
}

// ---- G019:154 — procedure が 2..=3 の範囲外なら true、範囲内なら false。
pub fn row154_outside_two_three(procedure: i32) -> bool {
    let value = procedure;
    if value < 2 || value > 3 {
        true
    } else {
        false
    }
}

// ---- G019:31 — インデックス取得シームで位置を求め、要素へ代入し返す行。
pub struct ElementStore<T> {
    pub elements: Vec<T>,
}
pub fn row31_store<T: Default + Clone>(
    store: &mut ElementStore<T>,
    value: T,
    next_index: &mut dyn FnMut() -> usize,
) -> usize {
    let index = next_index();
    if store.elements.len() <= index {
        store.elements.resize(index + 1, T::default());
    }
    store.elements[index] = value;
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row154_boundaries() {
        assert!(row154_outside_two_three(1));
        assert!(!row154_outside_two_three(2));
        assert!(!row154_outside_two_three(3));
        assert!(row154_outside_two_three(4));
    }

    #[test]
    fn row58_defaults() {
        let d = row58_construct();
        assert_eq!(
            d,
            Defaults58 { a: 0, b: 0, c: 0, d: 0, h: -1, e: 0, f: 0x7fff_ffff, g: 0 }
        );
    }

    #[test]
    fn row153_copy() {
        let mut v = Vec4Fields { field_2d0: 0.0, field_2d4: 0.0, field_2d8: 0.0, field_2dc: 0.0 };
        row153_copy_vec4(&mut v, &[1.5, -2.5, 3.25, 4.75]);
        assert_eq!(
            v,
            Vec4Fields { field_2d0: 1.5, field_2d4: -2.5, field_2d8: 3.25, field_2dc: 4.75 }
        );
    }

    #[test]
    fn row211_flags_or() {
        let mut f = ProcessFlags { dirty: false, body: true, weapon: false, loading: false };
        row211_set_flags(&mut f, true, false, true);
        assert!(f.dirty && f.body && f.weapon && f.loading);
    }

    #[test]
    fn row203_arg() {
        let h = ResetHolder { field_12c: 77 };
        assert_eq!(row203_arg_value(&h, 0), 77);
        assert_eq!(row203_arg_value(&h, 5), 0);
    }

    #[test]
    fn row225_clears() {
        let mut s = StateBlock { state: [9; 16], value218: 3, value21c: 4 };
        row225_clear_state(&mut s);
        assert_eq!(s.state, [0; 16]);
        assert_eq!((s.value218, s.value21c), (0, 0));
    }

    #[test]
    fn row244_args() {
        let actor = 11i32;
        let mut seen = (0.0f32, 0i32);
        row244_start_timed(&actor, &mut |_a, f, i| seen = (f, i));
        assert_eq!(seen, (3600.0, 1));
    }
}
