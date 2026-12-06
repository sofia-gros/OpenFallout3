//! B038 下書き: 頂点ストリーム変換群の計算トレース移植。
//!
//! 形式情報の分類と、ソース無し時のゼロ埋め、インデックス有無で分岐する
//! 要素コピー（不足分は 0 埋め）を扱う。変換はバイト列に対して行い、
//! ストライドと要素数は記述子で与える。

/// 形式コードから（要素数, バイト数, 分類コード）を返す。
/// 既定は要素数 1・バイト数 4 で、形式ごとに上書きされる。
pub fn vertex_format_info(format: u32) -> (u32, u32, u32) {
    let mut components = 1u32;
    let mut bytes = 4u32;
    match format {
        1 | 22 => {
            bytes = 1;
            (components, bytes, 4)
        }
        2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 14 | 15 | 18 | 19 | 20 | 21 => {
            (components, bytes, 7)
        }
        12 | 13 | 23 | 24 => {
            components = 4;
            bytes = 16;
            (components, bytes, 9)
        }
        16 | 17 => {
            components = 3;
            bytes = 12;
            (components, bytes, 8)
        }
        _ => (components, bytes, 0),
    }
}

/// 変換の共通記述子。
pub struct StreamDesc<'a> {
    /// ソースバイト列（None はゼロ埋め経路）。
    pub source: Option<&'a [u8]>,
    /// 頂点インデックス列（None は逐次）。
    pub indices: Option<&'a [u32]>,
    /// 頂点数。
    pub vertex_count: u16,
    /// 1 頂点の出力バイト数。
    pub bytes_per_vertex: usize,
    /// 出力ストライド。
    pub output_stride: usize,
    /// 入力ストライド。
    pub source_stride: usize,
    /// 入力バイト数（要素数の算出に使う）。
    pub input_bytes: u32,
    /// 形式コード。
    pub format: u32,
}

fn zero_fill(dest: &mut [u8], desc: &StreamDesc) -> usize {
    let mut total = 0usize;
    let mut offset = 0usize;
    for _ in 0..desc.vertex_count {
        dest[offset..offset + desc.bytes_per_vertex].fill(0);
        offset += desc.output_stride;
        total += desc.bytes_per_vertex;
    }
    total
}

fn read_u16le(b: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([b[off], b[off + 1]])
}

fn write_u16le(b: &mut [u8], off: usize, v: u16) {
    b[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

fn write_f32le(b: &mut [u8], off: usize, v: f32) {
    b[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// u8 正規化ストリームを f32 化する。供給要素数は type-24、
/// 出力要素数は last_component+1 で、小さい方がコピー数になる。
pub fn convert_normalized_u8_to_f32(
    desc: &StreamDesc,
    stream_type: u32,
    last_component: u32,
    dest: &mut [u8],
) -> usize {
    let Some(src) = desc.source else {
        return zero_fill(dest, desc);
    };
    let src_components = stream_type.wrapping_sub(24);
    let components = last_component + 1;
    let copy = src_components.min(components);
    let mut total = 0usize;
    let mut dst_off = 0usize;
    let mut src_off = 0usize;
    let mut remap = 0usize;
    for _ in 0..desc.vertex_count {
        let in_off = match desc.indices {
            Some(idx) => {
                let o = idx[remap] as usize * desc.source_stride;
                remap += 1;
                o
            }
            None => src_off,
        };
        let mut out = dst_off;
        for j in 0..components {
            let v = if j < copy { src[in_off + j as usize] as f32 / 255.0 } else { 0.0 };
            write_f32le(dest, out, v);
            out += 4;
        }
        if desc.indices.is_none() {
            src_off += desc.source_stride;
        }
        dst_off += desc.output_stride;
        total += desc.bytes_per_vertex;
    }
    total
}

/// u32 間隔で並ぶ u16 要素を u16 へ詰める。供給要素数は input_bytes-4、
/// 出力要素数は形式 6 のとき 2、それ以外は 4。
pub fn convert_strided_u16(desc: &StreamDesc, dest: &mut [u8]) -> usize {
    let Some(src) = desc.source else {
        return zero_fill(dest, desc);
    };
    let available = desc.input_bytes.wrapping_sub(4);
    let output_components = if desc.format == 6 { 2 } else { 4 };
    let copy = available.min(output_components);
    copy_loop_u16(desc, dest, src, copy, output_components, 4)
}

/// u16 要素をそのまま詰める。供給要素数は input_bytes-16（u16 化）、
/// 出力要素数は形式 6 のとき 2、それ以外は 4。
pub fn convert_packed_u16(desc: &StreamDesc, dest: &mut [u8]) -> usize {
    let Some(src) = desc.source else {
        return zero_fill(dest, desc);
    };
    let available = desc.input_bytes.wrapping_sub(16) as u16;
    let elems = if desc.format != 6 { 4u16 } else { 2u16 };
    let copy = available.min(elems) as u32;
    copy_loop_u16(desc, dest, src, copy, elems as u32, 2)
}

fn copy_loop_u16(
    desc: &StreamDesc,
    dest: &mut [u8],
    src: &[u8],
    copy: u32,
    output_components: u32,
    input_step: usize,
) -> usize {
    let mut total = 0usize;
    let mut dst_off = 0usize;
    let mut src_off = 0usize;
    let mut remap = 0usize;
    for _ in 0..desc.vertex_count {
        let in_off = match desc.indices {
            Some(idx) => {
                let o = idx[remap] as usize * desc.source_stride;
                remap += 1;
                o
            }
            None => src_off,
        };
        let mut out = dst_off;
        for j in 0..output_components {
            let v = if j < copy {
                read_u16le(src, in_off + j as usize * input_step)
            } else {
                0
            };
            write_u16le(dest, out, v);
            out += 2;
        }
        if desc.indices.is_none() {
            src_off += desc.source_stride;
        }
        dst_off += desc.output_stride;
        total += desc.bytes_per_vertex;
    }
    total
}

/// i8 要素を i16 へ符号拡張して詰める。供給要素数は comps-0x14、
/// 出力要素数は形式 6 のとき 2、それ以外は 4。
pub fn convert_i8_to_i16(desc: &StreamDesc, comps: u16, dest: &mut [u8]) -> usize {
    let Some(src) = desc.source else {
        return zero_fill(dest, desc);
    };
    let src_comps = comps.wrapping_sub(0x14);
    let dest_comps: u16 = if desc.format != 6 { 4 } else { 2 };
    let copy = src_comps.min(dest_comps);
    let mut total = 0usize;
    let mut dst_off = 0usize;
    let mut src_off = 0usize;
    let mut remap = 0usize;
    for _ in 0..desc.vertex_count {
        let in_off = match desc.indices {
            Some(idx) => {
                let o = idx[remap] as usize * desc.source_stride;
                remap += 1;
                o
            }
            None => src_off,
        };
        let mut out = dst_off;
        for j in 0..dest_comps {
            let v: i16 = if j < copy { src[in_off + j as usize] as i8 as i16 } else { 0 };
            write_u16le(dest, out, v as u16);
            out += 2;
        }
        if desc.indices.is_none() {
            src_off += desc.source_stride;
        }
        dst_off += desc.output_stride;
        total += desc.bytes_per_vertex;
    }
    total
}

/// u8 要素を u16 へ広げて詰める。供給要素数は source_type-24、
/// 出力要素数は形式 6 のとき 2、それ以外は 4。
pub fn convert_u8_to_u16(desc: &StreamDesc, source_type: u32, dest: &mut [u8]) -> usize {
    let Some(src) = desc.source else {
        return zero_fill(dest, desc);
    };
    let supplied = source_type.wrapping_sub(24);
    let components = if desc.format == 6 { 2 } else { 4 };
    let copy = supplied.min(components);
    let mut total = 0usize;
    let mut dst_off = 0usize;
    let mut src_off = 0usize;
    let mut remap = 0usize;
    for _ in 0..desc.vertex_count {
        let in_off = match desc.indices {
            Some(idx) => {
                let o = idx[remap] as usize * desc.source_stride;
                remap += 1;
                o
            }
            None => src_off,
        };
        let mut out = dst_off;
        for j in 0..components {
            let v: u16 = if j < copy { src[in_off + j as usize] as u16 } else { 0 };
            write_u16le(dest, out, v);
            out += 2;
        }
        if desc.indices.is_none() {
            src_off += desc.source_stride;
        }
        dst_off += desc.output_stride;
        total += desc.bytes_per_vertex;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_info_table() {
        assert_eq!(vertex_format_info(1), (1, 1, 4));
        assert_eq!(vertex_format_info(22), (1, 1, 4));
        assert_eq!(vertex_format_info(7), (1, 4, 7));
        assert_eq!(vertex_format_info(12), (4, 16, 9));
        assert_eq!(vertex_format_info(17), (3, 12, 8));
        assert_eq!(vertex_format_info(99), (1, 4, 0));
    }

    #[test]
    fn normalized_zero_fill_without_source() {
        let desc = StreamDesc {
            source: None,
            indices: None,
            vertex_count: 2,
            bytes_per_vertex: 4,
            output_stride: 4,
            source_stride: 0,
            input_bytes: 0,
            format: 0,
        };
        let mut dest = [9u8; 8];
        assert_eq!(convert_normalized_u8_to_f32(&desc, 28, 3, &mut dest), 8);
        assert_eq!(dest, [0u8; 8]);
    }

    #[test]
    fn normalized_scales_by_255() {
        let src = [255u8, 0, 128, 64];
        let desc = StreamDesc {
            source: Some(&src),
            indices: None,
            vertex_count: 1,
            bytes_per_vertex: 16,
            output_stride: 16,
            source_stride: 4,
            input_bytes: 0,
            format: 0,
        };
        let mut dest = [0u8; 16];
        convert_normalized_u8_to_f32(&desc, 28, 3, &mut dest);
        let first = f32::from_le_bytes(dest[0..4].try_into().unwrap());
        assert_eq!(first, 1.0);
        let third = f32::from_le_bytes(dest[8..12].try_into().unwrap());
        assert_eq!(third, 128.0 / 255.0);
    }

    #[test]
    fn u8_to_u16_pads_zero() {
        let src = [7u8, 9];
        let desc = StreamDesc {
            source: Some(&src),
            indices: None,
            vertex_count: 1,
            bytes_per_vertex: 8,
            output_stride: 8,
            source_stride: 2,
            input_bytes: 0,
            format: 0,
        };
        let mut dest = [0u8; 8];
        convert_u8_to_u16(&desc, 26, &mut dest);
        assert_eq!(read_u16le(&dest, 0), 7);
        assert_eq!(read_u16le(&dest, 2), 9);
        assert_eq!(read_u16le(&dest, 4), 0);
        assert_eq!(read_u16le(&dest, 6), 0);
    }
}
