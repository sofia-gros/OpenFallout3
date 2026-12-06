//! 小規模な双子関数群の下書き。
//!
//! グローバル単一オブジェクトの破棄、1引数・2引数の転送呼び出し、
//! 基底初期化に続く追加初期化、および段階的に型タグを差し替える
//! 構築チェーンを、呼び出し先をシーム（クロージャ）として明示して表す。

/// グローバルスロットの中身を破棄し、空に戻す。
///
/// 順序: 保持値を取り出して破棄してからスロットを空にする。
pub fn delete_global<T>(slot: &mut Option<T>) -> Option<T> {
    slot.take()
}

/// 第1のグローバル単一オブジェクトを破棄して空にする。
pub fn delete_global_singleton_a<T>(slot: &mut Option<T>) {
    drop(delete_global(slot));
}

/// 第2のグローバル単一オブジェクトを破棄して空にする。
pub fn delete_global_singleton_b<T>(slot: &mut Option<T>) {
    drop(delete_global(slot));
}

/// 第3のグローバル単一オブジェクトを破棄して空にする。
pub fn delete_global_singleton_c<T>(slot: &mut Option<T>) {
    drop(delete_global(slot));
}

/// グローバルマネージャへ1引数をそのまま転送する。
pub fn forward_arg_to_manager<F: FnMut(i32)>(mut sink: F, a: i32) {
    sink(a);
}

/// 別関数へ2引数をそのまま転送する（第1の転送先）。
pub fn forward_pair_first<F: FnMut(i32, i32)>(mut sink: F, a: i32, b: i32) {
    sink(a, b);
}

/// 別関数へ2引数をそのまま転送する（第2の転送先）。
pub fn forward_pair_second<F: FnMut(i32, i32)>(mut sink: F, a: i32, b: i32) {
    sink(a, b);
}

/// 別関数へ2引数をそのまま転送する（第3の転送先）。
pub fn forward_pair_third<F: FnMut(i32, i32)>(mut sink: F, a: i32, b: i32) {
    sink(a, b);
}

/// グローバルレジストリへ1引数をそのまま転送する。
pub fn forward_arg_to_registry<F: FnMut(i32)>(mut sink: F, a: i32) {
    sink(a);
}

/// グローバルディスパッチャへ1引数をそのまま転送する。
pub fn forward_arg_to_dispatcher<F: FnMut(i32)>(mut sink: F, a: i32) {
    sink(a);
}

/// 基底初期化（引数あり）の後に追加初期化を行う構築手順（第1の追加分）。
pub fn construct_with_extra_a<F: FnMut(i32), G: FnMut()>(a: i32, mut base: F, mut extra: G) {
    base(a);
    extra();
}

/// 基底初期化（引数あり）の後に追加初期化を行う構築手順（第2の追加分）。
pub fn construct_with_extra_b<F: FnMut(i32), G: FnMut()>(a: i32, mut base: F, mut extra: G) {
    base(a);
    extra();
}

/// 基底初期化（引数あり）の後に追加初期化を行う構築手順（第3の追加分）。
pub fn construct_with_extra_c<F: FnMut(i32), G: FnMut()>(a: i32, mut base: F, mut extra: G) {
    base(a);
    extra();
}

/// 段階構築で共有される生成カウンタ群。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChainCounters {
    /// 第1段階の生成カウンタ。
    pub stage1: u32,
    /// 第2段階の生成カウンタ。
    pub stage2: u32,
    /// 第3段階の生成カウンタ。
    pub stage3: u32,
    /// 最終段階Aの生成カウンタ。
    pub final_a: u32,
    /// 最終段階Bの生成カウンタ。
    pub final_b: u32,
    /// 最終段階Cの生成カウンタ。
    pub final_c: u32,
}

/// 最終段階の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinalStage {
    /// 最終段階A。
    A,
    /// 最終段階B。
    B,
    /// 最終段階C。
    C,
}

/// 段階的に型タグを差し替える構築結果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainedConstruction {
    /// 基底初期化が済んだかどうか。
    pub base_initialized: bool,
    /// 0で初期化される第1フィールド。
    pub field_c: i32,
    /// 0で初期化される第2フィールド。
    pub field_d: i32,
    /// 差し替えが進んだ段階（0=基底、1..=3=中間、4=最終）。
    pub stage_history: Vec<u8>,
    /// 最終段階。
    pub final_stage: FinalStage,
}

/// 段階構築を実行する。
///
/// 順序: 基底初期化 → 2フィールドを0にする → 段階1のタグを付けカウンタ1を増やす
/// → 段階2のタグを付けカウンタ2を増やす → 段階3のタグを付けカウンタ3を増やす
/// → 最終段階のタグを付け、対応する最終カウンタを増やす → 自身を返す。
pub fn construct_chained(counters: &mut ChainCounters, final_stage: FinalStage) -> ChainedConstruction {
    let mut result = ChainedConstruction {
        base_initialized: true,
        field_c: 0,
        field_d: 0,
        stage_history: Vec::new(),
        final_stage,
    };
    result.stage_history.push(1);
    counters.stage1 += 1;
    result.stage_history.push(2);
    counters.stage2 += 1;
    result.stage_history.push(3);
    counters.stage3 += 1;
    result.stage_history.push(4);
    match final_stage {
        FinalStage::A => counters.final_a += 1,
        FinalStage::B => counters.final_b += 1,
        FinalStage::C => counters.final_c += 1,
    }
    result
}

/// 最終段階Aで終わる段階構築。
pub fn construct_chained_a(counters: &mut ChainCounters) -> ChainedConstruction {
    construct_chained(counters, FinalStage::A)
}

/// 最終段階Bで終わる段階構築。
pub fn construct_chained_b(counters: &mut ChainCounters) -> ChainedConstruction {
    construct_chained(counters, FinalStage::B)
}

/// 最終段階Cで終わる段階構築。
pub fn construct_chained_c(counters: &mut ChainCounters) -> ChainedConstruction {
    construct_chained(counters, FinalStage::C)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn delete_global_clears_slot() {
        let mut slot = Some(42);
        delete_global_singleton_a(&mut slot);
        assert_eq!(slot, None);
        let mut empty: Option<i32> = None;
        delete_global_singleton_b(&mut empty);
        assert_eq!(empty, None);
    }

    #[test]
    fn forwards_preserve_arguments() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let s = seen.clone();
        forward_pair_first(|a, b| s.borrow_mut().push((a, b)), 3, -7);
        assert_eq!(*seen.borrow(), vec![(3, -7)]);
        let mut got = 0;
        forward_arg_to_manager(|a| got = a, 11);
        assert_eq!(got, 11);
    }

    #[test]
    fn construct_extra_runs_base_first() {
        let order = Rc::new(RefCell::new(Vec::new()));
        let o = order.clone();
        construct_with_extra_a(5, |a| o.borrow_mut().push(a), || o.borrow_mut().push(99));
        assert_eq!(*order.borrow(), vec![5, 99]);
    }

    #[test]
    fn chained_construction_counts_each_stage() {
        let mut counters = ChainCounters::default();
        let r = construct_chained_a(&mut counters);
        assert_eq!(r.stage_history, vec![1, 2, 3, 4]);
        assert_eq!(counters.stage1, 1);
        assert_eq!(counters.stage2, 1);
        assert_eq!(counters.stage3, 1);
        assert_eq!(counters.final_a, 1);
        assert_eq!(counters.final_b, 0);
        let _ = construct_chained_c(&mut counters);
        assert_eq!(counters.final_c, 1);
        assert_eq!(counters.stage1, 2);
    }
}
