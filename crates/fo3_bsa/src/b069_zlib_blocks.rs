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
    /// 総入力
    pub total_in: u64,
    /// 良好一致の閾値
    pub good_match: usize,
    /// 十分な一致長
    pub nice_match: i32,
    /// 最大鎖長
    pub max_chain_length: u32,
    /// リテラル/長さ木の頻度
    pub ltree_freq: [u16; 286],
    /// 距離木の頻度
    pub dtree_freq: [u16; 30],
    /// 保留バッファ総容量
    pub pending_buf_size: usize,
}

/// 長さ値（3..258）に対応する長さ記号の番号（0 始まり）を返す。
/// 基本長と追加ビットの区間は伸長側の標準表と同一の並びを使う。
fn length_code_of(length: usize) -> usize {
    const BASE: [usize; 29] = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
    const EXTRA: [usize; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
    if length == 258 { return 28; }
    for sym in 0..29 {
        if length >= BASE[sym] && length - BASE[sym] < (1usize << EXTRA[sym]) {
            return sym;
        }
    }
    28
}

/// 距離値（1..32768）に対応する距離記号の番号（0 始まり）を返す。
fn dist_code_of(dist: usize) -> usize {
    const BASE: [usize; 30] = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
    const EXTRA: [usize; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];
    for sym in 0..30 {
        if dist >= BASE[sym] && dist - BASE[sym] < (1usize << EXTRA[sym]) {
            return sym;
        }
    }
    29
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
        self.ltree_freq[c as usize] += 1;
        self.last_lit == self.lit_bufsize - 1
    }
    fn tally_dist(&mut self, dist: usize, len: usize) -> bool {
        self.d_buf[self.last_lit] = dist as u16;
        self.l_buf[self.last_lit] = (len - 3) as u8;
        self.last_lit += 1;
        self.ltree_freq[257 + length_code_of(len)] += 1;
        self.dtree_freq[dist_code_of(dist)] += 1;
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

/// 最長一致（本体）: ハッシュ鎖をたどりながら、現在の最良長より
/// 長い一致を探す。走査端の 2 バイトで候補を早期に弾き、一致すれば
/// 8 バイトずつ前進比較する。前回長が良好閾値以上なら鎖長を 1/4 にし、
/// 十分な一致長に達したら鎖走査を打ち切る。結果は先読み量で頭打ち。
pub fn longest_match(s: &mut BlockEngine, cur_match_in: usize) -> usize {
    let mut chain_length = s.max_chain_length;
    let scan_start = s.strstart;
    let mut best_len = s.prev_length;
    let mut nice_match = s.nice_match;
    let limit = if s.strstart > s.w_size - 262 { s.strstart - (s.w_size - 262) } else { 0 };
    let strend = scan_start + 258;
    if s.prev_length >= s.good_match {
        chain_length >>= 2;
    }
    if nice_match > s.lookahead as i32 {
        nice_match = s.lookahead as i32;
    }
    let at = |i: usize| s.window.get(i).copied().unwrap_or(0);
    let mut scan_end1 = at(scan_start + best_len.saturating_sub(1));
    let mut scan_end = at(scan_start + best_len);
    let mut cur_match = cur_match_in;
    loop {
        let m0 = cur_match;
        let gated = at(m0 + best_len) != scan_end
            || at(m0 + best_len.saturating_sub(1)) != scan_end1
            || at(m0) != at(scan_start)
            || at(m0 + 1) != at(scan_start + 1);
        if !gated {
            let mut scan = scan_start + 2;
            let mut m = m0 + 2;
            'group: loop {
                for _ in 0..8 {
                    scan += 1;
                    m += 1;
                    if at(scan) != at(m) { break 'group; }
                }
                if scan >= strend { break 'group; }
            }
            let len = (258i64 - (strend as i64 - scan as i64)) as usize;
            if len > best_len {
                s.match_start = cur_match;
                best_len = len;
                if (len as i32) >= nice_match { break; }
                scan_end1 = at(scan_start + best_len - 1);
                scan_end = at(scan_start + best_len);
            }
        }
        cur_match = s.prev[cur_match & s.w_mask] as usize;
        if cur_match <= limit { break; }
        chain_length -= 1;
        if chain_length == 0 { break; }
    }
    if best_len <= s.lookahead { best_len } else { s.lookahead }
}

/// レベル別構成（最大遅延・良好閾値・十分長・最大鎖長）。
pub struct DeflateConfigEntry {
    /// 最大遅延一致長
    pub max_lazy: usize,
    /// 良好一致の閾値
    pub good_length: usize,
    /// 十分な一致長
    pub nice_length: i32,
    /// 最大鎖長
    pub max_chain: u32,
}

/// 作業領域初期化: ウィンドウ総容量をウィンドウサイズの 2 倍にし、
/// ハッシュ先頭表を全て 0 にし、レベル別構成を読み込み、
/// 位置・先読み・一致長（現在/前回とも 2）・ハッシュ値を初期値へ戻す。
pub fn lm_init(s: &mut BlockEngine, cfg: &DeflateConfigEntry) {
    s.window_size = s.w_size * 2;
    for v in s.head.iter_mut() { *v = 0; }
    s.max_lazy_match = cfg.max_lazy;
    s.good_match = cfg.good_length;
    s.nice_match = cfg.nice_length;
    s.max_chain_length = cfg.max_chain;
    s.strstart = 0;
    s.block_start = 0;
    s.match_length = 2;
    s.prev_length = 2;
    s.lookahead = 0;
    s.match_available = false;
    s.ins_h = 0;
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
        s.total_in += len as u64;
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

/// 蓄積ブロック駆動（全体）: 先読みが 1 以下なら補充し、入力待ち
/// （フラッシュなし）なら 0 を返す。現在位置までを未圧縮範囲として
/// 進め、ブロック上限（0xffff、保留容量-5 で頭打ち）や
/// ウィンドウ末尾までの距離に達したら範囲を送信して保留を流す。
/// 最後は末尾部分（deflate_stored_tail）の戻り値をそのまま返す。
pub fn deflate_stored(
    s: &mut BlockEngine,
    flush: i32,
    fill: &mut dyn FnMut(&mut BlockEngine),
    emit: &mut dyn FnMut(Option<&[u8]>, bool),
    flush_pending: &mut dyn FnMut(),
) -> i32 {
    let mut max_block_size = 0xffffusize;
    if max_block_size > s.pending_buf_size.saturating_sub(5) {
        max_block_size = s.pending_buf_size.saturating_sub(5);
    }
    loop {
        if s.lookahead <= 1 {
            fill(s);
            if s.lookahead == 0 && flush == 0 {
                return 0;
            }
            if s.lookahead == 0 {
                break;
            }
        }
        s.strstart += s.lookahead;
        s.lookahead = 0;
        let max_start = s.block_start + max_block_size as i64;
        if s.strstart == 0 || s.strstart as i64 >= max_start {
            s.lookahead = (s.strstart as i64 - max_start) as usize;
            s.strstart = max_start as usize;
            let data: Option<Vec<u8>> = if s.block_start >= 0 {
                let a = s.block_start as usize;
                Some(s.window[a..s.strstart].to_vec())
            } else {
                None
            };
            emit(data.as_deref(), false);
            s.block_start = s.strstart as i64;
            flush_pending();
            if s.avail_out == 0 {
                return 0;
            }
        }
        if s.strstart as i64 - s.block_start >= (s.w_size - 262) as i64 {
            let data: Option<Vec<u8>> = if s.block_start >= 0 {
                let a = s.block_start as usize;
                Some(s.window[a..s.strstart].to_vec())
            } else {
                None
            };
            emit(data.as_deref(), false);
            s.block_start = s.strstart as i64;
            flush_pending();
            if s.avail_out == 0 {
                return 0;
            }
        }
    }
    deflate_stored_tail(s, flush, emit, flush_pending)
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

/// 遅延ブロック駆動: 前回の一致を保持し、今回の一致がそれ以下なら
/// 前回分を記録して挿入しながら進める。短い一致（5 以下）は戦略 1、
/// または距離 4096 超の長さ 3 の一致では無効化する。
/// 一致保留中なら保留リテラルを記録し、無ければ保留を立てる。
pub fn deflate_slow(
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
        s.prev_length = s.match_length;
        s.prev_match = s.match_start;
        s.match_length = 2;
        if hash_head != 0 && s.prev_length < s.max_lazy_match && s.strstart - hash_head <= s.w_size - 262 {
            if s.strategy < 2 {
                s.match_length = longest_main(s, hash_head);
            } else if s.strategy == 3 && s.strstart - hash_head == 1 {
                s.match_length = longest_match_checked(s, hash_head);
            }
            if s.match_length <= 5 && (s.strategy == 1 || (s.match_length == 3 && s.strstart - s.match_start > 4096)) {
                s.match_length = 2;
            }
        }
        if s.prev_length >= 3 && s.match_length <= s.prev_length {
            let max_insert = s.strstart + s.lookahead - 3;
            let dist = s.strstart - 1 - s.prev_match;
            let bflush = s.tally_dist(dist, s.prev_length);
            s.lookahead -= s.prev_length - 1;
            s.prev_length -= 2;
            loop {
                s.strstart += 1;
                if s.strstart <= max_insert {
                    s.insert_string();
                }
                s.prev_length -= 1;
                if s.prev_length == 0 { break; }
            }
            s.match_available = false;
            s.match_length = 2;
            s.strstart += 1;
            if bflush {
                emit_block(s, false);
                s.block_start = s.strstart as i64;
                if s.avail_out == 0 {
                    return BlockState::NeedMore;
                }
            }
        } else if s.match_available {
            let c = s.window[s.strstart - 1];
            let bflush = s.tally_lit(c);
            if bflush {
                emit_block(s, false);
                s.block_start = s.strstart as i64;
            }
            s.strstart += 1;
            s.lookahead -= 1;
            if s.avail_out == 0 {
                return BlockState::NeedMore;
            }
        } else {
            s.match_available = true;
            s.strstart += 1;
            s.lookahead -= 1;
        }
    }
    if s.match_available {
        let c = s.window[s.strstart - 1];
        s.tally_lit(c);
        s.match_available = false;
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
            lit_bufsize: 1024, avail_out: 10, total_in: 0, good_match: 4, nice_match: 258,
            max_chain_length: 4096, ltree_freq: [0; 286], dtree_freq: [0; 30],
            pending_buf_size: 262144 }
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
    fn longest_main_match() {
        let mut w = vec![0u8; 600];
        w[0..8].copy_from_slice(&[7, 8, 9, 10, 11, 12, 13, 14]);
        w[100..108].copy_from_slice(&[7, 8, 9, 10, 11, 12, 13, 14]);
        let mut e = engine(w);
        e.strstart = 100;
        e.lookahead = 300;
        e.prev_length = 2;
        let len = longest_match(&mut e, 0);
        assert!(len >= 8, "len={len}");
        assert_eq!(e.match_start, 0);
    }
    #[test]
    fn lm_init_resets() {
        let mut e = engine(vec![0; 16]);
        e.head[3] = 9;
        e.strstart = 50;
        lm_init(&mut e, &DeflateConfigEntry { max_lazy: 258, good_length: 4, nice_length: 258, max_chain: 4096 });
        assert_eq!(e.window_size, 65536);
        assert!(e.head.iter().all(|&v| v == 0));
        assert_eq!((e.strstart, e.match_length, e.prev_length, e.lookahead), (0, 2, 2, 0));
    }
    #[test]
    fn slow_literal_flow() {
        // 一致のない入力では保留リテラルが最後に記録される
        let mut e = engine(vec![65, 66, 67, 68]);
        e.lookahead = 4;
        e.w_size = 32768;
        let rc = deflate_slow(&mut e, 4, &mut |_| {}, &mut |_, _| 0, &mut |_, _| {});
        assert_eq!(rc, BlockState::FinishDone);
        assert!(e.last_lit >= 1);
        assert_eq!(e.ltree_freq[65], 1);
    }
    #[test]
    fn stored_full_empty() {
        let mut e = engine(Vec::new());
        e.lookahead = 0;
        let rc = deflate_stored(&mut e, 4, &mut |_| {}, &mut |_, _| {}, &mut || {});
        assert_eq!(rc, 3);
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
