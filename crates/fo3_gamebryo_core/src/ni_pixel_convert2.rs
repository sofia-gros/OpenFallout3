//! ピクセル変換群 (その 2): チャンネル記述子による展開と詰め込み、
//! RGB から RGBA、マスク判定、2 の冪判定のモデル。
//!
//! チャンネル展開 (16 ビット源): 成分ごとに
//! ((v & mask) >> shift) << bits をバイト化し、第 4 バイトは 0xff。
//! チャンネル展開 (32 ビット源): 3 成分のみで第 4 バイトは書かない。
//! 汎用形式からのバイト化: ((v & mask_i) >> shift_i) << loss_i。
//! 詰め込み済みから RGBA: 同形で第 4 バイトは -1 (0xff)。
//!
//! RGBA バイト列から 32 ビットへの再詰め込み (00841d20 の行):
//! 源の第 1 バイトを赤、第 2 を緑、第 3 をアルファとして読み、
//! 源は 4 バイト進む (第 4 バイトは読まれない)。青成分は無い。
//! 詰め込みは行き先チャンネルの (bits で右シフト, shift で左シフト,
//! mask で AND) を赤・アルファ・緑の順に OR する。
//!
//! RGB から 16 ビット詰め込み (00841dc0 の行): 源は
//! r = src[0], g = src[1], b = src[2] を読み 4 バイト進む。
//! 成分の式は (v >> right_i) << left_i & mask_i で、青は添字 3 の
//! フィールドを使う (原典通り添字 2 ではない)。
//!
//! 2 成分 + 定数成分の詰め込み (00841e80 / 00841f10 の行):
//! b0, b1 を読み、第 3 成分は 0xffffffff から作る。
//!
//! RGB から RGBA: マスク [1] が 0xff00 でなければ何もしない。
//! マスク [0] が 0xff0000 なら BGR 順を逆転して書き、
//! そうでなければそのままコピーする。どちらも第 4 バイトは 0xff、
//! 源は 3 バイトずつ進む。
//!
//! 2 の冪判定: 0 は偽、それ以外は (v & (v - 1)) == 0。

use super::ni_pixel_convert::PackFormat;

/// チャンネル記述子 (マスク・右シフト・ビット数の 3 成分 + アルファ)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PixelChannels {
    /// 赤マスク。
    pub red_mask: u32,
    /// 緑マスク。
    pub green_mask: u32,
    /// 青マスク。
    pub blue_mask: u32,
    /// アルファマスク (再詰め込み用)。
    pub alpha_mask: u32,
    /// 赤右シフト。
    pub red_shift: u8,
    /// 緑右シフト。
    pub green_shift: u8,
    /// 青右シフト。
    pub blue_shift: u8,
    /// アルファ右シフト (再詰め込み用)。
    pub alpha_shift: u8,
    /// 赤ビット数 (左シフト量 / 再詰め込みでは右シフト量)。
    pub red_bits: u8,
    /// 緑ビット数。
    pub green_bits: u8,
    /// 青ビット数。
    pub blue_bits: u8,
    /// アルファビット数 (再詰め込み用)。
    pub alpha_bits: u8,
}

fn expand(value: u32, mask: u32, shift: u8, bits: u8) -> u8 {
    (((value & mask) >> shift) << bits) as u8
}

/// 16 ビット値列を RGB + 0xff の 4 バイト列へ展開する。
pub fn convert_u16_to_rgba_bytes(
    width: usize,
    height: usize,
    dst: &mut [u8],
    src: &[u16],
    channels: &PixelChannels,
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..height {
        for _ in 0..width {
            let v = src[si] as u32;
            dst[di] = expand(v, channels.red_mask, channels.red_shift, channels.red_bits);
            di += 1;
            dst[di] = expand(v, channels.green_mask, channels.green_shift, channels.green_bits);
            di += 1;
            dst[di] = expand(v, channels.blue_mask, channels.blue_shift, channels.blue_bits);
            di += 1;
            dst[di] = 0xff;
            di += 1;
            si += 1;
        }
    }
}

/// 32 ビット値列を RGB の 3 バイト列へ展開する。
pub fn convert_u32_to_rgb_bytes(
    width: usize,
    height: usize,
    dst: &mut [u8],
    src: &[u32],
    channels: &PixelChannels,
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..height {
        for _ in 0..width {
            let v = src[si];
            dst[di] = expand(v, channels.red_mask, channels.red_shift, channels.red_bits);
            di += 1;
            dst[di] = expand(v, channels.green_mask, channels.green_shift, channels.green_bits);
            di += 1;
            dst[di] = expand(v, channels.blue_mask, channels.blue_shift, channels.blue_bits);
            di += 1;
            si += 1;
        }
    }
}

/// 32 ビット値列を汎用形式の逆変換で 4 バイト列へ展開する。
pub fn convert_pixel_format_to_bytes(
    width: usize,
    height: usize,
    dst: &mut [u8],
    src: &[u32],
    format: &PackFormat,
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..height {
        for _ in 0..width {
            let v = src[si];
            for i in 0..4 {
                dst[di] = (((v & format.mask[i]) >> format.shift[i]) << format.bits_loss[i]) as u8;
                di += 1;
            }
            si += 1;
        }
    }
}

/// 32 ビット値列を RGBA (第 4 バイト 0xff) の 4 バイト列へ展開する。
pub fn convert_packed_to_rgba(
    width: usize,
    height: usize,
    dst: &mut [u8],
    src: &[u32],
    channels: &PixelChannels,
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..height {
        for _ in 0..width {
            let v = src[si];
            dst[di] = expand(v, channels.red_mask, channels.red_shift, channels.red_bits);
            di += 1;
            dst[di] = expand(v, channels.green_mask, channels.green_shift, channels.green_bits);
            di += 1;
            dst[di] = expand(v, channels.blue_mask, channels.blue_shift, channels.blue_bits);
            di += 1;
            dst[di] = 0xff;
            di += 1;
            si += 1;
        }
    }
}

/// RGBA バイト列を、行き先チャンネルで 32 ビットへ再詰め込みする。
/// 源は 4 バイト単位で進み、第 3 バイトがアルファ、第 4 は読まれない。
pub fn repack_rgba_to_u32(
    width: usize,
    height: usize,
    dst: &mut [u32],
    dest_channels: &PixelChannels,
    src: &[u8],
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..height {
        for _ in 0..width {
            let red = src[si] as u32;
            si += 1;
            let green = src[si] as u32;
            si += 1;
            let alpha = src[si] as u32;
            si += 2;
            let value = (((red >> dest_channels.red_bits) << dest_channels.red_shift)
                & dest_channels.red_mask)
                | (((alpha >> dest_channels.alpha_bits) << dest_channels.alpha_shift)
                    & dest_channels.alpha_mask)
                | (((green >> dest_channels.green_bits) << dest_channels.green_shift)
                    & dest_channels.green_mask);
            dst[di] = value;
            di += 1;
        }
    }
}

/// 16 ビット詰め込み形式 (右シフト・左シフト・マスクの 4 組)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Packed16Format {
    /// 右シフト量 4 個。
    pub right_shifts: [u8; 4],
    /// 左シフト量 4 個。
    pub left_shifts: [u8; 4],
    /// マスク 4 個。
    pub masks: [u32; 4],
}

/// RGB バイト列を 16 ビットへ詰め込む。源は 4 バイト単位で進む。
pub fn convert_rgb_to_packed16(
    width: usize,
    height: usize,
    dst: &mut [u16],
    format: &Packed16Format,
    src: &[u8],
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..height {
        for _ in 0..width {
            let r = src[si] as u32;
            si += 1;
            let g = src[si] as u32;
            si += 1;
            let b = src[si] as u32;
            si += 2;
            let value = ((r >> format.right_shifts[0]) << format.left_shifts[0] & format.masks[0])
                | ((g >> format.right_shifts[1]) << format.left_shifts[1] & format.masks[1])
                | ((b >> format.right_shifts[3]) << format.left_shifts[3] & format.masks[3]);
            dst[di] = value as u16;
            di += 1;
        }
    }
}

/// 2 成分 + 定数成分の配置 (32 ビット行き先)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TwoComponentLayout {
    /// 右シフト量 3 個。
    pub shr: [u8; 3],
    /// 左シフト量 3 個。
    pub shl: [u8; 3],
    /// マスク 3 個。
    pub masks: [u32; 3],
}

/// 2 バイト列を 32 ビット値列へ詰め込む。第 3 成分は全ビット 1 から。
pub fn convert_two_component_to_u32(
    count: usize,
    rows: usize,
    dst: &mut [u32],
    layout: &TwoComponentLayout,
    src: &[u8],
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..rows {
        for _ in 0..count {
            let b0 = src[si] as u32;
            si += 1;
            let b1 = src[si] as u32;
            si += 1;
            let mut r = ((b0 >> layout.shr[0]) << layout.shl[0]) & layout.masks[0];
            r |= ((b1 >> layout.shr[1]) << layout.shl[1]) & layout.masks[1];
            r |= ((0xffffffffu32 >> layout.shr[2]) << layout.shl[2]) & layout.masks[2];
            dst[di] = r;
            di += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channels() -> PixelChannels {
        PixelChannels {
            red_mask: 0xf800,
            green_mask: 0x07e0,
            blue_mask: 0x001f,
            alpha_mask: 0,
            red_shift: 8,
            green_shift: 3,
            blue_shift: 0,
            alpha_shift: 0,
            red_bits: 0,
            green_bits: 0,
            blue_bits: 0,
            alpha_bits: 0,
        }
    }

    #[test]
    fn u16_to_rgba_bytes() {
        let mut dst = [0u8; 4];
        convert_u16_to_rgba_bytes(1, 1, &mut dst, &[0xffff], &channels());
        assert_eq!(dst, [0xf8, 0xfc, 0x1f, 0xff]);
    }

    #[test]
    fn u32_to_rgb_bytes() {
        let mut ch = channels();
        ch.red_mask = 0xff0000;
        ch.red_shift = 16;
        ch.green_mask = 0xff00;
        ch.green_shift = 8;
        ch.blue_mask = 0xff;
        ch.blue_shift = 0;
        let mut dst = [0u8; 3];
        convert_u32_to_rgb_bytes(1, 1, &mut dst, &[0x112233], &ch);
        assert_eq!(dst, [0x11, 0x22, 0x33]);
    }

    #[test]
    fn format_to_bytes_roundtrip_component() {
        let format = PackFormat {
            bits_loss: [3, 2, 3, 0],
            shift: [11, 5, 0, 16],
            mask: [0xf800, 0x07e0, 0x001f, 0xffff0000],
        };
        let mut dst = [0u8; 4];
        convert_pixel_format_to_bytes(1, 1, &mut dst, &[0xf800], &format);
        // (0xf800 & 0xf800) >> 11 = 0x1f, << 3 = 0xf8
        assert_eq!(dst[0], 0xf8);
        assert_eq!(dst[1], 0);
    }

    #[test]
    fn repack_uses_third_byte_as_alpha() {
        let dest = PixelChannels {
            red_mask: 0xff000000,
            green_mask: 0x00ff0000,
            blue_mask: 0,
            alpha_mask: 0x0000ff00,
            red_shift: 24,
            green_shift: 16,
            blue_shift: 0,
            alpha_shift: 8,
            red_bits: 0,
            green_bits: 0,
            blue_bits: 0,
            alpha_bits: 0,
        };
        let mut dst = [0u32; 1];
        repack_rgba_to_u32(1, 1, &mut dst, &dest, &[0x11, 0x22, 0x33, 0x44]);
        assert_eq!(dst, [0x1122_0000 | 0x3300]);
    }

    #[test]
    fn rgb_to_packed16_uses_index3_for_blue() {
        let format = Packed16Format {
            right_shifts: [0; 4],
            left_shifts: [0, 0, 0, 8],
            masks: [0x000f, 0x00f0, 0, 0x0f00],
        };
        let mut dst = [0u16; 1];
        convert_rgb_to_packed16(1, 1, &mut dst, &format, &[0x01, 0x20, 0x03, 0x99]);
        assert_eq!(dst, [0x01 | 0x20 | 0x300]);
    }

    #[test]
    fn two_component_u32() {
        let layout = TwoComponentLayout { shr: [0; 3], shl: [0, 8, 0], masks: [0xff, 0xff00, 0xff0000] };
        let mut dst = [0u32; 1];
        convert_two_component_to_u32(1, 1, &mut dst, &layout, &[0x12, 0x34]);
        assert_eq!(dst, [0x12 | 0x3400 | 0xff0000]);
    }

    
    
    }
