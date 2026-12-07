//! ≤100行帯その6: プロパティ同期・タイル挿入B・キー探索・能力値差分等。
use crate::reatk_b1_680000a::m05::{tile_insert, InsertState};

/// プロパティ同期の状態（0x0069b090）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PropState {
    pub dest60: Option<u32>,
    pub dest38: i32,
    pub q2_counter: i32,
}

/// 0x0069b090: プロパティ参照を差し替え、不足分を生成し、色と更新を行う。
pub fn property_sync(
    state: &mut PropState,
    src: Option<u32>,
    create_needed: bool,
    q2_present: bool,
    new_flags_base: u32,
    log: &mut dyn FnMut(String),
) {
    if state.dest60 != src {
        if let Some(old) = state.dest60 {
            log(format!("dec({old})"));
            log(format!("maybe_delete({old})"));
        }
        state.dest60 = src;
        if let Some(new) = src {
            log(format!("inc({new})"));
        }
    }
    state.dest38 = 0;
    if create_needed {
        let flags = (new_flags_base & 0xfe0c) | 0xc;
        log(format!("create_prop({flags})"));
        log("attach".to_string());
    }
    if q2_present {
        log("set_color".to_string());
        state.q2_counter += 1;
    }
    log("update".to_string());
    log("update_params".to_string());
}

/// 0x00685d20: 0x00685ef0 と同型のタイル挿入（未設定値と後処理が別系統）。
#[allow(clippy::too_many_arguments)]
pub fn tile_insert_b(
    state: &mut InsertState,
    new_tile: u32,
    has_faa: bool,
    value: i32,
    prop: Option<&str>,
    index: i32,
    id: i32,
    default_faa: f32,
    log: &mut dyn FnMut(String),
) -> Option<u32> {
    tile_insert(state, new_tile, has_faa, value, prop, index, id, default_faa, "post_a2", log)
}

/// キー探索ノード（0x0068e610）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyNode2 {
    pub key: u32,
    pub next: Option<usize>,
}

/// 0x0068e610: 開始ノードから鎖を辿り、キー一致ノードを探す（番兵で打ち切り）。
pub fn find_node_by_key(nodes: &[KeyNode2], start: usize, key: u32) -> Option<usize> {
    let mut cur = Some(start);
    while let Some(c) = cur {
        let node = &nodes[c];
        if node.next.is_none() && node.key == 0 {
            break;
        }
        if node.key == key {
            return Some(c);
        }
        cur = node.next;
    }
    None
}

/// 0x0069d510: 有効でフラグ未設定なら UI を開き、そうでなければ代替処理の結果。
pub fn fallback_open(enabled: bool, flags_set: bool, fallback_result: bool, log: &mut dyn FnMut(String)) -> bool {
    if enabled && !flags_set {
        log("ui_call(0)".to_string());
        return true;
    }
    log("fallback".to_string());
    fallback_result
}

/// 0x006845f0: 能力値の基礎・現在・差分をタイルへ反映する。
#[allow(clippy::too_many_arguments)]
pub fn stat_delta(
    tile_present: bool,
    base: i32,
    current: i32,
    first: f32,
    second: f32,
    plus_label: &str,
    minus_label: &str,
    log: &mut dyn FnMut(String),
) -> i32 {
    if !tile_present {
        return 0;
    }
    let diff = first - second;
    // 正典の float→int 変換は fistp (最近接・偶数への丸め)
    let delta = (diff.round_ties_even() as i32) - current + base;
    log(format!("set_1005={base}"));
    if delta != 0 {
        log("set_1004=1".to_string());
        log(format!("text({})", if delta > 0 { plus_label } else { minus_label }));
        log("sub_set_1004=1".to_string());
    } else {
        log("set_1004=0".to_string());
    }
    delta
}

/// HUDノード群（0x0068a420）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HudNodes {
    pub nodes: [u32; 8],
    pub unk_e8: u32,
}

/// キーの丸め（0x006891d0 相当）: 100 以上は 0、それ以外はそのまま。
fn clamp_key(key: i32) -> i32 {
    if key >= 100 {
        0
    } else {
        key
    }
}

/// 0x0068a420: a 番の子を外し b 番の子を付け、名前引きの結果を保持する。
/// 正典は負の index をそのまま使う（未定義寄り）ため、範囲外は seam 側で読み飛ばす。
pub fn detach_attach(state: &mut HudNodes, a: i32, b: i32, name_result: u32, log: &mut dyn FnMut(String)) {
    let ia = clamp_key(a);
    if ia >= 0 {
        if let Some(child) = state.nodes.get(ia as usize) {
            log(format!("detach({child})"));
        }
    }
    let ib = clamp_key(b);
    if ib >= 0 {
        if let Some(child) = state.nodes.get(ib as usize) {
            log(format!("attach({child})"));
        }
    }
    state.unk_e8 = name_result;
}

/// 選択肢ゲートの状態（0x0068dea0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GateState {
    pub unk106: u8,
}

/// 0x0068dea0: 入力種別が通常系のときだけ、値域 2..=5 の場合に印を消す。
pub fn option_gate(g1: u8, g2: u8, value: i32, state: &mut GateState) {
    if g1 == 0 || g2 != 0 {
        if value < 2 {
            return;
        }
        if value > 5 {
            return;
        }
        state.unk106 = 0;
    }
}

/// 0x00694e70: 全体破棄の順序（系呼び出し→一覧消去→課題実行→全体を空に）。
pub fn global_dtor(task_present: bool, global: &mut bool, log: &mut dyn FnMut(String)) {
    log("sys(0,0)".to_string());
    log("clear_list".to_string());
    if task_present {
        log("task_run(1)".to_string());
    }
    *global = false;
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn stat_delta_rounds_ties_even() {
        // 3.5 は最近接偶数で 4 (切捨てでは 3)、2.5 は 2、-3.5 は -4 (切捨てでは -3)
        let mut sink = |_: String| {};
        assert_eq!(stat_delta(true, 0, 0, 3.5, 0.0, "plus", "minus", &mut sink), 4);
        let mut sink = |_: String| {};
        assert_eq!(stat_delta(true, 0, 0, 2.5, 0.0, "plus", "minus", &mut sink), 2);
        let mut sink = |_: String| {};
        assert_eq!(stat_delta(true, 0, 0, -3.5, 0.0, "plus", "minus", &mut sink), -4);
    }
}
