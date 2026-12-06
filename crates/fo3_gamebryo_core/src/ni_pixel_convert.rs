//! ピクセル変換群 (その 1): 16 ビット化、RGB から汎用形式、
//! RGBA の詰め込み、特殊形式の並べ替え、汎用形式からの詰め込み、
//! ビット詰めの展開、16 ビットからバイト列への変換のモデル。
//!
//! 共通の読み方: 変換はすべて行 x 列の二重ループで源を先頭から
//! 順に読み、行き先へ順に書く。ストライド引数は原典でも
//! ループ計算に現れないため、モデルでは受け取らない。
//!
//! 16 ビット化: 3 バイト読み、
//! px = ((0xff >> s7) << s3) & m3 で初期化し、
//! ((b0 >> s4) << s0) & m0、((b2 >> s6) << s2) & m2、
//! ((b1 >> s5) << s1) & m1 を順に OR する (評価順も原典通り)。
//!
//! RGB から汎用形式: c_i = ((b_i >> loss_i) << shift_i) & mask_i、
//! 第 4 成分は源バイトではなく 0xff から作る。
//!
//! RGBA の詰め込み: 第 4 成分も源から読む以外は同形で、
//! 行き先は 16 ビット。
//!
//! 特殊形式の並べ替え (00841710 の行): 形式フラグが 0xff00 で
//! なければ何もしない。キー 0xff0000 では BGR の 3 バイトを
//! 逆順に書き源は 4 バイト進む。キー 0xff では 3 バイトを
//! そのまま書き源は 4 バイト進む。それ以外のキーは何もしない。
//!
//! ビット詰めの展開: 16 ビット値から 3 成分を
//! ((v & mask) >> rshift) << lshift で取り出してバイトにする。
//! 源ポインタは第 3 成分の読みで進む。
//!
//! 16 ビットからバイト列: 4 成分を
//! ((v & mask_i) >> right_i) << left_i でバイト化する。
//! 行ループは原典では行数をポインタ化した奇妙な形だが、
//! 繰り返し回数は行数と等しい。

/// 汎用ピクセル形式 (loss / shift / mask の 4 成分)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackFormat {
    /// 成分ごとのビット損失 (右シフト量)。
    pub bits_loss: [u8; 4],
    /// 成分ごとのシフト量。
    pub shift: [u8; 4],
    /// 成分ごとのマスク。
    pub mask: [u32; 4],
}

/// 1 成分を詰める: ((v >> loss) << shift) & mask。
fn pack(value: u32, format: &PackFormat, i: usize) -> u32 {
    ((value >> format.bits_loss[i]) << format.shift[i]) & format.mask[i]
}

/// 16 ビット化用の形式 (シフト 8 個とマスク 4 個)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConvertFormat16 {
    /// シフト量 8 個 (原典の m_shift0..m_shift7 順)。
    pub shifts: [u8; 8],
    /// マスク 4 個。
    pub masks: [u32; 4],
}

/// RGB 3 バイト列を 16 ビット値列へ変換する。
pub fn convert_pixels_to_16bit(
    width: usize,
    height: usize,
    dst: &mut [u16],
    format: &ConvertFormat16,
    src: &[u8],
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..height {
        for _ in 0..width {
            let b0 = src[si] as u32;
            si += 1;
            let b1 = src[si] as u32;
            si += 1;
            let b2 = src[si] as u32;
            si += 1;
            let s = &format.shifts;
            let m = &format.masks;
            let mut px: u32 = ((0xffu32 >> s[7]) << s[3]) & m[3];
            px |= ((b0 >> s[4]) << s[0]) & m[0];
            px |= ((b2 >> s[6]) << s[2]) & m[2];
            px |= ((b1 >> s[5]) << s[1]) & m[1];
            dst[di] = px as u16;
            di += 1;
        }
    }
}

/// RGB 3 バイト列を汎用形式の 32 ビット値列へ変換する。
pub fn convert_rgb_to_format(
    width: usize,
    height: usize,
    dst: &mut [u32],
    format: &PackFormat,
    src: &[u8],
) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..height {
        for _ in 0..width {
            let b0 = src[si] as u32;
            si += 1;
            let b1 = src[si] as u32;
            si += 1;
            let b2 = src[si] as u32;
            si += 1;
            let c0 = pack(b0, format, 0);
            let c1 = pack(b1, format, 1);
            let c2 = pack(b2, format, 2);
            let c3 = pack(0xff, format, 3);
            dst[di] = c0 | c1 | c2 | c3;
            di += 1;
        }
    }
}

/// RGBA 4 バイト列を汎用形式の 16 ビット値列へ変換する。
pub fn convert_rgba_to_packed16(
    width: usize,
    height: usize,
    dst: &mut [u16],
    format: &PackFormat,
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
            let blue = src[si] as u32;
            si += 1;
            let alpha = src[si] as u32;
            si += 1;
            let value =
                pack(red, format, 0) | pack(green, format, 1) | pack(blue, format, 2) | pack(alpha, format, 3);
            dst[di] = value as u16;
            di += 1;
        }
    }
}

/// 特殊形式情報 (フラグと頂点形式キー)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpecialFormatInfo {
    /// フラグ (0xff00 と比べられる)。
    pub flags: u32,
    /// 頂点形式キー。
    pub vertex_format: u32,
}

/// 特殊形式の並べ替え変換。該当キー以外では何もしない。
pub fn convert_special_format(
    width: usize,
    rows: usize,
    dst: &mut [u8],
    info: &SpecialFormatInfo,
    src: &[u8],
) {
    if info.flags != 0xff00 {
        return;
    }
    let key = info.vertex_format;
    let mut si = 0usize;
    let mut di = 0usize;
    if key == 0xff0000 {
        for _ in 0..rows {
            for _ in 0..width {
                dst[di] = src[si + 2];
                di += 1;
                dst[di] = src[si + 1];
                di += 1;
                dst[di] = src[si];
                di += 1;
                si += 4;
            }
        }
    } else if key == 0xff {
        for _ in 0..rows {
            for _ in 0..width {
                dst[di] = src[si];
                di += 1;
                si += 1;
                dst[di] = src[si];
                di += 1;
                si += 1;
                dst[di] = src[si];
                di += 1;
                si += 2;
            }
        }
    }
}

/// RGBA 4 バイト列を汎用形式の 32 ビット値列へ変換する。
pub fn convert_rgba_to_format32(
    width: usize,
    height: usize,
    dst: &mut [u32],
    format: &PackFormat,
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
            let blue = src[si] as u32;
            si += 1;
            let alpha = src[si] as u32;
            si += 1;
            dst[di] =
                pack(red, format, 0) | pack(green, format, 1) | pack(blue, format, 2) | pack(alpha, format, 3);
            di += 1;
        }
    }
}

/// ビット詰め配置 (展開用、3 成分)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BitPackLayout {
    /// 成分ごとのマスク。
    pub masks: [u16; 3],
    /// 成分ごとの右シフト。
    pub rshifts: [u8; 3],
    /// 成分ごとの左シフト。
    pub lshifts: [u8; 3],
}

/// 16 ビット値列を 3 バイト列へ展開する。
pub fn unpack_pixels(count: usize, rows: usize, dst: &mut [u8], src: &[u16], layout: &BitPackLayout) {
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..rows {
        for _ in 0..count {
            let v = src[si];
            dst[di] = (((v & layout.masks[0]) >> layout.rshifts[0]) << layout.lshifts[0]) as u8;
            di += 1;
            dst[di] = (((v & layout.masks[1]) >> layout.rshifts[1]) << layout.lshifts[1]) as u8;
            di += 1;
            dst[di] = (((v & layout.masks[2]) >> layout.rshifts[2]) << layout.lshifts[2]) as u8;
            di += 1;
            si += 1;
        }
    }
}

/// バイト化形式 (マスクと左右シフトの 4 成分)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ByteFormat {
    /// 成分ごとのマスク。
    pub masks: [u16; 4],
    /// 成分ごとの右シフト。
    pub shift_right: [u8; 4],
    /// 成分ごとの左シフト。
    pub shift_left: [u8; 4],
}

/// 16 ビット値列を 4 バイト列へ変換する。
pub fn convert_pixels_to_bytes(
    count: usize,
    rows: usize,
    dst: &mut [u8],
    src: &[u16],
    format: &ByteFormat,
) {
    if rows == 0 {
        return;
    }
    let mut si = 0usize;
    let mut di = 0usize;
    for _ in 0..rows {
        for _ in 0..count {
            let v = src[si];
            for i in 0..4 {
                dst[di] = (((v & format.masks[i]) >> format.shift_right[i]) << format.shift_left[i]) as u8;
                di += 1;
            }
            si += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RGBA565 風: loss [3,2,3,0], shift [11,5,0,0]... 第4成分は mask 0。
    fn format565() -> PackFormat {
        PackFormat {
            bits_loss: [3, 2, 3, 8],
            shift: [11, 5, 0, 0],
            mask: [0xf800, 0x07e0, 0x001f, 0],
        }
    }

    #[test]
    fn rgb_to_format_565() {
        // 白 (255,255,255): r=(255>>3)<<11 & 0xf800 = 0xf800
        // g=(255>>2)<<5 & 0x7e0 = 0x7e0, b=(255>>3) & 0x1f = 0x1f, a=0
        let mut dst = [0u32; 1];
        convert_rgb_to_format(1, 1, &mut dst, &format565(), &[255, 255, 255]);
        assert_eq!(dst, [0xf800 | 0x07e0 | 0x001f]);
        // 黒は 0
        let mut dst = [9u32; 1];
        convert_rgb_to_format(1, 1, &mut dst, &format565(), &[0, 0, 0]);
        assert_eq!(dst, [0]);
    }

    #[test]
    fn rgba_to_packed16_uses_alpha() {
        let format = PackFormat {
            bits_loss: [7, 7, 7, 7],
            shift: [3, 2, 1, 0],
            mask: [0b1000, 0b0100, 0b0010, 0b0001],
        };
        let mut dst = [0u16; 1];
        convert_rgba_to_packed16(1, 1, &mut dst, &format, &[255, 0, 255, 0]);
        assert_eq!(dst, [0b1010]);
    }

    #[test]
    fn to_16bit_identity_shifts() {
        // 全シフト 0、マスク: masks = [0x000f, 0x00f0, 0x0f00, 0xf000]
        // px = (0xff & 0xf000)=0 | (0x05 & 0x000f)=5 | (0x07 & 0x0f00)=0
        //      | (0x30 & 0x00f0)=0x30 -> 0x35
        let format = ConvertFormat16 {
            shifts: [0; 8],
            masks: [0x000f, 0x00f0, 0x0f00, 0xf000],
        };
        let mut dst = [0u16; 1];
        convert_pixels_to_16bit(1, 1, &mut dst, &format, &[0x05, 0x30, 0x07]);
        assert_eq!(dst, [0x35]);
    }

    #[test]
    fn special_format_swap() {
        let info = SpecialFormatInfo { flags: 0xff00, vertex_format: 0xff0000 };
        let mut dst = [0u8; 6];
        convert_special_format(2, 1, &mut dst, &info, &[1, 2, 3, 99, 4, 5, 6, 99]);
        assert_eq!(dst, [3, 2, 1, 6, 5, 4]);
    }

    #[test]
    fn special_format_straight() {
        let info = SpecialFormatInfo { flags: 0xff00, vertex_format: 0xff };
        let mut dst = [0u8; 3];
        convert_special_format(1, 1, &mut dst, &info, &[7, 8, 9, 10]);
        assert_eq!(dst, [7, 8, 9]);
    }

    #[test]
    fn special_format_wrong_flags_noop() {
        let info = SpecialFormatInfo { flags: 0, vertex_format: 0xff0000 };
        let mut dst = [5u8; 3];
        convert_special_format(1, 1, &mut dst, &info, &[1, 2, 3, 4]);
        assert_eq!(dst, [5, 5, 5]);
    }

    #[test]
    fn unpack_pixels_basic() {
        let layout = BitPackLayout { masks: [0xf800, 0x07e0, 0x001f], rshifts: [8, 3, 0], lshifts: [0; 3] };
        let mut dst = [0u8; 3];
        unpack_pixels(1, 1, &mut dst, &[0xffff], &layout);
        // (0xffff&0xf800)>>8 = 0xf8; (0xffff&0x7e0)>>3 = 0xfc; &0x1f = 0x1f
        assert_eq!(dst, [0xf8, 0xfc, 0x1f]);
    }

    #[test]
    fn to_bytes_basic() {
        let format = ByteFormat {
            masks: [0x8000, 0x4000, 0x2000, 0x1000],
            shift_right: [15, 14, 13, 12],
            shift_left: [7, 7, 7, 7],
        };
        let mut dst = [0u8; 4];
        convert_pixels_to_bytes(1, 1, &mut dst, &[0xf000], &format);
        assert_eq!(dst, [128, 128, 128, 128]);
        let mut dst = [0u8; 4];
        convert_pixels_to_bytes(1, 0, &mut dst, &[0xf000], &format);
        assert_eq!(dst, [0, 0, 0, 0]);
    }
}
