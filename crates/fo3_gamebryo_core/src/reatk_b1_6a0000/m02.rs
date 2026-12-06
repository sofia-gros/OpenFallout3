//! 第一群その2: ゲート判定と仮想スロット分岐。
//! 仮想スロット呼び出しは seam（解決済みの真偽値・イベント）で受け取る。

/// 0x006bc830: handle と actor があり、blocked でなければ 1。
pub fn actor_ready(has_handle: bool, blocked: Option<bool>) -> i32 {
    if !has_handle {
        return 0;
    }
    match blocked {
        Some(false) => 1,
        _ => 0,
    }
}

/// 0x006a6600: スロット139・186 が両方 false のときだけ true。
pub fn usable_actor(has_object: bool, slots: Option<(bool, bool)>) -> bool {
    if !has_object {
        return false;
    }
    match slots {
        Some((first, second)) => !first && !second,
        None => false,
    }
}

/// 0x006a5670 の actor 側ゲート材料。
#[derive(Clone, Copy, Debug)]
pub struct GateActor {
    pub first: bool,
    pub second: bool,
    pub active: bool,
    pub id: u16,
}

/// 0x006a5670: 短絡順 first→second→active の後に確率チェックを行う。
pub fn gate_check(
    has_ref: bool,
    actor: Option<GateActor>,
    amount: f32,
    check: impl Fn(u16, f32) -> bool,
) -> bool {
    if !has_ref {
        return false;
    }
    if let Some(actor) = actor {
        if !actor.first && !actor.second && actor.active {
            let amount_copy = amount;
            if check(actor.id, amount_copy) {
                return true;
            }
        }
    }
    false
}

/// 0x006bc4a0 のゲート連鎖材料。
#[derive(Clone, Copy, Debug)]
pub struct GateChain {
    pub has_holder: bool,
    pub has_actor: bool,
    pub blocked: bool,
    pub unavailable: bool,
    pub check_ok: bool,
    pub cast_found: bool,
    pub kind: i32,
}

/// 0x006bc4a0: 全ゲートを順に通過し、変換結果が無く kind==4 のときだけ true。
pub fn gate_chain(chain: GateChain, amount: f32, check: impl Fn(u16, f32) -> bool) -> bool {
    if !chain.has_holder {
        return false;
    }
    if !chain.has_actor {
        return false;
    }
    if chain.blocked {
        return false;
    }
    if chain.unavailable {
        return false;
    }
    if !chain.check_ok || !check(0, amount) {
        return false;
    }
    if chain.cast_found {
        return false;
    }
    chain.kind == 4
}

/// 0x006a62c0: 両方解決できたとき、スロット139/186 のどちらかが真なら通知、両方偽なら適用。
pub fn dispatch_pair(
    first: Option<i32>,
    second: Option<i32>,
    slots: Option<(bool, bool)>,
    mut event: impl FnMut(&str),
) {
    if let (Some(_a), Some(_b)) = (first, second) {
        let (s139, s186) = slots.unwrap_or((false, false));
        if s139 || s186 {
            event("notify0");
        } else {
            event("apply");
        }
    }
}

/// 0x006a6280: 両方解決できたときだけペアで呼び出す。
pub fn call_pair(first: Option<i32>, second: Option<i32>, mut call: impl FnMut(i32, i32)) {
    let a = first;
    let b = second;
    if let (Some(a), Some(b)) = (a, b) {
        call(a, b);
    }
}

/// 0x006a6340: sub があれば set(0)、続いて apply(-100.0) と action(1,-100,0)。
pub fn actor_action(has_a: bool, has_b: bool, has_sub: bool, mut event: impl FnMut(&str)) {
    if has_a && has_b {
        if has_sub {
            event("subset0");
        }
        event("apply-100");
        event("action");
    }
}

/// 0x006a6210: reset 時のみ object をリセットし、その後 apply と adjust を常時行う。
pub fn apply_penalty(has_object: bool, reset: bool, mut event: impl FnMut(&str)) {
    if has_object && reset {
        event("resetobj");
    }
    event("apply-100");
    event("adjust");
}
