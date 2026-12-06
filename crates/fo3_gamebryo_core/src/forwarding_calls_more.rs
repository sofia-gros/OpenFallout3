//! 単一呼び出し転送のモデル。
//!
//! 各本体は引数や部分オブジェクトを組み立て直して 1 回だけ対象を呼び、
//! それ以外に観測できる効果を持たない。対象はシームとして受け取る。
//! 組み立ての定数 (部分オブジェクトのオフセット、即値、対象オブジェクトを
//! 保持するグローバル) だけが本体ごとに違う。

/// グローバルに対象オブジェクトを保持する状態。
#[derive(Debug, Clone, Copy, Default)]
pub struct ForwardTargetGlobals {
    /// 対象オブジェクトへのポインタ。
    pub target_object: *mut u8,
    /// 転送に使う単語値 (インポート呼び出し形)。
    pub source_word: usize,
}

/// 引数のアドレスを、オフセット 0x128 の部分オブジェクトへ転送する (対象 0x49fac0)。
pub fn forward_value_address_to_sub_object_at_0x128(object: *mut u8, mut value: u32, target: fn(*mut u8, *mut u32)) {
    target(object.wrapping_add(0x128), &mut value);
}

/// オフセット 0x10 の部分オブジェクト、コード 50、引数の順で対象を呼ぶ (対象 0x9a1770)。
pub fn forward_to_sub_object_with_code_0x32_at_0x10(object: *mut u8, arg: *mut u8, target: fn(*mut u8, i32, *mut u8)) {
    target(object.wrapping_add(0x10), 50, arg);
}

/// 引数を、グローバル (0x10768ec) が保持する対象オブジェクトのメソッドへ転送する (対象 0x6551a0)。
pub fn forward_to_global_target_at_0x10768ec(globals: &ForwardTargetGlobals, a: i32, target: fn(*mut u8, i32)) {
    target(globals.target_object, a);
}

/// 2 引数をそのまま対象へ転送する (対象 0x797ee0)。
pub fn forward_two_args_0x797ee0(a: i32, b: i32, target: fn(i32, i32)) {
    target(a, b);
}

/// 引数を、グローバル (0x108f104) が保持する対象オブジェクトのメソッドへ転送する (対象 0x899cf0)。
pub fn forward_to_global_target_at_0x108f104(globals: &ForwardTargetGlobals, a: i32, target: fn(*mut u8, i32)) {
    target(globals.target_object, a);
}

/// 引数オブジェクトのメソッドへ残りの引数をそのまま転送する (対象 0x89f040)。
pub fn forward_method_call_to_argument_object_0x89f040(a: *mut u8, b: i32, c: i32, target: fn(*mut u8, i32, i32)) {
    target(a, b, c);
}

/// 引数を、グローバル (0x116ef9c) が保持する対象オブジェクトのメソッドへ転送する (対象 0xb1cdf0)。
pub fn forward_to_global_target_at_0x116ef9c(globals: &ForwardTargetGlobals, a: i32, target: fn(*mut u8, i32)) {
    target(globals.target_object, a);
}

/// 引数オブジェクトのメソッドへ残りの引数をそのまま転送する (対象 0xbca160)。
pub fn forward_method_call_to_argument_object_0xbca160(a: *mut u8, b: i32, c: i32, target: fn(*mut u8, i32, i32)) {
    target(a, b, c);
}

/// グローバル (0x108f118) の単語値をインポート関数へ渡す。
pub fn call_import_with_global_at_0x108f118(globals: &ForwardTargetGlobals, imported: fn(usize)) {
    imported(globals.source_word);
}

/// グローバル (0x116913c) の単語値をインポート関数へ渡す。
pub fn call_import_with_global_at_0x116913c(globals: &ForwardTargetGlobals, imported: fn(usize)) {
    imported(globals.source_word);
}

/// 2 引数をそのまま対象へ転送する (対象 0xb28530)。
pub fn forward_two_args_0xb28530(texture_name: *mut u8, texture: *mut u8, target: fn(*mut u8, *mut u8)) {
    target(texture_name, texture);
}

/// 引数のアドレスを、オフセット 0x10c の部分オブジェクトへ転送する (対象 0x421610)。
pub fn forward_value_address_to_sub_object_at_0x10c(object: *mut u8, mut value: i32, target: fn(*mut u8, *mut i32)) {
    target(object.wrapping_add(0x10c), &mut value);
}

/// 2 引数を、グローバル (0x1075b24) が保持する対象オブジェクトのメソッドへ転送する (対象 0x6203e0)。
pub fn forward_two_args_to_global_target_at_0x1075b24(globals: &ForwardTargetGlobals, a: i32, b: i32, target: fn(*mut u8, i32, i32)) {
    target(globals.target_object, a, b);
}

/// オフセット 0x4 のメンバへのポインタとサイズ 32 を、グローバルの対象へ転送する。
pub fn forward_member_at_0x4_with_size_32_to_global_target_0x6db460(object: *mut u8, globals: &ForwardTargetGlobals, target: fn(*mut u8, *mut u8, i32)) {
    target(globals.target_object, object.wrapping_add(0x4), 32);
}

/// オフセット 0x4 のメンバへのポインタとサイズ 32 を、引数の対象へ転送する。
pub fn forward_member_at_0x4_with_size_32_to_argument_target_0x6e0750(object: *mut u8, target_object: *mut u8, target: fn(*mut u8, *mut u8, i32)) {
    target(target_object, object.wrapping_add(0x4), 32);
}

/// オフセット 0x8 のメンバへのポインタとサイズ 4 を、引数の対象へ転送する。
pub fn forward_member_at_0x8_with_size_4_to_argument_target_0x6e0750(object: *mut u8, target_object: *mut u8, target: fn(*mut u8, *mut u8, i32)) {
    target(target_object, object.wrapping_add(0x8), 4);
}

#[cfg(test)]
#[allow(dead_code)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
    static SEEN_PTR: AtomicUsize = AtomicUsize::new(0);
    static SEEN_A: AtomicI32 = AtomicI32::new(0);
    static SEEN_B: AtomicI32 = AtomicI32::new(0);
    fn rec_ptr_i32(p: *mut u8, v: i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(v, Ordering::SeqCst); }
    fn rec_ptr_mut_i32(p: *mut u8, v: *mut i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(unsafe { *v }, Ordering::SeqCst); }
    fn rec_ptr_mut_u32(p: *mut u8, v: *mut u32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(unsafe { *v } as i32, Ordering::SeqCst); }
    fn rec_ptr_u32(p: *mut u8, v: u32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(v as i32, Ordering::SeqCst); }
    fn rec3(p: *mut u8, c: i32, v: i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(c, Ordering::SeqCst); SEEN_B.store(v, Ordering::SeqCst); }
    fn rec3u(p: *mut u8, c: i32, v: u32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(c, Ordering::SeqCst); SEEN_B.store(v as i32, Ordering::SeqCst); }
    fn rec3p(p: *mut u8, c: i32, v: *mut u8) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(c, Ordering::SeqCst); SEEN_B.store(v as usize as i32, Ordering::SeqCst); }
    fn rec_usize(v: usize) { SEEN_PTR.store(v, Ordering::SeqCst); }
    fn rec_i32(v: i32) { SEEN_A.store(v, Ordering::SeqCst); }
    fn rec_u32(v: u32) { SEEN_A.store(v as i32, Ordering::SeqCst); }
    fn rec_two_i32(a: i32, b: i32) { SEEN_A.store(a, Ordering::SeqCst); SEEN_B.store(b, Ordering::SeqCst); }
    #[test]
    fn forward_value_address_to_sub_object_at_0x128_behavior() {
        let base = 0x4000usize;
        forward_value_address_to_sub_object_at_0x128(base as *mut u8, 77, rec_ptr_mut_u32);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x128);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 77);
    }
    #[test]
    fn forward_to_sub_object_with_code_0x32_at_0x10_behavior() {
        forward_to_sub_object_with_code_0x32_at_0x10(0x4000 as *mut u8, 0x6000 as *mut u8, rec3p);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x10);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 50);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 0x6000);
    }
    #[test]
    fn forward_to_global_target_at_0x10768ec_behavior() {
        let g = ForwardTargetGlobals { target_object: 0x9000 as *mut u8, source_word: 0 };
        forward_to_global_target_at_0x10768ec(&g, 55, rec_ptr_i32);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x9000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 55);
    }
    #[test]
    fn forward_two_args_0x797ee0_behavior() {
        forward_two_args_0x797ee0(11, 22, rec_two_i32);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 11);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 22);
    }
    #[test]
    fn forward_to_global_target_at_0x108f104_behavior() {
        let g = ForwardTargetGlobals { target_object: 0x9000 as *mut u8, source_word: 0 };
        forward_to_global_target_at_0x108f104(&g, 55, rec_ptr_i32);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x9000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 55);
    }
    #[test]
    fn forward_method_call_to_argument_object_0x89f040_behavior() {
        fn rec(p: *mut u8, a: i32, b: i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(a, Ordering::SeqCst); SEEN_B.store(b, Ordering::SeqCst); }
        forward_method_call_to_argument_object_0x89f040(0x8000 as *mut u8, 11, 22, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x8000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 11);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 22);
    }
    #[test]
    fn forward_to_global_target_at_0x116ef9c_behavior() {
        let g = ForwardTargetGlobals { target_object: 0x9000 as *mut u8, source_word: 0 };
        forward_to_global_target_at_0x116ef9c(&g, 55, rec_ptr_i32);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x9000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 55);
    }
    #[test]
    fn forward_method_call_to_argument_object_0xbca160_behavior() {
        fn rec(p: *mut u8, a: i32, b: i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(a, Ordering::SeqCst); SEEN_B.store(b, Ordering::SeqCst); }
        forward_method_call_to_argument_object_0xbca160(0x8000 as *mut u8, 11, 22, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x8000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 11);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 22);
    }
    #[test]
    fn call_import_with_global_at_0x108f118_behavior() {
        let g = ForwardTargetGlobals { target_object: std::ptr::null_mut(), source_word: 0x5151 };
        call_import_with_global_at_0x108f118(&g, rec_usize);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x5151);
    }
    #[test]
    fn call_import_with_global_at_0x116913c_behavior() {
        let g = ForwardTargetGlobals { target_object: std::ptr::null_mut(), source_word: 0x5151 };
        call_import_with_global_at_0x116913c(&g, rec_usize);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x5151);
    }
    #[test]
    fn forward_two_args_0xb28530_behavior() {
        forward_two_args_0xb28530(0x1111 as *mut u8, 0x2222 as *mut u8, |a: *mut u8, b: *mut u8| { SEEN_PTR.store(a as usize, Ordering::SeqCst); SEEN_A.store(b as usize as i32, Ordering::SeqCst); });
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x1111);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 0x2222);
    }
    #[test]
    fn forward_value_address_to_sub_object_at_0x10c_behavior() {
        let base = 0x4000usize;
        forward_value_address_to_sub_object_at_0x10c(base as *mut u8, 77, rec_ptr_mut_i32);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x10c);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 77);
    }
    #[test]
    fn forward_two_args_to_global_target_at_0x1075b24_behavior() {
        fn rec(p: *mut u8, a: i32, b: i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(a, Ordering::SeqCst); SEEN_B.store(b, Ordering::SeqCst); }
        let g = ForwardTargetGlobals { target_object: 0x9000 as *mut u8, source_word: 0 };
        forward_two_args_to_global_target_at_0x1075b24(&g, 11, 22, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x9000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 11);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 22);
    }
    #[test]
    fn forward_member_at_0x4_with_size_32_to_global_target_0x6db460_behavior() {
        fn rec(_p: *mut u8, m: *mut u8, s: i32) { SEEN_PTR.store(m as usize, Ordering::SeqCst); SEEN_A.store(s, Ordering::SeqCst); }
        let g = ForwardTargetGlobals::default();
        forward_member_at_0x4_with_size_32_to_global_target_0x6db460(0x4000 as *mut u8, &g, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x4);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 32);
    }
    #[test]
    fn forward_member_at_0x4_with_size_32_to_argument_target_0x6e0750_behavior() {
        fn rec(_p: *mut u8, m: *mut u8, s: i32) { SEEN_PTR.store(m as usize, Ordering::SeqCst); SEEN_A.store(s, Ordering::SeqCst); }
        forward_member_at_0x4_with_size_32_to_argument_target_0x6e0750(0x4000 as *mut u8, 0x9000 as *mut u8, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x4);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 32);
    }
    #[test]
    fn forward_member_at_0x8_with_size_4_to_argument_target_0x6e0750_behavior() {
        fn rec(_p: *mut u8, m: *mut u8, s: i32) { SEEN_PTR.store(m as usize, Ordering::SeqCst); SEEN_A.store(s, Ordering::SeqCst); }
        forward_member_at_0x8_with_size_4_to_argument_target_0x6e0750(0x4000 as *mut u8, 0x9000 as *mut u8, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x8);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 4);
    }
}
