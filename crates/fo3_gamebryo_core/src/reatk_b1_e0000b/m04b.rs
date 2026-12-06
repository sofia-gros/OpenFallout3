//! 参照リスト転送系の下書き群 (続き)。
use super::Log;

/// 0x004ebde0: リストへ値を入れ、0x40 でマークし、ホルダとその対象があれば
/// 対象へ 0 を入れてその 0x40 結果を返す。対象がない経路は原典では
/// 戻り値が未定義 (関数末尾への到達) のため一致対象外とし None で表す。
pub fn push_and_forward(holder_target_result: Option<Option<i32>>, log: &mut Log) -> Option<i32> {
    log.push("push");
    log.push("mark40");
    match holder_target_result {
        Some(Some(r)) => {
            log.push("inner_push0");
            Some(r)
        }
        _ => None,
    }
}

/// 0x004ebe50: 引数を入れ 0x40 を転送し、ホルダの対象があれば
/// 対象へ 0 を入れ、再度 0x40 を転送する。
pub fn forward_to_holder(holder_target: Option<bool>, _a1: i32, log: &mut Log) {
    log.push("push_arg");
    log.push("fwd40");
    if let Some(true) = holder_target {
        log.push("push0");
        log.push("fwd40_2");
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ExtraSrc {
    Direct,
    ViaHolder,
    Missing,
}

/// 0x004ec600 (true) / 0x004ec660 (false): 0x2a の追加データを
/// 直接、またはホルダ経由で取得し、その対象へ真偽を設定して自身を呼ぶ。
/// 取得できない経路では何もしない。
pub fn set_target_flag(value: bool, src: ExtraSrc, log: &mut Log) {
    if src == ExtraSrc::Missing {
        return;
    }
    log.push(if value { "set_true" } else { "set_false" });
    log.push("self_call");
}

/// 0x004ec9d0: v18.y が 2 つの大域 (seam) のどちらかなら部分取得を行い、
/// エントリがあれば (一致すれば代入して) エントリ側を返し、
/// なければ取得結果か大域既定を返す。
pub fn pick_vec(
    y: u32,
    global_a: u32,
    global_b: u32,
    sub_result: Option<u32>,
    ent: Option<(u32, bool)>,
    log: &mut Log,
) -> VecOut {
    let mut result = None;
    if y == global_a || y == global_b {
        log.push("sub_get");
        result = sub_result;
    }
    if let Some((ev, eq)) = ent {
        if result.is_some() && eq {
            log.push("assign");
        }
        return VecOut::Ent(ev);
    }
    match result {
        Some(v) => VecOut::Result(v),
        None => VecOut::Default,
    }
}

#[derive(Debug, PartialEq)]
pub enum VecOut {
    Ent(u32),
    Result(u32),
    Default,
}
