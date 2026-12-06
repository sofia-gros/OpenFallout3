//! ウェーブレット圧縮アニメーション関連の下書きモジュール。
//!
//! 圧縮データの量子化・ブロック配置・フレーム位置計算など、計算トレースが
//! 台帳に明記された処理を着地させる。ストリーム書き込みやキャッシュ管理など
//! 外部オブジェクトに依存する部分は、名前つきシーム（トレイト／クロージャ）として明示する。

/// ソルバ設定の既定値群。生成時に順に代入される定数を保持する。
#[derive(Debug, Clone, PartialEq)]
pub struct SolverSettings {
    /// オフセット 0x00 の値。
    pub value00: f32,
    /// オフセット 0x04 の値。
    pub value04: f32,
    /// オフセット 0x08 の値。
    pub value08: f32,
    /// オフセット 0x0c の値。
    pub value0c: f32,
    /// オフセット 0x10 の値。
    pub value10: f32,
    /// オフセット 0x14 の値。
    pub value14: f32,
    /// オフセット 0x18 の値。
    pub value18: f32,
    /// オフセット 0x1c のフラグ値。
    pub flag1c: u32,
    /// オフセット 0x20 のインデックス値。
    pub index20: i32,
}

impl Default for SolverSettings {
    /// 既定値の代入順（08, 1c, 20, 0c, 04, 00, 18, 10, 14）で初期化する。
    fn default() -> Self {
        let mut s = Self { value00: 0.0, value04: 0.0, value08: 0.0, value0c: 0.0, value10: 0.0, value14: 0.0, value18: 0.0, flag1c: 0, index20: 0 };
        s.value08 = 8.0;
        s.flag1c = 4;
        s.index20 = -1;
        s.value0c = 32.0;
        s.value04 = 32.0;
        s.value00 = 8.0;
        s.value18 = 1.0;
        s.value10 = 32.0;
        s.value14 = 4.0;
        s
    }
}

/// 処理ディスパッチのラッパ。定数 0 を第 3 引数に差し込んで転送する。
pub fn process_dispatch_wrapper<T, F: FnOnce(&T, f32, i32, i32, i32, i32)>(target: &T, time: f32, second: i32, fourth: i32, fifth: i32, call: F) {
    call(target, time, 0, second, fourth, fifth);
}

/// 量子化ブロックサイズ式。`((値 - x) * y + 7) / 8 + x * 4`（x=バイト列[1]、y=バイト列[0]）。
pub fn quantization_block_size(value: i32, bytes: &[u8]) -> i32 {
    let x = bytes[1] as i32;
    let y = bytes[0] as i32;
    ((value - x) * y + 7) / 8 + x * 4
}

/// 時刻からフレーム番号と端数を求める。最終フレームを超えたら最終-1 と端数 1.0 を返す。
pub fn frame_index_and_fraction(duration: f32, frame_count: u32, time: f32) -> (u32, f32) {
    let last_index = frame_count - 1;
    let x = time / duration * last_index as f32;
    let index = x as u32;
    if last_index >= 1 && index > last_index - 1 {
        return (last_index - 1, 1.0);
    }
    (index, x - index as f32)
}

/// トラック種別判定。`(値 % 除数 + 1 == 除数)` なら 4、そうでなければ 3。
pub fn track_block_kind(value: u32, divisor: u32) -> u32 {
    if value % divisor + 1 == divisor { 4 } else { 3 }
}

/// ストリーム制御シーム（開始・書き込み・終了の 3 操作）。
pub trait StreamControl {
    /// 書き込み開始操作。
    fn begin(&mut self);
    /// 件数・データ・サイズを指定する書き込み操作。
    fn write(&mut self, count: &i32, data: &[u8], size: usize);
    /// 書き込み終了操作。戻り値をそのまま返す。
    fn end(&mut self) -> i32;
}

/// 要素データを取り出し、要素数×件数×4 バイトをストリームへ書く一連の操作。
pub fn write_track_block<S: StreamControl>(element_data: &[u8], dof_count: i32, count: i32, stream: &mut S) -> i32 {
    let mut size = dof_count * count;
    size *= 2;
    size *= 2;
    stream.begin();
    stream.write(&count, element_data, size as usize);
    stream.end()
}

/// 32 ビット整数配列を指定件数だけ 0 で埋める。件数が 0 以下なら何もしない。
pub fn zero_fill_i32(dest: &mut [i32]) {
    for p in dest.iter_mut() {
        *p = 0;
    }
}

/// 16 ビット値のバイト順を入れ替える。
pub fn swap_u16_bytes(value: u16) -> u16 {
    let b0 = (value >> 8) as u8;
    let b1 = value as u8;
    ((b1 as u16) << 8) | b0 as u16
}

/// 32 ビット値のバイト順を入れ替える（f32 のビット列に対して使う）。
pub fn swap_f32_bytes(value: f32) -> f32 {
    f32::from_bits(value.to_bits().swap_bytes())
}

/// ブロック番号計算。`a / 除数（オブジェクト +0x2c）+ 基準値（オブジェクト +0x64）`。
pub fn block_index_offset(a: u32, divisor: u32, base: i32) -> u32 {
    (a / divisor).wrapping_add(base as u32)
}

/// バッファ書き込みシーム（オフセットとバイト数を受け取る）。
pub trait BlockWriter {
    /// 指定オフセットへ指定バイト数を書く。
    fn write_block(&mut self, offset: usize, bytes: usize);
}

/// 全ブロックを順に書く。ブロック数 = (要素数 - 1) / 自由度数 + 1、ブロックバイト数 = 要素位置 × 自由度数 × 4。
pub fn write_all_blocks<W: BlockWriter>(num_elements: i32, dof_count: i32, element_index: i32, writer: &mut W) {
    let num_blocks = (num_elements - 1) / dof_count + 1;
    let block_bytes = element_index * dof_count * 4;
    for i in 0..num_blocks {
        writer.write_block(i as usize, block_bytes as usize);
    }
}

/// チャンクの開始位置とサイズ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkRange {
    /// 開始位置（動的自由度数 + オフセット表[ブロック]）。
    pub start: u32,
    /// サイズ。
    pub size: u32,
}

/// ブロックに対応するチャンク範囲を求める。最終ブロックだけ終端の基準が変わる。
pub fn chunk_range(offsets: &[u32], block: usize, num_dynamic_dofs: u32, num_indices: u32, num_dynamic_tracks: u32) -> ChunkRange {
    let start = num_dynamic_dofs + offsets[block];
    let size = if block as u32 != num_indices - 1 {
        offsets[block + 1] - offsets[block]
    } else {
        num_dynamic_tracks - offsets[block]
    };
    ChunkRange { start, size }
}

/// DMA ディスクリプタ 1 件分。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DmaDescriptor {
    /// 対象アドレス。
    pub ptr_addr: usize,
    /// 要素数。
    pub element_count: u32,
    /// アドレス下位 4 ビットのオフセット。
    pub offset: u8,
}

/// DMA ディスクリプタ列（先頭 2 件＋チャンク 1〜2 件）を組み立てる。
pub fn build_dma_descriptors(self_addr: usize, data_addr: usize, data_size: u32, offset: u32, slot_size: u32, num_slots: u32, mode: i32, chunk_for_slot: impl Fn(u32) -> ChunkRange) -> [DmaDescriptor; 4] {
    let mut desc = [DmaDescriptor::default(); 4];
    desc[0].ptr_addr = self_addr;
    desc[0].element_count = 0x70;
    desc[0].offset = (desc[0].ptr_addr & 15) as u8;
    desc[1].ptr_addr = data_addr;
    desc[1].element_count = (data_size + 15) & !15;
    desc[1].offset = (desc[1].ptr_addr & 15) as u8;
    let slot = offset / slot_size;
    let c = chunk_for_slot(slot);
    desc[2] = DmaDescriptor { ptr_addr: c.start as usize, element_count: c.size, offset: 0 };
    if mode == 4 {
        let next_slot = (slot + 1) % num_slots;
        let c2 = chunk_for_slot(next_slot);
        desc[3] = DmaDescriptor { ptr_addr: c2.start as usize, element_count: c2.size, offset: 0 };
    }
    desc
}

/// 全ブロック中の最大サイズを求める。各ブロックで次ブロック分も加算し、最大値を残す。
pub fn max_block_size(num_indices: u32, num_dynamic_dofs: u32, logical_size_of: impl Fn(u32) -> u32) -> i32 {
    let mut max_size: i32 = 0;
    let mut i: u32 = 0;
    let mut last_index = num_indices;
    if i < last_index {
        loop {
            let base_offset = (num_dynamic_dofs + 15) & !15;
            last_index -= 1;
            let mut size = base_offset + logical_size_of(i) + 0x70;
            if i < last_index {
                size += logical_size_of(i + 1);
            }
            if size as i32 > max_size {
                max_size = size as i32;
            }
            i += 1;
            if i >= num_indices {
                break;
            }
        }
    }
    max_size
}

/// 既定トランスフォーム列を埋める。1 件 = ゼロ 4 個＋固定 4 個＋一様値 4 個の 12 要素。
pub fn fill_default_transforms(dest: &mut [f32], fixed_quad: [f32; 4], uniform_value: f32, count: usize) {
    if count > 0 {
        let mut remaining = count;
        let mut p = 0usize;
        loop {
            for j in 0..4 {
                dest[p + j] = 0.0;
            }
            for j in 0..4 {
                dest[p + 4 + j] = fixed_quad[j];
            }
            for j in 0..4 {
                dest[p + 8 + j] = uniform_value;
            }
            p += 12;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
}

/// トラック統計（静的／動的それぞれ 4 分類の件数）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrackCounts {
    /// 静的分類 a。
    pub a: u32,
    /// 静的分類 b。
    pub b: u32,
    /// 静的分類 c。
    pub c: u32,
    /// 静的分類 d。
    pub d: u32,
    /// 動的分類 h。
    pub h: u32,
    /// 動的分類 i。
    pub i: u32,
    /// 動的分類 j。
    pub j: u32,
    /// 動的分類 k。
    pub k: u32,
}

/// 圧縮データ先頭のエンディアン変換（部分着地）。
/// フレーム/ブロック数が 4 で先頭バイトが非ゼロのとき、マスク列を交換し、
/// 統計に基づく静的値列を交換する。残部（オフセット／スケール／動的列）はシームに委ねる。
pub fn swap_compressed_header(data: &mut [u8], frames_per_block: u32, num_transform_tracks: usize, num_float_tracks: usize, num_blocks_offset: usize, analyze: impl Fn(&[u16], &[u16], usize, usize) -> TrackCounts, rest_seam: &mut dyn FnMut(&mut [u8], &TrackCounts)) -> Option<TrackCounts> {
    if frames_per_block != 4 {
        return None;
    }
    let flag = data[0] != 0;
    if !flag {
        return None;
    }
    let total_tracks = num_transform_tracks + num_float_tracks;
    let mut masks: Vec<u16> = (0..total_tracks).map(|i| u16::from_le_bytes([data[4 + i * 2], data[4 + i * 2 + 1]])).collect();
    for m in masks.iter_mut() {
        *m = swap_u16_bytes(*m);
    }
    for (i, m) in masks.iter().enumerate() {
        data[4 + i * 2..4 + i * 2 + 2].copy_from_slice(&m.to_le_bytes());
    }
    let counts = analyze(&masks, &masks[num_transform_tracks..], num_transform_tracks, num_float_tracks);
    let static_count = counts.a + counts.b + counts.c + counts.d;
    for i in 0..static_count as usize {
        let off = num_blocks_offset + i * 4;
        let v = f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
        data[off..off + 4].copy_from_slice(&swap_f32_bytes(v).to_le_bytes());
    }
    rest_seam(data, &counts);
    Some(counts)
}

/// 量子化ヘッダ（保持バイト数とビット幅の記述子）。
#[derive(Debug, Clone, Copy, Default)]
pub struct QuantDescriptor {
    /// 保持値（ヘッダ下位バイト）。
    pub preserved: u8,
    /// ビット幅（ヘッダ第 2 バイト）。
    pub bits: u8,
}

/// 量子化ブロック復号の引数一式。
#[derive(Debug, Clone, Copy, Default)]
pub struct DecodeArgs {
    /// 対象アドレス（f00: 値）。
    pub value: u32,
    /// 除数（f04）。
    pub divisor: u32,
    /// フラグ b08。
    pub flag08: bool,
    /// フラグ b09。
    pub flag09: bool,
    /// アドレス f0c。
    pub addr0c: u32,
    /// アドレス f10。
    pub addr10: u32,
    /// アドレス f14。
    pub addr14: u32,
    /// アドレス f18。
    pub addr18: u32,
}

/// 復号引数を組み立てる。`q = インデックス / 除数` を使い、表引きで f18 を決める。
pub fn build_decode_args(index: u32, value: u32, divisor: u32, flag31: bool, flag30: bool, off38: u32, off3c: u32, off40: u32, off54: u32, off5c: u32, base: u32, table: &[u32]) -> DecodeArgs {
    let q = index / divisor;
    DecodeArgs {
        value,
        divisor,
        flag08: flag31,
        flag09: flag30,
        addr0c: off38 + base,
        addr10: off3c + base,
        addr14: off40 + base,
        addr18: table[((off54 + q * 4) / 4) as usize] + off5c + base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_settings_defaults_match_trace_literals() {
        let s = SolverSettings::default();
        assert_eq!((s.value00, s.value04, s.value08, s.value0c, s.value10, s.value14, s.value18), (8.0, 32.0, 8.0, 32.0, 32.0, 4.0, 1.0));
        assert_eq!((s.flag1c, s.index20), (4, -1));
    }

    #[test]
    fn quantization_formula_literals() {
        // x=bytes[1]=2, y=bytes[0]=3: ((100-2)*3+7)/8 + 2*4 = 301/8 + 8 = 37 + 8 = 45
        assert_eq!(quantization_block_size(100, &[3, 2]), 45);
        // x=0, y=8: ((16)*8+7)/8 = 16 (135/8=16)
        assert_eq!(quantization_block_size(16, &[8, 0]), 16);
    }

    #[test]
    fn frame_index_clamps_at_end() {
        // duration=2.0, count=11 -> last=10, x=0.5/2*10=2.5 -> (2, 0.5)
        assert_eq!(frame_index_and_fraction(2.0, 11, 0.5), (2, 0.5));
        // x=1.0/1.0*10=10 > 9 -> (9, 1.0)
        assert_eq!(frame_index_and_fraction(1.0, 11, 1.0), (9, 1.0));
    }

    #[test]
    fn kind_and_swap_and_offset_literals() {
        assert_eq!(track_block_kind(7, 4), 4);
        assert_eq!(track_block_kind(6, 4), 3);
        assert_eq!(swap_u16_bytes(0x1234), 0x3412);
        assert_eq!(block_index_offset(10, 3, 5), 8);
    }

    #[test]
    fn chunk_range_last_and_middle() {
        let offsets = [0u32, 10, 25];
        assert_eq!(chunk_range(&offsets, 0, 4, 3, 100), ChunkRange { start: 4, size: 10 });
        assert_eq!(chunk_range(&offsets, 2, 4, 3, 100), ChunkRange { start: 29, size: 75 });
    }

    #[test]
    fn max_block_size_literal() {
        // dofs=16 -> base=16; sizes: i0:16+10+0x70 + next 20 = 178; i1:16+20+112=148; i2(last starts 3? num=3) loop runs i=0,1,2
        let sizes = [10u32, 20, 30];
        let got = max_block_size(3, 16, |i| sizes[i as usize]);
        assert_eq!(got, 158);
    }
}
