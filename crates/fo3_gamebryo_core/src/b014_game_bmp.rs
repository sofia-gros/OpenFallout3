//! B014 下書き: BMP 読み込み本体。
//!
//! 台帳トレースの読み込み順序（色表処理・余分読み飛ばし・行読み・RB 入替）を写す。

/// BMP 読み込みのバイトストリームシーム。
pub trait BmpStream {
    /// バッファぶん読み込む。
    fn read(&mut self, buf: &mut [u8]);
    /// 相対シークする。
    fn seek(&mut self, amount: i64);
}

/// BMP ヘッダ情報（ヘッダ解析シームの結果）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BmpHeader {
    /// 幅。
    pub width: u32,
    /// 高さ。
    pub height: u32,
    /// 形式。
    pub format: u32,
    /// 色数。
    pub color_count: usize,
    /// 画素あたりビット数。
    pub bpp: u32,
    /// データ開始オフセット。
    pub data_offset: i64,
    /// 上下反転するか。
    pub flip: bool,
}

/// BMP の形式定数群（元の大域名値に対応する入力）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BmpFormats {
    /// パレット形式。
    pub palette: u32,
    /// RB 入替形式その 1。
    pub swap_a: u32,
    /// RB 入替形式その 2。
    pub swap_b: u32,
}

/// 読み込み先の画素バッファ。
#[derive(Debug, Clone, PartialEq)]
pub struct BmpPixels {
    /// 幅。
    pub width: u32,
    /// 高さ。
    pub height: u32,
    /// 形式。
    pub format: u32,
    /// 画素ストライド（バイト）。
    pub stride: usize,
    /// 画素データ。
    pub pixels: Vec<u8>,
    /// パレット（設定された場合）。
    pub palette: Option<Vec<[u8; 4]>>,
}

/// BMP 読み込み本体。
///
/// ヘッダが取れなければ None。既存バッファの寸法と形式が合えば再利用。
/// パレット形式では色表を読み RB を入れ替えて不透明化し、
/// そうでなければ色表ぶんを読み飛ばす。データ開始までの余分を飛ばし、
/// 4bpp はニブル展開、それ以外は行単位（反転・詰め物処理つき）で読む。
/// 最後に該当形式なら各画素の RB を入れ替える。
pub fn read_bmp<S: BmpStream>(
    stream: &mut S,
    header: Option<BmpHeader>,
    existing: Option<BmpPixels>,
    formats: BmpFormats,
) -> Option<BmpPixels> {
    let header = header?;
    let mut dest = match existing {
        Some(e) if e.width == header.width && e.height == header.height && e.format == header.format => e,
        _ => BmpPixels {
            width: header.width,
            height: header.height,
            format: header.format,
            stride: 1,
            pixels: vec![0; (header.width * header.height) as usize],
            palette: None,
        },
    };
    if header.format == formats.palette {
        let mut colors = vec![[0u8; 4]; header.color_count];
        for color in colors.iter_mut() {
            stream.read(color);
        }
        for color in colors.iter_mut() {
            color.swap(0, 2);
            color[3] = 255;
        }
        dest.palette = Some(colors);
    } else {
        stream.seek((header.color_count * 4) as i64);
    }
    let extra = header.data_offset - 54 - (header.color_count * 4) as i64;
    if extra > 0 {
        stream.seek(extra);
    }
    let image_size = ((((header.width * header.bpp + 31) & !31) >> 3) * header.height) as usize;
    let row_size = dest.width as usize * dest.stride;
    if header.bpp == 4 {
        let packed_size = (header.width >> 1) + (header.width & 1);
        let padding = if packed_size & 3 != 0 { 4 - (packed_size & 3) } else { 0 };
        let mut input = vec![0u8; (packed_size + padding) as usize];
        for y in 0..header.height as usize {
            stream.read(&mut input);
            let row = if header.flip {
                (header.height as usize - 1 - y) * row_size
            } else {
                y * row_size
            };
            for x in 0..packed_size as usize {
                let byte = input[x];
                dest.pixels[row + x * 2] = byte >> 4;
                if row + x * 2 + 1 < dest.pixels.len() {
                    dest.pixels[row + x * 2 + 1] = byte & 15;
                }
            }
        }
    } else if header.flip {
        if row_size & 3 != 0 {
            let padding = 4 - (row_size & 3);
            let mut dummy = vec![0u8; padding];
            for y in 0..header.height as usize {
                let row = (header.height as usize - 1 - y) * row_size;
                stream.read(&mut dest.pixels[row..row + row_size]);
                stream.read(&mut dummy);
            }
        } else {
            for y in 0..header.height as usize {
                let row = (header.height as usize - 1 - y) * row_size;
                stream.read(&mut dest.pixels[row..row + row_size]);
            }
        }
    } else if row_size & 3 != 0 {
        let padding = 4 - (row_size & 3);
        let mut dummy = vec![0u8; padding];
        for y in 0..header.height as usize {
            let row = y * row_size;
            stream.read(&mut dest.pixels[row..row + row_size]);
            stream.read(&mut dummy);
        }
    } else {
        let n = image_size.min(dest.pixels.len());
        stream.read(&mut dest.pixels[..n]);
    }
    if header.format == formats.swap_a || header.format == formats.swap_b {
        let count = (header.width * header.height) as usize;
        let mut pixel = 0usize;
        for _ in 0..count {
            dest.pixels.swap(pixel, pixel + 2);
            pixel += dest.stride;
        }
    }
    Some(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bmp_palette_path() {
        struct Stream {
            data: Vec<u8>,
            pos: usize,
        }
        impl BmpStream for Stream {
            fn read(&mut self, buf: &mut [u8]) {
                buf.copy_from_slice(&self.data[self.pos..self.pos + buf.len()]);
                self.pos += buf.len();
            }
            fn seek(&mut self, amount: i64) {
                self.pos = (self.pos as i64 + amount) as usize;
            }
        }
        // 色表 1 色 (B=10,G=20,R=30,A=0) + 画素 2 バイト
        let mut stream = Stream { data: vec![10, 20, 30, 0, 1, 2, 0, 0], pos: 0 };
        let header = BmpHeader {
            width: 2, height: 1, format: 100, color_count: 1, bpp: 8,
            data_offset: 58, flip: false,
        };
        let out = read_bmp(&mut stream, Some(header), None, BmpFormats { palette: 100, swap_a: 200, swap_b: 201 }).unwrap();
        assert_eq!(out.palette.unwrap()[0], [30, 20, 10, 255]);
        assert_eq!(out.pixels, vec![1, 2]);
    }
}
