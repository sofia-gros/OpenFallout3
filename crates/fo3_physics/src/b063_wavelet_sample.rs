//! ウェーブレット圧縮アニメーションのサンプリング 2 関数の下書きモジュール。
//!
//! チャンク復号とトラック再構成は他単位の処理のため名前つきシームとし、
//! この単位の中核である動的自由度数の決定・フレーム間補間・引数組み立てを着地させる。
//! 計測（モニタ）呼び出しはプロファイル計装のためシーム側に含めない。

/// 静的データ側の見え方（マスク列・静的自由度列・量子化形式）。
#[derive(Clone, Copy)]
pub struct WaveletStaticView<'a> {
    /// トラックマスク列。
    pub masks: &'a [u16],
    /// 静的自由度列。
    pub static_dofs: &'a [f32],
    /// 量子化形式が持つ動的自由度数。
    pub quantized_dynamic_dofs: u32,
    /// トランスフォームトラック数。
    pub transform_tracks: u32,
    /// 浮動小数トラック数。
    pub float_tracks: i32,
    /// ブロックあたりの自由度数。
    pub dof_count: i32,
    /// 第 2 量子化パラメータ（保持値の個数）。
    pub preserved: u8,
    /// 第 1 量子化パラメータ（最大ビット幅）。
    pub max_bit_width: u8,
    /// 動的オフセット列。
    pub offsets: &'a [f32],
    /// 動的スケール列。
    pub scales: &'a [f32],
    /// ビット幅列（無い場合は最大ビット幅を使う）。
    pub bit_widths: Option<&'a [u8]>,
    /// 静的浮動小数列の開始位置（静的自由度列の要素単位オフセット）。
    pub offset_data_offset: usize,
    /// 動的浮動小数列の開始位置（出力列の要素単位オフセット）。
    pub scale_data_offset: usize,
}

/// 復号シームへ渡すパラメータ一式。
#[derive(Clone, Copy)]
pub struct WaveletDecodeParams<'a> {
    /// 復号する値の個数。
    pub count: u32,
    /// ブロックサイズ。
    pub block_size: i32,
    /// 保持値の個数。
    pub preserved: u8,
    /// 最大ビット幅。
    pub max_bit_width: u8,
    /// オフセット列。
    pub offsets: &'a [f32],
    /// スケール列。
    pub scales: &'a [f32],
    /// ビット幅列。
    pub bit_widths: Option<&'a [u8]>,
    /// 量子化データ。
    pub data: &'a [u8],
}

/// 再構成シームへ渡す引数一式。
pub struct RecomposeView<'a> {
    /// トランスフォームトラック数。
    pub num_transform_tracks: u32,
    /// 浮動小数トラック数。
    pub num_float_tracks: u32,
    /// トランスフォームマスク列。
    pub transform_masks: &'a [u16],
    /// 浮動小数マスク列。
    pub float_masks: &'a [u16],
    /// 静的トランスフォーム列。
    pub static_transforms: &'a [f32],
    /// 静的浮動小数列。
    pub static_floats: &'a [f32],
    /// 動的トランスフォーム列。
    pub dynamic_transforms: &'a [f32],
    /// 動的浮動小数列。
    pub dynamic_floats: &'a [f32],
}

/// チャンク列からのサンプリング。重みで 2 フレーム分を補間し、再構成シームへ渡す。
/// チャンク数が 3 のときは 1 回の復号から隣接要素で補間し、そうでないときは
/// 2 チャンクを別々に復号して重み付きで加算する。
#[allow(clippy::too_many_arguments)]
pub fn sample_wave_chunk(
    frame: u32,
    weight: f32,
    num_transforms: u32,
    num_floats: u32,
    view: &WaveletStaticView,
    chunk_count: i32,
    data_chunk: &[u8],
    next_data_chunk: Option<&[u8]>,
    analyze_seam: &mut dyn FnMut(bool, u32) -> u32,
    decode_seam: &mut dyn FnMut(&WaveletDecodeParams, &mut [f32]),
    recompose_seam: &mut dyn FnMut(&RecomposeView),
) -> Vec<f32> {
    let mut count = view.quantized_dynamic_dofs;
    if num_transforms != view.transform_tracks || num_floats != view.float_tracks as u32 {
        if num_floats == 0 {
            count = analyze_seam(true, num_transforms);
        } else {
            count = analyze_seam(false, view.transform_tracks);
        }
    }
    let inverse_weight = 1.0f32 - weight;
    let total = count * view.dof_count as u32;
    let mut decoded = vec![0.0f32; total as usize];
    let mut output = vec![0.0f32; count as usize];
    let mut params = WaveletDecodeParams {
        count,
        block_size: view.dof_count,
        preserved: view.preserved,
        max_bit_width: view.max_bit_width,
        offsets: view.offsets,
        scales: view.scales,
        bit_widths: view.bit_widths,
        data: data_chunk,
    };
    if chunk_count == 3 {
        decode_seam(&params, &mut decoded);
        let stride = view.dof_count as u32;
        let mut index = frame % stride;
        for i in 0..count as usize {
            output[i] = inverse_weight * decoded[index as usize] + weight * decoded[index as usize + 1];
            index += stride;
        }
    } else {
        decode_seam(&params, &mut decoded);
        let mut index = frame % view.dof_count as u32;
        for i in 0..count as usize {
            output[i] = inverse_weight * decoded[index as usize];
            index += view.dof_count as u32;
        }
        if let Some(next) = next_data_chunk {
            params.data = next;
        }
        decode_seam(&params, &mut decoded);
        let mut index = 0u32;
        for i in 0..count as usize {
            output[i] += weight * decoded[index as usize];
            index += view.dof_count as u32;
        }
    }
    let recompose = RecomposeView {
        num_transform_tracks: num_transforms,
        num_float_tracks: num_floats,
        transform_masks: view.masks,
        float_masks: &view.masks[view.transform_tracks as usize..],
        static_transforms: view.static_dofs,
        static_floats: &view.static_dofs[view.offset_data_offset..],
        dynamic_transforms: &output,
        dynamic_floats: &output[view.scale_data_offset..],
    };
    recompose_seam(&recompose);
    output
}

/// アニメーション本体からのサンプリング。フレーム位置を求め、キャッシュ又は
/// 直接復号でブロックを取り、端数で補間して再構成シームへ渡す。
/// ブロック末尾のフレームでは次のブロックも取り直して加算する。
#[allow(clippy::too_many_arguments)]
pub fn wavelet_sample_pose(
    time: f32,
    duration: f32,
    frame_count: u32,
    transform_count: u32,
    float_count: u32,
    view: &WaveletStaticView,
    has_cache: bool,
    analyze_seam: &mut dyn FnMut(bool, u32) -> u32,
    cache_acquire: &mut dyn FnMut(u32, u32) -> Option<Vec<f32>>,
    decode_direct: &mut dyn FnMut(u32, u32, &mut [f32]),
    release_seam: &mut dyn FnMut(u32, u32),
    recompose_seam: &mut dyn FnMut(&RecomposeView),
) -> Vec<f32> {
    let quantized_dofs = view.quantized_dynamic_dofs;
    let mut dynamic_dofs = quantized_dofs;
    let num_tt = view.transform_tracks;
    if transform_count != num_tt || float_count != view.float_tracks as u32 {
        if float_count == 0 {
            dynamic_dofs = analyze_seam(true, transform_count);
        } else {
            dynamic_dofs = analyze_seam(false, num_tt);
        }
    }
    let (mut frame, frac) = crate::b063_wavelet::frame_index_and_fraction(duration, frame_count, time);
    let inverse_delta = 1.0f32 - frac;
    let block_dofs = view.dof_count * dynamic_dofs as i32;
    let mut block = vec![0.0f32; block_dofs as usize];
    let mut interpolated = vec![0.0f32; dynamic_dofs as usize];
    let mut cached: Option<Vec<f32>> = None;
    if has_cache {
        cached = cache_acquire(frame, quantized_dofs);
    }
    let from_cache = cached.is_some();
    if !from_cache {
        decode_direct(frame, dynamic_dofs, &mut block);
    }
    let dof = view.dof_count as u32;
    let mut offset = frame % dof;
    if offset + 1 != dof {
        {
            let decompressed: &[f32] = match &cached {
                Some(c) => c,
                None => &block,
            };
            let mut off = offset as usize;
            for i in 0..dynamic_dofs as usize {
                interpolated[i] = decompressed[off] * inverse_delta + decompressed[off + 1] * frac;
                off += dof as usize;
            }
        }
        if from_cache {
            release_seam(frame, quantized_dofs);
        }
    } else {
        {
            let decompressed: &[f32] = match &cached {
                Some(c) => c,
                None => &block,
            };
            let mut off = offset as usize;
            for i in 0..dynamic_dofs as usize {
                interpolated[i] = decompressed[off] * inverse_delta;
                off += dof as usize;
            }
        }
        if from_cache {
            release_seam(frame, quantized_dofs);
            cached = None;
        }
        frame += 1;
        offset = 0;
        let mut cached2: Option<Vec<f32>> = None;
        if has_cache {
            cached2 = cache_acquire(frame, quantized_dofs);
        }
        let from_cache2 = cached2.is_some();
        if !from_cache2 {
            decode_direct(frame, dynamic_dofs, &mut block);
        }
        {
            let decompressed: &[f32] = match &cached2 {
                Some(c) => c,
                None => &block,
            };
            let mut off = offset as usize;
            for i in 0..dynamic_dofs as usize {
                interpolated[i] += decompressed[off] * frac;
                off += dof as usize;
            }
        }
        if from_cache2 {
            release_seam(frame, quantized_dofs);
        }
    }
    let recompose = RecomposeView {
        num_transform_tracks: transform_count,
        num_float_tracks: float_count,
        transform_masks: view.masks,
        float_masks: &view.masks[view.transform_tracks as usize..],
        static_transforms: view.static_dofs,
        static_floats: &view.static_dofs[view.offset_data_offset..],
        dynamic_transforms: &interpolated,
        dynamic_floats: &interpolated[view.scale_data_offset..],
    };
    recompose_seam(&recompose);
    interpolated
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view<'a>(masks: &'a [u16], statics: &'a [f32], offsets: &'a [f32], scales: &'a [f32]) -> WaveletStaticView<'a> {
        WaveletStaticView {
            masks,
            static_dofs: statics,
            quantized_dynamic_dofs: 2,
            transform_tracks: 1,
            float_tracks: 0,
            dof_count: 4,
            preserved: 0,
            max_bit_width: 0,
            offsets,
            scales,
            bit_widths: None,
            offset_data_offset: 0,
            scale_data_offset: 0,
        }
    }

    #[test]
    fn sample_wave_chunk_three_chunks_interpolates_adjacent() {
        let masks = [0u16; 1];
        let statics = [0.0f32; 4];
        let v = view(&masks, &statics, &statics, &statics);
        // decoded layout: count=2 tracks x dof=4; frame=1 -> indices 1,5 then 2,6 weighted 0.75/0.25
        let out = sample_wave_chunk(1, 0.25, 1, 0, &v, 3, &[], None, &mut |_, _| 0, &mut |_, buf| {
            for (i, x) in buf.iter_mut().enumerate() {
                *x = i as f32;
            }
        }, &mut |_| {});
        assert_eq!(out, vec![1.25, 5.25]);
    }

    #[test]
    fn sample_wave_chunk_two_chunks_blends() {
        let masks = [0u16; 1];
        let statics = [0.0f32; 4];
        let v = view(&masks, &statics, &statics, &statics);
        // chunkCount!=3: first decode fills 10.., output=0.75*decoded[frame%dof + i*dof]; second fills 100.., output += 0.25*decoded[i*dof]
        let mut call = 0;
        let out = sample_wave_chunk(1, 0.25, 1, 0, &v, 4, &[], Some(&[]), &mut |_, _| 0, &mut |_, buf| {
            call += 1;
            let base = if call == 1 { 10.0 } else { 100.0 };
            for (i, x) in buf.iter_mut().enumerate() {
                *x = base + i as f32;
            }
        }, &mut |_| {});
        // i0: 0.75*11 + 0.25*100 = 33.25; i1: 0.75*15 + 0.25*104 = 37.25
        assert_eq!(out, vec![33.25, 37.25]);
    }

    #[test]
    fn wavelet_sample_pose_mid_block_interpolates() {
        let masks = [0u16; 1];
        let statics = [0.0f32; 4];
        let v = view(&masks, &statics, &statics, &statics);
        // duration=1, frame_count=5 -> last=4; time=0.375 -> x=1.5, frame=1, frac=0.5, offset=1 != dof-1=3
        let out = wavelet_sample_pose(0.375, 1.0, 5, 1, 0, &v, false, &mut |_, _| 0, &mut |_, _| None, &mut |_, _, buf| {
            for (i, x) in buf.iter_mut().enumerate() {
                *x = i as f32 * 10.0;
            }
        }, &mut |_, _| {}, &mut |_| {});
        // i0: dec[1]*0.5+dec[2]*0.5 = 5+10=15; i1: dec[5]*0.5+dec[6]*0.5 = 25+30=55
        assert_eq!(out, vec![15.0, 55.0]);
    }
}
