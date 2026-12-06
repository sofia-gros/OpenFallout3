//! 小規模な登録・仮想呼出・フィールド転送ユーティリティ群の下書き。
//!
//! 外部呼出はシーム（クロージャ／トレイト）として明示し、中核の条件評価・
//! 代入順序・反復は台帳トレース通りに実装する。

/// 登録シーム経由でクリーンアップを登録する（サイズ 0x14、種別 5）。
pub fn register_cleanup(
    register: &mut dyn FnMut(usize, u32, u32, usize),
    target: usize,
    cleanup: usize,
) {
    register(target, 0x14, 5, cleanup);
}

/// 登録済み小オブジェクト。生成時に二つのコールバックで基本登録し、
/// フラグを 0 にして自身を返す流れを表す。
#[derive(Debug, Default)]
pub struct RegisteredSmall {
    /// 登録後 0 にされるフラグ。
    pub flag: u32,
}

impl RegisteredSmall {
    /// 基本登録（サイズ 0x14、種別 5）を実行してからフラグを 0 にする。
    pub fn new(register: &mut dyn FnMut(usize, u32, u32, usize, usize), this_addr: usize, cb_a: usize, cb_b: usize) -> Self {
        register(this_addr, 0x14, 5, cb_a, cb_b);
        Self { flag: 0 }
    }
}

/// 仮想スロット対を持つ対象。
pub trait VSlotPair {
    /// 先に呼ばれるスロット。
    fn slot_first(&mut self);
    /// 後で呼ばれるスロット。
    fn slot_second(&mut self);
}

/// オフセット 316 のスロット、続いて 320 のスロットを順に呼ぶ。
pub fn invoke_slots_316_320<T: VSlotPair>(obj: &mut T) { obj.slot_first(); obj.slot_second(); }
/// オフセット 0x140 のスロット、続いて 0x144 のスロットを順に呼ぶ。
pub fn invoke_slots_140_144<T: VSlotPair>(obj: &mut T) { obj.slot_first(); obj.slot_second(); }
/// オフセット 316 のスロット、続いて 328 のスロットを順に呼ぶ。
pub fn invoke_slots_316_328<T: VSlotPair>(obj: &mut T) { obj.slot_first(); obj.slot_second(); }
/// オフセット 0x144 のスロット、続いて 0x158 のスロットを順に呼ぶ。
pub fn invoke_slots_144_158<T: VSlotPair>(obj: &mut T) { obj.slot_first(); obj.slot_second(); }
/// 単一スロット（オフセット 324）を呼ぶ。
pub fn invoke_slot_324<T: VSlotPair>(obj: &mut T) { obj.slot_first(); }

/// グローバルな再生状態の受け皿。
#[derive(Debug, Default, Clone, Copy)]
pub struct GlobalPlaybackState {
    /// 有効ワード（インデックス 8 相当）。
    pub enabled_word: u32,
    /// 転送先その1。
    pub value_a: f32,
    /// 転送先その2。
    pub value_b: f32,
}

/// 有効ワードが非 0 のときだけ、入力レコードから値を転送する。
/// レコード +0xe0 の float を value_a へ、+0x24 のフラグに 0x10 が
/// 立てば特殊値、そうでなければ 1.0 を value_b へ書く。
pub fn update_global_playback(state: &mut GlobalPlaybackState, record: &[u8], special: f32) {
    if state.enabled_word != 0 {
        state.value_a = f32::from_le_bytes(record[0xe0..0xe4].try_into().unwrap());
        let flags = u32::from_le_bytes(record[0x24..0x28].try_into().unwrap());
        state.value_b = if flags & 0x10 > 0 { special } else { 1.0 };
    }
}

/// 条件付きで二つの子を呼び、最後に必ず全体リセットシームを呼ぶ。
pub struct ConditionalChildren<A, B> {
    /// 子呼出の条件フラグ。
    pub has_children: bool,
    /// 第一の子。
    pub child_a: A,
    /// 第二の子。
    pub child_b: B,
}

/// 子呼出トレイト。
pub trait ChildCall {
    /// 子の処理を行う。
    fn call(&mut self);
}

impl<A: ChildCall, B: ChildCall> ConditionalChildren<A, B> {
    /// フラグがあれば child_a、child_b の順に呼び、最後に reset を呼ぶ。
    pub fn run(&mut self, reset: &mut dyn FnMut()) {
        if self.has_children {
            self.child_a.call();
            self.child_b.call();
        }
        reset();
    }
}

/// 引数つき仮想呼出（オフセット 0x128）を持つ対象。
pub trait VSlotArg {
    /// 引数を伴うスロット呼出。
    fn slot_with_arg(&mut self, arg: i32);
}

/// 保持フィールドを引数として仮想スロットを呼ぶ。
pub struct ArgSlotCaller {
    /// 引数フィールド。
    pub field: i32,
}

impl ArgSlotCaller {
    /// 自身のフィールドを渡してスロットを呼ぶ。
    pub fn call<T: VSlotArg>(&self, obj: &mut T) { obj.slot_with_arg(self.field); }
}

/// 状態切替ノード。
#[derive(Debug, Default, Clone, Copy)]
pub struct ToggleNode {
    /// 有効フラグ（84 相当）。
    pub enabled: u8,
    /// モード値（34 相当）。
    pub mode: u32,
}

/// ノードが存在すれば (0, 2) に切り替えて本体シームを呼び、
/// その後 (1, 0) に戻す。ノードが無くても本体シームは呼ばれる。
pub fn with_node_toggled(mut node: Option<&mut ToggleNode>, body: &mut dyn FnMut()) {
    if let Some(n) = node.as_deref_mut() { n.enabled = 0; n.mode = 2; }
    body();
    if let Some(n) = node { n.enabled = 1; n.mode = 0; }
}

/// 一度だけ実行される初期化ガード。
#[derive(Debug, Default)]
pub struct OnceGuard {
    /// 実行済みフラグ。
    pub done: u32,
}

impl OnceGuard {
    /// フラグが立っていれば a、b の順に呼び、フラグを 0 に落とす。
    pub fn run_once(&mut self, a: &mut dyn FnMut(), b: &mut dyn FnMut()) {
        if self.done != 0 {
            a();
            b();
            self.done = 0;
        }
    }
}

/// 容量制限つき並行配列（要素と値）。
#[derive(Debug)]
pub struct BoundedPairArray<T: Copy> {
    /// 要素列。
    pub items: Vec<Option<T>>,
    /// 値列。
    pub vals: Vec<i32>,
    /// 現在の要素数。
    pub count: usize,
    /// 容量。
    pub capacity: usize,
}

impl<T: Copy> BoundedPairArray<T> {
    /// 空の配列を作る。
    pub fn new(capacity: usize) -> Self {
        Self { items: vec![None; capacity], vals: vec![0; capacity], count: 0, capacity }
    }
    /// 満杯でなく要素が存在すれば末尾へ追加し true、そうでなければ false。
    pub fn push(&mut self, item: Option<T>, value: i32) -> bool {
        if self.count != self.capacity && item.is_some() {
            self.items[self.count] = item;
            self.vals[self.count] = value;
            self.count += 1;
            true
        } else {
            false
        }
    }
}

/// 比較用フィールドを持つ対象。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct ComparableBlock {
    /// 比較キー。
    pub key: u32,
}

/// 前段シームが真で、キーが一致し、キーが非 0 なら内側比較シームへ委ねる。
/// キーが 0 なら真を返す。前段が偽ならそのまま偽。
pub fn compare_blocks(
    mine: &ComparableBlock,
    other: &ComparableBlock,
    pre: &mut dyn FnMut(&ComparableBlock) -> bool,
    inner: &mut dyn FnMut(&ComparableBlock) -> bool,
) -> bool {
    let mut r = pre(other);
    if r {
        if mine.key != other.key { return false; }
        if mine.key != 0 { return inner(other); }
        r = true;
    }
    r
}

/// 整数フィールドを float として読み出す（+228 の int を float 化）。
pub fn read_int_field_as_float(field_value: i32, out: &mut f32) {
    *out = field_value as f32;
}

/// 前段チェックが真なら失敗（false）を返し、そうでなければ後段シームへ委ねる。
pub fn guarded_check(
    sub_result: bool,
    rest: &mut dyn FnMut() -> bool,
) -> bool {
    if sub_result { return false; }
    rest()
}

/// 二段シーム呼出：先に第一シームの戻り文字を得て、第二シームが
/// 非 0 を返せば消費シームへ渡し、最後に第一の戻り値を返す。
pub fn two_stage_call(
    first: &mut dyn FnMut() -> u8,
    second: &mut dyn FnMut(u32) -> usize,
    consume: &mut dyn FnMut(usize),
) -> u8 {
    let c = first();
    let r = second(10);
    if r != 0 { consume(r); }
    c
}

/// フィールドを引数に仮想呼出するだけの小さな対象。
pub trait VSlotField {
    /// フィールド値を受け取るスロット。
    fn slot_with_field(&mut self, field: usize);
}

/// 保持フィールドを渡してスロットを呼ぶ。
pub fn call_slot_with_field<T: VSlotField>(obj: &mut T, field: usize) { obj.slot_with_field(field); }

/// 二つのフィールドを順に設定する対象（先に 0x6c、次に 0x64）。
#[derive(Debug, Default, Clone, Copy)]
pub struct DualField {
    /// 先に設定されるフィールド。
    pub field_6c: i32,
    /// 後に設定されるフィールド。
    pub field_64: u8,
}

impl DualField {
    /// a を field_6c へ、b を field_64 へ順に設定する。
    pub fn set_both(&mut self, a: i32, b: u8) { self.field_6c = a; self.field_64 = b; }
}

/// 単一フィールドのゲッタ対象。
#[derive(Debug, Default, Clone, Copy)]
pub struct SingleField {
    /// 返されるフィールド。
    pub field_6c: i32,
}

impl SingleField {
    /// フィールドをそのまま返す。
    pub fn get(&self) -> i32 { self.field_6c }
}

/// 条件で二つのフィールドから選ぶ対象。
#[derive(Debug, Default, Clone, Copy)]
pub struct ChoiceFields {
    /// 条件が真のときに返る値。
    pub field_70: i32,
    /// 条件が偽のときに返る値。
    pub field_6c: i32,
}

impl ChoiceFields {
    /// 引数オブジェクトのフラグで選択する。
    pub fn choose(&self, flag: bool) -> i32 { if flag { self.field_70 } else { self.field_6c } }
}

/// 要素配列を確保して保持する対象。
#[derive(Debug, Default)]
pub struct ArrayHolder {
    /// 確保された要素列。
    pub elements: Vec<u32>,
}

impl ArrayHolder {
    /// 指定個数の要素を確保して保持し、自身への参照を返す。
    pub fn allocate(&mut self, count: usize) -> &mut Self {
        self.elements = vec![0; count];
        self
    }
}

/// 内側の呼出結果が非 0 かどうかを返す。
pub fn inner_nonzero(inner: &mut dyn FnMut() -> i32) -> bool { inner() != 0 }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_push_full_and_none() {
        let mut a = BoundedPairArray::new(1);
        assert!(a.push(Some(7i32), 3));
        assert!(!a.push(Some(8i32), 4));
        let mut b = BoundedPairArray::<i32>::new(2);
        assert!(!b.push(None, 1));
        assert_eq!(b.count, 0);
    }

    #[test]
    fn playback_update_branches() {
        let mut rec = vec![0u8; 0xe4];
        rec[0xe0..0xe4].copy_from_slice(&2.5f32.to_le_bytes());
        rec[0x24..0x28].copy_from_slice(&0x10u32.to_le_bytes());
        let mut s = GlobalPlaybackState { enabled_word: 1, value_a: 0.0, value_b: 0.0 };
        update_global_playback(&mut s, &rec, 9.0);
        assert_eq!(s.value_a, 2.5);
        assert_eq!(s.value_b, 9.0);
        rec[0x24..0x28].copy_from_slice(&0u32.to_le_bytes());
        update_global_playback(&mut s, &rec, 9.0);
        assert_eq!(s.value_b, 1.0);
        s.enabled_word = 0;
        s.value_a = -1.0;
        update_global_playback(&mut s, &rec, 9.0);
        assert_eq!(s.value_a, -1.0);
    }

    #[test]
    fn compare_blocks_paths() {
        let mine = ComparableBlock { key: 0 };
        let other = ComparableBlock { key: 0 };
        assert!(compare_blocks(&mine, &other, &mut |_| true, &mut |_| false));
        let mine2 = ComparableBlock { key: 5 };
        assert!(!compare_blocks(&mine2, &other, &mut |_| true, &mut |_| true));
        assert!(!compare_blocks(&mine, &other, &mut |_| false, &mut |_| true));
    }

    #[test]
    fn toggle_and_once() {
        let mut n = ToggleNode::default();
        let mut body_calls = 0;
        with_node_toggled(Some(&mut n), &mut || body_calls += 1);
        assert_eq!(body_calls, 1);
        assert_eq!((n.enabled, n.mode), (1, 0));
        let mut g = OnceGuard { done: 1 };
        let calls = std::cell::Cell::new(0);
        g.run_once(&mut || calls.set(calls.get() + 1), &mut || calls.set(calls.get() + 10));
        assert_eq!(calls.get(), 11);
        assert_eq!(g.done, 0);
    }

    #[test]
    fn choice_and_read_float() {
        let c = ChoiceFields { field_70: 70, field_6c: 60 };
        assert_eq!(c.choose(true), 70);
        assert_eq!(c.choose(false), 60);
        let mut out = 0.0f32;
        read_int_field_as_float(-3, &mut out);
        assert_eq!(out, -3.0);
    }
}
