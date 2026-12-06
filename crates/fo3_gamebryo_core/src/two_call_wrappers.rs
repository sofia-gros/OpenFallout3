//! 2 呼び出しラッパのモデル。
//!
//! 各本体は 2 つの対象を決まった順序で呼ぶ。それ以外に観測できる
//! 効果は持たない。対象はシームとして受け取り、呼び出し順序と
//! 引数の受け渡しだけが本体の意味である。

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x6565c0) を呼ぶ。
pub fn set_member_then_refresh_0x6565c0(object: *mut u8, value: u32, member_set: fn(*mut u8, u32), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x662040) を呼ぶ。
pub fn set_member_then_refresh_0x662040(object: *mut u8, v: i32, member_set: fn(*mut u8, i32), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), v);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x6620c0) を呼ぶ。
pub fn set_member_then_refresh_0x6620c0(object: *mut u8, value: *mut u8, member_set: fn(*mut u8, *mut u8), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x662140) を呼ぶ。
pub fn set_member_then_refresh_0x662140(object: *mut u8, value: *mut u8, member_set: fn(*mut u8, *mut u8), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x663a80) を呼ぶ。
pub fn set_member_then_refresh_0x663a80(object: *mut u8, value: *mut u8, member_set: fn(*mut u8, *mut u8), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x67de20) を呼ぶ。
pub fn set_member_then_refresh_0x67de20(object: *mut u8, n: i32, member_set: fn(*mut u8, i32), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), n);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x67eac0) を呼ぶ。
pub fn set_member_then_refresh_0x67eac0(object: *mut u8, value: *mut u8, member_set: fn(*mut u8, *mut u8), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// ストリームで自身を読み込み (対象 0x78c030)、続けてストリームのスロット +0x30 を
/// オフセット 0xc のフィールド値で呼ぶ。
pub fn load_then_link_field_at_0xc(object: *mut u8, stream: *mut u8, load: fn(*mut u8, *mut u8), link_slot: fn(*mut u8, i32)) {
    load(object, stream);
    let field_value = unsafe { *(object.wrapping_add(0xc) as *const i32) };
    link_slot(stream, field_value);
}

/// 引数オブジェクトへ自由関数 (対象 0x825ad0)、続けてそのメソッド (対象 0x82b620) を呼ぶ。
pub fn run_pair_on_argument_0x825ad0_0x82b620(argument: *mut u8, first: fn(*mut u8), second: fn(*mut u8)) {
    first(argument);
    second(argument);
}

/// 引数オブジェクトへ自由関数 (対象 0xac5fa0)、続けてそのメソッド (対象 0x82b560) を呼ぶ。
pub fn run_pair_on_argument_0xac5fa0_0x82b560(argument: *mut u8, first: fn(*mut u8), second: fn(*mut u8)) {
    first(argument);
    second(argument);
}

/// 引数オブジェクトへ自由関数 (対象 0x8381d0)、続けてそのメソッド (対象 0x82b560) を呼ぶ。
pub fn run_pair_on_argument_0x8381d0_0x82b560(argument: *mut u8, first: fn(*mut u8), second: fn(*mut u8)) {
    first(argument);
    second(argument);
}

/// ストリームで自身を読み込み (対象 0x78c030)、続けてストリームのスロット +0x30 を
/// オフセット 0x8 のフィールド値で呼ぶ。
pub fn load_then_link_field_at_0x8(object: *mut u8, stream: *mut u8, load: fn(*mut u8, *mut u8), link_slot: fn(*mut u8, i32)) {
    load(object, stream);
    let field_value = unsafe { *(object.wrapping_add(0x8) as *const i32) };
    link_slot(stream, field_value);
}

/// 引数オブジェクトへ自由関数 (対象 0x845bc0)、続けてそのメソッド (対象 0x82b620) を呼ぶ。
pub fn run_pair_on_argument_0x845bc0_0x82b620(argument: *mut u8, first: fn(*mut u8), second: fn(*mut u8)) {
    first(argument);
    second(argument);
}

/// 引数オブジェクトへ自由関数 (対象 0x825ad0)、続けてそのメソッド (対象 0x82b560) を呼ぶ。
pub fn run_pair_on_argument_0x825ad0_0x82b560(argument: *mut u8, first: fn(*mut u8), second: fn(*mut u8)) {
    first(argument);
    second(argument);
}

/// 引数オブジェクトへ自由関数 (対象 0x78c030)、続けてそのメソッド (対象 0x82a280) を呼ぶ。
pub fn run_pair_on_argument_0x78c030_0x82a280(argument: *mut u8, first: fn(*mut u8), second: fn(*mut u8)) {
    first(argument);
    second(argument);
}

/// 引数オブジェクトへ自由関数 (対象 0x8d0e00)、続けてそのメソッド (対象 0x82b560) を呼ぶ。
pub fn run_pair_on_argument_0x8d0e00_0x82b560(argument: *mut u8, first: fn(*mut u8), second: fn(*mut u8)) {
    first(argument);
    second(argument);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x630880) を呼ぶ。
pub fn set_member_then_refresh_0x630880(object: *mut u8, item: *mut u8, member_set: fn(*mut u8, *mut u8), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), item);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x630900) を呼ぶ。
pub fn set_member_then_refresh_0x630900(object: *mut u8, value: *mut u8, member_set: fn(*mut u8, *mut u8), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x630980) を呼ぶ。
pub fn set_member_then_refresh_0x630980(object: *mut u8, item: *mut u8, member_set: fn(*mut u8, *mut u8), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), item);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x630a00) を呼ぶ。
pub fn set_member_then_refresh_0x630a00(object: *mut u8, a: i32, member_set: fn(*mut u8, i32), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), a);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x630a80) を呼ぶ。
pub fn set_member_then_refresh_0x630a80(object: *mut u8, value: i32, member_set: fn(*mut u8, i32), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x62a0e0) を呼ぶ。
pub fn set_member_then_refresh_0x62a0e0(object: *mut u8, value: i32, member_set: fn(*mut u8, i32), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x637d80) を呼ぶ。
pub fn set_member_then_refresh_0x637d80(object: *mut u8, value: *mut u8, member_set: fn(*mut u8, *mut u8), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), value);
    refresh(object);
}

/// オフセット +4 のメンバへ値を渡し (対象 0x67cf50)、続けて所有者自身の後処理 (対象 0x63df40) を呼ぶ。
pub fn set_member_then_refresh_0x63df40(object: *mut u8, arg: i32, member_set: fn(*mut u8, i32), refresh: fn(*mut u8)) {
    member_set(object.wrapping_add(4), arg);
    refresh(object);
}

/// ストリームで自身を読み込み (対象 0x82e820)、続けてストリームのスロット +0x30 を
/// オフセット 0xac のフィールド値で呼ぶ。
pub fn load_then_link_field_at_0xac(object: *mut u8, stream: *mut u8, load: fn(*mut u8, *mut u8), link_slot: fn(*mut u8, i32)) {
    load(object, stream);
    let field_value = unsafe { *(object.wrapping_add(0xac) as *const i32) };
    link_slot(stream, field_value);
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
    static ORDER: AtomicUsize = AtomicUsize::new(0);
    static FIRST_ORDER: AtomicUsize = AtomicUsize::new(0);
    static SECOND_ORDER: AtomicUsize = AtomicUsize::new(0);
    static SEEN_PTR: AtomicUsize = AtomicUsize::new(0);
    static SEEN_A: AtomicI32 = AtomicI32::new(0);
    fn mark_first(_p: *mut u8) { FIRST_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    fn mark_second(_p: *mut u8) { SECOND_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    fn mark_first_val(p: *mut u8, _v: i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); FIRST_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    fn mark_first_val_u32(p: *mut u8, _v: u32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); FIRST_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    fn mark_first_val_ptr(p: *mut u8, _v: *mut u8) { SEEN_PTR.store(p as usize, Ordering::SeqCst); FIRST_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    fn mark_load(_o: *mut u8, _s: *mut u8) { FIRST_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    fn mark_link(_s: *mut u8, v: i32) { SEEN_A.store(v, Ordering::SeqCst); SECOND_ORDER.store(ORDER.fetch_add(1, Ordering::SeqCst), Ordering::SeqCst); }
    #[test]
    fn set_member_then_refresh_0x6565c0_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x6565c0(0x4000 as *mut u8, 42, mark_first_val_u32, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x662040_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x662040(0x4000 as *mut u8, 42, mark_first_val, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x6620c0_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x6620c0(0x4000 as *mut u8, 0x6000 as *mut u8, mark_first_val_ptr, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x662140_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x662140(0x4000 as *mut u8, 0x6000 as *mut u8, mark_first_val_ptr, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x663a80_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x663a80(0x4000 as *mut u8, 0x6000 as *mut u8, mark_first_val_ptr, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x67de20_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x67de20(0x4000 as *mut u8, 42, mark_first_val, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x67eac0_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x67eac0(0x4000 as *mut u8, 0x6000 as *mut u8, mark_first_val_ptr, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn load_then_link_field_at_0xc_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0i32; 64];
        buf[3] = 314;
        load_then_link_field_at_0xc(buf.as_mut_ptr() as *mut u8, 0x9000 as *mut u8, mark_load, mark_link);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 314);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn run_pair_on_argument_0x825ad0_0x82b620_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        run_pair_on_argument_0x825ad0_0x82b620(0x5000 as *mut u8, mark_first, mark_second);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn run_pair_on_argument_0xac5fa0_0x82b560_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        run_pair_on_argument_0xac5fa0_0x82b560(0x5000 as *mut u8, mark_first, mark_second);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn run_pair_on_argument_0x8381d0_0x82b560_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        run_pair_on_argument_0x8381d0_0x82b560(0x5000 as *mut u8, mark_first, mark_second);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn load_then_link_field_at_0x8_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0i32; 64];
        buf[2] = 314;
        load_then_link_field_at_0x8(buf.as_mut_ptr() as *mut u8, 0x9000 as *mut u8, mark_load, mark_link);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 314);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
    }
    #[test]
    fn run_pair_on_argument_0x845bc0_0x82b620_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        run_pair_on_argument_0x845bc0_0x82b620(0x5000 as *mut u8, mark_first, mark_second);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn run_pair_on_argument_0x825ad0_0x82b560_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        run_pair_on_argument_0x825ad0_0x82b560(0x5000 as *mut u8, mark_first, mark_second);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn run_pair_on_argument_0x78c030_0x82a280_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        run_pair_on_argument_0x78c030_0x82a280(0x5000 as *mut u8, mark_first, mark_second);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn run_pair_on_argument_0x8d0e00_0x82b560_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        run_pair_on_argument_0x8d0e00_0x82b560(0x5000 as *mut u8, mark_first, mark_second);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x630880_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x630880(0x4000 as *mut u8, 0x6000 as *mut u8, mark_first_val_ptr, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x630900_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x630900(0x4000 as *mut u8, 0x6000 as *mut u8, mark_first_val_ptr, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x630980_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x630980(0x4000 as *mut u8, 0x6000 as *mut u8, mark_first_val_ptr, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x630a00_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x630a00(0x4000 as *mut u8, 42, mark_first_val, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x630a80_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x630a80(0x4000 as *mut u8, 42, mark_first_val, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x62a0e0_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x62a0e0(0x4000 as *mut u8, 42, mark_first_val, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x637d80_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x637d80(0x4000 as *mut u8, 0x6000 as *mut u8, mark_first_val_ptr, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn set_member_then_refresh_0x63df40_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        set_member_then_refresh_0x63df40(0x4000 as *mut u8, 42, mark_first_val, mark_second);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 4);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
        assert_eq!(ORDER.load(Ordering::SeqCst), 2);
    }
    #[test]
    fn load_then_link_field_at_0xac_behavior() {
        ORDER.store(0, Ordering::SeqCst);
        let mut buf = [0i32; 64];
        buf[43] = 314;
        load_then_link_field_at_0xac(buf.as_mut_ptr() as *mut u8, 0x9000 as *mut u8, mark_load, mark_link);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 314);
        assert!(FIRST_ORDER.load(Ordering::SeqCst) < SECOND_ORDER.load(Ordering::SeqCst));
    }
}
