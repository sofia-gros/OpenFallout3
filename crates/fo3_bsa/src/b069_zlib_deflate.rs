//! B069: 圧縮駆動（ヘッダ・末尾・分岐判断）の部分着地。
//! ブロック関数本体は別モジュールのシーム越しに呼ぶ形で、
//! ここではトレースに明示された判断順序をそのまま写す。

/// 圧縮駆動の入力状態。
#[derive(Clone, Default)]
pub struct DeflateDrive {
    /// 状態有無
    pub has_state: bool,
    /// 出力先有無
    pub has_next_out: bool,
    /// 入力先有無
    pub has_next_in: bool,
    /// 入力残量
    pub avail_in: u32,
    /// 出力残量
    pub avail_out: u32,
    /// 内部状態コード（42=初期, 113=本体, 666=終了処理中）
    pub status: i32,
    /// ラップ種別
    pub wrap: i32,
    /// ウィンドウビット
    pub w_bits: u32,
    /// レベル
    pub level: i32,
    /// 戦略
    pub strategy: i32,
    /// 現在位置が 0 でないか
    pub strstart_nonzero: bool,
    /// チェックサム現在値
    pub adler: u32,
    /// 総入力
    pub total_in: u64,
    /// 保留量
    pub pending: usize,
    /// 先読み量
    pub lookahead: usize,
    /// 前回フラッシュ
    pub last_flush: i32,
}

/// 駆動が返す動作指示。
#[derive(Debug, PartialEq, Eq)]
pub enum DeflateAction {
    /// エラーコードで戻る
    Return(i32),
    /// 本体処理を継続する（ブロック関数シームへ）
    Continue,
    /// 正常終了コードで戻る
    Done(i32),
}

/// ヘッダ生成: ラップ 2 では固定 10 バイト列
/// （1f 8b 08 00 0000 0000, レベル指標, ff）を返し、
/// それ以外では 2 バイトヘッダ値を計算する。
/// レベル指標: レベル 9 で 2、戦略 2 以上またはレベル 2 未満で 4、それ以外 0。
/// 通常ヘッダ: ((8 + ((w_bits-8)<<4))<<8) にレベル旗 <<6、
/// 開始位置が非 0 なら 0x20 を加え、31 の剰余で検査値を補う。
pub fn deflate_header(d: &DeflateDrive) -> Vec<u8> {
    if d.wrap == 2 {
        let lvl = if d.level == 9 { 2 } else if d.strategy >= 2 || d.level < 2 { 4 } else { 0 };
        return vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, lvl, 0xff];
    }
    let mut header: u32 = (8 + ((d.w_bits - 8) << 4)) << 8;
    let level_flags: u32 = if d.strategy >= 2 || d.level < 2 {
        0
    } else if d.level < 6 {
        1
    } else if d.level == 6 {
        2
    } else {
        3
    };
    header |= level_flags << 6;
    if d.strstart_nonzero {
        header |= 0x20;
    }
    header += 31 - header % 31;
    vec![(header >> 8) as u8, header as u8]
}

/// 圧縮駆動の前段判断（トレース冒頭から本体呼び出し直前まで）:
/// 引数不正で -2、出力先/入力不整合や終了状態での非終了フラッシュで -2、
/// 出力残量 0 で -5。保留があればフラッシュを試み、出力が尽きれば
/// 最終フラッシュを -1 にして 0 を返す。本体へ進む場合は Continue。
pub fn deflate_precheck(d: &mut DeflateDrive, flush: i32) -> DeflateAction {
    if !d.has_state || (flush as u32) > 4 {
        return DeflateAction::Return(-2);
    }
    if !d.has_next_out || (!d.has_next_in && d.avail_in != 0) || (d.status == 666 && flush != 4) {
        return DeflateAction::Return(-2);
    }
    if d.avail_out == 0 {
        return DeflateAction::Return(-5);
    }
    let old_flush = d.last_flush;
    d.last_flush = flush;
    if d.status == 42 {
        let _hdr = deflate_header(d);
        d.status = 113;
        d.adler = if d.wrap == 2 {
            super::b069_zlib_core::crc32_entry(0, None)
        } else {
            super::b069_zlib_core::adler32_update(0, None)
        };
    }
    if d.pending != 0 {
        // 保留フラッシュはシーム側で行う前提で、ここでは出力枯渇時の判断のみ写す
        if d.avail_out == 0 {
            d.last_flush = -1;
            return DeflateAction::Done(0);
        }
    } else if d.avail_in == 0 && flush <= old_flush && flush != 4 {
        return DeflateAction::Return(-5);
    }
    if d.status == 666 && d.avail_in != 0 {
        return DeflateAction::Return(-5);
    }
    DeflateAction::Continue
}

/// 終端判断: フラッシュが終了でなければ 0。ラップなしなら 1。
/// 末尾書き込み後、保留が残れば 0、無ければ 1 を返し、
/// ラップは負値へ反転する（呼び出し側で適用）。
pub fn deflate_finish_code(d: &DeflateDrive, flush: i32) -> Option<i32> {
    if flush != 4 {
        return Some(0);
    }
    if d.wrap <= 0 {
        return Some(1);
    }
    Some(if d.pending != 0 { 0 } else { 1 })
}

/// 末尾バイト列: ラップ 2 ではチェックサム 4 バイト（リトルエンディアン）
/// ＋総入力 4 バイト、それ以外ではチェックサムを 2 つの 16 ビット値として
/// 上位・下位の順に 2 バイトずつ書く形をバイト列で表す。
pub fn deflate_trailer(d: &DeflateDrive) -> Vec<u8> {
    if d.wrap == 2 {
        let mut v = Vec::new();
        v.extend_from_slice(&d.adler.to_le_bytes());
        v.extend_from_slice(&(d.total_in as u32).to_le_bytes());
        v
    } else {
        let hi = (d.adler >> 16) as u16;
        let lo = (d.adler & 0xffff) as u16;
        vec![(hi >> 8) as u8, hi as u8, (lo >> 8) as u8, lo as u8]
    }
}

/// 圧縮駆動（全体）の状態モデル。
#[derive(Clone, Default)]
pub struct DeflateCall {
    /// ストリーム有無
    pub present: bool,
    /// 状態有無
    pub has_state: bool,
    /// 出力先有無
    pub has_next_out: bool,
    /// 入力先有無
    pub has_next_in: bool,
    /// 入力残量
    pub avail_in: u32,
    /// 出力残量
    pub avail_out: u32,
    /// 内部状態コード（42=初期, 113=本体, 666=終了処理中）
    pub status: i32,
    /// ラップ種別
    pub wrap: i32,
    /// ウィンドウビット
    pub w_bits: u32,
    /// レベル
    pub level: i32,
    /// 戦略
    pub strategy: i32,
    /// 現在位置
    pub strstart: usize,
    /// 先読み量
    pub lookahead: usize,
    /// チェックサム現在値
    pub adler: u32,
    /// 総入力
    pub total_in: u64,
    /// 保留バイト列
    pub pending: Vec<u8>,
    /// 前回フラッシュ
    pub last_flush: i32,
    /// ハッシュ先頭表（終了時クリア用）
    pub head: Vec<u16>,
    /// ハッシュ表サイズ
    pub hash_size: usize,
    /// メッセージ設定有無（シーム観測用）
    pub msg_set: bool,
}

/// 圧縮駆動（全体）: 引数検査→ヘッダ生成→保留フラッシュ→
/// レベル別ブロック関数 dispatch→ブロック状態に応じた後処理→
/// 終了時の末尾書き込み、の順序を原典トレースどおりに実行する。
/// block_fn はブロック状態（0..3）を返し、flush_pending_fn は
/// 保留を出力へ流して avail_out/pending を更新するシーム。
pub fn deflate_run(
    d: &mut DeflateCall,
    flush: i32,
    block_fn: &mut dyn FnMut(&mut DeflateCall, i32) -> i32,
    flush_pending_fn: &mut dyn FnMut(&mut DeflateCall),
    stored_sync_fn: &mut dyn FnMut(&mut DeflateCall),
    flush_block_fn: &mut dyn FnMut(&mut DeflateCall),
) -> i32 {
    if !d.present || !d.has_state || (flush as u32) > 4 {
        return -2;
    }
    if !d.has_next_out || (!d.has_next_in && d.avail_in != 0) || (d.status == 666 && flush != 4) {
        d.msg_set = true;
        return -2;
    }
    if d.avail_out == 0 {
        d.msg_set = true;
        return -5;
    }
    let old_flush = d.last_flush;
    d.last_flush = flush;
    if d.status == 42 {
        if d.wrap == 2 {
            let lvl = if d.level == 9 { 2 } else if d.strategy >= 2 || d.level < 2 { 4 } else { 0 };
            d.pending.extend_from_slice(&[0x1f, 0x8b, 8, 0, 0, 0, 0, 0, lvl, 0xff]);
            d.status = 113;
            d.adler = super::b069_zlib_core::crc32_entry(0, None);
        } else {
            let mut header: u32 = (8 + ((d.w_bits - 8) << 4)) << 8;
            let level_flags: u32 = if d.strategy >= 2 || d.level < 2 {
                0
            } else if d.level < 6 {
                1
            } else if d.level == 6 {
                2
            } else {
                3
            };
            header |= level_flags << 6;
            if d.strstart != 0 {
                header |= 0x20;
            }
            header += 31 - header % 31;
            d.status = 113;
            d.pending.push((header >> 8) as u8);
            d.pending.push(header as u8);
            if d.strstart != 0 {
                let hi = d.adler >> 16;
                let lo = d.adler & 0xffff;
                d.pending.push((hi >> 8) as u8);
                d.pending.push(hi as u8);
                d.pending.push((lo >> 8) as u8);
                d.pending.push(lo as u8);
            }
            d.adler = super::b069_zlib_core::adler32_update(0, None);
        }
    }
    if !d.pending.is_empty() {
        flush_pending_fn(d);
        if d.avail_out == 0 {
            d.last_flush = -1;
            return 0;
        }
    } else if d.avail_in == 0 && flush <= old_flush && flush != 4 {
        d.msg_set = true;
        return -5;
    }
    if d.status == 666 && d.avail_in != 0 {
        d.msg_set = true;
        return -5;
    }
    if d.avail_in != 0 || d.lookahead != 0 || (flush != 0 && d.status != 666) {
        let bstate = block_fn(d, flush);
        if bstate == 2 || bstate == 3 {
            d.status = 666;
        }
        if bstate == 0 || bstate == 2 {
            if d.avail_out == 0 {
                d.last_flush = -1;
            }
            return 0;
        }
        if bstate == 1 {
            if flush == 1 {
                stored_sync_fn(d);
            } else {
                flush_block_fn(d);
                if flush == 3 {
                    if !d.head.is_empty() {
                        let last = d.head.len() - 1;
                        d.head[last] = 0;
                        for v in d.head[..last].iter_mut() { *v = 0; }
                    }
                }
            }
            flush_pending_fn(d);
            if d.avail_out == 0 {
                d.last_flush = -1;
                return 0;
            }
        }
    }
    if flush != 4 {
        return 0;
    }
    if d.wrap <= 0 {
        return 1;
    }
    if d.wrap == 2 {
        d.pending.extend_from_slice(&d.adler.to_le_bytes());
        d.pending.extend_from_slice(&(d.total_in as u32).to_le_bytes());
    } else {
        let hi = d.adler >> 16;
        let lo = d.adler & 0xffff;
        d.pending.push((hi >> 8) as u8);
        d.pending.push(hi as u8);
        d.pending.push((lo >> 8) as u8);
        d.pending.push(lo as u8);
    }
    flush_pending_fn(d);
    if d.wrap > 0 {
        d.wrap = -d.wrap;
    }
    if d.pending.is_empty() { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_zlib_known() {
        // レベル 6・ウィンドウ 15 の既定ヘッダは 0x789C
        let d = DeflateDrive { has_state: true, level: 6, w_bits: 15, ..Default::default() };
        assert_eq!(deflate_header(&d), vec![0x78, 0x9c]);
        let d9 = DeflateDrive { level: 9, w_bits: 15, ..Default::default() };
        assert_eq!(deflate_header(&d9), vec![0x78, 0xda]);
    }
    #[test]
    fn header_gzip() {
        let d = DeflateDrive { wrap: 2, level: 9, ..Default::default() };
        assert_eq!(deflate_header(&d), vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 2, 0xff]);
    }
    #[test]
    fn precheck_errors() {
        let mut d = DeflateDrive::default();
        assert_eq!(deflate_precheck(&mut d, 0), DeflateAction::Return(-2));
        let mut d = DeflateDrive { has_state: true, has_next_out: true, has_next_in: true, avail_out: 0, ..Default::default() };
        assert_eq!(deflate_precheck(&mut d, 0), DeflateAction::Return(-5));
    }
    #[test]
    fn run_header_and_finish() {
        // 初期状態から終了フラッシュ: ヘッダ 78 9c + 末尾 adler が保留へ出る
        let mut d = DeflateCall {
            present: true, has_state: true, has_next_out: true, has_next_in: true,
            avail_out: 10, status: 42, wrap: 1, w_bits: 15, level: 6,
            head: vec![7; 8], hash_size: 8, ..Default::default()
        };
        let mut flushed: Vec<u8> = Vec::new();
        let rc = deflate_run(&mut d, 4,
            &mut |_, _| 1,
            &mut |dd| { flushed.extend_from_slice(&dd.pending); dd.pending.clear(); },
            &mut |_| {},
            &mut |_| {});
        assert_eq!(rc, 1);
        assert_eq!(d.status, 113);
        assert_eq!(d.wrap, -1);
        assert_eq!(&flushed[..2], &[0x78, 0x9c]);
        // 末尾は adler 初期値 1 を 2 つの 16 ビット値で書いたもの
        assert_eq!(&flushed[flushed.len() - 4..], &[0, 0, 0, 1]);
    }
    #[test]
    fn run_errors() {
        let mut d = DeflateCall::default();
        assert_eq!(deflate_run(&mut d, 0, &mut |_, _| 0, &mut |_| {}, &mut |_| {}, &mut |_| {}), -2);
        let mut d = DeflateCall { present: true, has_state: true, has_next_out: true, has_next_in: true, avail_out: 0, ..Default::default() };
        assert_eq!(deflate_run(&mut d, 0, &mut |_, _| 0, &mut |_| {}, &mut |_| {}, &mut |_| {}), -5);
    }
    #[test]
    fn trailer_forms() {
        let d = DeflateDrive { wrap: 1, adler: 0x1234_5678, ..Default::default() };
        assert_eq!(deflate_trailer(&d), vec![0x12, 0x34, 0x56, 0x78]);
        let d = DeflateDrive { wrap: 2, adler: 0x0102_0304, total_in: 5, ..Default::default() };
        assert_eq!(deflate_trailer(&d), vec![4, 3, 2, 1, 5, 0, 0, 0]);
    }
}
