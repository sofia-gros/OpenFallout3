//! ピクセル変換群 (その 3): 2 成分 + 定数成分の 16 ビット詰め込み、
//! RGB から RGBA、2 の冪判定のモデル。
//!
//! 2 成分 + 定数成分: b0, b1 を読み、第 3 成分は 0xffffffff から作る。
//! 成分式は原典のフィールド順そのまま。
//!
//! RGB から RGBA: マスク [1] が 0xff00 でなければ何もしない。
//! マスク [0] が 0xff0000 なら BGR 順を逆転して書き、
//! そうでなければそのままコピーする。どちらも第 4 バイトは 0xff、
//! 源は 3 バイトずつ進む。
//!
//! 2 の冪判定: 0 は偽、それ以外は (v & (v - 1)) == 0。

/// 2 成分 + 定数成分の配置 (16 ビット行き先)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BitPackDesc {
    /// 第 1 成分のマスク。
    pub mask0: u32,
    /// 第 2 成分のマスク。
    pub mask1: u32,
    /// 定数成分のマスク。
    pub mask2: u32,
    /// b0 の右シフト。
    pub shift_b0: u8,
    /// b0 の左シフト。
    pub shift_b0_out: u8,
    /// b1 の右シフト。
    pub shift_b1: u8,
    /// b1 の左シフト。
    pub shift_b1_out: u8,
    /// 定数成分の右シフト。
    pub shift_const: u8,
    /// 定数成分の左シフト。
    pub shift_const_out: u8,
}

/// 2 バイト列を 16 ビット値列へ詰め込む。第 3 成分は全ビット 1 から。
pub fn convert_two_component_to_u16(
    count: usize,
    rows: usize,
    dst: &mut [u16],
    desc: &BitPackDesc,
    src: &[u8],
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..rows {
        for _ in 0..count {
            let b0 = src[si];
            si += 1;
            let b1 = src[si];
            si += 1;
            let comp1 = (((b0 as u32 >> desc.shift_b0) << desc.shift_b0_out) & desc.mask0) as u16;
            let comp2 = (((b1 as u32 >> desc.shift_b1) << desc.shift_b1_out) & desc.mask1) as u16;
            let comp3 =
                (((0xffffffffu32 >> desc.shift_const) << desc.shift_const_out) & desc.mask2) as u16;
            dst[di] = comp1 | comp2 | comp3;
            di += 1;
        }
    }
}

/// RGB 3 バイト列を RGBA 4 バイト列へ変換する。
pub fn convert_rgb_to_rgba(width: usize, height: usize, dst: &mut [u8], src: &[u8], mask: &[u32; 2]) {
    if mask[1] == 0xff00 {
        let mut si = 0usize;
        let mut di = 0usize;
        if mask[0] == 0xff0000 {
            for _ in 0..height {
                for _ in 0..width {
                    dst[di] = src[si + 2];
                    di += 1;
                    dst[di] = src[si + 1];
                    di += 1;
                    dst[di] = src[si];
                    di += 1;
                    dst[di] = 0xff;
                    di += 1;
                    si += 3;
                }
            }
        } else {
            for _ in 0..height {
                for _ in 0..width {
                    dst[di] = src[si];
                    di += 1;
                    si += 1;
                    dst[di] = src[si];
                    di += 1;
                    si += 1;
                    dst[di] = src[si];
                    di += 1;
                    si += 1;
                    dst[di] = 0xff;
                    di += 1;
                }
            }
        }
    }
}

/// 2 の冪かどうか。
pub fn is_power_of_two(value: i32) -> bool {
    if value == 0 {
        return false;
    }
    (value & value.wrapping_sub(1)) == 0
}


#[cfg(test)]
mod tests {
    use super::*;
#[test]
    fn two_component_u16() {
        let desc = BitPackDesc {
            mask0: 0xff,
            mask1: 0xff00,
            mask2: 0xff0000,
            shift_b0: 0,
            shift_b0_out: 0,
            shift_b1: 0,
            shift_b1_out: 8,
            shift_const: 0,
            shift_const_out: 16,
        };
        let mut dst = [0u16; 1];
        // 定数成分は 0xffff0000 & 0xff0000 = 0xff0000 -> u16 では 0
        convert_two_component_to_u16(1, 1, &mut dst, &desc, &[0x12, 0x34]);
        assert_eq!(dst, [0x3412]);
    }

#[test]
    fn rgb_to_rgba_swap_and_straight() {
        let mut dst = [0u8; 4];
        convert_rgb_to_rgba(1, 1, &mut dst, &[1, 2, 3], &[0xff0000, 0xff00]);
        assert_eq!(dst, [3, 2, 1, 0xff]);
        let mut dst = [0u8; 4];
        convert_rgb_to_rgba(1, 1, &mut dst, &[1, 2, 3], &[0, 0xff00]);
        assert_eq!(dst, [1, 2, 3, 0xff]);
        // マスク不一致では何もしない
        let mut dst = [9u8; 4];
        convert_rgb_to_rgba(1, 1, &mut dst, &[1, 2, 3], &[0, 0]);
        assert_eq!(dst, [9, 9, 9, 9]);
    }

#[test]
    fn power_of_two() {
        assert!(!is_power_of_two(0));
        assert!(is_power_of_two(1));
        assert!(is_power_of_two(1024));
        assert!(!is_power_of_two(1023));
        assert!(!is_power_of_two(3));
    }

}
