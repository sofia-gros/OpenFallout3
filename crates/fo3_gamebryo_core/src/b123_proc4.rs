//! プロセス／所有者まわりの下書き群（第4群）。

/// VA 00765da0: 基礎→プロセス→グラフ制御と辿り、状態が 2 なら真。
pub fn chain_state_is2(base: Option<Option<Option<i32>>>) -> bool {
    let mut result = false;
    if let Some(p) = base {
        if let Some(ctrl) = p {
            if let Some(state) = ctrl {
                if state == 2 {
                    result = true;
                }
            }
        }
    }
    result
}

/// VA 007663b0: 大域 3 値からフラグ語を組み立てる。
/// flags = (((a << 4) | b) << 9) | c
pub fn compose_flags(a: i32, b: i32, c: i32) -> i32 {
    (((a << 4) | b) << 9) | c
}

/// VA 007668b0: 内部→対象と辿り、値を計算して対象へ設定し、対象を返す。
/// 対象の種別が 5 なら追加の係数を掛ける。
pub fn target_scaled_value(
    target: Option<&mut (i32, f32)>,
    base_value: f32,
    coef_a: f32,
    coef_b: f32,
) -> bool {
    let (kind, slot) = match target {
        Some(t) => t,
        None => return false,
    };
    let mut value = base_value * coef_a;
    if *kind == 5 {
        value = coef_b * value;
    }
    *slot = value;
    true
}

/// VA 00766960: 内部の第2フィールドが 0 なら先行処理を呼び、
/// 基礎フラグを取得し、ノードがあれば後処理して flag に 1 を立てる。
pub fn flag_with_node(
    inner: Option<i32>,
    mut pre: impl FnMut(),
    base_flag: i32,
    has_node: bool,
    mut post: impl FnMut(),
) -> i32 {
    if let Some(v) = inner {
        if v == 0 {
            pre();
        }
    }
    let mut flag = base_flag;
    if has_node {
        post();
        flag |= 1;
    }
    flag
}

/// VA 00766b90: 基礎処理→提供者があれば通知→関係者のフラグ 0x800 を落とし、
/// 最後にフィールド群をトレース順に初期化する。
#[derive(PartialEq, Debug)]
pub struct ResetFields {
    pub first: i32,
    pub g: bool,
    pub second: i32,
    pub b: bool,
    pub c: bool,
    pub f: bool,
    pub index: i32,
    pub a: bool,
    pub d: bool,
    pub e: bool,
    pub h: bool,
}

/// VA 00766b90 本体。
pub fn notify_and_reset(
    mut base: impl FnMut(),
    has_provider: bool,
    related_flags: Option<&mut u32>,
    mut notify: impl FnMut(),
) -> ResetFields {
    base();
    if has_provider {
        notify();
        if let Some(flags) = related_flags {
            *flags &= !0x800;
        }
    }
    ResetFields {
        first: 0,
        g: false,
        second: 0,
        b: false,
        c: false,
        f: false,
        index: -1,
        a: true,
        d: true,
        e: true,
        h: true,
    }
}

/// VA 00765e40: 基礎呼び出しの後、3 者のフラグへ 2 を立てる（全て揃う場合のみ）。
/// b が真なら追加の 2 呼び出しを行う。
pub fn or_flags_and_maybe(
    b: bool,
    mut base: impl FnMut(bool),
    targets: Option<(&mut u32, &mut u32, &mut u32)>,
    mut extra: impl FnMut(&str),
) {
    base(b);
    if let Some((w, a, c)) = targets {
        *w |= 2;
        *a |= 2;
        *c |= 2;
    }
    if b {
        extra("s406");
        extra("s395");
    }
}

/// VA 0076a670 は未読のため対象外。VA 00765b90: 基礎条件が揃えば項目を作り、
/// フラグ bit1 で位置と所有者を設定し、最後に 2 つの後処理を呼ぶ。
pub fn build_entry(
    has_base: bool,
    entry: Option<i32>,
    flags: i32,
    mut set_pos: impl FnMut(i32),
    mut set_owner: impl FnMut(i32),
    mut post: impl FnMut(&str),
) -> Option<i32> {
    if has_base {
        if let Some(e) = entry {
            if flags & 2 != 0 {
                set_pos(e);
                set_owner(e);
            }
            post("scale1");
            post("set_b");
            return Some(e);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_compose_flags() {
        // ((1<<4)|2)<<9 | 3 = 18<<9|3 = 9219
        assert_eq!(compose_flags(1, 2, 3), 9219);
        assert_eq!(compose_flags(0, 0, 0), 0);
    }

    #[test]
    fn t_chain() {
        assert!(chain_state_is2(Some(Some(Some(2)))));
        assert!(!chain_state_is2(Some(Some(Some(3)))));
        assert!(!chain_state_is2(Some(None)));
        assert!(!chain_state_is2(None));
    }

    #[test]
    fn t_target_scaled() {
        let mut t = (5i32, 0.0f32);
        assert!(target_scaled_value(Some(&mut t), 2.0, 3.0, 10.0));
        assert_eq!(t.1, 60.0);
        let mut u = (4i32, 0.0f32);
        assert!(target_scaled_value(Some(&mut u), 2.0, 3.0, 10.0));
        assert_eq!(u.1, 6.0);
        assert!(!target_scaled_value(None, 2.0, 3.0, 10.0));
    }

    #[test]
    fn t_notify_reset() {
        let mut flags = 0x801u32;
        let mut notified = 0;
        let r = notify_and_reset(|| {}, true, Some(&mut flags), || notified += 1);
        assert_eq!(notified, 1);
        assert_eq!(flags, 0x001);
        assert_eq!(r.index, -1);
        assert!(r.a && r.d && r.e && r.h);
        assert!(!r.g && !r.b && !r.c && !r.f);
    }
}
