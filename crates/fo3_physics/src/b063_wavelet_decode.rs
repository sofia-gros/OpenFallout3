//! ウェーブレット圧縮アニメーションのキャッシュ取得と量子化ブロック復号の下書きモジュール。
//!
//! 取得経路の分岐と保持値の復号手順を着地させ、実データ操作は名前つきシームとして明示する。

/// キャッシュアクセス管理シーム。
pub trait ChunkAccessManager {
    /// ロックする。
    fn lock(&mut self);
    /// ロックを解除する。
    fn unlock(&mut self);
    /// キーがロック済みか。
    fn is_locked(&mut self, key: u64, size: usize) -> bool;
    /// チャンクを取り出す。無い場合は 0。
    fn retrieve_chunk(&mut self, key: u64, size: usize) -> usize;
    /// チャンクを確保する。失敗時は 0。
    fn allocate_chunk(&mut self, key: u64, size: usize) -> usize;
    /// 読み取り印を付ける。
    fn mark_for_read(&mut self, key: u64, size: usize);
    /// 書き込み印を付ける。
    fn mark_for_write(&mut self, key: u64, size: usize);
    /// 書き込み印を外す。
    fn unmark_for_write(&mut self, key: u64, size: usize);
}

/// ブロック用キャッシュデータを取得する（部分着地：取得経路の中核分岐）。
/// ロック済みなら即座に 0、確保もできなければ 0、新規確保時は復号シームを呼んでから印を外す。
pub fn acquire_block_data<M: ChunkAccessManager>(manager: &mut M, key: u64, dof_count: i32, num_poses: i32, decode_seam: &mut dyn FnMut(usize)) -> usize {
    let size = (dof_count * num_poses * 4) as usize;
    manager.lock();
    if manager.is_locked(key, size) {
        manager.unlock();
        return 0;
    }
    let mut data = manager.retrieve_chunk(key, size);
    if data == 0 {
        data = manager.allocate_chunk(key, size);
        if data == 0 {
            manager.unlock();
            return 0;
        }
        manager.mark_for_read(key, size);
        manager.mark_for_write(key, size);
        manager.unlock();
        decode_seam(data);
        manager.lock();
        manager.unmark_for_write(key, size);
        manager.unlock();
    } else {
        manager.mark_for_read(key, size);
        manager.unlock();
    }
    data
}

/// 量子化ブロックの先頭保持値を復号し、残部をシームへ渡す。
/// 保持値の個数だけ 4 バイト組を f32 として読み、初期化フラグが立たなければ中断する。
pub fn decode_quantized_block(input: &[u8], preserved: u8, total_count: i32, initialized: &mut bool, init_seam: &mut dyn FnMut(&mut bool), rest_seam: &mut dyn FnMut(&[u8], usize, i32)) -> Vec<f32> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    for _ in 0..preserved {
        let v = f32::from_le_bytes([input[pos], input[pos + 1], input[pos + 2], input[pos + 3]]);
        out.push(v);
        pos += 4;
    }
    if !*initialized {
        init_seam(initialized);
        if !*initialized {
            return out;
        }
    }
    rest_seam(&input[pos..], preserved as usize, total_count - preserved as i32);
    out
}


/// 量子化パラメータの作業領域。
#[derive(Debug, Clone, Copy, Default)]
pub struct QuantWork {
    /// オフセット値。
    pub off: f32,
    /// スケール値。
    pub scale: f32,
    /// 量子化値。
    pub quant: i32,
    /// ビット幅。
    pub bits: u8,
}

/// ブロック復号ループ（部分着地：トラックごとの量子化計算の中核）。
/// 初回に全体バイト数を求めてアライン済みスロットを進め、各トラックで
/// ビット幅を更新し、量子化値 `(-off * (1<<bits) / scale)`（上限なら -1）を求める。
/// 実復号 2 段はシームへ委ねる。
pub fn decode_block_loop(
    block_size: i32,
    preserved: u8,
    header_bits: u8,
    offsets: &[f32],
    scales: &[f32],
    bit_widths: Option<&[u8]>,
    slot: &mut usize,
    decode_seam: &mut dyn FnMut(i32, i32),
) -> Vec<QuantWork> {
    // 記述子のメモリ上の並びは [ビット幅, 保持値]。サイズ式は apBytes[0]=ビット幅、apBytes[1]=保持値として読む。
    let base_slot = *slot;
    let bytes = crate::b063_wavelet::quantization_block_size(block_size, &[header_bits, preserved]);
    *slot = base_slot + ((bytes + 0x7f) & !0x7f) as usize;
    let mut works = Vec::new();
    for i in 0..offsets.len() {
        let bits = match bit_widths {
            Some(bw) => bw[i],
            None => header_bits,
        };
        let track_bytes = crate::b063_wavelet::quantization_block_size(block_size, &[bits, preserved]);
        let lv = 1i32 << bits;
        let mut quant = (-offsets[i] * lv as f32 / scales[i]) as i32;
        if quant == lv {
            quant -= 1;
        }
        works.push(QuantWork { off: offsets[i], scale: scales[i], quant, bits });
        decode_seam(track_bytes, quant);
    }
    // 終了時にスロットを元の位置へ戻す。
    *slot = base_slot;
    works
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

/// インデックス指定のブロック復号呼び出し一式。
/// 計測開始シーム → 引数組み立て → 復号シーム → 計測終了シームの順に行う。
#[allow(clippy::too_many_arguments)]
pub fn decode_block_for_index(
    index: u32,
    target: u32,
    value: u32,
    divisor: u32,
    flag31: bool,
    flag30: bool,
    off38: u32,
    off3c: u32,
    off40: u32,
    off54: u32,
    off5c: u32,
    base: u32,
    table: &[u32],
    timer_seam: &mut dyn FnMut(bool),
    decode_seam: &mut dyn FnMut(u32, DecodeArgs),
) {
    timer_seam(true);
    let args = build_decode_args(index, value, divisor, flag31, flag30, off38, off3c, off40, off54, off5c, base, table);
    decode_seam(target, args);
    timer_seam(false);
}

/// サンプル／サンプラ共通の動的自由度数決定（部分着地）。
/// トラック数が一致しなければ統計シームで再計算し、一致すれば量子化形式の値をそのまま使う。
pub fn resolve_dynamic_dofs(
    requested_transforms: u32,
    requested_floats: u32,
    anim_transform_tracks: u32,
    anim_float_tracks: i32,
    quantized_dynamic_dofs: u32,
    analyze_seam: &dyn Fn(bool) -> u32,
) -> u32 {
    if requested_transforms != anim_transform_tracks || requested_floats != anim_float_tracks as u32 {
        return analyze_seam(requested_floats == 0);
    }
    quantized_dynamic_dofs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_loop_quant_literal() {
        // preserved=0, bits=3 -> lv=8; off=-0.5, scale=2.0 -> quant = (0.5*8/2)=2
        let mut slot = 0usize;
        let works = decode_block_loop(16, 0, 3, &[-0.5], &[2.0], None, &mut slot, &mut |_, _| {});
        assert_eq!(works[0].quant, 2);
        // 初回バイト数: 記述子 [bits=3, preserved=0] -> ((16-0)*3+7)/8+0 = 6。スロットは終了時に元の位置へ戻る。
        assert_eq!(slot, 0);
    }

    #[test]
    fn resolve_dynamic_dofs_branches() {
        assert_eq!(resolve_dynamic_dofs(4, 2, 4, 2, 99, &|_| 7), 99);
        assert_eq!(resolve_dynamic_dofs(3, 0, 4, 2, 99, &|zero| if zero { 7 } else { 8 }), 7);
    }
}
