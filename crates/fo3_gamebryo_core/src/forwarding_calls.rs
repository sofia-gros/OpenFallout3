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

/// 引数のアドレスを、オフセット 0x120 の部分オブジェクトへ転送する (対象 0x49fac0)。
pub fn forward_value_address_to_sub_object_at_0x120(object: *mut u8, mut value: u32, target: fn(*mut u8, *mut u32)) {
    target(object.wrapping_add(0x120), &mut value);
}

/// オフセット 0x10 の部分オブジェクト、コード 298、引数の順で対象を呼ぶ (対象 0x9a1770)。
pub fn forward_to_sub_object_with_code_0x12a_at_0x10(object: *mut u8, value: *mut u8, target: fn(*mut u8, i32, *mut u8)) {
    target(object.wrapping_add(0x10), 298, value);
}

/// 引数 size だけを対象へ転送する (対象 0xc064b8)。
pub fn forward_single_argument_0xc064b8(_ctx: *mut u8, size: u32, target: fn(u32)) {
    target(size);
}

/// 2 引数をそのまま対象へ転送する (対象 0x7971b0)。
pub fn forward_two_args_0x7971b0(a: i32, b: i32, target: fn(i32, i32)) {
    target(a, b);
}

/// 2 引数をそのまま対象へ転送する (対象 0x829350)。
pub fn forward_two_args_0x829350(a: i32, b: i32, target: fn(i32, i32)) {
    target(a, b);
}

/// 引数オブジェクトのメソッドへ残りの引数をそのまま転送する (対象 0x89ef80)。
pub fn forward_method_call_to_argument_object_0x89ef80(a: *mut u8, b: i32, c: i32, target: fn(*mut u8, i32, i32)) {
    target(a, b, c);
}

/// 引数オブジェクトのメソッドへ残りの引数をそのまま転送する (対象 0x8a0010)。
pub fn forward_method_call_to_argument_object_0x8a0010(a: *mut u8, b: i32, c: i32, target: fn(*mut u8, i32, i32)) {
    target(a, b, c);
}

/// オフセット 0x4 のフィールド値をインポート関数へ渡す。
pub fn call_import_with_field_at_0x4(object: *const u8, imported: fn(usize)) {
    let value = unsafe { *(object.wrapping_add(0x4) as *const u32) } as usize;
    imported(value);
}

/// グローバル (0x107aff8) の単語値をインポート関数へ渡す。
pub fn call_import_with_global_at_0x107aff8(globals: &ForwardTargetGlobals, imported: fn(usize)) {
    imported(globals.source_word);
}

/// グローバル (0x10f3170) の単語値をインポート関数へ渡す。
pub fn call_import_with_global_at_0x10f3170(globals: &ForwardTargetGlobals, imported: fn(usize)) {
    imported(globals.source_word);
}

/// グローバル (0x11692e0) の単語値をインポート関数へ渡す。
pub fn call_import_with_global_at_0x11692e0(globals: &ForwardTargetGlobals, imported: fn(usize)) {
    imported(globals.source_word);
}

/// オフセット 0x4 のフィールド値を自由関数へ転送する (対象 0x89e890)。
pub fn forward_field_at_0x4_to_free_function_0x89e890(object: *const u8, target: fn(usize)) {
    let value = unsafe { *(object.wrapping_add(0x4) as *const u32) } as usize;
    target(value);
}

/// 引数 value だけを対象へ転送する (対象 0x4d3f20)。
pub fn forward_single_argument_0x4d3f20(value: i32, _context: *mut u8, target: fn(i32)) {
    target(value);
}

/// 先頭フィールドの値を、グローバル (0x10799fc) が保持する対象オブジェクトのメソッドへ転送する (対象 0x6d4460)。
pub fn forward_first_field_to_global_target_at_0x10799fc(object: *const u8, globals: &ForwardTargetGlobals, target: fn(*mut u8, i32)) {
    let value = unsafe { *(object as *const i32) };
    target(globals.target_object, value);
}

/// オフセット 0x4 のメンバへのポインタとサイズ 32 を、グローバルの対象へ転送する。
pub fn forward_member_at_0x4_with_size_32_to_global_target_0x6db490(object: *mut u8, globals: &ForwardTargetGlobals, target: fn(*mut u8, *mut u8, i32)) {
    target(globals.target_object, object.wrapping_add(0x4), 32);
}

/// 引数のアドレスを、オフセット 0x80 の部分オブジェクトへ転送する (対象 0x421610)。
pub fn forward_value_address_to_sub_object_at_0x80(object: *mut u8, mut x: i32, target: fn(*mut u8, *mut i32)) {
    target(object.wrapping_add(0x80), &mut x);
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
    fn forward_value_address_to_sub_object_at_0x120_behavior() {
        let base = 0x4000usize;
        forward_value_address_to_sub_object_at_0x120(base as *mut u8, 77, rec_ptr_mut_u32);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x120);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 77);
    }
    #[test]
    fn forward_to_sub_object_with_code_0x12a_at_0x10_behavior() {
        forward_to_sub_object_with_code_0x12a_at_0x10(0x4000 as *mut u8, 0x6000 as *mut u8, rec3p);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x10);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 298);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 0x6000);
    }
    #[test]
    fn forward_single_argument_0xc064b8_behavior() {
        forward_single_argument_0xc064b8(0x1000 as *mut u8, 20, rec_u32);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 20);
    }
    #[test]
    fn forward_two_args_0x7971b0_behavior() {
        forward_two_args_0x7971b0(11, 22, rec_two_i32);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 11);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 22);
    }
    #[test]
    fn forward_two_args_0x829350_behavior() {
        forward_two_args_0x829350(11, 22, rec_two_i32);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 11);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 22);
    }
    #[test]
    fn forward_method_call_to_argument_object_0x89ef80_behavior() {
        fn rec(p: *mut u8, a: i32, b: i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(a, Ordering::SeqCst); SEEN_B.store(b, Ordering::SeqCst); }
        forward_method_call_to_argument_object_0x89ef80(0x8000 as *mut u8, 11, 22, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x8000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 11);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 22);
    }
    #[test]
    fn forward_method_call_to_argument_object_0x8a0010_behavior() {
        fn rec(p: *mut u8, a: i32, b: i32) { SEEN_PTR.store(p as usize, Ordering::SeqCst); SEEN_A.store(a, Ordering::SeqCst); SEEN_B.store(b, Ordering::SeqCst); }
        forward_method_call_to_argument_object_0x8a0010(0x8000 as *mut u8, 11, 22, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x8000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 11);
        assert_eq!(SEEN_B.load(Ordering::SeqCst), 22);
    }
    #[test]
    fn call_import_with_field_at_0x4_behavior() {
        let mut buf = [0u32; 8];
        buf[1] = 0x7777;
        call_import_with_field_at_0x4(buf.as_ptr() as *const u8, rec_usize);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x7777);
    }
    #[test]
    fn call_import_with_global_at_0x107aff8_behavior() {
        let g = ForwardTargetGlobals { target_object: std::ptr::null_mut(), source_word: 0x5151 };
        call_import_with_global_at_0x107aff8(&g, rec_usize);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x5151);
    }
    #[test]
    fn call_import_with_global_at_0x10f3170_behavior() {
        let g = ForwardTargetGlobals { target_object: std::ptr::null_mut(), source_word: 0x5151 };
        call_import_with_global_at_0x10f3170(&g, rec_usize);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x5151);
    }
    #[test]
    fn call_import_with_global_at_0x11692e0_behavior() {
        let g = ForwardTargetGlobals { target_object: std::ptr::null_mut(), source_word: 0x5151 };
        call_import_with_global_at_0x11692e0(&g, rec_usize);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x5151);
    }
    #[test]
    fn forward_field_at_0x4_to_free_function_0x89e890_behavior() {
        let mut buf = [0u32; 8];
        buf[1] = 0x3333;
        forward_field_at_0x4_to_free_function_0x89e890(buf.as_ptr() as *const u8, rec_usize);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x3333);
    }
    #[test]
    fn forward_single_argument_0x4d3f20_behavior() {
        forward_single_argument_0x4d3f20(10, 0x1000 as *mut u8, rec_i32);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 10);
    }
    #[test]
    fn forward_first_field_to_global_target_at_0x10799fc_behavior() {
        let buf = [123i32, 0];
        let g = ForwardTargetGlobals { target_object: 0x9000 as *mut u8, source_word: 0 };
        forward_first_field_to_global_target_at_0x10799fc(buf.as_ptr() as *const u8, &g, rec_ptr_i32);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x9000);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 123);
    }
    #[test]
    fn forward_member_at_0x4_with_size_32_to_global_target_0x6db490_behavior() {
        fn rec(_p: *mut u8, m: *mut u8, s: i32) { SEEN_PTR.store(m as usize, Ordering::SeqCst); SEEN_A.store(s, Ordering::SeqCst); }
        let g = ForwardTargetGlobals::default();
        forward_member_at_0x4_with_size_32_to_global_target_0x6db490(0x4000 as *mut u8, &g, rec);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x4);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 32);
    }
    #[test]
    fn forward_value_address_to_sub_object_at_0x80_behavior() {
        let base = 0x4000usize;
        forward_value_address_to_sub_object_at_0x80(base as *mut u8, 77, rec_ptr_mut_i32);
        assert_eq!(SEEN_PTR.load(Ordering::SeqCst), 0x4000 + 0x80);
        assert_eq!(SEEN_A.load(Ordering::SeqCst), 77);
    }
}
