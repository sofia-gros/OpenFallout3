//! IDENT146 解禁行の下書き（Gamebryo コア側の ICF 定数返し等）。
//!
//! 根拠: 原典の各 VA におけるバイト検証済み本体（再確認台帳 classified.json）。
//! 配置先（クラス・スロット）は MAPPING.md に列挙する。

/// VA 0x007e1050: 引数を無視して定数 5 を返す。
pub fn const_5_va007e1050(_arg: i32) -> i32 {
    5
}

/// VA 0x00811490: this の +44 の部分オブジェクト（部分バイト列）を返す。
pub fn subobject_at_44_va00811490(bytes: &[u8]) -> &[u8] {
    &bytes[44..]
}

/// VA 0x008257f0: 常に false を返す。
pub fn const_false_va008257f0() -> bool {
    false
}

/// VA 0x00923040: 定数 -1 を返す。
pub fn const_neg1_va00923040() -> i32 {
    -1
}

/// VA 0x00802330: 定数 2 を返す。
pub fn const_2_va00802330() -> i32 {
    2
}

/// VA 0x00882710: 引数を無視して常に false を返す。
pub fn const_false_va00882710(_arg: *mut core::ffi::c_void) -> bool {
    false
}

/// VA 0x007f9230: 3 引数を無視して定数 0 を返す。
pub fn const_0_va007f9230(_a: i32, _b: i32, _c: i32) -> i32 {
    0
}

/// VA 0x00860380: 定数 9 を返す。
pub fn const_9_va00860380() -> i32 {
    9
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_gamebryo_constants() {
        // 期待値は原典本体の定数から先に定めた。
        assert_eq!(const_5_va007e1050(123), 5);
        assert!(!const_false_va008257f0());
        assert_eq!(const_neg1_va00923040(), -1);
        assert_eq!(const_2_va00802330(), 2);
        assert!(!const_false_va00882710(std::ptr::null_mut()));
        assert_eq!(const_0_va007f9230(1, 2, 3), 0);
        assert_eq!(const_9_va00860380(), 9);
    }

    #[test]
    fn trace_subobject_offset() {
        let b = vec![7u8; 64];
        let sub = subobject_at_44_va00811490(&b);
        assert_eq!(sub.as_ptr(), unsafe { b.as_ptr().add(44) });
        assert_eq!(sub.len(), 20);
    }
}
