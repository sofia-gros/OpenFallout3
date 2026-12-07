//! B069: 圧縮ストリームの初期化・リセット系。
//! フィールドは原典のオフセット配置に対応する記述名で保持する。

use super::b069_zlib_core::{adler32_update, crc32_entry};

/// 伸長側ストリーム（フィールド順は原典レイアウト順）。
#[derive(Default)]
pub struct InflateStream {
    /// 入力残量フィールド（原典 +0x08）
    pub avail_in: u32,
    /// 総入力フィールド（原典 +0x14）
    pub total_in: u64,
    /// 出力残量フィールド（原典 +0x18 相当のストリーム側）
    pub avail_out: u32,
    /// 状態への参照インデックス（0 = 無し）
    pub state: Option<usize>,
    /// 予約フラグ（確保した直後は 1、既存状態の再利用時は 0）
    pub reserved: u32,
    /// メッセージ有無
    pub has_msg: bool,
    /// カスタム確保フック有無
    pub has_zalloc: bool,
    /// カスタム解放フック有無
    pub has_zfree: bool,
    /// 不透明ポインタ有無
    pub opaque_is_null: bool,
    /// 確定したラップ種別
    pub wrap: u32,
    /// 確定したウィンドウビット数
    pub wbits: u32,
}

/// 伸長側状態。
#[derive(Default, Clone)]
pub struct InflateState {
    /// モード（原典 +0x00）
    pub mode: u32,
    /// ラップ種別（原典 +0x18 の対象フィールド群の先頭）
    pub wrap: u32,
    /// ウィンドウビット数
    pub wbits: u32,
    /// ウィンドウ確保有無
    pub has_window: bool,
    /// 汎用フィールド群（原典 +0x00,+0x04,+0x0c,+0x20,+0x24,+0x30,+0x34 を 0 化）
    pub fields_zeroed: [u32; 7],
    /// 保留バッファ先頭オフセット（原典では状態 +0x528）
    pub pending_base: usize,
    /// 保留ポインタ 3 点（いずれも保留バッファ先頭を指す）
    pub pending_ptrs: [usize; 3],
    /// ウィンドウ内容（未確保なら空）
    pub window: Vec<u8>,
    /// ウィンドウ有効サイズ
    pub wsize: usize,
    /// ウィンドウ書き込み位置
    pub write: usize,
    /// ウィンドウ内有効バイト数
    pub whave: usize,
}

/// ウィンドウ保守: ウィンドウが無ければ 2^wbits バイトを確保し
/// （失敗で 1 を返す）、有効サイズが 0 なら初期化する。
/// 今回出力された分（out - avail_out）をウィンドウ末尾へ取り込む:
/// 出力量が有効サイズ以上なら末尾だけを全体へコピーし、
/// それ以外は書き込み位置から折り返しを考慮してコピーする。
pub fn update_window(state: &mut InflateState, next_out_tail: &[u8], out_total: usize, avail_out: usize, alloc_fails: bool) -> i32 {
    if state.window.is_empty() {
        if alloc_fails {
            return 1;
        }
        state.window = vec![0; 1usize << state.wbits];
        state.has_window = true;
    }
    if state.wsize == 0 {
        state.wsize = 1usize << state.wbits;
        state.write = 0;
        state.whave = 0;
    }
    let copy = out_total - avail_out;
    let wsize = state.wsize;
    if copy >= wsize {
        let src = &next_out_tail[next_out_tail.len() - wsize..];
        state.window[..wsize].copy_from_slice(src);
        state.write = 0;
        state.whave = wsize;
    } else {
        let mut dist = wsize - state.write;
        if dist > copy { dist = copy; }
        let start = next_out_tail.len() - copy;
        state.window[state.write..state.write + dist].copy_from_slice(&next_out_tail[start..start + dist]);
        let rest = copy - dist;
        if rest != 0 {
            state.window[..rest].copy_from_slice(&next_out_tail[start + dist..start + dist + rest]);
            state.write = rest;
            state.whave = wsize;
        } else {
            state.write += dist;
            if state.write == wsize { state.write = 0; }
            if state.whave < wsize { state.whave += dist; }
        }
    }
    0
}

/// 伸長リセット本体: ストリームと状態が両方存在すれば状態側の
/// 指定フィールドとストリーム側 3 フィールドを 0 にし、保留ポインタ
/// 3 点を保留バッファ先頭へ揃えて 0 を返す。欠ければ -2 を返す。
pub fn inflate_reset_keep(stream: Option<&mut InflateStream>, state: Option<&mut InflateState>) -> i32 {
    let (stream, state) = match (stream, state) {
        (Some(s), Some(t)) => (s, t),
        _ => return -2,
    };
    state.wrap = 0;
    stream.total_in = 0;
    stream.avail_in = 0;
    stream.avail_out = 0;
    state.fields_zeroed = [0; 7];
    state.mode = 0;
    let p = state.pending_base;
    state.pending_ptrs = [p, p, p];
    0
}

/// 伸長初期化（ウィンドウビット指定版）。
/// バージョン先頭文字が '1' でなく、または構造体サイズが 0x38 と
/// 異なれば -6、ストリームが無ければ -2 を返す。
/// 状態が無ければ確保を試み（失敗で -4）、確保時は予約フラグ 1、
/// 既存時は 0。負のウィンドウビットはラップ 0 で絶対値化し、
/// 正ではラップ = (bits >> 4) + 1、48 未満なら下位 4 ビットに丸める。
/// 範囲外（8 未満・15 超）は確保した状態を解放して -2。
/// 最後に伸長リセット本体の結果を返す。
#[allow(clippy::too_many_arguments)]
pub fn inflate_init2(
    stream: Option<&mut InflateStream>,
    mut state: Option<&mut InflateState>,
    window_bits_in: i32,
    version: Option<&[u8]>,
    stream_size: i32,
    state_exists: bool,
    alloc_fails: bool,
) -> i32 {
    if version.map_or(true, |v| v.is_empty() || v[0] != b'1') || stream_size != 0x38 {
        return -6;
    }
    let stream = match stream {
        None => return -2,
        Some(s) => s,
    };
    stream.has_msg = false;
    if !stream.has_zalloc {
        stream.has_zalloc = true;
        stream.opaque_is_null = true;
    }
    if !stream.has_zfree {
        stream.has_zfree = true;
    }
    let mut window_bits = window_bits_in;
    let wrap: i32;
    if !state_exists {
        if alloc_fails {
            return -4;
        }
        stream.state = Some(0);
        stream.reserved = 1;
    } else {
        stream.reserved = 0;
    }
    if window_bits < 0 {
        wrap = 0;
        window_bits = -window_bits;
    } else {
        wrap = (window_bits >> 4) + 1;
        if window_bits < 48 {
            window_bits &= 15;
        }
    }
    // ラップは範囲検査より前に状態側へ書かれる（原典の順序）。
    if let Some(t) = state.as_mut() {
        t.wrap = wrap as u32;
    }
    if !(8..=15).contains(&window_bits) {
        if stream.reserved == 1 {
            stream.state = None;
        }
        stream.state = None;
        return -2;
    }
    // 状態側へラップとウィンドウビットを書き、ウィンドウを未確保に戻して
    // 伸長リセット本体へ委ねる（原典の委譲順序どおり）。
    let state = match state {
        Some(t) => t,
        None => return -2,
    };
    state.wbits = window_bits as u32;
    state.has_window = false;
    state.window = Vec::new();
    state.wsize = 0;
    stream.wrap = wrap as u32;
    stream.wbits = window_bits as u32;
    inflate_reset_keep(Some(stream), Some(state))
}

/// 伸長初期化の既定版: ウィンドウビット 15 で指定版へ転送する。
pub fn inflate_init(stream: Option<&mut InflateStream>, state: Option<&mut InflateState>, version: Option<&[u8]>, stream_size: i32, state_exists: bool, alloc_fails: bool) -> i32 {
    inflate_init2(stream, state, 15, version, stream_size, state_exists, alloc_fails)
}

/// 圧縮側状態の最小モデル（初期化・リセット用）。
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct DeflateInitState {
    /// ラップ種別（0=なし, 1=adler, 2=crc）
    pub wrap: i32,
    /// ウィンドウビット
    pub w_bits: u32,
    /// ハッシュサイズ等から決まる作業領域サイズ
    pub lit_bufsize: u32,
}

/// 圧縮初期化本体: バージョン先頭が '1' でなくサイズが 0x38 でなければ -6、
/// 対象が無ければ -2（符号変数 1 から 3 を引いた値）。
/// レベル -1 は 6 に直し、負のウィンドウビットは符号 0 で絶対値化、
/// 15 超は符号 2 で 16 を引く。検証範囲を外れれば -2。
/// ウィンドウビット 8 は 9 に上げる。作業領域は 0x16b8 バイト。
/// 各サイズは 2 の冪で計算し、確保失敗時は -4 を返す。
#[allow(clippy::too_many_arguments)]
pub fn deflate_init2_core(
    obj_present: bool,
    level_in: i32,
    method: i32,
    window_bits_in: i32,
    mem_level: i32,
    strategy: i32,
    version: Option<&[u8]>,
    stream_size: i32,
    alloc_fails: bool,
    sub_alloc_fails: bool,
) -> Result<DeflateInitState, i32> {
    if version.map_or(true, |v| v.is_empty() || v[0] != b'1') || stream_size != 0x38 {
        return Err(-6);
    }
    if !obj_present {
        return Err(1 - 3);
    }
    let mut level = level_in;
    let mut sign: i32 = 1;
    let mut window_bits = window_bits_in;
    if level == -1 { level = 6; }
    if window_bits < 0 {
        sign = 0;
        window_bits = -window_bits;
    } else if window_bits > 15 {
        sign = 2;
        window_bits -= 16;
    }
    let b = window_bits as u32;
    if !(1..=9).contains(&mem_level) || method != 8 || !(8..=15).contains(&b) || level < 0 || level > 9 || strategy < 0 || strategy > 3 {
        return Err(-2);
    }
    let mut b = b;
    if b == 8 { b = 9; }
    if alloc_fails {
        return Err(-4);
    }
    let s1 = 1u32 << b;
    let t = (mem_level + 7) as u32;
    let s2 = 1u32 << t;
    let s3 = 1u32 << (mem_level + 6) as u32;
    if sub_alloc_fails {
        return Err(-4);
    }
    let _ = (s1, s2, sign);
    // 作業領域サイズは 2^(メモリレベル+6)（原典の該当フィールドの値。
    // 2^(メモリレベル+7) はハッシュ表サイズ側の値で、こちらではない）
    Ok(DeflateInitState { wrap: sign, w_bits: b, lit_bufsize: s3 })
}

/// 圧縮初期化の既定版: 手法 8・ウィンドウ 15・メモリ 8・戦略 0 で本体へ転送する。
pub fn deflate_init_default(obj_present: bool, level: i32, version: Option<&[u8]>, stream_size: i32, alloc_fails: bool, sub_alloc_fails: bool) -> Result<DeflateInitState, i32> {
    deflate_init2_core(obj_present, level, 8, 15, 8, 0, version, stream_size, alloc_fails, sub_alloc_fails)
}

/// 圧縮リセットの末尾部分（抽出断片の範囲）:
/// チェックサム初期値はラップ 2 のとき CRC 系、それ以外は Adler 系で、
/// いずれも空入力に対する値。最終フラッシュ種別を 0 に戻し、
/// 内部リセットと作業領域初期化のシームを順に呼んで 0 を返す。
pub fn deflate_reset_tail(wrap: i32, seams: &mut Vec<&'static str>) -> (u32, i32) {
    let adler = if wrap == 2 {
        crc32_entry(0, None)
    } else {
        adler32_update(0, None)
    };
    seams.push("reset_internal");
    seams.push("lm_init");
    (adler, 0)
}

/// 圧縮リセットのストリーム側モデル。
#[derive(Default)]
pub struct DeflateResetStream {
    /// ストリーム有無
    pub present: bool,
    /// 状態有無
    pub has_state: bool,
    /// 確保フック有無
    pub has_alloc: bool,
    /// 解放フック有無
    pub has_free: bool,
    /// 総入力
    pub total_in: u64,
    /// 総出力
    pub total_out: u64,
    /// メッセージ有無
    pub has_msg: bool,
    /// データ種別
    pub data_type: i32,
    /// チェックサム現在値
    pub adler: u32,
}

/// 圧縮リセットの状態側モデル。
#[derive(Default)]
pub struct DeflateResetState {
    /// ラップ種別（負なら反転して戻す）
    pub wrap: i32,
    /// 内部状態コード
    pub status: i32,
    /// 保留量
    pub pending: usize,
    /// 保留出力位置が保留バッファ先頭か
    pub pending_out_at_base: bool,
    /// 前回フラッシュ
    pub last_flush: i32,
}

/// 圧縮リセット本体: ストリーム・状態・確保/解放フックのいずれかが
/// 欠ければ -2。総入出力を 0 にし、メッセージを消し、データ種別を 2、
/// 保留を空にして保留出力位置を先頭へ戻す。ラップが負なら反転し、
/// 状態コードはラップ有りで 42、無しで 113。チェックサムはラップ 2 で
/// CRC 系、それ以外で Adler 系の空値を入れ、前回フラッシュを 0 に戻し、
/// 状態クリアと作業領域初期化のシームを順に呼んで 0 を返す。
pub fn deflate_reset_full(
    stream: Option<&mut DeflateResetStream>,
    state: Option<&mut DeflateResetState>,
    seams: &mut Vec<&'static str>,
) -> i32 {
    let (stream, state) = match (stream, state) {
        (Some(s), Some(t)) if s.has_state && s.has_alloc && s.has_free => (s, t),
        _ => return -2,
    };
    stream.total_in = 0;
    stream.total_out = 0;
    stream.has_msg = false;
    stream.data_type = 2;
    state.pending_out_at_base = true;
    state.pending = 0;
    if state.wrap < 0 { state.wrap = -state.wrap; }
    state.status = if state.wrap != 0 { 42 } else { 113 };
    stream.adler = if state.wrap == 2 {
        crc32_entry(0, None)
    } else {
        adler32_update(0, None)
    };
    state.last_flush = 0;
    seams.push("reset_internal");
    seams.push("lm_init");
    0
}

/// 既定確保フック: 個数×サイズのバイト数を確保サイズとして返す
/// （実確保は呼び出し側シーム）。
pub fn default_alloc(count: u32, size: u32) -> u32 {
    count.wrapping_mul(size)
}

/// 既定解放フック: 解放対象サイズを受け取るだけの転送点。
pub fn default_free(size: u32) -> u32 {
    size
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_keep_paths() {
        assert_eq!(inflate_reset_keep(None, None), -2);
        let mut s = InflateStream { avail_in: 9, total_in: 9, avail_out: 9, ..Default::default() };
        let mut t = InflateState { pending_base: 0x528, ..Default::default() };
        assert_eq!(inflate_reset_keep(Some(&mut s), Some(&mut t)), 0);
        assert_eq!(t.pending_ptrs, [0x528; 3]);
        assert_eq!((s.avail_in, s.total_in), (0, 0));
    }
    #[test]
    fn init2_version_and_range() {
        let mut s = InflateStream::default();
        let mut t = InflateState::default();
        assert_eq!(inflate_init2(Some(&mut s), Some(&mut t), 15, Some(b"2.0"), 0x38, false, false), -6);
        let mut s = InflateStream::default();
        let mut t = InflateState::default();
        assert_eq!(inflate_init2(Some(&mut s), Some(&mut t), 7, Some(b"1.2"), 0x38, false, false), -2);
        let mut s = InflateStream { avail_in: 5, total_in: 5, ..Default::default() };
        let mut t = InflateState { pending_base: 0x528, ..Default::default() };
        assert_eq!(inflate_init2(Some(&mut s), Some(&mut t), -12, Some(b"1.2"), 0x38, false, false), 0);
        assert_eq!(s.reserved, 1);
        // リセット委譲でストリーム側が 0 化され、状態にラップ 0 と wbits 12 が残る
        assert_eq!((s.avail_in, s.total_in), (0, 0));
        assert_eq!((t.wrap, t.wbits), (0, 12));
    }
    #[test]
    fn update_window_paths() {
        let mut t = InflateState { wbits: 3, ..Default::default() };
        // 確保失敗で 1
        assert_eq!(update_window(&mut t, &[1, 2, 3], 3, 0, true), 1);
        // 出力 3 バイトを取り込む（wsize=8）
        assert_eq!(update_window(&mut t, &[1, 2, 3], 3, 0, false), 0);
        assert_eq!((t.whave, t.write), (3, 3));
        assert_eq!(&t.window[..3], &[1, 2, 3]);
        // 出力量が wsize 以上なら末尾 wsize バイトで全体を置き換える
        let tail: Vec<u8> = (0..20).collect();
        assert_eq!(update_window(&mut t, &tail, 20, 0, false), 0);
        assert_eq!((t.whave, t.write), (8, 0));
        assert_eq!(&t.window[..], &tail[12..20]);
    }
    #[test]
    fn deflate_reset_full_paths() {
        let mut seams = Vec::new();
        assert_eq!(deflate_reset_full(None, None, &mut seams), -2);
        let mut s = DeflateResetStream { present: true, has_state: true, has_alloc: true, has_free: true, total_in: 9, total_out: 9, data_type: 0, adler: 0, ..Default::default() };
        let mut t = DeflateResetState { wrap: -2, pending: 7, last_flush: 3, ..Default::default() };
        assert_eq!(deflate_reset_full(Some(&mut s), Some(&mut t), &mut seams), 0);
        assert_eq!((s.total_in, s.total_out, s.data_type, s.adler), (0, 0, 2, 0));
        assert_eq!((t.wrap, t.status, t.pending, t.last_flush), (2, 42, 0, 0));
        assert_eq!(seams, vec!["reset_internal", "lm_init"]);
    }
    #[test]
    fn deflate_init_paths() {
        assert_eq!(deflate_init_default(true, -1, Some(b"1.2"), 0x38, false, false).unwrap().w_bits, 15);
        assert_eq!(deflate_init_default(false, 6, Some(b"1.2"), 0x38, false, false), Err(-2));
        assert_eq!(deflate_init_default(true, 6, Some(b"1.2"), 0x30, false, false), Err(-6));
        // ウィンドウ 8 は 9 に上がる
        assert_eq!(deflate_init2_core(true, 6, 8, 8, 8, 0, Some(b"1"), 0x38, false, false).unwrap().w_bits, 9);
    }
    #[test]
    fn reset_tail_values() {
        let mut seams = Vec::new();
        let (adler, rc) = deflate_reset_tail(1, &mut seams);
        assert_eq!((adler, rc), (1, 0));
        assert_eq!(seams, vec!["reset_internal", "lm_init"]);
        let (crc, _) = deflate_reset_tail(2, &mut Vec::new());
        assert_eq!(crc, 0);
    }
    #[test]
    fn alloc_hooks() {
        assert_eq!(default_alloc(3, 16), 48);
        assert_eq!(default_free(48), 48);
    }
}
