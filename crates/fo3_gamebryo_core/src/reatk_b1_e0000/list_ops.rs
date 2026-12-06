//! リスト走査・登録・解放系の下書き群。副作用は seam クロージャで表す。

/// 0x004ff470: 4つのスロットを順に走査し、非null のものだけを
/// タグ 0x44414900 + index とその ID で登録 seam へ渡す。
pub fn register_forms(forms: [Option<u32>; 4], seam: &dyn Fn(u32, u32)) {
    let mut index: u32 = 0;
    for form in forms {
        if let Some(id) = form {
            seam(0x44414900u32 + index, id);
        }
        index += 1;
    }
}

/// 0x004fca10 の状態: 参照カウンタと2つの保留スロット (大域値の seam モデル)。
pub struct ReleaseState {
    pub counter: i32,
    pub slot1: Option<u32>,
    pub slot2: Option<u32>,
}

/// 0x004fca10: カウンタを先に減らし、0 でなければ何もしない。
/// 0 になったら slot1 → slot2 の順に、非null のものを解放 seam へ渡して null 化する。
pub fn release_tick(state: &mut ReleaseState, seam: &dyn Fn(u32)) {
    state.counter -= 1;
    if state.counter != 0 {
        return;
    }
    if let Some(p) = state.slot1.take() {
        seam(p);
    }
    if let Some(p) = state.slot2.take() {
        seam(p);
    }
}

/// 0x004ffce0: リストを先頭から辿り、item が空のノードに出会ったら break する。
/// 各 item は登録 seam へ渡す。走査の後、cleanup seam を必ず1回呼ぶ。
pub fn registry_walk<const N: usize>(
    items: [Option<u32>; N],
    registry: &dyn Fn(u32),
    cleanup: &dyn Fn(),
) {
    for item in items {
        match item {
            None => break,
            Some(v) => registry(v),
        }
    }
    cleanup();
}

/// 0x004e2f80: 差し替え。旧 item があれば release seam → registry seam の順に渡し、
/// その後に新 item を置く。旧 item が無ければ何も起きない。
pub fn replace_item(current: &mut Option<u32>, new: Option<u32>, seam: &dyn Fn(&str, u32)) {
    let old = *current;
    if let Some(o) = old {
        seam("release", o);
        seam("registry", o);
    }
    *current = new;
}

/// 0x004e6250: 子が存在し、その取得バイト (seam 解決済み) が 0 でなければ true。
pub fn child_byte_nonzero(child_byte: Option<u8>) -> bool {
    match child_byte {
        Some(b) => b != 0,
        None => false,
    }
}

/// 0x004ffd20: 型キャスト seam が成功した場合だけ、4スロットをそのままコピーする。
pub fn copy_modifiers(dst: &mut [u32; 4], cast_result: Option<[u32; 4]>) {
    if let Some(rhs) = cast_result {
        for i in 0..4 {
            dst[i] = rhs[i];
        }
    }
}

/// 0x004fe5e0: 先に prepare seam を呼び、対象のフラグが立っていれば
/// apply seam を (保持フィールド, 0) で呼ぶ。
pub fn flagged_dispatch(flag: bool, field: u32, seam: &dyn Fn(&str, u32, i32)) {
    seam("prepare", 0, 0);
    if flag {
        seam("apply", field, 0);
    }
}

/// 0x004ffcb0: (flags >> 3) の最下位ビットが 0 のときだけ、
/// component seam → set seam (引数 1) の順に呼ぶ。
pub fn bit3_gate(flags: u32, seam: &dyn Fn(&str)) {
    let shifted = flags >> 3;
    if (shifted as u8) & 1 == 0 {
        seam("component");
        seam("set");
    }
}

/// 0x004e6210: 対象が無ければ即 return。有れば lock seam → enable なら on seam /
/// そうでなければ off seam → lock seam の順。
pub fn toggle_with_lock(has_target: bool, enable: bool, seam: &dyn Fn(&str)) {
    if !has_target {
        return;
    }
    seam("lock");
    if enable {
        seam("on");
    } else {
        seam("off");
    }
    seam("lock");
}

/// 0x004ebec0: member へ n を設定 → 自分へ notify(0x40) →
/// リンク先取得 seam を条件判定・対象取得・notify 対象として計3回引く。
/// 対象があれば対象の member へ -1 を設定し、対象へ notify(0x40) する。
/// (リンク取得そのものは seam 状態側で保持し、ここでは対象の有無だけを受け取る。)
pub fn notify_chain(n: i32, target: Option<u32>, seam: &dyn Fn(&str, i32)) {
    seam("member_set", n);
    seam("notify", 0x40);
    seam("get_target", 0);
    if target.is_some() {
        seam("get_target", 0);
        seam("target_member_set", -1);
        seam("get_target", 0);
        seam("target_notify", 0x40);
    }
}

/// 0x004ed250 のノードモデル: 子オーナー列と自分の bit11。
pub struct PropNode {
    pub children: Vec<Option<usize>>,
    pub flag_bit11: bool,
}

/// 0x004ed250: 子リストを順に辿る。子ごとに value = 自分の bit11 とし、
/// 子の判定 seam が真なら value を反転する。子の bit11 と value が違えば
/// set seam を呼んでから子へ再帰する。null の子は飛ばす。
pub fn propagate(
    nodes: &[PropNode],
    self_idx: usize,
    check: &dyn Fn(usize) -> bool,
    seam: &dyn Fn(&str, usize, bool),
) {
    let self_bit = nodes[self_idx].flag_bit11;
    for child in nodes[self_idx].children.clone() {
        if let Some(child_idx) = child {
            let mut value = self_bit;
            if check(child_idx) {
                value = !value;
            }
            if nodes[child_idx].flag_bit11 != value {
                seam("set", child_idx, value);
                propagate(nodes, child_idx, check, seam);
            }
        }
    }
}
