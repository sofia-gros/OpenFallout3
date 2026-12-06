//! IDENT146 解禁行の下書き A（ゲームコード側の ICF アクセサと自由関数）。
//!
//! 根拠: 原典の各 VA におけるバイト検証済み本体（再確認台帳 classified.json）。
//! ICF 行は本体を 1 実装として書き、配置先は MAPPING.md に列挙する。
//! グローバルはアドレスで位置同定済みの seam として引数で受け取る。

/// バイト列の固定オフセットから i32 を読む（原典の固定オフセット読みと同一）。
fn read_i32_at(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

/// バイト列の固定オフセットへ i32 を書く。
fn write_i32_at(bytes: &mut [u8], offset: usize, value: i32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

// ---- ICF アクセサ ----

/// VA 0x0076b3f0: オフセット 0x154 の i32 フィールドへ引数を書く。
pub fn set_i32_at_0x154_va0076b3f0(bytes: &mut [u8], value: i32) {
    write_i32_at(bytes, 0x154, value);
}

/// VA 0x0077b320: オフセット 0x140 の i32 フィールドを返す。
pub fn get_i32_at_0x140_va0077b320(bytes: &[u8]) -> i32 {
    read_i32_at(bytes, 0x140)
}

/// VA 0x00405e40: オフセット 0x6c のフィールドのアドレス（部分バイト列）を返す。
pub fn field_addr_at_0x6c_va00405e40(bytes: &[u8]) -> &[u8] {
    &bytes[0x6c..]
}

/// VA 0x00424320: オフセット 0x1a0 の i32 フィールドを返す。
pub fn get_i32_at_0x1a0_va00424320(bytes: &[u8]) -> i32 {
    read_i32_at(bytes, 0x1a0)
}

/// VA 0x00550740: オフセット 0x118 の u32 フィールドを返す。
pub fn get_u32_at_0x118_va00550740(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[0x118..0x11c].try_into().unwrap())
}

/// VA 0x0070c910: オフセット 0x194 の i32 フィールドを返す。
pub fn get_i32_at_0x194_va0070c910(bytes: &[u8]) -> i32 {
    read_i32_at(bytes, 0x194)
}

/// VA 0x0073b340: オフセット 0x18b の符号付きバイトを返す。
pub fn get_i8_at_0x18b_va0073b340(bytes: &[u8]) -> i8 {
    bytes[0x18b] as i8
}

/// VA 0x0073b3a0: オフセット 0x18c の符号なしバイトを返す。
pub fn get_u8_at_0x18c_va0073b3a0(bytes: &[u8]) -> u8 {
    bytes[0x18c]
}

/// VA 0x00ab6b20: オフセット 0x24 の f32 フィールドを返す。
pub fn get_f32_at_0x24_va00ab6b20(bytes: &[u8]) -> f32 {
    f32::from_le_bytes(bytes[0x24..0x28].try_into().unwrap())
}

/// VA 0x00bc8610: オフセット 0x154 の i32 フィールドを返す。
pub fn get_i32_at_0x154_va00bc8610(bytes: &[u8]) -> i32 {
    read_i32_at(bytes, 0x154)
}

// ---- 自由関数（グローバル seam） ----

/// VA 0x0076d7f0: グローバルポインタ（アドレス 0x0107a0d4）が指す
/// オブジェクトの +0x2 バイトへ 1 を書く。
pub fn set_flag_byte_at_2_on_global_object_va0076d7f0(pointed_object: &mut [u8]) {
    pointed_object[2] = 1;
}

/// VA 0x0076de80: グローバルポインタ（アドレス 0x0107a104）が指す
/// オブジェクトの +0x58c フラグへ false（0）を書く。
pub fn clear_flag_at_0x58c_on_global_object_va0076de80(pointed_object: &mut [u8]) {
    pointed_object[0x58c] = 0;
}

/// VA 0x007f8824: グローバル i32（アドレス 0x00f71430、初期値 -4）を返す。
pub fn read_global_i32_va007f8824(global_value: &i32) -> i32 {
    *global_value
}

/// VA 0x0083ec20: グローバル i32（アドレス 0x00f73164）へ引数を書く。
pub fn write_global_i32_va0083ec20(global_value: &mut i32, value: i32) {
    *global_value = value;
}

/// VA 0x0083ec30: グローバル i32（アドレス 0x00f73168）へ引数を書く。
pub fn write_global_i32_va0083ec30(global_value: &mut i32, value: i32) {
    *global_value = value;
}

/// VA 0x00840c30: グローバル i32（アドレス 0x0108f47c）を返す。
pub fn read_global_i32_va00840c30(global_value: &i32) -> i32 {
    *global_value
}

/// VA 0x0086a880: グローバル i32（アドレス 0x01090a4c）を返す。
pub fn read_global_i32_va0086a880(global_value: &i32) -> i32 {
    *global_value
}

/// VA 0x0076cc10: グローバル u8（アドレス 0x0107ba5b）を返す。
pub fn read_global_u8_va0076cc10(global_value: &u8) -> u8 {
    *global_value
}

/// VA 0x0089f4f0: グローバル u8（アドレス 0x01091cec）を返す。
pub fn read_global_u8_va0089f4f0(global_value: &u8) -> u8 {
    *global_value
}

/// VA 0x0076ceb0: グローバル u8（アドレス 0x0107ba65）へ引数を書く。
pub fn write_global_u8_va0076ceb0(global_value: &mut u8, value: u8) {
    *global_value = value;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf() -> Vec<u8> {
        vec![0u8; 0x800]
    }

    #[test]
    fn trace_set_and_get_offsets() {
        // 期待値は原典本体のトレースから先に定めた（0x154 書込み、0x140 読出し等）。
        let mut b = buf();
        set_i32_at_0x154_va0076b3f0(&mut b, -7);
        assert_eq!(read_i32_at(&b, 0x154), -7);
        assert_eq!(get_i32_at_0x154_va00bc8610(&b), -7);
        write_i32_at(&mut b, 0x140, 42);
        assert_eq!(get_i32_at_0x140_va0077b320(&b), 42);
        write_i32_at(&mut b, 0x1a0, 1001);
        assert_eq!(get_i32_at_0x1a0_va00424320(&b), 1001);
        write_i32_at(&mut b, 0x194, -3);
        assert_eq!(get_i32_at_0x194_va0070c910(&b), -3);
    }

    #[test]
    fn trace_typed_getters() {
        let mut b = buf();
        b[0x118..0x11c].copy_from_slice(&0xdead_beefu32.to_le_bytes());
        assert_eq!(get_u32_at_0x118_va00550740(&b), 0xdead_beef);
        b[0x18b] = 0xff;
        assert_eq!(get_i8_at_0x18b_va0073b340(&b), -1);
        b[0x18c] = 0x80;
        assert_eq!(get_u8_at_0x18c_va0073b3a0(&b), 0x80);
        b[0x24..0x28].copy_from_slice(&1.5f32.to_le_bytes());
        assert_eq!(get_f32_at_0x24_va00ab6b20(&b), 1.5);
        assert_eq!(field_addr_at_0x6c_va00405e40(&b).as_ptr(), unsafe {
            b.as_ptr().add(0x6c)
        });
    }

    #[test]
    fn trace_free_global_functions() {
        let mut obj = buf();
        set_flag_byte_at_2_on_global_object_va0076d7f0(&mut obj);
        assert_eq!(obj[2], 1);
        obj[0x58c] = 9;
        clear_flag_at_0x58c_on_global_object_va0076de80(&mut obj);
        assert_eq!(obj[0x58c], 0);
        assert_eq!(read_global_i32_va007f8824(&-4), -4);
        let mut g = 0i32;
        write_global_i32_va0083ec20(&mut g, 5);
        assert_eq!(g, 5);
        write_global_i32_va0083ec30(&mut g, 6);
        assert_eq!(g, 6);
        assert_eq!(read_global_i32_va00840c30(&11), 11);
        assert_eq!(read_global_i32_va0086a880(&12), 12);
        assert_eq!(read_global_u8_va0076cc10(&3), 3);
        assert_eq!(read_global_u8_va0089f4f0(&4), 4);
        let mut gu = 0u8;
        write_global_u8_va0076ceb0(&mut gu, 0xab);
        assert_eq!(gu, 0xab);
    }
}
