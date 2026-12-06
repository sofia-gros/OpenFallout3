//! 参照オブジェクト初期化の下書き群。
//! 共通の流れ: 基底初期化シームを呼び、2 つの作業フィールドを 0 にし、
//! 仮想テーブル段階を 1→2→3→4 と進めるたびに対応カウンタを 1 増やす。

/// 初期化対象の状態。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RefInitState {
    /// 作業フィールド 1。
    pub work_a: u32,
    /// 作業フィールド 2。
    pub work_b: u32,
    /// 現在の仮想テーブル段階。
    pub vtable_stage: u32,
    /// フラグバイト。
    pub flag: u8,
    /// 仮想テーブル段階の遷移履歴。
    pub vtable_history: Vec<u32>,
}
/// 段階ごとの生成カウンタ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StageCounters {
    /// 段階 1〜4 のカウンタ。
    pub stages: [u32; 4],
}
fn set_stage(state: &mut RefInitState, stage: u32) {
    state.vtable_stage = stage;
    state.vtable_history.push(stage);
}
fn run_four_stage_init(state: &mut RefInitState, counters: &mut StageCounters, initialize: &mut dyn FnMut(&mut RefInitState)) {
    initialize(state);
    state.work_a = 0;
    state.work_b = 0;
    for stage in 1..=4u32 {
        set_stage(state, stage);
        counters.stages[(stage - 1) as usize] += 1;
    }
}
/// 4 段階初期化 (第 1 形態)。
pub fn initialize_ref_object_a(state: &mut RefInitState, counters: &mut StageCounters, initialize: &mut dyn FnMut(&mut RefInitState)) {
    run_four_stage_init(state, counters, initialize);
}
/// 4 段階初期化 (第 2 形態)。
pub fn initialize_ref_object_c(state: &mut RefInitState, counters: &mut StageCounters, initialize: &mut dyn FnMut(&mut RefInitState)) {
    run_four_stage_init(state, counters, initialize);
}
/// 4 段階初期化 (第 3 形態)。
pub fn initialize_ref_object_d(state: &mut RefInitState, counters: &mut StageCounters, initialize: &mut dyn FnMut(&mut RefInitState)) {
    run_four_stage_init(state, counters, initialize);
}
/// 4 段階初期化 (第 4 形態)。
pub fn initialize_ref_object_e(state: &mut RefInitState, counters: &mut StageCounters, initialize: &mut dyn FnMut(&mut RefInitState)) {
    run_four_stage_init(state, counters, initialize);
}

/// フラグを 2 回 0 にする変種の初期化。
/// 流れ: 基底初期化、段階 1 を設定、作業フィールド 2 つを 0、カウンタ 1 を増加、
/// 段階 2・3 を設定し各カウンタを増加、フラグを 0、段階 4 を設定しカウンタを増加、フラグを 0。
pub fn initialize_ref_object_b(state: &mut RefInitState, counters: &mut StageCounters, initialize: &mut dyn FnMut(&mut RefInitState)) {
    initialize(state);
    set_stage(state, 1);
    state.work_a = 0;
    state.work_b = 0;
    counters.stages[0] += 1;
    set_stage(state, 2);
    counters.stages[1] += 1;
    set_stage(state, 3);
    counters.stages[2] += 1;
    state.flag = 0;
    set_stage(state, 4);
    counters.stages[3] += 1;
    state.flag = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn four_stage() {
        let mut s = RefInitState { work_a: 9, work_b: 9, ..Default::default() };
        let mut c = StageCounters::default();
        initialize_ref_object_a(&mut s, &mut c, &mut |_| {});
        assert_eq!(s.vtable_history, [1, 2, 3, 4]);
        assert_eq!(c.stages, [1, 1, 1, 1]);
        assert_eq!((s.work_a, s.work_b, s.vtable_stage), (0, 0, 4));
    }
    #[test] fn variant_b() {
        let mut s = RefInitState { flag: 7, ..Default::default() };
        let mut c = StageCounters::default();
        initialize_ref_object_b(&mut s, &mut c, &mut |_| {});
        assert_eq!(s.vtable_history, [1, 2, 3, 4]);
        assert_eq!(s.flag, 0);
        assert_eq!(c.stages, [1, 1, 1, 1]);
    }
}
