//! 頂点成分の変換。16ビット成分の頂点データを8ビット成分へ
//! 変換し、不足分を 0 で埋める。変換情報は原典の変換情報
//! 構造体のフィールドそのまま。

/// 変換情報。ソースはバイト列 (16ビット成分がリトルエンディアンで
/// 並ぶ)、リマップは頂点ごとのソース頂点インデックス。
pub struct VertexConversionInfo<'a> {
    pub source: Option<&'a [u8]>,
    pub remap: Option<&'a [u16]>,
    pub vertex_count: u16,
    pub dest_size: usize,
    pub dest_stride: usize,
    pub source_stride: usize,
    pub component_count: u16,
}

fn read_source_u16(source: &[u8], byte_offset: usize) -> u16 {
    u16::from_le_bytes(
        source[byte_offset..byte_offset + 2]
            .try_into()
            .unwrap(),
    )
}

/// 変換を実行し、書き込んだ総バイト数 (頂点数 × dest_size) を返す。
///
/// 成分数は `component_count - 16` (16ビット折り返し) を 4 で
/// 抑えたもの。ソースが無い場合は各頂点の出力領域全体を 0 で
/// 埋める。リマップがある場合は頂点ごとにリマップされた
/// ソース頂点から読み、無い場合はソースを順に進める。
/// 変換した成分が 4 未満なら、残りを 0 で埋める。
pub fn convert_vertex_components(info: &VertexConversionInfo, dest: &mut [u8]) -> usize {
    let mut total_size = 0usize;
    let mut dest_offset = 0usize;
    match info.source {
        None => {
            for _vertex in 0..info.vertex_count {
                for byte in 0..info.dest_size {
                    dest[dest_offset + byte] = 0;
                }
                total_size += info.dest_size;
                dest_offset += info.dest_stride;
            }
            total_size
        }
        Some(source) => {
            let comp_count = info.component_count.wrapping_sub(16);
            let comps = if comp_count > 4 { 4 } else { comp_count } as usize;
            match info.remap {
                Some(remap) => {
                    let mut remap_index = 0usize;
                    for _vertex in 0..info.vertex_count {
                        let source_offset = remap[remap_index] as usize * info.source_stride;
                        remap_index += 1;
                        let mut out = dest_offset;
                        let mut read = source_offset;
                        for _component in 0..comps {
                            dest[out] = read_source_u16(source, read) as u8;
                            out += 1;
                            read += 2;
                        }
                        if comps < 4 {
                            for _pad in 0..4 - comps {
                                dest[out] = 0;
                                out += 1;
                            }
                        }
                        total_size += info.dest_size;
                        dest_offset += info.dest_stride;
                    }
                    total_size
                }
                None => {
                    let mut source_offset = 0usize;
                    for _vertex in 0..info.vertex_count {
                        let mut out = dest_offset;
                        let mut read = source_offset;
                        for _component in 0..comps {
                            dest[out] = read_source_u16(source, read) as u8;
                            out += 1;
                            read += 2;
                        }
                        if comps < 4 {
                            for _pad in 0..4 - comps {
                                dest[out] = 0;
                                out += 1;
                            }
                        }
                        total_size += info.dest_size;
                        source_offset += info.source_stride;
                        dest_offset += info.dest_stride;
                    }
                    total_size
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source_bytes(values: &[u16]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for value in values {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn missing_source_zero_fills_each_vertex() {
        let info = VertexConversionInfo {
            source: None,
            remap: None,
            vertex_count: 2,
            dest_size: 3,
            dest_stride: 4,
            source_stride: 8,
            component_count: 20,
        };
        let mut dest = [0xaa; 8];
        let total = convert_vertex_components(&info, &mut dest);
        assert_eq!(total, 6);
        assert_eq!(dest, [0, 0, 0, 0xaa, 0, 0, 0, 0xaa]);
    }

    #[test]
    fn sequential_conversion_truncates_and_pads_to_four() {
        // component_count 18 -> 2 components converted, 2 zero-padded
        let source = source_bytes(&[0x1234, 0x00ff, 0x9, 0x8, 0x7777, 0x6666, 0x5, 0x4]);
        let info = VertexConversionInfo {
            source: Some(&source),
            remap: None,
            vertex_count: 2,
            dest_size: 4,
            dest_stride: 4,
            source_stride: 8,
            component_count: 18,
        };
        let mut dest = [0xaa; 8];
        let total = convert_vertex_components(&info, &mut dest);
        assert_eq!(total, 8);
        assert_eq!(dest, [0x34, 0xff, 0, 0, 0x77, 0x66, 0, 0]);
    }

    #[test]
    fn remapped_conversion_reads_indexed_vertices() {
        let source = source_bytes(&[0x1111, 0x2222, 0x3333, 0x4444, 0x5555, 0x6666, 0x7777, 0x8888]);
        let info = VertexConversionInfo {
            source: Some(&source),
            remap: Some(&[1, 0]),
            vertex_count: 2,
            dest_size: 4,
            dest_stride: 4,
            source_stride: 8,
            component_count: 20,
        };
        let mut dest = [0xaa; 8];
        let total = convert_vertex_components(&info, &mut dest);
        assert_eq!(total, 8);
        // 4 components: no padding; vertex order follows the remap
        assert_eq!(dest, [0x55, 0x66, 0x77, 0x88, 0x11, 0x22, 0x33, 0x44]);
    }

    #[test]
    fn component_count_above_twenty_clamps_to_four() {
        let source = source_bytes(&[1, 2, 3, 4, 5, 6, 7, 8]);
        let info = VertexConversionInfo {
            source: Some(&source),
            remap: None,
            vertex_count: 1,
            dest_size: 4,
            dest_stride: 4,
            source_stride: 16,
            component_count: 25,
        };
        let mut dest = [0xaa; 4];
        convert_vertex_components(&info, &mut dest);
        assert_eq!(dest, [1, 2, 3, 4]);
    }
}
