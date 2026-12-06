//! IDENT146 解禁行の下書き（Havok 側の ICF 定数返し・アクセサ・出力書き込み）。
//!
//! 根拠: 原典の各 VA におけるバイト検証済み本体（再確認台帳 classified.json）。
//! 配置先（クラス・スロット）は MAPPING.md に列挙する。

/// VA 0x0090efc0: 定数 0x16（22）を返す（状態は読まない）。
pub fn const_22_va0090efc0() -> i32 {
    0x16
}

/// VA 0x00923030: 2 引数を無視して定数 1 を返す。
pub fn const_1_va00923030(_a: i32, _b: i32) -> i32 {
    1
}

/// VA 0x00896c00: オフセット 0x34 の i32 フィールドを返す。
pub fn get_i32_at_0x34_va00896c00(bytes: &[u8]) -> i32 {
    i32::from_le_bytes(bytes[0x34..0x38].try_into().unwrap())
}

/// VA 0x0090e7b0: 引数を無視して定数 -1 を返す。
pub fn const_neg1_va0090e7b0(_a: *mut core::ffi::c_void, _b: i32) -> i32 {
    -1
}

/// VA 0x0090e9a0: 出力ポインタ先へ 1 バイトの 0 を書く。
pub fn write_zero_byte_va0090e9a0(out: &mut u8) {
    *out = 0;
}

/// VA 0x00923020: 定数 1 を返す。
pub fn const_1_va00923020() -> i32 {
    1
}

/// VA 0x007efe40: 定数 0x0c（12）を返す。
pub fn const_12_va007efe40() -> i32 {
    0x0c
}

/// VA 0x007ee830: 定数 13 を返す。
pub fn const_13_va007ee830() -> i32 {
    13
}

/// VA 0x00921b90: 出力先へ 1 バイトの 0 を書く。
pub fn write_zero_byte_va00921b90(output: &mut u8) {
    *output = 0;
}

/// VA 0x00a4c6e0: i32 引数をそのまま返す恒等関数。
pub fn identity_i32_va00a4c6e0(p0: i32) -> i32 {
    p0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_havok_constants() {
        // 期待値は原典本体の定数から先に定めた。
        assert_eq!(const_22_va0090efc0(), 22);
        assert_eq!(const_1_va00923030(9, 9), 1);
        assert_eq!(const_neg1_va0090e7b0(std::ptr::null_mut(), 3), -1);
        assert_eq!(const_1_va00923020(), 1);
        assert_eq!(const_12_va007efe40(), 12);
        assert_eq!(const_13_va007ee830(), 13);
        assert_eq!(identity_i32_va00a4c6e0(-42), -42);
    }

    #[test]
    fn trace_havok_accessor_and_writes() {
        let mut b = vec![0u8; 0x40];
        b[0x34..0x38].copy_from_slice(&(-5i32).to_le_bytes());
        assert_eq!(get_i32_at_0x34_va00896c00(&b), -5);
        let mut out = 0xffu8;
        write_zero_byte_va0090e9a0(&mut out);
        assert_eq!(out, 0);
        let mut out2 = 0x7fu8;
        write_zero_byte_va00921b90(&mut out2);
        assert_eq!(out2, 0);
    }
}
