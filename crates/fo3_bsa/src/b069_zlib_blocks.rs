//! B069: 圧縮ブロック処理（ウィンドウ補充・最長一致・ブロック駆動）。
//! 外部ブロック送信はシーム（クロージャ）越しに呼ぶ。

/// ブロック処理の戻り区分。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockState {
    /// さらに入力が必要
    NeedMore,
    /// ブロック完了
    BlockDone,
    /// 終了処理開始
    FinishStarted,
    /// 終了完了
    FinishDone,
}

/// 圧縮エンジンの作業状態。
pub struct BlockEngine {
    /// ウィンドウ
    pub window: Vec<u8>,
    /// ウィンドウサイズ
    pub w_size: usize,
    /// ウィンドウ総容量
    pub window_size: usize,
    /// 現在位置
    pub strstart: usize,
    /// 先読み量
    pub lookahead: usize,
    /// ハッシュ値
    pub ins_h: u32,
    /// ハッシュシフト
    pub hash_shift: u32,
    /// ハッシュマスク
    pub hash_mask: u32,
    /// ハッシュ先頭表
    pub head: Vec<u16>,
    /// ハッシュ鎖表
    pub prev: Vec<u16>,
    /// ハッシュ表サイズ
    pub hash_size: usize,
    /// ウィンドウマスク
    pub w_mask: usize,
    /// 一致開始位置
    pub match_start: usize,
    /// 一致長
    pub match_length: usize,
    /// 前回一致長
    pub prev_length: usize,
    /// 前回一致位置
    pub prev_match: usize,
    /// 一致保留フラグ
    pub match_available: bool,
    /// 最大遅延一致長
    pub max_lazy_match: usize,
    /// 戦略（0..3）
    pub strategy: i32,
    /// ブロック開始位置（負数可）
    pub block_start: i64,
    /// リテラルバッファ
    pub l_buf: Vec<u8>,
    /// 距離バッファ
    pub d_buf: Vec<u16>,
    /// 記録済みリテラル数
    pub last_lit: usize,
    /// リテラルバッファ容量
    pub lit_bufsize: usize,
    /// 出力残量（シーム観測用）
    pub avail_out: usize,
}

impl BlockEngine {
    fn insert_string(&mut self) -> usize {
        self.ins_h = ((self.ins_h << self.hash_shift) ^ self.window[self.strstart + 2] as u32) & self.hash_mask;
        let hash_head = self.head[self.ins_h as usize] as usize;
        self.prev[self.strstart & self.w_mask] = hash_head as u16;
        self.head[self.ins_h as usize] = self.strstart as u16;
        hash_head
    }
    fn tally_lit(&mut self, c: u8) -> bool {
        self.d_buf[self.last_lit] = 0;
        self.l_buf[self.last_lit] = c;
        self.last_lit += 1;
        self.last_lit == self.lit_bufsize - 1
    }
    fn tally_dist(&mut self, dist: usize, len: usize) -> bool {
        self.d_buf[self.last_lit] = dist as u16;
        self.l_buf[self.last_lit] = (len - 3) as u8;
        self.last_lit += 1;
        self.last_lit == self.lit_bufsize - 1
    }
}

/// 2 バイト先行チェック付き最長一致: 先頭 2 バイトが異なれば 2 を返し、
/// 一致すれば走査を進めて長さを求め、先読み量で頭打ちにする。
/// 走査上限は現在位置 + 258。
pub fn longest_match_checked(s: &mut BlockEngine, cur_match: usize) -> usize {
    let scan_start = s.strstart;
    let strend = scan_start + 258;
    if s.window[cur_match] != s.window[scan_start] || s.window[cur_match + 1] != s.window[scan_start + 1] {
        return 3 - 1;
    }
    let mut scan = scan_start + 2;
    let mut m = cur_match + 2;
    loop {
        // 8 バイト分の前進比較（トレースの展開形）
        let mut advanced = false;
        for _ in 0..8 {
            scan += 1;
            m += 1;
            if s.window.get(scan) != s.window.get(m) {
                advanced = true;
                break;
            }
        }
        let _ = advanced;
        if s.window.get(scan) != s.window.get(m) || scan >= strend {
            break;
        }
    }
    let len = 258usize as i64 - (strend as i64 - scan as i64);
    if len < 3 {
        return 3 - 1;
    }
    s.match_start = cur_match;
    let len = len as usize;
    if len <= s.lookahead { len } else { s.lookahead }
}

/// ウィンドウ補充: 空きが不足する間、ウィンドウを前方へ詰め、
/// ハッシュ表の位置をウィンドウサイズ分だけ差し引いて（未満は 0）、
/// 入力を取り込み、チェックサム種別に応じた更新シームを呼ぶ。
/// ループ条件は先読み 262 未満かつ入力が残っている間。
pub fn fill_window(
    s: &mut BlockEngine,
    input: &[u8],
    input_pos: &mut usize,
    wrap: i32,
    checksum: &mut u32,
) {
    loop {
        let mut more = s.window_size - s.lookahead - s.strstart;
        if s.strstart >= s.w_size + (s.w_size - 262) {
            let wsize = s.w_size;
            // ウィンドウ後半を先頭へコピーする（長さはウィンドウサイズ）
            let src: Vec<u8> = s.window.iter().skip(wsize).take(wsize).cloned().collect();
            for (i, b) in src.iter().enumerate() {
                if i < s.window.len() { s.window[i] = *b; }
            }
            s.match_start = s.match_start.saturating_sub(wsize);
            s.strstart -= wsize;
            s.block_start -= wsize as i64;
            for v in s.head.iter_mut() { *v = if (*v as usize) >= wsize { *v - wsize as u16 } else { 0 }; }
            for v in s.prev.iter_mut() { *v = if (*v as usize) >= wsize { *v - wsize as u16 } else { 0 }; }
            more += wsize;
        }
        if *input_pos >= input.len() {
            return;
        }
        let avail = input.len() - *input_pos;
        let len = avail.min(more);
        if len == 0 {
            return;
        }
        let chunk = &input[*input_pos..*input_pos + len];
        if wrap == 1 {
            *checksum = super::b069_zlib_core::adler32_update(*checksum, Some(chunk));
        } else if wrap == 2 {
            *checksum = super::b069_zlib_core::crc32_entry(*checksum, Some(chunk));
        }
        let at = s.strstart + s.lookahead;
        if s.window.len() < at + len { s.window.resize(at + len, 0); }
        s.window[at..at + len].copy_from_slice(chunk);
        *input_pos += len;
        s.lookahead += len;
        if s.lookahead >= 3 {
            s.ins_h = s.window[s.strstart] as u32;
            s.ins_h = ((s.ins_h << s.hash_shift) ^ s.window[s.strstart + 1] as u32) & s.hash_mask;
        }
        if !(s.lookahead < 262 && *input_pos < input.len()) {
            break;
        }
    }
}

/// 蓄積ブロック送信の末尾部分（抽出断片の範囲）:
/// ブロック開始が負でなければウィンドウ上の範囲を送信シームへ渡し、
/// 開始位置を現在位置へ進め、保留を流す。出力が尽きれば
/// 終了フラッシュ時は 2、それ以外は 0。残れば終了時 3、それ以外は 1。
pub fn deflate_stored_tail(
    s: &mut BlockEngine,
    flush: i32,
    emit: &mut dyn FnMut(Option<&[u8]>, bool),
    flush_pending: &mut dyn FnMut(),
) -> i32 {
    let data: Option<Vec<u8>> = if s.block_start >= 0 {
        let a = s.block_start as usize;
        Some(s.window[a..s.strstart].to_vec())
    } else {
        None
    };
    emit(data.as_deref(), flush == 4);
    s.block_start = s.strstart as i64;
    flush_pending();
    if s.avail_out == 0 {
        if flush == 4 { 2 } else { 0 }
    } else if flush == 4 { 3 } else { 1 }
}

/// 高速ブロック駆動: 先読みが 262 未満なら補充し、入力待ちなら
/// NeedMore を返す。ハッシュ挿入後に一致を取り、一致長 3 以上なら
/// 距離を記録して一致分だけ進み、それ以外はリテラルを記録する。
/// バッファが満杯になったらブロック送信シームを呼ぶ。
pub fn deflate_fast(
    s: &mut BlockEngine,
    flush: i32,
    fill: &mut dyn FnMut(&mut BlockEngine),
    longest_main: &mut dyn FnMut(&mut BlockEngine, usize) -> usize,
    emit_block: &mut dyn FnMut(&mut BlockEngine, bool),
) -> BlockState {
    let mut hash_head = 0usize;
    loop {
        if s.lookahead < 262 {
            fill(s);
            if s.lookahead < 262 && flush == 0 {
                return BlockState::NeedMore;
            }
            if s.lookahead == 0 {
                break;
            }
        }
        if s.lookahead >= 3 {
            hash_head = s.insert_string();
        }
        if hash_head != 0 && s.strstart - hash_head <= s.w_size - 262 {
            if s.strategy < 2 {
                s.match_length = longest_main(s, hash_head);
            } else if s.strategy == 3 && s.strstart - hash_head == 1 {
                s.match_length = longest_match_checked(s, hash_head);
            }
        }
        let bflush;
        if s.match_length >= 3 {
            let dist = s.strstart - s.match_start;
            bflush = s.tally_dist(dist, s.match_length);
            s.lookahead -= s.match_length;
            if s.match_length <= s.max_lazy_match && s.lookahead >= 3 {
                s.match_length -= 1;
                while s.match_length != 0 {
                    s.strstart += 1;
                    s.insert_string();
                    s.match_length -= 1;
                }
                s.strstart += 1;
            } else {
                s.strstart += s.match_length;
                s.match_length = 0;
                s.ins_h = s.window[s.strstart] as u32;
                s.ins_h = ((s.ins_h << s.hash_shift) ^ s.window[s.strstart + 1] as u32) & s.hash_mask;
            }
        } else {
            let c = s.window[s.strstart];
            bflush = s.tally_lit(c);
            s.lookahead -= 1;
            s.strstart += 1;
        }
        if bflush {
            emit_block(s, false);
            s.block_start = s.strstart as i64;
            if s.avail_out == 0 {
                return BlockState::NeedMore;
            }
        }
    }
    emit_block(s, flush == 4);
    s.block_start = s.strstart as i64;
    if s.avail_out == 0 {
        return if flush == 4 { BlockState::FinishStarted } else { BlockState::NeedMore };
    }
    if flush == 4 { BlockState::FinishDone } else { BlockState::BlockDone }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn engine(window: Vec<u8>) -> BlockEngine {
        BlockEngine { window, w_size: 32768, window_size: 65536, strstart: 0, lookahead: 10,
            ins_h: 0, hash_shift: 5, hash_mask: 32767, head: vec![0; 32768], prev: vec![0; 32768],
            hash_size: 32768, w_mask: 32767, match_start: 0, match_length: 0, prev_length: 0,
            prev_match: 0, match_available: false, max_lazy_match: 258, strategy: 0,
            block_start: 0, l_buf: vec![0; 1024], d_buf: vec![0; 1024], last_lit: 0,
            lit_bufsize: 1024, avail_out: 10 }
    }
    #[test]
    fn longest_checked_mismatch() {
        let mut e = engine(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        e.window[0] = 9;
        assert_eq!(longest_match_checked(&mut e, 5), 2);
    }
    #[test]
    fn longest_checked_match() {
        // 同じ並びが 2 箇所にある場合、少なくとも 3 以上の長さが返る
        let mut w = vec![0u8; 600];
        w[0..6].copy_from_slice(&[7, 8, 9, 10, 11, 12]);
        w[100..106].copy_from_slice(&[7, 8, 9, 10, 11, 12]);
        let mut e = engine(w);
        e.strstart = 100;
        e.lookahead = 300;
        let len = longest_match_checked(&mut e, 0);
        assert!(len >= 3, "len={len}");
        assert_eq!(e.match_start, 0);
    }
    #[test]
    fn stored_tail_codes() {
        let mut e = engine(vec![1, 2, 3]);
        e.strstart = 3;
        let mut emitted = 0;
        let rc = deflate_stored_tail(&mut e, 4, &mut |d, _| { if d.is_some() { emitted += 1; } }, &mut || {});
        assert_eq!(rc, 3);
        assert_eq!(emitted, 1);
        e.avail_out = 0;
        let rc = deflate_stored_tail(&mut e, 0, &mut |_, _| {}, &mut || {});
        assert_eq!(rc, 0);
    }
}
