//! B070 下書き: 制約ソルバーの状態更新・チェーン解法・接触集計。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。未知の被呼び出しは
//! 名前つきシーム (クロージャ引数) として明示する。検証は後段フェーズ。

use super::b070_havok_copies::Vec3;

// ---------------------------------------------------------------------------
// G030:421 ソルバー状態のバイアス付き更新
// ---------------------------------------------------------------------------

/// バイアス更新のパラメータ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SolverStateParams {
    /// 収束スケール。
    pub scale: f32,
}

/// バイアス更新の対象状態 (2組の現在値と基準値)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SolverState {
    /// 第1の現在値。
    pub first: Vec3,
    /// 第2の現在値。
    pub second: Vec3,
    /// 第1の基準値。
    pub base_first: Vec3,
    /// 第2の基準値。
    pub base_second: Vec3,
}

fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn add_scaled3(a: Vec3, b: Vec3, s: f32) -> Vec3 {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}
fn mul3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}

/// 状態を更新する。
///
/// 差分を取り、基準値を差分×スケールで進め、フラグが偽なら基準値とバイアスを
/// 差分へ足し、真なら基準値へ重みを掛け、最後に差分を現在値へ戻す。
pub fn update_solver_state(
    params: &SolverStateParams,
    flag: bool,
    bias: &Vec3,
    weights: &Vec3,
    state: &mut SolverState,
) {
    let mut first = sub3(state.first, state.base_first);
    let mut second = sub3(state.second, state.base_second);
    state.base_first = add_scaled3(state.base_first, first, params.scale);
    state.base_second = add_scaled3(state.base_second, second, params.scale);
    if !flag {
        first = add3(first, state.base_first);
        second = add3(second, state.base_second);
        first = add3(first, *bias);
    } else {
        state.base_first = mul3(*weights, state.base_first);
        state.base_second = mul3(state.base_second, *weights);
    }
    state.first = first;
    state.second = second;
}

// ---------------------------------------------------------------------------
// G030:418 ソルバーステップの入口 (委譲 + 衝突入力の通知)
// ---------------------------------------------------------------------------

/// ソルバーステップを実行し、結果を返す。
///
/// 本体ソルバーと衝突入力の呼び出しはシームとして受け取る (部分着地)。
/// 引数として渡す蓄積器は先頭1つを飛ばした位置から渡す。
pub fn solver_step_entry(
    num_bodies: usize,
    solve: &dyn Fn(usize) -> i32,
    notify_collision_input: &dyn Fn(usize),
) -> i32 {
    // 元は accumulators + 1 を渡して本体を呼ぶ。ここでは個数だけを伝える。
    let result = solve(num_bodies);
    notify_collision_input(num_bodies);
    result
}

// ---------------------------------------------------------------------------
// G030:420 スクラッチ構造の既定値と後片付け条件
// ---------------------------------------------------------------------------

/// スクラッチ構造の既定値群。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScratchDefaults {
    /// 値 0x0c (1)。
    pub unk0c: u32,
    /// 値 0x10 (1)。
    pub unk10: u32,
    /// 値 0x14 (0)。
    pub unk14: u32,
    /// 値 0x18 (0)。
    pub unk18: u32,
    /// プール先頭 (0)。
    pub unk5c: u32,
    /// 容量ワード (最上位ビットが自前確保の印)。
    pub unk64: u32,
}

/// スクラッチの既定値を返す。
pub fn scratch_defaults() -> ScratchDefaults {
    ScratchDefaults {
        unk0c: 1,
        unk10: 1,
        unk14: 0,
        unk18: 0,
        unk5c: 0,
        unk64: 0x8000_0000,
    }
}

/// 処理本体 (シーム) を実行し、容量が外部プール由来なら解放シームを呼ぶ。
///
/// 戻り値は本体の結果。解放サイズは (容量の下位30ビット) * 4、種別 0x17。
pub fn run_with_scratch(
    defaults: &ScratchDefaults,
    body: &dyn Fn(&ScratchDefaults) -> i32,
    pool_free: &dyn Fn(u32, u32),
) -> i32 {
    let result = body(defaults);
    let capacity = defaults.unk64;
    if (capacity & 0x8000_0000) == 0 {
        pool_free(defaults.unk5c, (capacity & 0x3fff_ffff) * 4);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_state_flag_false_adds_bias() {
        let mut st = SolverState {
            first: [3.0, 0.0, 0.0],
            second: [0.0, 4.0, 0.0],
            base_first: [1.0, 0.0, 0.0],
            base_second: [0.0, 1.0, 0.0],
        };
        let p = SolverStateParams { scale: 0.5 };
        update_solver_state(&p, false, &[10.0, 0.0, 0.0], &[1.0; 3], &mut st);
        // 差分 first=(2,0,0), 基準=(1+1,0,0)=(2,0,0), 現在=差分+基準+バイアス=(14,0,0)
        assert_eq!(st.first, [14.0, 0.0, 0.0]);
        assert_eq!(st.base_first, [2.0, 0.0, 0.0]);
        // 差分 second=(0,3,0), 基準=(0,1+1.5,0)=(0,2.5,0), 現在=(0,5.5,0) (バイアスなし)
        assert_eq!(st.second, [0.0, 5.5, 0.0]);
    }

    #[test]
    fn solver_state_flag_true_weights_base() {
        let mut st = SolverState {
            first: [3.0, 0.0, 0.0],
            second: [0.0; 3],
            base_first: [1.0, 0.0, 0.0],
            base_second: [0.0; 3],
        };
        let p = SolverStateParams { scale: 1.0 };
        update_solver_state(&p, true, &[0.0; 3], &[2.0, 3.0, 4.0], &mut st);
        // 基準=(1+2,0,0)=(3,0,0) → 重みで (6,0,0)。現在値は差分のまま (2,0,0)。
        assert_eq!(st.base_first, [6.0, 0.0, 0.0]);
        assert_eq!(st.first, [2.0, 0.0, 0.0]);
    }

    #[test]
    fn scratch_defaults_values() {
        let d = scratch_defaults();
        assert_eq!(d.unk0c, 1);
        assert_eq!(d.unk64, 0x8000_0000);
    }
}
