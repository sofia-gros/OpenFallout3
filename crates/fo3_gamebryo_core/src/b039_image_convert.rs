//! ピクセルデータの形式変換。

use super::b039_image::PixelFormat;

/// ピクセルデータの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct PixelDataState {
    /// 同一性トークン（ポインタ同一性の代用）
    pub id: usize,
    /// ピクセル形式
    pub format: PixelFormat,
    /// レベルごとの幅
    pub widths: Vec<u32>,
    /// レベルごとの高さ
    pub heights: Vec<u32>,
    /// レベルごとのバイトオフセット（末尾に終端を含む）
    pub offsets: Vec<u32>,
    /// ピクセル本体
    pub pixels: Vec<u8>,
    /// ミップマップレベル数
    pub mipmap_levels: u32,
    /// パレット（バイト列、なし = パレットなし）
    pub palette: Option<Vec<u8>>,
}

/// ピクセルデータ変換の結果。
pub enum PixelConvertResult {
    /// 形式が一致せず変換できない
    Mismatch,
    /// 送信先が送信元そのものだった
    SameSource,
    /// 既存の送信先へ複写した
    ReusedDest,
    /// 新規に作られたピクセルデータ
    Created(Box<PixelDataState>),
}

/// ピクセルデータの変換。
///
/// 送信元の形式が送信先形式と異なれば変換不可。
/// 送信先が指定され、形式・幅・高さが一致し、レベル数が
/// 送信元以下なら、レベルごとのバイト範囲を複写し、
/// パレットを複写（なければ新規作成、あれば代入）して再利用する。
/// それ以外は送信元から新規に構築する（構築シームは複写で表す）。
pub fn convert_pixel_data(
    src: &PixelDataState,
    dest_format: &PixelFormat,
    opt_dest: Option<&mut PixelDataState>,
    format_equal: &dyn Fn(&PixelFormat, &PixelFormat) -> bool,
) -> PixelConvertResult {
    if !format_equal(&src.format, dest_format) {
        return PixelConvertResult::Mismatch;
    }
    if let Some(dest) = opt_dest {
        if dest.id == src.id {
            return PixelConvertResult::SameSource;
        }
        if format_equal(&dest.format, dest_format)
            && dest.widths.first() == src.widths.first()
            && dest.heights.first() == src.heights.first()
            && dest.mipmap_levels <= src.mipmap_levels
        {
            let max_level = dest.mipmap_levels;
            for level in 0..max_level as usize {
                let src_range = src.offsets[level] as usize..src.offsets[level + 1] as usize;
                let dst_start = dest.offsets[level] as usize;
                let len = src_range.end - src_range.start;
                dest.pixels[dst_start..dst_start + len]
                    .copy_from_slice(&src.pixels[src_range]);
            }
            if let Some(palette) = &src.palette {
                match &mut dest.palette {
                    None => dest.palette = Some(palette.clone()),
                    Some(existing) => *existing = palette.clone(),
                }
            }
            return PixelConvertResult::ReusedDest;
        }
    }
    PixelConvertResult::Created(Box::new(src.clone()))
}
