//! テクスチャ・データ復号系の下書き（DXT 系ブロック復号と RLE）。

/// ペアテーブル復号（ledger-G345:258）:
/// 8 回、入力 1 バイトからテーブルの (第 1, 第 2) を出力へ順に書く。
/// 出力は u32 単位で進むが書き込みはバイト単位（トレースの
/// バイトポインタ進行を、バイト列としてモデル化する）。
pub fn decode_pairs(input: &[u8], table: &[(u8, u8); 256], output: &mut [u8]) {
    let mut out = 0usize;
    for i in 0..8 {
        let (first, second) = table[input[i] as usize];
        output[out] = first;
        out += 4;
        output[out] = second;
        out += 4;
    }
}

/// アルファブロック復号（ledger-G345:259）:
/// 先頭 2 バイトで 8 段のアルファ表を作り（大小で分岐）、
/// 続く 6 バイトを 3 ビットずつ 16 個取り出して stride 4 で書く。
pub fn decode_alpha_block(cursor: &[u8], output: &mut [u8]) {
    let mut alpha = [0u8; 8];
    let first = cursor[0];
    let second = cursor[1];
    alpha[0] = first;
    alpha[1] = second;
    if first > second {
        alpha[2] = ((6 * first as u32 + second as u32) / 7) as u8;
        alpha[3] = ((5 * first as u32 + 2 * second as u32) / 7) as u8;
        alpha[4] = ((4 * first as u32 + 3 * second as u32) / 7) as u8;
        alpha[5] = ((3 * first as u32 + 4 * second as u32) / 7) as u8;
        alpha[6] = ((2 * first as u32 + 5 * second as u32) / 7) as u8;
        alpha[7] = ((first as u32 + 6 * second as u32) / 7) as u8;
    } else {
        alpha[2] = ((4 * first as u32 + second as u32) / 5) as u8;
        alpha[3] = ((3 * first as u32 + 2 * second as u32) / 5) as u8;
        alpha[4] = ((2 * first as u32 + 3 * second as u32) / 5) as u8;
        alpha[5] = ((first as u32 + 4 * second as u32) / 5) as u8;
        alpha[6] = 0;
        alpha[7] = 255;
    }
    let mut c = 2usize;
    let mut out = 0usize;
    for _group in 0..2 {
        let idx = [
            cursor[c] & 7,
            (cursor[c] >> 3) & 7,
            (cursor[c] >> 6) + ((cursor[c + 1] & 1) << 2),
            (cursor[c + 1] >> 1) & 7,
            (cursor[c + 1] >> 4) & 7,
            (cursor[c + 1] >> 7) + ((cursor[c + 2] & 3) << 1),
            (cursor[c + 2] >> 2) & 7,
            cursor[c + 2] >> 5,
        ];
        for k in idx {
            output[out] = alpha[k as usize];
            out += 4;
        }
        c += 3;
    }
}

/// 565 色の展開ヘルパ: (r, g, b) を 8 ビット域へ広げる。
fn expand565(word: u16) -> [u8; 3] {
    [
        ((word >> 8) & 0xf8) as u8,
        ((word >> 3) & 0xfe) as u8,
        (word << 3) as u8,
    ]
}

/// ブロック色復号（ledger-G345:260）:
/// 2 ワードから 4 色を作り（3,4 色目は 2:1 と 1:2 の混合）、
/// 4 行 × 4 列の 2 ビット添字で出力へ RGB を書き、4 バイト進める。
pub fn decode_block_colors(words: [u16; 2], index_bytes: &[u8], output: &mut [u8]) {
    let c0 = expand565(words[0]);
    let c1 = expand565(words[1]);
    let mut colors = [[0u8; 3]; 4];
    colors[0] = c0;
    colors[1] = c1;
    for ch in 0..3 {
        colors[2][ch] = ((2u32 * c0[ch] as u32 + c1[ch] as u32) / 3) as u8;
        colors[3][ch] = ((c0[ch] as u32 + 2u32 * c1[ch] as u32) / 3) as u8;
    }
    let mut out = 0usize;
    for row in 0..4 {
        let mut indices = index_bytes[row];
        for _col in 0..4 {
            let color = colors[(indices & 3) as usize];
            output[out] = color[0];
            output[out + 1] = color[1];
            output[out + 2] = color[2];
            out += 4;
            indices >>= 2;
        }
    }
}

/// パレットブロック復号（ledger-G345:261）:
/// 16 バイトパレットを作り（color0>color1 で混合式と末尾アルファが分岐）、
/// 4 行 × 4 列の 2 ビット添字で RGBA を書く。
/// 入力は先頭 2 ワードの後に 4 バイトの添字が続く。
pub fn decode_palette_block(input: &[u8], dest: &mut [u8]) {
    let color0 = u16::from_le_bytes([input[0], input[1]]);
    let color1 = u16::from_le_bytes([input[2], input[3]]);
    let mut palette = [0u8; 16];
    let green0 = ((color0 >> 3) & 0xfe) as u8;
    palette[0] = ((color0 >> 8) & 0xf8) as u8;
    palette[2] = (color0 << 3) as u8;
    palette[4] = ((color1 >> 8) & 0xf8) as u8;
    palette[5] = ((color1 >> 3) & 0xfe) as u8;
    palette[1] = green0;
    palette[3] = 0xff;
    palette[6] = (color1 << 3) as u8;
    palette[7] = 0xff;
    palette[11] = 0xff;
    if color0 > color1 {
        let red0 = palette[0];
        let red1 = palette[4];
        palette[8] = ((red1 as u32 + red0 as u32 * 2) / 3) as u8;
        palette[9] = ((palette[5] as u32 + green0 as u32 * 2) / 3) as u8;
        palette[10] = ((palette[6] as u32 + palette[2] as u32 * 2) / 3) as u8;
        palette[12] = ((red0 as u32 + red1 as u32 * 2) / 3) as u8;
        palette[13] = ((green0 as u32 + palette[5] as u32 * 2) / 3) as u8;
        palette[14] = ((palette[2] as u32 + palette[6] as u32 * 2) / 3) as u8;
        palette[15] = 0xff;
    } else {
        palette[8] = ((palette[0] as u32 + palette[4] as u32) / 2) as u8;
        palette[9] = ((palette[1] as u32 + palette[5] as u32) / 2) as u8;
        palette[10] = ((palette[2] as u32 + palette[6] as u32) / 2) as u8;
        palette[12] = palette[8];
        palette[13] = palette[9];
        palette[14] = palette[10];
        palette[15] = 0;
    }
    let mut out = 0usize;
    for row in 0..4 {
        let mut b = input[4 + row];
        for _k in 0..4 {
            let base = (b & 3) as usize * 4;
            dest[out] = palette[base];
            dest[out + 1] = palette[base + 1];
            dest[out + 2] = palette[base + 2];
            dest[out + 3] = palette[base + 3];
            out += 4;
            b >>= 2;
        }
    }
}

/// 展開テーブル構築（ledger-G345:262）:
/// 256 エントリについて低ニブルと高ニブルを `nibble / d_max * 255.0` で
/// 変換する。`d_max` はランタイム初期化値（名前つきシーム）。
pub fn build_nibble_table(d_max: f64) -> [(u8, u8); 256] {
    let mut table = [(0u8, 0u8); 256];
    for (i, entry) in table.iter_mut().enumerate() {
        let i = i as u32;
        entry.0 = ((i & 0xf) as f64 / d_max * 255.0) as u8;
        entry.1 = (((i >> 4) & 0xf) as f64 / d_max * 255.0) as u8;
    }
    table
}

/// テーブル経由ブロック複製（ledger-G345:263）:
/// 任意手続きシーム 2 件を順に呼び、`count` 回、行サイズ `a2*4` を
/// 複製シームでコピーしながら dst を stride、src を 16 ずつ進める。
pub fn decode_via_table(
    dst: &mut [u8],
    dst_stride: usize,
    a2: u32,
    count: u32,
    has_first_proc: bool,
    mut first_proc: impl FnMut(&mut [u8]),
    mut second_proc: impl FnMut(&mut [u8]),
    mut copy_block: impl FnMut(&[u8], &mut [u8]),
) {
    let mut scratch = [0u8; 64];
    if has_first_proc {
        first_proc(&mut scratch);
    }
    second_proc(&mut scratch);
    let size = (a2 * 4) as usize;
    if count > 0 {
        let mut n = count;
        let mut dst_off = 0usize;
        let mut src_off = 0usize;
        loop {
            let src_start = src_off % 64;
            let src_end = (src_start + size).min(64);
            copy_block(&scratch[src_start..src_end], &mut dst[dst_off..dst_off + size]);
            dst_off += dst_stride;
            src_off += 0x10;
            n -= 1;
            if n == 0 {
                break;
            }
        }
    }
}

/// バイト復号（ledger-G345:264）: `count >> 1` 回、`*src - bias` を書く。
pub fn decode_bytes(src: &[u8], dst: &mut [u8], count: usize, bias: u8) {
    for i in 0..(count >> 1) {
        dst[i] = src[i].wrapping_sub(bias);
    }
}

/// RLE 復号の入力ストリームシーム。
pub trait ByteStream {
    /// 指定バイト数を読む。
    fn read(&mut self, buf: &mut [u8]);
}

/// RLE 復号（ledger-G345:265）:
/// パケットヘッダの最上位ビットで繰り返し/連続を切り替え、
/// run は繰り返し時 header-127、連続時 header+1。残量で n を切り、
/// 繰り返し時は保持値を stride ずつ複製、連続時はストリームから読む。
pub fn decode_rle<S: ByteStream>(
    stream: &mut S,
    dest: &mut [u8],
    count: usize,
    stride: usize,
) {
    let mut i = 0usize;
    let mut run = 0usize;
    let mut repeat = false;
    let mut value0 = vec![0u8; stride];
    let mut dest_off = 0usize;
    while i < count {
        if run == 0 {
            let mut header = [0u8; 1];
            stream.read(&mut header);
            let header = header[0];
            repeat = header & 128 != 0;
            if header & 128 != 0 {
                run = header as usize - 127;
                repeat = true;
                stream.read(&mut value0);
            } else {
                repeat = false;
                run = header as usize + 1;
            }
        }
        let mut n = count - i;
        if run < n {
            n = run;
        }
        if repeat {
            for _ in 0..n {
                dest[dest_off..dest_off + stride].copy_from_slice(&value0);
                dest_off += stride;
            }
        } else {
            let bytes = stride * n;
            stream.read(&mut dest[dest_off..dest_off + bytes]);
            dest_off += bytes;
        }
        run -= n;
        i += n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_greater_branch() {
        // first=255, second=0: 表は (6f)/7 系
        let mut input = [0u8; 8];
        input[0] = 255;
        input[1] = 0;
        let mut out = [0u8; 64];
        decode_alpha_block(&input, &mut out);
        assert_eq!(out[0], 255);
        // 2 番目のグループ先頭も同じ添字 0
        assert_eq!(out[32], 255);
    }

    #[test]
    fn alpha_equal_branch_uses_five() {
        let mut input = [0u8; 8];
        input[0] = 100;
        input[1] = 100;
        input[2] = 0b00_010_010;
        let mut out = [0u8; 64];
        decode_alpha_block(&input, &mut out);
        assert_eq!(out[0], 100);
        // 添字 2 の値は (4*100+100)/5 = 100
        assert_eq!(out[4], 100);
    }

    #[test]
    fn block_colors_white_black() {
        // 0xffff = (248, 254, 248 相当ではなく展開値), 0x0000 = (0,0,0)
        let mut out = [0u8; 64];
        decode_block_colors([0xffff, 0x0000], &[0, 0, 0, 0], &mut out);
        assert_eq!(&out[0..3], &[248, 254, 248]);
        let mut out2 = [0u8; 64];
        decode_block_colors([0xffff, 0x0000], &[0xe4, 0, 0, 0], &mut out2);
        // 添字列 0,1,2,3: 色2 = (2*c0 + c1)/3
        assert_eq!(&out2[8..11], &[165, 169, 165]);
    }

    #[test]
    fn palette_equal_colors() {
        // color0 == color1 (黒): 平均分岐、末尾アルファ 0
        let input = [0u8, 0, 0, 0, 0b10_10_10_10, 0, 0, 0];
        let mut dest = [0u8; 64];
        decode_palette_block(&input, &mut dest);
        // 添字 2 のエントリは palette[8..12]、アルファは分岐前に置かれた 0xff
        assert_eq!(&dest[0..4], &[0, 0, 0, 255]);
    }

    #[test]
    fn nibble_table_literal() {
        let t = build_nibble_table(15.0);
        assert_eq!(t[0], (0, 0));
        assert_eq!(t[0x1f], (255, 17));
        assert_eq!(t[0xff], (255, 255));
    }

    #[test]
    fn decode_bytes_half_count() {
        let mut dst = [0u8; 4];
        decode_bytes(&[10, 20, 30, 40], &mut dst, 5, 5);
        assert_eq!(dst, [5, 15, 0, 0]);
    }

    struct VecStream {
        data: Vec<u8>,
        pos: usize,
    }
    impl ByteStream for VecStream {
        fn read(&mut self, buf: &mut [u8]) {
            let n = buf.len();
            buf.copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
        }
    }

    #[test]
    fn rle_repeat_and_literal() {
        // 繰り返し: header 0x80|2 -> run=3? 0x82-127=3, value 'A'
        // 連続: header 0x01 -> run=2, bytes 'B','C'
        let data = vec![0x82, b'A', 0x01, b'B', b'C'];
        let mut s = VecStream { data, pos: 0 };
        let mut dest = [0u8; 5];
        decode_rle(&mut s, &mut dest, 5, 1);
        assert_eq!(&dest, b"AAABC");
    }

    #[test]
    fn pairs_decode() {
        let mut table = [(0u8, 0u8); 256];
        table[3] = (9, 8);
        let input = [3u8; 8];
        let mut out = [0u8; 64];
        decode_pairs(&input, &table, &mut out);
        assert_eq!(out[0], 9);
        assert_eq!(out[4], 8);
        assert_eq!(out[8], 9);
    }
}
