//! ピクセルデータ群の下書き: ミップ段数計算、寸法・オフセット表の構築、
//! 複製、生成時初期値、読込み・書出しの表コピー順序、デバッグ文字列。

/// ミップ段数: 幅・高さのどちらかが 0 なら 0。
/// それ以外は各辺を 1 ずつ右シフトして数えた段数の大きい方。
pub fn mip_level_count(width: u32, height: u32) -> u32 {
    if width == 0 || height == 0 {
        return 0;
    }
    let mut levels_w = 1u32;
    let mut w = width;
    while {
        w >>= 1;
        w != 0
    } {
        levels_w += 1;
    }
    let mut levels_h = 1u32;
    let mut h = height;
    while {
        h >>= 1;
        h != 0
    } {
        levels_h += 1;
    }
    if levels_h >= levels_w {
        levels_h
    } else {
        levels_w
    }
}

/// ピクセル形式の要約（圧縮判定とブロックサイズ選択に使う部分）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelFormatSummary {
    /// 形式コード（4 のときブロック 8 バイト、それ以外は 16 バイト）
    pub format_code: u32,
    /// 1画素あたりビット数
    pub bits_per_pixel: u32,
    /// 圧縮形式かどうか
    pub compressed: bool,
}

/// ピクセルデータ本体の下書き表現。
#[derive(Clone, Debug, PartialEq)]
pub struct PixelDataDraft {
    /// 変換禁止フラグ（複製時は常に false で始まる）
    pub no_convert: bool,
    /// パレットが複製されたかどうか
    pub palette_cloned: bool,
    /// ミップ段数
    pub mipmap_levels: u32,
    /// 面数
    pub faces: u32,
    /// 画素ストライド
    pub pixel_stride: u32,
    /// 段ごとの幅
    pub widths: Vec<u32>,
    /// 段ごとの高さ
    pub heights: Vec<u32>,
    /// 段ごとの開始オフセット（末尾に総バイト数を持つ）
    pub offsets: Vec<u32>,
    /// 画素バイト列
    pub pixels: Vec<u8>,
    /// 改訂番号（構築・複製で 1）
    pub rev_id: u32,
}

/// 寸法指定コンストラクタの中核計算。
/// 段ごとに現在寸法（0 なら 1）を記録し、オフセットを積み上げてから半分にする。
/// 非圧縮: ストライド = ビット数>>3、0 でなければ 幅×高さ×ストライド、
/// 0 なら (幅×高さ)>>1。圧縮: ストライド 0、4 単位へ切り上げた面積>>4 × ブロックサイズ。
pub fn build_pixel_data(width: u32, height: u32, format: PixelFormatSummary, mipmap_levels: u32, faces: u32) -> PixelDataDraft {
    let levels = if mipmap_levels == 0 { mip_level_count(width, height) } else { mipmap_levels };
    let mut widths = vec![0u32; levels as usize];
    let mut heights = vec![0u32; levels as usize];
    let mut offsets = vec![0u32; levels as usize + 1];
    let mut w = width;
    let mut h = height;
    let stride;
    if !format.compressed {
        stride = format.bits_per_pixel >> 3;
        for level in 0..levels as usize {
            widths[level] = if w != 0 { w } else { 1 };
            heights[level] = if h != 0 { h } else { 1 };
            let bytes = if stride != 0 {
                widths[level] * heights[level] * stride
            } else {
                (widths[level] * heights[level]) >> 1
            };
            offsets[level + 1] = offsets[level] + bytes;
            w >>= 1;
            h >>= 1;
        }
    } else {
        stride = 0;
        let block_size: u32 = if format.format_code == 4 { 8 } else { 16 };
        for level in 0..levels as usize {
            widths[level] = if w != 0 { w } else { 1 };
            heights[level] = if h != 0 { h } else { 1 };
            let bw = (widths[level] + 3) & !3u32;
            let bh = (heights[level] + 3) & !3u32;
            offsets[level + 1] = offsets[level] + ((bw * bh) >> 4) * block_size;
            w >>= 1;
            h >>= 1;
        }
    }
    let total = offsets[levels as usize];
    PixelDataDraft {
        no_convert: false,
        palette_cloned: false,
        mipmap_levels: levels,
        faces,
        pixel_stride: stride,
        widths,
        heights,
        offsets,
        pixels: vec![0u8; total as usize],
        rev_id: 1,
    }
}

/// 複製コンストラクタの中核: 一時配列へ寸法・オフセットを取り出してから確保し、
/// 表と画素をコピーする。パレットがあれば深い複製を作る。
pub fn copy_pixel_data(src: &PixelDataDraft, src_has_palette: bool) -> PixelDataDraft {
    let mut out = PixelDataDraft {
        no_convert: false,
        palette_cloned: src_has_palette,
        mipmap_levels: src.mipmap_levels,
        faces: src.faces,
        pixel_stride: src.pixel_stride,
        widths: src.widths.clone(),
        heights: src.heights.clone(),
        offsets: src.offsets.clone(),
        pixels: src.pixels.clone(),
        rev_id: 1,
    };
    // 総バイト数は元オフセット表の段数位置の値で決まる
    let total = src.offsets[src.mipmap_levels as usize];
    out.pixels.truncate(total as usize);
    out
}

/// 生成される派生ピクセルデータの初期値。
/// 9 フィールドのうち 1 つだけが 1 で、残りは 0。
pub fn spawned_pixel_data_defaults() -> [u32; 9] {
    // 並び: +0x4c,+0x50,+0x54,+0x58,+0x5c,+0x60,+0x64,+0x68,+0x6c
    [0, 0, 0, 0, 0, 0, 0, 1, 0]
}

/// 読込み中核: 値列カーソルから段数・ストライド・各段の幅/高さ/オフセット・
/// 終端オフセットを読み、版数が境界未満なら面数 1、以上なら値列から読む。
/// 最後に画素を 総バイト数×面数 だけ取り込む。
pub fn load_pixel_data(values: &[u32], pixels: &[u8], nif_version: u32) -> PixelDataDraft {
    let mut cur = 0usize;
    let mut take = || {
        let v = values[cur];
        cur += 1;
        v
    };
    let levels = take();
    let stride = take();
    let mut widths = vec![0u32; levels as usize];
    let mut heights = vec![0u32; levels as usize];
    let mut offsets = vec![0u32; levels as usize + 1];
    for i in 0..levels as usize {
        widths[i] = take();
        heights[i] = take();
        offsets[i] = take();
    }
    offsets[levels as usize] = take();
    let faces = if nif_version < 0x0A03_0006 { 1 } else { take() };
    let total = (offsets[levels as usize] * faces) as usize;
    let mut px = pixels.to_vec();
    px.truncate(total);
    PixelDataDraft {
        no_convert: false,
        palette_cloned: false,
        mipmap_levels: levels,
        faces,
        pixel_stride: stride,
        widths,
        heights,
        offsets,
        pixels: px,
        rev_id: 0,
    }
}

/// 書出し中核の順序記録: 基底、形式、パレット、各段の幅/高さ/オフセット、
/// 終端オフセット、面数、画素（総バイト数×面数）の順。
pub fn save_pixel_data_order(data: &PixelDataDraft) -> (Vec<&'static str>, u32) {
    let mut order = vec!["base", "format", "palette"];
    for _ in 0..data.mipmap_levels {
        order.push("width");
        order.push("height");
        order.push("offset");
    }
    order.push("final_offset");
    order.push("faces");
    order.push("pixels");
    (order, data.offsets[data.mipmap_levels as usize] * data.faces)
}

/// リンク時の中核順序: 基底リンクの後に読み込まれたパレットを保持する。
pub fn link_pixel_data_events(loaded_palette_id: u32) -> (Vec<&'static str>, u32) {
    (vec!["base_link", "palette_from_stream"], loaded_palette_id)
}

/// デバッグ文字列の中核: 基底の後に見出し、幅、高さ、段数、面数、
/// 総サイズ、面サイズの順で名前付き文字列を作る。
pub fn pixel_data_debug_strings(data: &PixelDataDraft) -> Vec<String> {
    let total = data.offsets[data.mipmap_levels as usize] * data.faces;
    let face = data.offsets[data.mipmap_levels as usize];
    vec![
        "Width".to_string() + &format!(": {}", data.widths.first().copied().unwrap_or(0)),
        format!("Height: {}", data.heights.first().copied().unwrap_or(0)),
        format!("m_uiMipmapLevels: {}", data.mipmap_levels),
        format!("m_uiFaces: {}", data.faces),
        format!("TotalSizeInBytes: {}", total),
        format!("FaceSizeInBytes: {}", face),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mip_counts() {
        assert_eq!(mip_level_count(0, 8), 0);
        assert_eq!(mip_level_count(8, 0), 0);
        assert_eq!(mip_level_count(1, 1), 1);
        assert_eq!(mip_level_count(256, 64), 9);
        assert_eq!(mip_level_count(5, 3), 3);
    }
    #[test]
    fn build_uncompressed() {
        let d = build_pixel_data(4, 2, PixelFormatSummary { format_code: 0, bits_per_pixel: 32, compressed: false }, 0, 1);
        assert_eq!(d.mipmap_levels, 3);
        assert_eq!(d.pixel_stride, 4);
        assert_eq!(d.widths, vec![4, 2, 1]);
        assert_eq!(d.heights, vec![2, 1, 1]);
        assert_eq!(d.offsets, vec![0, 32, 40, 44]);
        assert_eq!(d.pixels.len(), 44);
        assert_eq!(d.rev_id, 1);
    }
    #[test]
    fn build_compressed() {
        let d = build_pixel_data(8, 8, PixelFormatSummary { format_code: 4, bits_per_pixel: 0, compressed: true }, 1, 1);
        assert_eq!(d.pixel_stride, 0);
        assert_eq!(d.offsets, vec![0, 32]);
    }
    #[test]
    fn load_faces_by_version() {
        let values = [1u32, 4, 4, 4, 0, 64, 2];
        let old = load_pixel_data(&values, &[7u8; 128], 0x0A02_0000);
        assert_eq!(old.faces, 1);
        assert_eq!(old.pixels.len(), 64);
        let new = load_pixel_data(&values, &[7u8; 128], 0x0A03_0006);
        assert_eq!(new.faces, 2);
        assert_eq!(new.pixels.len(), 128);
    }
    #[test]
    fn spawned_defaults_only_one_one() {
        assert_eq!(spawned_pixel_data_defaults().iter().sum::<u32>(), 1);
        assert_eq!(spawned_pixel_data_defaults()[7], 1);
    }
}
