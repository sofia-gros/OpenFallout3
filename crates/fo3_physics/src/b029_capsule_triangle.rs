//! カプセル・三角形衝突エージェントの計算モデル（下書き）。
//!
//! 受信先への配信・接触処理の入口・登録表の構築・コールバック包装を
//! 台帳トレースの計算順序そのままにモデル化する。
//! 実際の衝突計算は名前つきシームとして渡す。

/// 配信先が無効であることを示す識別子。
pub const INVALID_RECEIVER_ID: u16 = 0xFFFF;

/// 受信先への配信: 3 件の識別子を順に走査し、無効でないものへ配信シームを
/// 呼び、最後に自分が存在すれば解放シームを呼ぶ。
pub fn dispatch_to_receivers(
    receiver_ids: &[u16; 3],
    self_present: bool,
    dispatch: &dyn Fn(u32, usize),
    release: &dyn Fn(i32),
    value: usize,
) {
    let mut count = 3;
    let mut index = 0;
    loop {
        let current = receiver_ids[index] as u32;
        if (current as u16) != INVALID_RECEIVER_ID {
            dispatch(current, value);
        }
        index += 1;
        count -= 1;
        if count == 0 {
            break;
        }
    }
    if self_present {
        release(1);
    }
}

/// 接触点のモデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactHit {
    /// 第 1 点の距離。
    pub dist0: f32,
    /// 第 2 点の距離。
    pub dist1: f32,
}

/// 接触処理の入口: プロファイル記録シーム（開始）を書き、衝突計算シームを
/// 呼び、どちらかの点の距離が負ならコレクタシームを呼び、プロファイル
/// 記録シーム（終了）を書く。
pub fn capsule_triangle_process_entry(
    profile: &dyn Fn(&str),
    process: &dyn Fn() -> ContactHit,
    collector_run: &dyn Fn(),
) {
    profile("CapsuleTriangleBegin");
    let hit = process();
    if hit.dist0 < 0.0 || hit.dist1 < 0.0 {
        collector_run();
    }
    profile("CapsuleTriangleEnd");
}

/// 貫通取得の入口: プロファイル記録シーム（開始）を書き、形状頂点から
/// キャッシュ構築シームを行い、衝突計算シームを呼び、どちらかの点の
/// 距離が負ならコレクタ追加シームを呼び、プロファイル記録（終了）を書く。
pub fn capsule_triangle_penetrations_entry(
    profile: &dyn Fn(&str),
    build_cache: &dyn Fn(),
    process: &dyn Fn() -> ContactHit,
    collector_add: &dyn Fn(),
) {
    profile("CapsuleTriangleBegin");
    build_cache();
    let hit = process();
    if hit.dist0 < 0.0 || hit.dist1 < 0.0 {
        collector_add();
    }
    profile("CapsuleTriangleEnd");
}

/// 登録関数トークン: 生成。
pub const AGENT_FN_CREATE: usize = 1;
/// 登録関数トークン: 線形キャスト。
pub const AGENT_FN_LINEAR_CAST: usize = 2;
/// 登録関数トークン: 貫通取得。
pub const AGENT_FN_GET_PENETRATIONS: usize = 3;
/// 登録関数トークン: 接触処理。
pub const AGENT_FN_PROCESS: usize = 4;
/// コールバック状態の記述子トークン。
pub const CALLBACK_DESCRIPTOR_TOKEN: usize = 0x010c_e7fc;
/// コールバック状態の境界トークン。
pub const CALLBACK_BOUND_TOKEN: usize = 0x0104_da48;
/// コールバック包装の仮想表トークン。
pub const CALLBACK_VTABLE_TOKEN: usize = 0x010c_e81c;

/// エージェント登録表のモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentTable {
    /// 関数トークンの列（4 件）。
    pub entries: [usize; 4],
    /// オフセット 0x10 のバイト。
    pub flag_10: u8,
    /// オフセット 0x11 のバイト。
    pub flag_11: u8,
}

/// 登録表の構築: 4 つの関数トークンを順に置き、バイト 0x10 へ 1、
/// バイト 0x11 へ 0 を書く。
pub fn register_capsule_triangle_agent() -> AgentTable {
    AgentTable {
        entries: [AGENT_FN_CREATE, AGENT_FN_LINEAR_CAST, AGENT_FN_GET_PENETRATIONS, AGENT_FN_PROCESS],
        flag_10: 1,
        flag_11: 0,
    }
}

/// コールバック包装の一時状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CallbackTemp {
    /// 第 4 引数。
    pub value: u32,
    /// フラグ（0 で初期化）。
    pub flag: u8,
    /// 仮想表トークン。
    pub vtable_token: usize,
}

/// コールバック包装: 一時状態（値・フラグ 0・仮想表トークン）を作り、
/// 引数の順を入れ替えて接触処理シームを呼ぶ。
pub fn capsule_triangle_callback(
    first: usize,
    second: usize,
    third: usize,
    value: u32,
    process: &dyn Fn(usize, usize, usize, &CallbackTemp),
) {
    let temp = CallbackTemp { value, flag: 0, vtable_token: CALLBACK_VTABLE_TOKEN };
    process(second, first, third, &temp);
}

/// 呼び出しデータのモデル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CpuCallData {
    /// 値（第 4 引数）。
    pub value: u32,
    /// 境界トークン。
    pub bound_token: usize,
    /// 記述子トークン。
    pub descriptor_token: usize,
}

/// CPU オブジェクト呼び出し: 呼び出しデータ（値・境界・記述子）を作り、
/// 引数の順を入れ替えて実行シームを呼ぶ。
pub fn cpu_object_call(
    first: usize,
    second: usize,
    third: u32,
    fourth: u32,
    run: &dyn Fn(usize, usize, u32, &CpuCallData),
) {
    let data = CpuCallData {
        value: fourth,
        bound_token: CALLBACK_BOUND_TOKEN,
        descriptor_token: CALLBACK_DESCRIPTOR_TOKEN,
    };
    run(second, first, third, &data);
}

/// 貫通取得の状態モデル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenetrationState {
    /// 第 1 光パラメータ（FLT_MAX で初期化）。
    pub first_light_parameter: f32,
    /// 値。
    pub value: i32,
    /// 整数トークン。
    pub integer_token: usize,
}

/// 貫通取得エントリ: 状態（FLT_MAX・値・記述子トークン）を作り、
/// 引数の順を入れ替えて処理シームを呼ぶ。
pub fn capsule_triangle_get_penetrations(
    one: usize,
    two: usize,
    three: usize,
    value: i32,
    process: &dyn Fn(usize, usize, usize, &PenetrationState),
) {
    let state = PenetrationState {
        first_light_parameter: 3.40282e38,
        value,
        integer_token: CALLBACK_DESCRIPTOR_TOKEN,
    };
    process(two, one, three, &state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn dispatch_skips_invalid_and_releases() {
        let calls = RefCell::new(Vec::new());
        dispatch_to_receivers(
            &[5, 0xFFFF, 7],
            true,
            &|id, _| calls.borrow_mut().push(id),
            &|n| calls.borrow_mut().push(1000 + n as u32),
            0,
        );
        assert_eq!(*calls.borrow(), vec![5, 7, 1001]);
    }

    #[test]
    fn process_entry_collector_gate() {
        let ran = RefCell::new(0);
        capsule_triangle_process_entry(&|_| {}, &|| ContactHit { dist0: -0.1, dist1: 1.0 }, &|| *ran.borrow_mut() += 1);
        assert_eq!(*ran.borrow(), 1);
        capsule_triangle_process_entry(&|_| {}, &|| ContactHit { dist0: 0.0, dist1: 0.0 }, &|| *ran.borrow_mut() += 1);
        assert_eq!(*ran.borrow(), 1);
    }

    #[test]
    fn register_table_layout() {
        let t = register_capsule_triangle_agent();
        assert_eq!(t.entries, [AGENT_FN_CREATE, AGENT_FN_LINEAR_CAST, AGENT_FN_GET_PENETRATIONS, AGENT_FN_PROCESS]);
        assert_eq!(t.flag_10, 1);
        assert_eq!(t.flag_11, 0);
    }

    #[test]
    fn callback_swaps_arguments() {
        let seen = RefCell::new(Vec::new());
        capsule_triangle_callback(1, 2, 3, 9, &|a, b, c, t| {
            seen.borrow_mut().push((a, b, c, t.value, t.flag));
        });
        assert_eq!(*seen.borrow(), vec![(2, 1, 3, 9, 0)]);
    }

    #[test]
    fn penetrations_state_defaults() {
        let seen = RefCell::new(0.0f32);
        capsule_triangle_get_penetrations(1, 2, 3, 4, &|_, _, _, s| *seen.borrow_mut() = s.first_light_parameter);
        assert_eq!(*seen.borrow(), 3.40282e38f32);
    }
}
