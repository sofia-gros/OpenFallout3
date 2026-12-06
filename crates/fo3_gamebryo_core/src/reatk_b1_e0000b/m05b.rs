//! 有効化種別系の下書き群 (続き)。
use super::Log;

#[derive(Clone, Copy)]
pub struct A470 {
    pub is_actor: bool,
    pub flag23: bool,
    pub name_len: i32,
    pub call9260: bool,
    pub add30: bool,
    pub add40: bool,
    pub vfn22c: bool,
    pub actor_is_global: bool,
    pub actor_unkfc: i32,
    pub actor_unk19c: i32,
    pub player_fun: bool,
    pub player_mgr: bool,
    pub call6f: bool,
    pub sub_v18: bool,
    pub activator_flag1: bool,
}

/// 0x004ef470: フォーム種別ごとの有効化アクション種別。
/// 判定に使う呼び出し結果は全て seam 解決済み値で受領する。
pub fn action_for(form_type: u8, a: &A470) -> i32 {
    if !a.is_actor && a.flag23 {
        return 0;
    }
    match form_type {
        0x23 => 0xe,
        0x19 => 6,
        0x1c => {
            if 0 < a.name_len {
                8
            } else {
                0
            }
        }
        0x15 => {
            if a.call9260 {
                4
            } else {
                0
            }
        }
        0x27 => {
            if a.add30 {
                3
            } else if a.add40 {
                5
            } else {
                0
            }
        }
        0x16 | 0x2a => {
            if a.is_actor && a.actor_is_global {
                return 0;
            }
            if a.vfn22c && a.actor_unkfc != 6 {
                return 2;
            }
            if a.is_actor && a.actor_unk19c == 9 && a.player_fun {
                return 0xb;
            }
            if a.player_mgr && form_type != 0x16 {
                return 1;
            }
            if a.is_actor && a.call6f {
                return 0xa;
            }
            7
        }
        0x1b => 2,
        0x2b => {
            if a.vfn22c {
                return 2;
            }
            if a.sub_v18 {
                7
            } else {
                0
            }
        }
        0x1e => {
            if !a.activator_flag1 {
                return 4;
            }
            1
        }
        0x18 | 0x1a | 0x1d | 0x1f | 0x26 | 0x28 | 0x29 | 0x2e | 0x2f | 0x31 | 0x32 | 0x34 | 0x3e => 1,
        0x17 => 4,
        _ => 0,
    }
}

/// 0x004ef8f0: ノードのデータに値があり対象チェックが通れば
/// 計算呼び出し (seam) の結果を残す。
pub fn compute_result(
    node_present: bool,
    data_nonzero: Option<bool>,
    actor_ok: bool,
    seam_result: Option<i32>,
    log: &mut Log,
) -> Option<i32> {
    if node_present {
        if let Some(true) = data_nonzero {
            if actor_ok {
                log.push("call_ec800");
                return seam_result;
            }
        }
    }
    None
}
