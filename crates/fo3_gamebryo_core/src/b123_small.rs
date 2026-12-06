//! 小規模な条件分岐・転送・状態更新の下書き群。

/// VA 00763790: コンストラクタ。kind に 2 を入れる。
pub fn ctor_kind2() -> i32 {
    2
}

/// VA 00764e60: 内部ポインタ経由の仮想呼び出し結果を返す。
pub fn forward_virtual(get: impl Fn() -> i32) -> i32 {
    get()
}

/// VA 007663a0: 内部ポインタ経由の仮想呼び出し結果を返す（別所有者）。
pub fn forward_virtual_b(get: impl Fn() -> i32) -> i32 {
    get()
}

/// VA 0077b2d0: スロット 0x20 の仮想呼び出し結果を返す。
pub fn forward_virtual_20(get: impl Fn() -> i32) -> i32 {
    get()
}

/// VA 00764e80: ポインタがあれば仮想呼び出しする。
pub fn call_if_present(present: bool, mut call: impl FnMut()) {
    if present {
        call();
    }
}

/// VA 00764ea0（VTJUMP-DISPATCH）: 対象があればその処理結果、無ければ 0。
pub fn dispatch_or_zero(target: Option<impl Fn() -> i32>) -> i32 {
    match target {
        Some(f) => f(),
        None => 0,
    }
}

/// VA 00766020（VTJUMP-DISPATCH）: オフセット 0x278 の関数ポインタを呼ぶ。無ければ 0。
pub fn dispatch_offset_or_zero(target: Option<impl Fn() -> i32>) -> i32 {
    match target {
        Some(f) => f(),
        None => 0,
    }
}

/// VA 00765400: 現在距離に delta を足して見出しへ設定する。
pub fn add_heading(current: f32, delta: f32, mut set: impl FnMut(f32)) {
    set(current + delta);
}

/// VA 007654d0: フィールドに d を足した値を転送関数へ渡す。
pub fn add_and_forward(f: f32, d: f32, callee: impl Fn(f32)) {
    let t = f + d;
    callee(t);
}

/// VA 007654f0: ポインタがあれば破棄し、0 に戻す。
pub fn delete_and_null(present: bool, mut on_delete: impl FnMut()) -> bool {
    if present {
        on_delete();
    }
    false // 戻り値は新しく格納される 0（不在）を表す
}

/// VA 0076b760: ポインタがあれば転送する。
pub fn forward_if_present(present: bool, x: i32, mut call: impl FnMut(i32)) {
    if present {
        call(x);
    }
}

/// VA 007655b0: 保存サイズ = 1 + 共通分 + （プロセスがあればその分）。
pub fn save_size(flags: u32, common: impl Fn(u32) -> u16, process: Option<impl Fn(u32) -> u16>) -> u16 {
    let mut size: u16 = 0;
    size += 1;
    size += common(flags);
    if let Some(p) = process {
        size += p(flags);
    }
    size
}

/// VA 00763d00: 保存サイズの合算。基礎＋条件つき加算の順序を守る。
pub fn save_size_total(
    base: u16,
    manager_active: bool,
    flags: u32,
    extension: impl Fn() -> u16,
) -> u16 {
    let mut size = base;
    if manager_active {
        size += 6;
    }
    size += 4;
    if flags & 0x100000 != 0 {
        size += extension();
    }
    size
}

/// VA 00766550: 対象値が大域制限以下か（結果は bool だがトレースは比較結果を返す）。
pub fn within_limit(value: i32, limit: i32) -> bool {
    value <= limit
}

/// VA 0076b740 は av 側。こちらは VA 0076e160: bit17 が立っていれば 1.0、無ければフィールド。
pub fn flag17_or_value(unk60: u32, unk64: f32) -> f32 {
    if ((unk60 >> 17) & 1) != 0 {
        1.0
    } else {
        unk64
    }
}

/// VA 0076e180: 値を格納し、ビジー条件で通知引数を切り替える。
pub fn set_value_notify(
    stored: &mut u8,
    flag: bool,
    other_a: u8,
    other_b: u8,
    value: u8,
    mut notify: impl FnMut(i32),
) {
    *stored = value;
    let busy = flag || value != 0 || other_a != value || other_b != value;
    if busy {
        notify(0);
    } else {
        notify(1);
    }
}

/// VA 0076e1d0: 値を格納し、自身を含む 4 バイト全て 0 のときだけ状態 1、それ以外は 0。
pub fn set_state_gate(
    stored: &mut u8,
    others: [u8; 3],
    value: u8,
    mut set_state: impl FnMut(i32),
) {
    *stored = value;
    if value != 0 || others.iter().any(|b| *b != 0) {
        set_state(0);
    } else {
        set_state(1);
    }
}

/// VA 0076ced0: サブオブジェクトが真で、負値の禁止種別／正値の 0x36 を弾く。
pub fn kind_value_allowed(sub_ok: bool, kind: i32, v: f32) -> bool {
    if sub_ok {
        if v < 0.0 {
            if kind == 0x10 || (kind > 0x18 && kind <= 0x1f) {
                return false;
            }
        } else if v > 0.0 && kind == 0x36 {
            return false;
        }
    }
    true
}

/// VA 0076cd40: 対象があり、引数と同一なら真。
pub fn target_matches<T: PartialEq>(target: Option<&T>, p: &T) -> bool {
    match target {
        Some(t) => t == p,
        None => false,
    }
}

/// VA 0076cd20: フラグで 2 フィールドのどちらかを返す。
pub fn pick_field(flag: bool, when_true: i32, when_false: i32) -> i32 {
    if flag {
        when_true
    } else {
        when_false
    }
}

/// VA 0076cce0: フラグが真ならフィールド、無ければ転送結果。
pub fn flag_or_forward(flag: bool, field: i32, fwd: impl Fn() -> i32) -> i32 {
    if flag {
        field
    } else {
        fwd()
    }
}

/// VA 0076cd00: フォールバック不使用かつ代替があれば代替、無ければフォールバック。
pub fn pick_pointer<T: Copy>(use_fallback: bool, alternate: Option<T>, fallback: T) -> T {
    if !use_fallback {
        if let Some(a) = alternate {
            return a;
        }
    }
    fallback
}

/// VA 0076ccb0: 主があれば主、フラグ無しで代替があれば代替、無ければ転送結果。
pub fn pick_animation<T: Copy>(
    primary: Option<T>,
    flag: bool,
    alternate: Option<T>,
    fwd: impl Fn() -> T,
) -> T {
    if let Some(p) = primary {
        return p;
    }
    if !flag {
        if let Some(a) = alternate {
            return a;
        }
    }
    fwd()
}

/// VA 00764fb0: 対象と補助値からキーを作り、解決関数へ渡す。
pub fn resolve_key(target: i32, aux: i32, resolve: impl Fn(i32) -> i32, key_of: impl Fn(i32, i32) -> i32) -> i32 {
    resolve(key_of(target, aux))
}

/// VA 00765380: 自他位置の差分から角度を計算して設定する。
pub fn aim_at(
    own: [f32; 3],
    target: [f32; 3],
    angle_of: impl Fn([f32; 3]) -> f32,
    mut set_angle: impl FnMut(f32),
) {
    let delta = [target[0] - own[0], target[1] - own[1], target[2] - own[2]];
    let angle = angle_of(delta);
    set_angle(angle);
}

/// VA 00770580: 状態が変わったときだけ差し替え、0 になったらリストを片付ける。
pub fn set_state_clear_list(state: &mut i32, a: i32, mut clear: impl FnMut()) {
    if a != *state {
        *state = a;
        if *state == 0 {
            clear();
        }
    }
}

/// VA 0076e040: 値が変わったときだけ格納して通知する。
pub fn set_char_notify(stored: &mut i8, v: i8, arg: i32, mut notify: impl FnMut(i32)) {
    if *stored != v {
        *stored = v;
        notify(arg);
    }
}

/// VA 0076e0a0: メンバがあり、そのオフセット 0x94 の int が非 0 なら真。
pub fn member_field_nonzero(member: Option<i32>) -> bool {
    match member {
        Some(v) => v != 0,
        None => false,
    }
}

/// VA 0076fdf0: 大域フラグが立っていれば false、無ければ転送結果。
pub fn guarded_forward(global: bool, fwd: impl Fn() -> bool) -> bool {
    if global {
        return false;
    }
    fwd()
}

/// VA 0076fef0: 一人称でなく一人称ノードがあればそれ、無ければ基礎結果。
pub fn pick_node<T: Copy>(third_person: bool, first_node: Option<T>, base: impl Fn() -> T) -> T {
    if !third_person {
        if let Some(n) = first_node {
            return n;
        }
    }
    base()
}

/// VA 0076ff90（HELD）: 一人称なら一人称ノードを返す分岐までを下書きする。
/// スレッド局所スロット解決は未モデル化のためシームに分離する。
pub fn pick_node_held<T: Copy>(
    third_person: bool,
    first_node: Option<T>,
    slot_value: impl Fn() -> Option<T>,
    field_value: impl Fn() -> Option<T>,
) -> Option<T> {
    if !third_person {
        return first_node;
    }
    if let Some(v) = slot_value() {
        return Some(v);
    }
    field_value()
}

/// VA 007730f0: ホルダとその内部があれば内部の値を、無ければ 0。
pub fn holder_inner_value(holder: Option<Option<i32>>) -> i32 {
    let mut result = 0;
    if let Some(inner) = holder {
        if let Some(v) = inner {
            result = v;
        }
    }
    result
}

/// VA 00773110: 先頭要素があればその値を、無ければ 0。
pub fn head_item_value(head: Option<i32>) -> i32 {
    let mut result = 0;
    if let Some(v) = head {
        result = v;
    }
    result
}

/// VA 00774e70: 3 条件のいずれかが崩れていれば 0、それ以外は 1。
pub fn gate_char(a_nonzero: bool, b_zero: bool, b: i8) -> i8 {
    if a_nonzero && b_zero && b != 1 {
        return 0;
    }
    1
}

/// VA 0076e220: 大域条件を満たすときだけ、負の値を種別 0xc で送る。
pub fn send_negative(global: bool, manager_flag: bool, f: f32, mut send: impl FnMut(i32, f32, i32)) {
    if !global && !manager_flag {
        if f > 0.0 {
            send(0xc, -f, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_save_size() {
        assert_eq!(save_size(0, |_| 4, None::<fn(u32) -> u16>), 5);
        assert_eq!(save_size(0, |_| 4, Some(|_| 3u16)), 8);
    }

    #[test]
    fn t_save_size_total() {
        // base=10, manager有り(+6), +4, flags無し → 20
        assert_eq!(save_size_total(10, true, 0, || 7), 20);
        // flags 0x100000 → +7 = 27
        assert_eq!(save_size_total(10, true, 0x100000, || 7), 27);
        // manager無し → 10+0+4=14
        assert_eq!(save_size_total(10, false, 0, || 7), 14);
    }

    #[test]
    fn t_notify() {
        let mut stored = 0u8;
        let mut calls = Vec::new();
        set_value_notify(&mut stored, false, 0, 0, 0, |v| calls.push(v));
        assert_eq!(calls, vec![1]);
        let mut calls2 = Vec::new();
        set_value_notify(&mut stored, false, 5, 5, 3, |v| calls2.push(v));
        assert_eq!(calls2, vec![0]);
    }

    #[test]
    fn t_gate() {
        let mut s = Vec::new();
        set_state_gate(&mut 0u8, [0, 0, 0], 0, |v| s.push(v));
        assert_eq!(s, vec![1]);
        let mut s2 = Vec::new();
        set_state_gate(&mut 0u8, [1, 0, 0], 0, |v| s2.push(v));
        assert_eq!(s2, vec![0]);
    }

    #[test]
    fn t_kind_allowed() {
        assert!(!kind_value_allowed(true, 0x10, -1.0));
        assert!(!kind_value_allowed(true, 0x19, -1.0));
        assert!(kind_value_allowed(true, 0x18, -1.0));
        assert!(!kind_value_allowed(true, 0x36, 1.0));
        assert!(kind_value_allowed(true, 0x36, -1.0));
        assert!(kind_value_allowed(false, 0x10, -1.0));
        assert!(kind_value_allowed(true, 0x10, 0.0));
    }

    #[test]
    fn t_pick_animation() {
        assert_eq!(pick_animation(Some(1), true, Some(2), || 3), 1);
        assert_eq!(pick_animation(None, false, Some(2), || 3), 2);
        assert_eq!(pick_animation(None, true, Some(2), || 3), 3);
        assert_eq!(pick_animation(None, false, None, || 3), 3);
    }
}
