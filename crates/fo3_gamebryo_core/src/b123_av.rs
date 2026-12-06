//! アクター値（AV）まわりの下書き群。
//! 各関数はトレースの計算順序（条件評価・代入・呼び出し順）をそのまま写す。

/// VA 0076b3f0（HELD・自明な setter のため下書きに含む）: フィールドへ引数を格納する。
pub fn set_arg_store(state: &mut i32, x: i32) {
    *state = x;
}

/// VA 0076cc00（HELD・自明な setter）: フィールドへ引数を格納する。
pub fn set_arg_store_char(state: &mut i8, c: i8) {
    *state = c;
}

/// VA 0076c8e0（HELD・自明な getter）: 値が 0 より大きいか。
pub fn acc_gt_zero(v: i32) -> i8 {
    (v > 0) as i8
}

/// VA 0076d290（HELD・自明な getter）: 値が 0 でないか。
pub fn acc_ne_zero(v: i32) -> i8 {
    (v != 0) as i8
}

/// VA 0076db40（HELD・自明な定数格納）: オフセット 0x7a4 のバイトへ 0 を書く。
pub fn set_const_store(buf: &mut [u8]) {
    buf[0x7a4] = 0;
}

/// VA 0077b320（HELD・自明な getter）: フィールドをそのまま返す。
pub fn acc_load_ret(v: i32) -> i32 {
    v
}

/// VA 0076be70（HELD・自明なアドレス返却）: 内部フィールドへの参照を返す。
pub fn acc_addr_ret<'a, T>(sub: &'a mut T) -> &'a mut T {
    sub
}

/// VA 00763ac0: フラグ bit8 が立っていれば素通し、そうでなければ補正値を加える。
pub fn av_get_with_modifier(
    flag44: u32,
    base: impl Fn(i32, i32, i32) -> i32,
    modifier: impl Fn(i32) -> i32,
    a: i32,
    index: i32,
    c: i32,
) -> i32 {
    if ((flag44 >> 8) & 1) != 0 {
        return base(a, index, c);
    }
    let t = modifier(index) as i32;
    base(a, index, c) + t
}

/// VA 00763b20: Flag8 が真なら素通し、そうでなければ補正値を加える（float 版）。
pub fn av_get_with_modifier_f(
    flag8: bool,
    base: impl Fn(i32, i32, i32) -> f32,
    modifier: impl Fn(i32) -> f32,
    a: i32,
    idx: i32,
    c: i32,
) -> f32 {
    if flag8 {
        return base(a, idx, c);
    }
    modifier(idx) + base(a, idx, c)
}

/// VA 00763b90: IsSet(8) でなければ (値, 2) で補正設定を行う。
pub fn av_set_if_not_flagged(
    is_set8: bool,
    mut set_mod: impl FnMut(i32, f32, i32),
    av: i32,
    value: i32,
) {
    if !is_set8 {
        set_mod(av, value as f32, 2);
    }
}

/// VA 00763bc0: blocked でなければ (値, 2) で補正設定を行う。
pub fn av_set_if_not_blocked(
    blocked: bool,
    mut set_mod: impl FnMut(i32, f32, i32),
    index: i32,
    value: f32,
) {
    if !blocked {
        set_mod(index, value, 2);
    }
}

/// VA 00763ce0: そのまま転送する。
pub fn forward_ae50(a: i32, f: f32, callee: impl Fn(i32, f32) -> i32) -> i32 {
    callee(a, f)
}

/// VA 00763c00: フラグ bit8 が立っていれば何もしない。そうでなければ
/// 所有者経由で値を計算し、bit9 を第3引数として補正設定する。
pub fn av_apply_scaled(
    flag44: u32,
    has_actor: bool,
    compute: impl Fn(i32, f32) -> f32,
    mut set_mod: impl FnMut(i32, f32, u32),
    index: i32,
    value: f32,
) {
    if ((flag44 >> 8) & 1) != 0 {
        return;
    }
    let _owner_present = has_actor;
    let v = compute(index, value);
    set_mod(index, v, (flag44 >> 9) & 1);
}

/// VA 0076b000: キーでノードを引いて float を返す。無ければ 0.0。
pub fn modifier_value(lookup: impl Fn(i32) -> Option<f32>, k: i32) -> f32 {
    match lookup(k) {
        Some(f) => f,
        None => 0.0,
    }
}

/// VA 0076afc0: キーでノードを引いて found と値を返す。
pub fn modifier_value_found(lookup: impl Fn(i32) -> Option<f32>, key: i32) -> (bool, f32) {
    match lookup(key) {
        Some(v) => (true, v),
        None => (false, 0.0),
    }
}

/// VA 0076c670: 0x164 バイト先を先頭とする float 配列の index 番目。
pub fn float_at_offset(values: &[f32], base_elem: usize, index: i32) -> f32 {
    values[base_elem + index as usize]
}

/// VA 0076c690: index==0x10 のときだけ専用フィールド、それ以外は配列。
pub fn float_indexed(arr: &[f32], special: f32, i: i32) -> f32 {
    if i != 0x10 {
        arr[i as usize]
    } else {
        special
    }
}

/// VA 0076c6c0: 0x288 バイト先を先頭とする float 配列の index 番目。
pub fn float_at_288(bytes: &[u8], index: i32) -> f32 {
    let off = 0x288 + index as usize * 4;
    f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

/// VA 0076b630: 残量から delta を引いて差し戻し、0 以下なら 1、それ以外は 0。
pub fn countdown_tick(remaining: &mut f32, delta_in: f32) -> i32 {
    let delta = *remaining - delta_in;
    *remaining = delta;
    if delta <= 0.0 {
        return 1;
    }
    0
}

/// VA 0076b740: 値が 0 以下か。
pub fn value_le_zero(value: f32) -> bool {
    value <= 0.0
}

/// VA 0076b3c0: 大域オブジェクトがあればそのフラグ、無ければ false。
pub fn global_flag(flag: Option<bool>) -> bool {
    match flag {
        Some(f) => f,
        None => false,
    }
}

/// VA 0076b4c0: 大域オブジェクトがあればそのフラグ、無ければ false（別大域）。
pub fn global_flag_b(flag: Option<bool>) -> bool {
    flag.unwrap_or(false)
}

/// VA 0076b400: ターゲットがあり、かつアクティブならそれを返す。
pub fn active_target<T: Copy>(target: Option<T>, active: Option<i32>) -> Option<T> {
    if target.is_some() && active.unwrap_or(0) != 0 {
        target
    } else {
        None
    }
}

/// VA 0076a7a0: a+b を mode で片側クランプする。0: 正なら 0、1: 負なら 0。
pub fn clamp_sum_mode(a: f32, b: f32, mode: i32) -> f32 {
    let mut x = a + b;
    match mode {
        0 => {
            if x > 0.0 {
                x = 0.0;
            }
        }
        1 => {
            if x < 0.0 {
                x = 0.0;
            }
        }
        _ => {}
    }
    x
}

/// VA 0076d2e0: 大域フラグが非 0 なら転送、そうでなければ 1.0。
pub fn gated_forward(global_nonzero: bool, fwd: impl Fn(i32, f32) -> f32, value: i32) -> f32 {
    if global_nonzero {
        return fwd(value, 0.0);
    }
    1.0
}

/// VA 0076c820: そのまま転送する（stdcall）。
pub fn forward_c820(value: i32, amount: f32, callee: impl Fn(i32, f32)) {
    callee(value, amount)
}

/// VA 0076bbb0: int を float 化して仮想呼び出しへ渡す。
pub fn forward_int_as_float(a: i32, b: i32, callee: impl Fn(i32, f32)) {
    callee(a, b as f32)
}

/// VA 0076bdf0: 生値から (raw & 0xcc00) | 0x400 を作って渡す。
pub fn masked_value_forward(raw: u32, mut callee: impl FnMut(u16)) {
    let value = ((raw & 0xcc00) | 0x400) as u16;
    callee(value);
}

/// VA 0076dc80: フラグで 2 つの大域 float のどちらかを返す。
pub fn pick_global_float(flag: bool, when_true: f32, when_false: f32) -> f32 {
    if flag {
        when_true
    } else {
        when_false
    }
}

/// VA 0076db50: キーが 0x25 未満ならスロットへの参照、そうでなければ None。
pub fn slot_ref<'a, T>(slots: &'a [T], k: u8) -> Option<&'a T> {
    if k >= 0x25 {
        return None;
    }
    Some(&slots[k as usize])
}

/// VA 0076e2f0: 基礎値＋3 種の補正の合計（index==0x10 のとき第3項は専用値）。
pub fn av_total(
    modifiers: &[f32],
    script_modifiers: &[f32],
    data: &[f32],
    state_value: f32,
    base: impl Fn(u32) -> f32,
    index: u32,
) -> f32 {
    let a = modifiers[index as usize];
    let b = script_modifiers[index as usize];
    let c = if index != 0x10 {
        data[index as usize]
    } else {
        state_value
    };
    base(index) + a + b + c
}

/// VA 0076be20: フィールド複写と、条件つきで解決値／元のどちらかを格納する。
pub fn copy_and_resolve(src_a: i32, src_b: Option<i32>, resolved: Option<i32>) -> (i32, Option<i32>) {
    let first = src_a;
    let second = if src_b.is_some() && resolved.is_some() {
        resolved
    } else {
        src_b
    };
    (first, second)
}

/// VA 0076d1f0: out があればバイト b を書き、a を返す。
pub fn read_two_bytes(a: i8, b: u8, out: Option<&mut u8>) -> i8 {
    if let Some(o) = out {
        *o = b;
    }
    a
}

/// VA 0076d210: 2 フィールドを初期化する。
pub fn reset_pair(b: &mut i32, f: &mut f32) {
    *b = 0;
    *f = 0.0;
}

/// VA 0076d220: アクティブかつ値が 5.0 超なら両方を落とす。
pub fn deactivate_if_over(active: &mut i32, value: &mut f32) {
    if *active != 0 && *value > 5.0 {
        *active = 0;
        *value = 0.0;
    }
}

/// VA 0076dc20 / 0076dc50: カウンタを増やし、-1.0 のときだけ 5.0 を入れる。
pub fn bump_counter(counter: &mut i32, f: &mut f32) {
    *counter += 1;
    if *f == -1.0 {
        *f = 5.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_av_get_with_modifier() {
        // フラグ bit8=1 → 素通し
        assert_eq!(av_get_with_modifier(0x100, |a, _, _| a + 10, |_| 5, 1, 0, 0), 11);
        // bit8=0 → base + modifier
        assert_eq!(av_get_with_modifier(0, |a, _, _| a + 10, |_| 5, 1, 0, 0), 16);
    }

    #[test]
    fn t_av_get_with_modifier_f() {
        assert_eq!(av_get_with_modifier_f(true, |_, _, _| 2.0, |_| 3.0, 0, 0, 0), 2.0);
        assert_eq!(av_get_with_modifier_f(false, |_, _, _| 2.0, |_| 3.0, 0, 0, 0), 5.0);
    }

    #[test]
    fn t_countdown() {
        let mut r = 3.0f32;
        assert_eq!(countdown_tick(&mut r, 1.0), 0);
        assert_eq!(r, 2.0);
        assert_eq!(countdown_tick(&mut r, 2.0), 1);
        assert_eq!(r, 0.0);
    }

    #[test]
    fn t_clamp_sum_mode() {
        assert_eq!(clamp_sum_mode(1.0, 2.0, 0), 0.0);
        assert_eq!(clamp_sum_mode(-1.0, -2.0, 0), -3.0);
        assert_eq!(clamp_sum_mode(-1.0, -2.0, 1), 0.0);
        assert_eq!(clamp_sum_mode(1.0, 2.0, 1), 3.0);
        assert_eq!(clamp_sum_mode(1.0, 2.0, 7), 3.0);
    }

    #[test]
    fn t_float_indexed() {
        let arr = [0.0f32; 0x11];
        assert_eq!(float_indexed(&arr, 9.0, 0x10), 9.0);
        assert_eq!(float_indexed(&arr, 9.0, 3), 0.0);
    }

    #[test]
    fn t_masked() {
        let mut got = 0u16;
        masked_value_forward(0xffff, |v| got = v);
        assert_eq!(got, 0xcc00 | 0x400);
    }

    #[test]
    fn t_av_total() {
        let m = [1.0f32; 32];
        let s = [2.0f32; 32];
        let d = [4.0f32; 32];
        assert_eq!(av_total(&m, &s, &d, 8.0, |_| 10.0, 3), 17.0);
        assert_eq!(av_total(&m, &s, &d, 8.0, |_| 10.0, 0x10), 21.0);
    }

    #[test]
    fn t_slot_ref() {
        let s = [0i32; 0x25];
        assert!(slot_ref(&s, 0x24).is_some());
        assert!(slot_ref(&s, 0x25).is_none());
    }

    #[test]
    fn t_bump() {
        let (mut c, mut f) = (0i32, -1.0f32);
        bump_counter(&mut c, &mut f);
        assert_eq!((c, f), (1, 5.0));
        bump_counter(&mut c, &mut f);
        assert_eq!((c, f), (2, 5.0));
    }

    #[test]
    fn t_small_accessors() {
        let mut v = 0i32;
        set_arg_store(&mut v, 42);
        assert_eq!(v, 42);
        assert_eq!(acc_gt_zero(1), 1);
        assert_eq!(acc_gt_zero(0), 0);
        assert_eq!(acc_ne_zero(0), 0);
        let mut buf = vec![0xffu8; 0x800];
        set_const_store(&mut buf);
        assert_eq!(buf[0x7a4], 0);
    }
}
