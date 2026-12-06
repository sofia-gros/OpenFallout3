//! 画像読み取り系の下書き（ピクセル変換と BMP ヘッダ解析）。

/// ピクセル読み取りの状態（ledger-G345:266）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PixelReadState {
    /// 出力容量（ピクセル数）。
    pub output_capacity: u32,
    /// 出力バッファ（RGBA）。
    pub output: Vec<u8>,
    /// 入力容量（バイト数）。
    pub input_capacity: u32,
    /// 入力バッファ。
    pub input: Vec<u8>,
}

/// ピクセル読み取り: 容量不足なら再確保し、ビット深度ごとに変換する。
/// `fill_input(stream_bytes)` が AdvancePosition 相当のシームで、
/// 必要バイト数を入力バッファへ読み込む。
pub fn read_pixels(
    state: &mut PixelReadState,
    pixel_count: u32,
    bits_per_pixel: u32,
    stream_bytes: &[u8],
) {
    if state.output_capacity < pixel_count {
        state.output_capacity = pixel_count;
        state.output = vec![0u8; pixel_count as usize * 4];
    }
    if state.input_capacity < pixel_count * 4 {
        state.input_capacity = pixel_count * 4;
        state.input = vec![0u8; state.input_capacity as usize];
    }
    let needed = match bits_per_pixel {
        8 => pixel_count as usize,
        15 | 16 => pixel_count as usize * 2,
        24 => pixel_count as usize * 3,
        32 => pixel_count as usize * 4,
        _ => 0,
    };
    state.input[..needed].copy_from_slice(&stream_bytes[..needed]);
    let input = &state.input;
    let out = &mut state.output;
    match bits_per_pixel {
        8 => {
            for i in 0..pixel_count as usize {
                let v = input[i];
                out[i * 4] = v;
                out[i * 4 + 1] = v;
                out[i * 4 + 2] = v;
                out[i * 4 + 3] = 255;
            }
        }
        15 | 16 => {
            for i in 0..pixel_count as usize {
                let in0 = input[i * 2];
                let in1 = input[i * 2 + 1];
                out[i * 4] = (in1 & 0xfc) << 1;
                out[i * 4 + 1] = ((in0 >> 2) & 0x38) + (in1 << 6);
                out[i * 4 + 2] = in0 << 3;
                out[i * 4 + 3] = 255;
            }
        }
        24 => {
            for i in 0..pixel_count as usize {
                out[i * 4 + 2] = input[i * 3];
                out[i * 4 + 1] = input[i * 3 + 1];
                out[i * 4] = input[i * 3 + 2];
                out[i * 4 + 3] = 255;
            }
        }
        32 => {
            for i in 0..pixel_count as usize {
                out[i * 4 + 2] = input[i * 4];
                out[i * 4 + 1] = input[i * 4 + 1];
                out[i * 4] = input[i * 4 + 2];
                out[i * 4 + 3] = input[i * 4 + 3];
            }
        }
        _ => {}
    }
}

/// BMP ヘッダ読み取りの入力シーム。
pub trait HeaderStream {
    /// 先頭へシークする。
    fn seek_start(&mut self);
    /// u32 を 1 つ読む。
    fn read_u32(&mut self) -> u32;
    /// i32 を 1 つ読む。
    fn read_i32(&mut self) -> i32;
    /// u16 を 1 つ読む。
    fn read_u16(&mut self) -> u16;
}

/// BMP ヘッダ解析結果（ledger-G345:267）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitmapHeader {
    /// 幅。
    pub width: u32,
    /// 高さ（絶対値）。
    pub height: u32,
    /// 書式トークン（深度で決まるシーム値）。
    pub format_token: u32,
    /// 出力フラグ（成功時 true）。
    pub flag: bool,
    /// ミップ数。
    pub mips: u32,
    /// 下から上か。
    pub bottom_up: bool,
}

/// BMP ヘッダを読む。書式トークン 3 種とエラー通知シームは引数で受ける。
/// 読み取り順: シーク、mips=1、署名 u16 (0x4d42) 検証、作業領域開始通知、
/// ファイルサイズ、予約 2 件、ピクセルオフセット、ヘッダサイズ、幅、
/// 高さ、プレーン数、深度、圧縮、サイズ、解像度 2 件、使用色数、サイズ。
/// ヘッダサイズ 4、未対応深度、圧縮 1/2 はエラー通知後に失敗する。
#[allow(clippy::too_many_arguments)]
pub fn read_bitmap_header<S: HeaderStream>(
    stream: &mut S,
    format_tokens: [u32; 3],
    mut begin_notify: impl FnMut(),
    mut end_notify: impl FnMut(),
) -> Option<BitmapHeader> {
    stream.seek_start();
    let mut result = BitmapHeader { mips: 1, ..Default::default() };
    let signature = stream.read_u16();
    if signature != 0x4d42 {
        return None;
    }
    begin_notify();
    let _file_size = stream.read_u32();
    let _reserved = stream.read_u16();
    let _reserved2 = stream.read_u16();
    let _pixel_offset = stream.read_u32();
    let header_size = stream.read_u32();
    let image_width = stream.read_i32();
    let image_height = stream.read_i32();
    let _planes = stream.read_u16();
    let bits_per_pixel = stream.read_u16();
    let compression = stream.read_u32();
    let _size = stream.read_u32();
    let _res = stream.read_i32();
    let _res2 = stream.read_i32();
    let mut colors_used = stream.read_u32();
    let _size2 = stream.read_u32();
    if header_size == 4 {
        end_notify();
        return None;
    }
    let format = match bits_per_pixel {
        4 | 8 => format_tokens[0],
        24 => format_tokens[1],
        32 => format_tokens[2],
        _ => {
            end_notify();
            return None;
        }
    };
    if compression == 2 || compression == 1 {
        end_notify();
        return None;
    }
    result.width = image_width as u32;
    result.bottom_up = image_height >= 0;
    result.height = if image_height > 0 {
        image_height as u32
    } else {
        image_height.unsigned_abs()
    };
    if colors_used == 0 && bits_per_pixel != 24 && bits_per_pixel != 32 {
        colors_used = 1u32 << bits_per_pixel;
    }
    let _ = colors_used;
    result.format_token = format;
    result.flag = true;
    end_notify();
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_8bit_gray() {
        let mut s = PixelReadState::default();
        read_pixels(&mut s, 2, 8, &[10, 200]);
        assert_eq!(s.output, vec![10, 10, 10, 255, 200, 200, 200, 255]);
        assert_eq!(s.output_capacity, 2);
        assert_eq!(s.input_capacity, 8);
    }

    #[test]
    fn pixels_24_swaps_channels() {
        let mut s = PixelReadState::default();
        read_pixels(&mut s, 1, 24, &[1, 2, 3]);
        assert_eq!(s.output, vec![3, 2, 1, 255]);
    }

    #[test]
    fn pixels_16_formula() {
        let mut s = PixelReadState::default();
        read_pixels(&mut s, 1, 16, &[0xff, 0xff]);
        // (0xfc << 1) の u8 切り捨て = 248、((0xff>>2)&0x38)+(0xff<<6) = 56+192 = 248
        assert_eq!(s.output, vec![248, 248, 248, 255]);
    }

    struct ScriptStream {
        u16s: std::collections::VecDeque<u16>,
        u32s: std::collections::VecDeque<u32>,
        i32s: std::collections::VecDeque<i32>,
        sought: bool,
    }
    impl HeaderStream for ScriptStream {
        fn seek_start(&mut self) {
            self.sought = true;
        }
        fn read_u32(&mut self) -> u32 {
            self.u32s.pop_front().unwrap()
        }
        fn read_i32(&mut self) -> i32 {
            self.i32s.pop_front().unwrap()
        }
        fn read_u16(&mut self) -> u16 {
            self.u16s.pop_front().unwrap()
        }
    }

    fn script(bpp: u16, compression: u32, height: i32) -> ScriptStream {
        // u16: signature, reserved x2, planes, bpp
        // u32: filesize, offset, headersize, compression, size, colors, size2
        // i32: width, height, res, res2 -- 読む順に並べる
        ScriptStream {
            u16s: vec![0x4d42, 0, 0, 1, bpp].into(),
            u32s: vec![100, 54, 40, compression, 0, 0, 0].into(),
            i32s: vec![64, height, 2835, 2835].into(),
            sought: false,
        }
    }

    #[test]
    fn bmp_header_ok() {
        let mut s = script(24, 0, -32);
        let notes = std::cell::Cell::new(0);
        let r = read_bitmap_header(&mut s, [11, 22, 33], || notes.set(notes.get() + 1), || notes.set(notes.get() + 10)).unwrap();
        assert!(s.sought);
        assert_eq!(r.width, 64);
        assert_eq!(r.height, 32);
        assert!(!r.bottom_up);
        assert_eq!(r.format_token, 22);
        assert_eq!(r.mips, 1);
        assert_eq!(notes.get(), 11);
    }

    #[test]
    fn bmp_header_bad_compression() {
        let mut s = script(24, 1, 32);
        assert!(read_bitmap_header(&mut s, [11, 22, 33], || {}, || {}).is_none());
    }
}
