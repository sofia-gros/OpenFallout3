//! IDENT146 解禁行の下書き B（定数返し・恒等・変換・転送・アドレス返し）。
//!
//! 根拠: 原典の各 VA におけるバイト検証済み本体（再確認台帳 classified.json）。
//! 転送先・構築関数は VA で同定済みの seam として表す。

/// VA 0x008d40b0: 引数構造体の +0xc の u16 ワードへ 0x40 を OR する。
/// （原典バイト列 `or word ptr [eax+0xc], 0x40` が正であり、除算ではない。）
pub fn or_flag_word_at_0x0c_va008d40b0(bytes: &mut [u8]) {
    let word = u16::from_le_bytes(bytes[0x0c..0x0e].try_into().unwrap());
    bytes[0x0c..0x0e].copy_from_slice(&(word | 0x40).to_le_bytes());
}

/// VA 0x008e8b00: 定数 96 を返す。
pub fn const_96_va008e8b00() -> i32 {
    96
}

/// VA 0x009479b0: 定数 0x14（20）を返す。
pub fn const_20_va009479b0() -> i32 {
    0x14
}

/// VA 0x007527c0 の転送先（VA 0x006f8d60 のメソッド）の seam。
pub trait ForwardTargetVa007527c0 {
    /// 転送先メソッド（引数なし、戻り値なし）。
    fn forwarded_method_va006f8d60(&mut self);
}

/// VA 0x007527c0: 引数オブジェクトの転送先メソッドを 1 回呼ぶだけの転送。
pub fn forward_to_method_va007527c0<T: ForwardTargetVa007527c0>(target: &mut T) {
    target.forwarded_method_va006f8d60();
}

/// VA 0x0078bd10: グローバル f32（アドレス 0x0107c04c）を返す。
pub fn read_global_f32_va0078bd10(global_value: &f32) -> f32 {
    *global_value
}

/// VA 0x007f3a90: 引数をそのまま転送先（VA 0x007f3a50）へ 1 回渡すサンク。
pub fn thunk_to_va007f3a50(p: *mut core::ffi::c_void, callee: impl FnOnce(*mut core::ffi::c_void)) {
    callee(p);
}

/// VA 0x007961c0: 引数を無視して常に true を返す。
pub fn const_true_va007961c0(_a: u32, _b: u32) -> bool {
    true
}

/// VA 0x0046c650: 定数 0x18（24）を返す。
pub fn const_24_va0046c650() -> i32 {
    0x18
}

/// VA 0x006c0eb0: 定数 3（符号付きバイト）を返す。
pub fn const_3_va006c0eb0() -> i8 {
    3
}

/// VA 0x0072a410: 引数を無視して定数 5（u16）を返す。
pub fn const_5_u16_va0072a410(_arg: i32) -> u16 {
    5
}

/// VA 0x00423bd0: 定数 28（i16）を返す。
pub fn const_28_i16_va00423bd0() -> i16 {
    28
}

/// VA 0x0054b780: u8 引数を u32 へゼロ拡張してそのまま返す恒等変換。
pub fn widen_u8_identity_va0054b780(value: u8) -> u32 {
    value as u32
}

/// VA 0x00581a50: f32 引数をそのまま返す恒等関数。
pub fn identity_f32_va00581a50(p0: f32) -> f32 {
    p0
}

/// VA 0x00582630: 第 2 引数を f32 へ変換して返す（第 1 引数は使わない）。
pub fn second_arg_as_f32_va00582630(_p0: i32, p1: i32) -> f32 {
    p1 as f32
}

/// VA 0x006f50b0: 第 2 引数（f32）をそのまま返す（他の引数は使わない）。
pub fn passthrough_second_f32_va006f50b0(_a: i32, b: f32, _c: i32) -> f32 {
    b
}

/// VA 0x008491f0 が格納する平方根ルックアップ表へのポインタ seam 型。
pub type SqrtLutPtr = *mut core::ffi::c_void;

/// VA 0x008491f0: 構築関数を 1 回呼び、その戻り値をグローバル
/// （アドレス 0x011f4aa8）へ格納する。評価順序は「呼び出し→格納」。
pub fn store_built_sqrt_lut_va008491f0(slot: &mut SqrtLutPtr, build: impl FnOnce() -> SqrtLutPtr) {
    *slot = build();
}

/// VA 0x00901e10 が返す対象の不透明グローバル（アドレス 0x012683f4）の seam 型。
#[derive(Debug, Default)]
pub struct CpuOpaqueGlobal {
    /// 不透明な内容（原典でも中身は本行の計算に現れない）。
    pub raw: [u8; 4],
}

/// VA 0x00901e10: 不透明グローバルのアドレス（参照）を返す。
pub fn addr_of_cpu_opaque_global_va00901e10(global: &CpuOpaqueGlobal) -> &CpuOpaqueGlobal {
    global
}

/// VA 0x0093e470: グローバル i32（アドレス 0x012685e0）のアドレス（参照）を返す。
pub fn addr_of_global_i32_va0093e470(global: &i32) -> &i32 {
    global
}

/// VA 0x0085e200: オフセット 0x50 の u16 フィールドを返す。
pub fn get_u16_at_0x50_va0085e200(bytes: &[u8]) -> u16 {
    u16::from_le_bytes(bytes[0x50..0x52].try_into().unwrap())
}

/// VA 0x0094df00: 定数 64 を返す。
pub fn const_64_va0094df00() -> i32 {
    64
}

/// VA 0x009509e0: 定数 0x20（32）を返す。
pub fn const_32_va009509e0() -> i32 {
    0x20
}

/// VA 0x008e90c0: 定数 28 を返す。
pub fn const_28_va008e90c0() -> i32 {
    28
}

/// VA 0x00887da0: 定数 0 を返す。
pub fn const_0_va00887da0() -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn trace_or_flag_word() {
        // 期待値: 0x0001 | 0x40 = 0x0041（原典の OR トレース）。
        let mut b = vec![0u8; 16];
        b[0x0c..0x0e].copy_from_slice(&1u16.to_le_bytes());
        or_flag_word_at_0x0c_va008d40b0(&mut b);
        assert_eq!(u16::from_le_bytes(b[0x0c..0x0e].try_into().unwrap()), 0x41);
    }

    #[test]
    fn trace_constants() {
        assert_eq!(const_96_va008e8b00(), 96);
        assert_eq!(const_20_va009479b0(), 20);
        assert!(const_true_va007961c0(1, 2));
        assert_eq!(const_24_va0046c650(), 24);
        assert_eq!(const_3_va006c0eb0(), 3);
        assert_eq!(const_5_u16_va0072a410(99), 5);
        assert_eq!(const_28_i16_va00423bd0(), 28);
        assert_eq!(const_64_va0094df00(), 64);
        assert_eq!(const_32_va009509e0(), 32);
        assert_eq!(const_28_va008e90c0(), 28);
        assert_eq!(const_0_va00887da0(), 0);
    }

    #[test]
    fn trace_identity_and_forwarding() {
        assert_eq!(widen_u8_identity_va0054b780(0xff), 255);
        assert_eq!(identity_f32_va00581a50(-2.5), -2.5);
        assert_eq!(second_arg_as_f32_va00582630(7, -3), -3.0);
        assert_eq!(passthrough_second_f32_va006f50b0(1, 4.25, 2), 4.25);
        assert_eq!(read_global_f32_va0078bd10(&0.5), 0.5);

        struct Counter(u32);
        impl ForwardTargetVa007527c0 for Counter {
            fn forwarded_method_va006f8d60(&mut self) {
                self.0 += 1;
            }
        }
        let mut c = Counter(0);
        forward_to_method_va007527c0(&mut c);
        assert_eq!(c.0, 1);

        let seen = Cell::new(0usize);
        thunk_to_va007f3a50(std::ptr::null_mut(), |p| {
            seen.set(p as usize + 1);
        });
        assert_eq!(seen.get(), 1);
    }

    #[test]
    fn trace_sqrt_lut_and_addresses() {
        let mut slot: SqrtLutPtr = std::ptr::null_mut();
        let marker = 0x1234usize as SqrtLutPtr;
        store_built_sqrt_lut_va008491f0(&mut slot, || marker);
        assert_eq!(slot, marker);
        let g = CpuOpaqueGlobal::default();
        assert!(std::ptr::eq(addr_of_cpu_opaque_global_va00901e10(&g), &g));
        let gi = 77i32;
        assert!(std::ptr::eq(addr_of_global_i32_va0093e470(&gi), &gi));
        let mut b = vec![0u8; 0x60];
        b[0x50..0x52].copy_from_slice(&0xbeefu16.to_le_bytes());
        assert_eq!(get_u16_at_0x50_va0085e200(&b), 0xbeef);
    }
}
