//! 単一・複合の転送メソッド群のモデル。
//!
//! 本モジュールは、保持する相手への仮想呼び出しや大域関数への
//! 転送だけからなるメソッド群を集めたものである。相手は全て
//! 名前つきシームとして分離し、呼び出しの順序と引数は
//! 原典の計算トレースどおりに保つ。

/// 単一スロット転送のシーム群。
pub trait SingleSlotSeams {
    /// 子オブジェクトのスロット 0x40 相当。
    fn child_slot40(&mut self);
    /// 子オブジェクトのスロット 0xb0 相当。
    fn child_slot_b0(&mut self);
    /// 子オブジェクトのスロット 42 相当。
    fn child_slot42(&mut self);
    /// 自身のスロット 122 相当。
    fn self_slot122(&mut self);
    /// 自身のスロット 108 相当。引数をそのまま渡す。
    fn self_slot108(&mut self, a: i32);
    /// 自身のスロット 39 相当。引数をそのまま渡す。
    fn self_slot39(&mut self, a: i32);
    /// 部分オブジェクトへの値 0 の転送。
    fn sub_store_zero(&mut self);
    /// 相手へ自身を渡す呼び出し。
    fn partner_accept_self(&mut self, self_id: u32);
}

/// 子のスロット 0x40 へ転送する。
pub fn forward_child_slot40<S: SingleSlotSeams>(s: &mut S) {
    s.child_slot40();
}

/// 子のスロット 0xb0 へ転送する。
pub fn forward_child_slot_b0<S: SingleSlotSeams>(s: &mut S) {
    s.child_slot_b0();
}

/// 子のスロット 42 へ転送する。
pub fn forward_child_slot42<S: SingleSlotSeams>(s: &mut S) {
    s.child_slot42();
}

/// 自身のスロット 122 へ転送する。
pub fn forward_self_slot122<S: SingleSlotSeams>(s: &mut S) {
    s.self_slot122();
}

/// 引数を自身のスロット 108 へ転送する。
pub fn forward_self_slot108<S: SingleSlotSeams>(s: &mut S, a: i32) {
    s.self_slot108(a);
}

/// 引数を自身のスロット 39 へ転送する。
pub fn forward_self_slot39<S: SingleSlotSeams>(s: &mut S, a: i32) {
    s.self_slot39(a);
}

/// 部分オブジェクトへ 0 を渡す。
pub fn forward_sub_store_zero<S: SingleSlotSeams>(s: &mut S) {
    s.sub_store_zero();
}

/// 子が保持する相手へ自身を渡す。
pub fn forward_partner_accept<S: SingleSlotSeams>(s: &mut S, self_id: u32) {
    s.partner_accept_self(self_id);
}

/// 三つの仮想スロットを順に呼ぶ所有者のシーム。
pub trait TripleSlotSeams {
    fn slot_c4(&mut self, a: i32);
    fn slot_c8(&mut self, a: i32);
    fn slot_1cc(&mut self, a: i32, b: i32);
}

/// 順序: スロット c4 へ 1、スロット c8 へ 1、スロット 1cc へ 0 と 0。
pub fn triple_slot_reset<S: TripleSlotSeams>(s: &mut S) {
    s.slot_c4(1);
    s.slot_c8(1);
    s.slot_1cc(0, 0);
}

/// リスト追記とフラグ通知のシーム。
pub trait ListFlagSeams {
    fn list_append_a(&mut self, value: u32);
    fn list_append_b(&mut self, value: u32);
    fn part_set(&mut self, value: i32);
    fn notify_flag(&mut self, flag: u32);
}

/// リスト A へ追記してからフラグ 0x80000000 を通知する。
pub fn list_a_then_flag<S: ListFlagSeams>(s: &mut S, value: u32) {
    s.list_append_a(value);
    s.notify_flag(0x80000000);
}

/// リスト B へ追記してからフラグ 0x80000000 を通知する。
pub fn list_b_then_flag<S: ListFlagSeams>(s: &mut S, value: u32) {
    s.list_append_b(value);
    s.notify_flag(0x80000000);
}

/// 部分へ値を設定してからフラグ 0x80000000 を立てる。
pub fn part_set_then_flag<S: ListFlagSeams>(s: &mut S, value: i32) {
    s.part_set(value);
    s.notify_flag(0x80000000);
}

/// 値を保持し、代入後に通知する所有者。
#[derive(Debug, Clone, PartialEq)]
pub struct ValueNotifyOwner {
    pub value: f32,
}

impl ValueNotifyOwner {
    /// 値を代入してからスロット 48 相当へ 2 を渡して通知する。
    pub fn assign_and_notify<S: NotifySeam>(&mut self, s: &mut S, supplied: f32) {
        self.value = supplied;
        s.notify_slot48(2);
    }
}

/// 通知シーム。
pub trait NotifySeam {
    fn notify_slot48(&mut self, arg: i32);
}

/// 格納シーム。要素と所有者識別子を受け取る。
pub trait StorageSeam {
    fn store_a(&mut self, item: u32, owner: u32);
    fn store_b(&mut self, item: u32, owner: u32);
}

/// 格納 A を呼んで要素そのものを返す。
pub fn store_a_and_return<S: StorageSeam>(s: &mut S, item: u32, owner: u32) -> u32 {
    s.store_a(item, owner);
    item
}

/// 格納 B を呼んで要素そのものを返す。
pub fn store_b_and_return<S: StorageSeam>(s: &mut S, item: u32, owner: u32) -> u32 {
    s.store_b(item, owner);
    item
}

/// 二要素と定数 1 を受け取る大域関数のシーム。
pub trait PairCallSeam {
    fn pair_call(&mut self, first: u32, second: u32, third: i32);
}

/// (first, second, 1) の順で転送する。
pub fn pair_forward<S: PairCallSeam>(s: &mut S, first: u32, second: u32) {
    s.pair_call(first, second, 1);
}

/// ノード生成のシーム。
pub trait FactorySeam {
    fn create_node(&mut self) -> u32;
}

/// 生成シームの結果をそのまま返す。
pub fn create_node_forward<S: FactorySeam>(s: &mut S) -> u32 {
    s.create_node()
}

/// 基底タグだけを持つ記録。タグは構築時に 0x1d。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedRecord {
    pub base_tag: u32,
}

impl Default for TypedRecord {
    fn default() -> Self {
        Self::new()
    }
}

impl TypedRecord {
    /// 基底へ 0x1d を渡して構築する。
    pub fn new() -> Self {
        TypedRecord { base_tag: 0x1d }
    }
}

/// 構築カウンタのシーム。
pub trait CounterCtorSeams {
    fn init_from_source_a(&mut self, source: u32);
    fn init_from_source_b(&mut self, source: u32);
    fn increment_counter_a(&mut self);
    fn increment_counter_b(&mut self);
}

/// 構築 A: 元データで初期化し、大域カウンタを 1 つ進める。
pub fn construct_a<S: CounterCtorSeams>(s: &mut S, source: u32) {
    s.init_from_source_a(source);
    s.increment_counter_a();
}

/// 構築 B: 元データで初期化し、大域カウンタを 1 つ進め、
/// フラグを 0 にする対象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterRecordB {
    pub flag: u8,
}

impl CounterRecordB {
    /// 構築トレースどおりの順序で初期化する。
    pub fn new<S: CounterCtorSeams>(s: &mut S, source: u32) -> Self {
        s.init_from_source_b(source);
        s.increment_counter_b();
        CounterRecordB { flag: 0 }
    }
}

