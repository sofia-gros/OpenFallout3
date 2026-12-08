//! その7: 状態述語・モデル切替・パッケージ適用まわり。

#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    ModelTouch,
    ProcessRefresh(u32),
    FullSetup(u32),
    PartialSetup(u32),
    CounterFlag(bool),
    /// The full-path virtual call that precedes the whole-object step.
    VirtCall(u32),
    /// The whole-object processing step of the full path.
    WholeStep(u32),
}

/// 0x006f57b0: ハンドラの状態が種別1かつ否定述語が偽なら真。
pub fn handler_state_check(handler: Option<Option<(u8, bool)>>) -> bool {
    let mut result = false;
    if let Some(state) = handler {
        if let Some((kind, neg)) = state {
            if kind == 1 && !neg {
                result = true;
            }
        }
    }
    result
}

/// 0x006f5800: 仮想判定が真で部品があれば、その部品の識別子フィールドを返す。
pub fn gated_component(virt_ok: bool, component: Option<u32>) -> u32 {
    if virt_ok {
        if let Some(c) = component {
            return c;
        }
    }
    0
}

/// 0x006f5900: (値0x1d==0 かつ 値0x1e==0) または 値0x48 が真なら結果は真。
/// プロセスの部品があれば結果を書き込み、フラグに 0x4000 を立てる。
pub fn idle_state_update(
    get: &mut dyn FnMut(i32, bool) -> f32,
    get_av: &mut dyn FnMut(i32) -> bool,
    process_part: Option<&mut (bool, u32)>,
) -> bool {
    let mut result = false;
    if (get(0x1d, false) == 0.0 && get(0x1e, false) == 0.0) || get_av(0x48) {
        result = true;
    }
    if let Some((slot, flags)) = process_part {
        *slot = result;
        *flags |= 0x4000;
    }
    result
}

/// 0x006f5fa0: フラグ bit21 があれば即帰る。条件付きで速度係数を差し替え、
/// 部品経由の呼び出しと、ノード判定による適用呼び出しを行う。イベント列で記録。
#[allow(clippy::too_many_arguments)]
pub fn timed_update(
    flags: u32,
    state_is_4: bool,
    is_global: bool,
    speed: f32,
    a: f32,
    part: Option<(bool, Option<u32>, bool)>, // present 時の (仮想A後, 仮想B結果識別子, unk28)
    node_flag: bool,
    node: Option<(u32, bool, bool)>, // present, flag1, inside
    has_unk1c: bool,
    events: &mut Vec<Ev>,
) -> f32 {
    let mut v = a;
    if (flags >> 21) & 1 != 0 {
        return v;
    }
    if state_is_4 && is_global {
        v = speed * a;
    }
    if let Some((_, second, unk28_zero)) = part {
        events.push(Ev::ModelTouch);
        if let Some(id) = second {
            events.push(Ev::ProcessRefresh(id));
        }
        let _ = unk28_zero;
    }
    if has_unk1c {
        if let Some((node_id, flag1, inside)) = node {
            if !flag1 && !inside {
                events.push(Ev::FullSetup(node_id));
            }
        }
        let _ = node_flag;
    }
    if let Some((_, _, unk28_zero)) = part {
        if unk28_zero {
            events.push(Ev::PartialSetup(0));
        }
    }
    v
}

/// 0x006f61c0: 状態→データ→種別で大域表を引く。
pub fn lookup_by_kind(data_kind: Option<Option<i8>>, table: &[u32]) -> u32 {
    if let Some(Some(kind)) = data_kind {
        return table[kind as usize];
    }
    0
}

/// 0x006f64e0: モデルに触れた後、full なら仮想呼び出し＋全体処理＋プロセス処理、
/// そうでなければ部分処理。
pub fn actor_refresh(actor: u32, full: bool, process: Option<u32>, events: &mut Vec<Ev>) {
    events.push(Ev::ModelTouch);
    if full {
        // The full path is three distinct calls in order: the virtual
        // call, the whole-object step, and only then (when a process
        // exists) the process step (VV-143: previously compressed into
        // one event, dropping a call).
        events.push(Ev::VirtCall(actor));
        events.push(Ev::WholeStep(actor));
        if let Some(p) = process {
            events.push(Ev::ProcessRefresh(p));
        }
    } else {
        events.push(Ev::PartialSetup(actor));
    }
}

/// 0x006f69a0: 自分が大域アクター、または部品が無ければ偽。基本値が真で引数も真で
/// blocked なら偽、それ以外は基本値。
pub fn self_gate(is_global_self: bool, has_part: bool, enabled: bool, arg: bool, blocked: bool) -> bool {
    if is_global_self || !has_part {
        return false;
    }
    let result = enabled;
    if result && arg && blocked {
        return false;
    }
    result
}

/// 0x006f69d0: プロセスとフラグがあり、取得アイテムの種別が 0x12 ならそれを返す。
pub fn gated_item(process: Option<(bool, Option<(u32, u32)>)>) -> u32 {
    if let Some((flag, item)) = process {
        if flag {
            if let Some((kind, id)) = item {
                if kind == 0x12 {
                    return id;
                }
            }
        }
    }
    0
}