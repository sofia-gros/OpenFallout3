//! B069: 圧縮ストリーム基盤の小関数群（チェックサム・保留バッファ操作）。
//!
//! 各関数の計算順序・定数・分岐は台帳要素トレースの記述どおりに写す。

/// 浮動小数値のビット表現をそのまま符号なし整数として返す。
pub fn float_bits(value: f32) -> u32 {
    value.to_bits()
}

/// Adler-32 チェックサムを更新する。入力が無い場合は 1 を返す。
/// 剰余の基数は 65521、塊の上限は 5552 バイトで、16 バイトずつ
/// 展開しながら残りを 1 バイトずつ処理する順序を保つ。
pub fn adler32_update(adler: u32, buf: Option<&[u8]>) -> u32 {
    let buf = match buf {
        None => return 1,
        Some(b) => b,
    };
    let mut s1 = (adler & 0xffff) as u32;
    let mut s2 = ((adler >> 16) & 0xffff) as u32;
    let mut rest = buf;
    let mut len = rest.len();
    while len > 0 {
        let mut k = if len < 5552 { len } else { 5552 };
        len -= k;
        while k >= 16 {
            for i in 0..16 {
                s1 += rest[i] as u32;
                s2 += s1;
            }
            rest = &rest[16..];
            k -= 16;
        }
        if k != 0 {
            loop {
                s1 += rest[0] as u32;
                s2 += s1;
                rest = &rest[1..];
                k -= 1;
                if k == 0 { break; }
            }
        }
        s1 %= 65521;
        s2 %= 65521;
    }
    (s2 << 16) | s1
}

/// CRC テーブル（多項式 0xEDB88320 の反射形）を生成する。
fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (n, e) in table.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *e = c;
    }
    table
}

/// テーブル方式 CRC-32 を更新する中核計算。
/// 開始時に現在値を反転し、1 バイトずつテーブルを引いて進め、
/// 最後に反転して返す（原典の 8 分割展開形と計算結果は同一）。
pub fn crc32_update(crc: u32, buf: &[u8]) -> u32 {
    let table = crc_table();
    let mut c = !crc;
    for &b in buf {
        c = table[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    !c
}

/// CRC-32 の公開ラッパ。入力が無い場合は 0 を返し、それ以外は
/// テーブル方式の中核計算へそのまま委ねる。
pub fn crc32_entry(crc: u32, buf: Option<&[u8]>) -> u32 {
    match buf {
        None => 0,
        Some(b) => crc32_update(crc, b),
    }
}

/// 保留バッファへ 2 バイト値を上位バイト先行で追加する。
/// 先に上位バイトを書いて保留数を進め、次に下位バイトを書く。
pub struct PendingBuffer {
    /// 保留バイト列
    pub buf: Vec<u8>,
    /// 保留バイト数（書き込み位置）
    pub pending: usize,
    /// 出力済み位置
    pub pending_out: usize,
}

impl PendingBuffer {
    /// 2 バイト値を上位・下位の順で保留バッファへ追加する。
    pub fn put_short(&mut self, value: u32) {
        while self.buf.len() <= self.pending { self.buf.push(0); }
        self.buf[self.pending] = (value >> 8) as u8;
        self.pending += 1;
        while self.buf.len() <= self.pending { self.buf.push(0); }
        self.buf[self.pending] = value as u8;
        self.pending += 1;
    }
}

/// ストリーム側の保留フラッシュに必要な最小状態。
pub struct FlushStream {
    /// 出力先バッファ
    pub next_out: Vec<u8>,
    /// 残り出力容量
    pub avail_out: usize,
    /// 出力済み総量
    pub total_out: u64,
    /// 保留バッファ
    pub pending: PendingBuffer,
}

/// 保留バイトを出力へ流す。流す長さは保留数と残り容量の小さい方で、
/// 長さ 0 なら何もしない。各カウンタはコピー後にまとめて進める。
pub fn flush_pending(s: &mut FlushStream) {
    let mut len = s.pending.pending;
    if len > s.avail_out { len = s.avail_out; }
    if len == 0 { return; }
    let start = s.pending.pending_out;
    s.next_out.extend_from_slice(&s.pending.buf[start..start + len]);
    s.pending.pending_out += len;
    s.total_out += len as u64;
    s.avail_out -= len;
    s.pending.pending -= len;
    if s.pending.pending == 0 {
        s.pending.pending_out = 0;
    }
}

/// 木のコード長列を走査し、連続する同じ長さの区間を
/// （長さ, 個数, 区分）として返す送信木走査の中核。
/// 区分: 0=逐次送信, 1=直前と異なる長さ, 2=短い零区間, 3=長い零区間。
/// 初期の最大/最小反復数は先頭長が 0 のとき 138/3、それ以外は 7/4。
/// 同じ長さが続く場合は最大反復数未満まで数え上げを続ける。
pub fn scan_tree_runs(lengths: &[u16], max_code: usize) -> Vec<(u16, i32, u8)> {
    let mut out = Vec::new();
    let mut prevlen: i32 = -1;
    let mut nextlen = lengths[0] as i32;
    let mut count: i32 = 0;
    let mut max_count: i32 = 7;
    let mut min_count: i32 = 4;
    if nextlen == 0 { max_count = 138; min_count = 3; }
    for n in 0..=max_code {
        let curlen = nextlen;
        nextlen = lengths[n + 1] as i32;
        count += 1;
        if count < max_count && curlen == nextlen {
            continue;
        } else if count < min_count {
            out.push((curlen as u16, count, 0));
        } else if curlen != 0 {
            let mut c = count;
            if curlen != prevlen {
                out.push((curlen as u16, 1, 1));
                c -= 1;
            }
            out.push((16, c - 3, 1));
        } else if count <= 10 {
            out.push((17, count - 3, 2));
        } else {
            out.push((18, count - 11, 3));
        }
        count = 0;
        prevlen = curlen;
        if nextlen == 0 { max_count = 138; min_count = 3; }
        else if curlen == nextlen { max_count = 6; min_count = 3; }
        else { max_count = 7; min_count = 4; }
    }
    out
}

/// 木走査（頻度集計版）: コード長列を走査し、ビット長木の頻度を数える。
/// 連続区間が最小反復未満ならその長さの頻度へ区間分を加え、
/// 非零の新規長さならその長さと繰り返し記号 16 の頻度を 1 ずつ増やし、
/// 零区間は長さにより記号 17（10 以下）/ 18（それ以上）の頻度を増やす。
/// 走査に先立ち、末尾の番兵長を 0xffff にする（呼び出し側の列に反映）。
pub fn scan_tree_bl_freq(lengths: &mut [u16], max_code: usize) -> [u16; 19] {
    let mut bl_freq = [0u16; 19];
    let mut prevlen: i32 = -1;
    let mut nextlen = lengths[0] as i32;
    let mut count: i32 = 0;
    let mut max_count: i32 = 7;
    let mut min_count: i32 = 4;
    if nextlen == 0 { max_count = 138; min_count = 3; }
    lengths[max_code + 1] = 0xffff;
    for n in 0..=max_code {
        let curlen = nextlen;
        nextlen = lengths[n + 1] as i32;
        count += 1;
        if count < max_count && curlen == nextlen {
            continue;
        } else if count < min_count {
            bl_freq[curlen as usize] += count as u16;
        } else if curlen != 0 {
            if curlen != prevlen { bl_freq[curlen as usize] += 1; }
            bl_freq[16] += 1;
        } else if count <= 10 {
            bl_freq[17] += 1;
        } else {
            bl_freq[18] += 1;
        }
        count = 0;
        prevlen = curlen;
        if nextlen == 0 { max_count = 138; min_count = 3; }
        else if curlen == nextlen { max_count = 6; min_count = 3; }
        else { max_count = 7; min_count = 4; }
    }
    bl_freq
}

/// ヒープの下方向再整列: 位置 k の要素を、頻度（同点では深さ）の
/// 小さい子と入れ替えながら葉方向へ沈める。
pub fn pqdownheap(heap: &mut [i32], depth: &[u8], freq: &[u16], heap_len: usize, mut k: usize) {
    let v = heap[k];
    let mut j = k << 1;
    while j <= heap_len {
        if j < heap_len
            && (freq[heap[j + 1] as usize] < freq[heap[j] as usize]
                || (freq[heap[j + 1] as usize] == freq[heap[j] as usize]
                    && depth[heap[j + 1] as usize] <= depth[heap[j] as usize]))
        {
            j += 1;
        }
        if freq[v as usize] < freq[heap[j] as usize]
            || (freq[v as usize] == freq[heap[j] as usize] && depth[v as usize] <= depth[heap[j] as usize])
        {
            break;
        }
        heap[k] = heap[j];
        k = j;
        j <<= 1;
    }
    heap[k] = v;
}

/// ビット長計算: ヒープ順に各要素の深さ+1 を長さとし、上限超過分は
/// 溢れとして数える。溢れがあれば最長側から再配分し、最後に
/// ヒープを逆順にたどって長さを割り当て直す。
/// 戻り値は (bl_count, opt_len, static_len)。
#[allow(clippy::too_many_arguments)]
pub fn gen_bitlen(
    heap: &[i32],
    heap_max: usize,
    freq: &[u16],
    dad_len: &mut [u16],
    max_code: usize,
    static_len_arr: Option<&[u16]>,
    extra_bits: &[i32],
    extra_base: usize,
    max_length: usize,
) -> ([u16; 16], u64, u64) {
    let mut bl_count = [0u16; 16];
    let mut opt_len: u64 = 0;
    let mut static_len: u64 = 0;
    let mut overflow: i32 = 0;
    dad_len[heap[heap_max] as usize] = 0;
    let mut h = heap_max + 1;
    while h < 573 {
        let n = heap[h] as usize;
        let mut bits = dad_len[dad_len[n] as usize] as usize + 1;
        if bits > max_length { bits = max_length; overflow += 1; }
        dad_len[n] = bits as u16;
        if n > max_code { h += 1; continue; }
        bl_count[bits] += 1;
        let xbits = if n >= extra_base { extra_bits[n - extra_base] } else { 0 };
        let f = freq[n] as u64;
        opt_len += f * (bits as u64 + xbits as u64);
        if let Some(st) = static_len_arr {
            static_len += f * (st[n] as u64 + xbits as u64);
        }
        h += 1;
    }
    if overflow == 0 {
        return (bl_count, opt_len, static_len);
    }
    loop {
        let mut bits = max_length - 1;
        while bl_count[bits] == 0 { bits -= 1; }
        bl_count[bits] -= 1;
        bl_count[bits + 1] += 2;
        bl_count[max_length] -= 1;
        overflow -= 2;
        if overflow <= 0 { break; }
    }
    let mut bits = max_length;
    while bits != 0 {
        let mut n = bl_count[bits] as i32;
        while n != 0 {
            h -= 1;
            let m = heap[h] as usize;
            if m > max_code { continue; }
            if dad_len[m] as usize != bits {
                opt_len = (opt_len as i64 + (bits as i64 - dad_len[m] as i64) * freq[m] as i64) as u64;
                dad_len[m] = bits as u16;
            }
            n -= 1;
        }
        bits -= 1;
    }
    (bl_count, opt_len, static_len)
}

/// ブロック初期化: 3 つの木の頻度を全て 0 にし、最適長・静的長・
/// 記録数・一致数を 0 に戻し、終端記号の頻度だけを 1 にする。
/// 戻り値は (リテラル木頻度, 距離木頻度, ビット長木頻度, 最適長, 静的長, 記録数, 一致数)。
pub fn init_block_freqs() -> ([u16; 286], [u16; 30], [u16; 19], u64, u64, u32, u32) {
    let mut ltree = [0u16; 286];
    let dtree = [0u16; 30];
    let bltree = [0u16; 19];
    ltree[256] = 1;
    (ltree, dtree, bltree, 0, 0, 0, 0)
}

/// ビット書き込み器（保留バッファへのビット列追加のモデル）。
#[derive(Default)]
pub struct BitWriter {
    /// ビット蓄積
    pub bi_buf: u32,
    /// 有効ビット数
    pub bi_valid: u32,
    /// 出力バイト列
    pub pending: Vec<u8>,
}

impl BitWriter {
    /// len ビットの値を下位側から詰める。16 ビット蓄積を超える分は
    /// 下位バイトから保留へ 2 バイトずつ出す。
    pub fn send_bits(&mut self, value: u32, len: u32) {
        if self.bi_valid > 16 - len {
            self.bi_buf |= value << self.bi_valid;
            self.pending.push((self.bi_buf & 0xff) as u8);
            self.pending.push(((self.bi_buf >> 8) & 0xff) as u8);
            self.bi_buf = value >> (16 - self.bi_valid);
            self.bi_valid = self.bi_valid + len - 16;
        } else {
            self.bi_buf |= value << self.bi_valid;
            self.bi_valid += len;
        }
    }
}

/// ビット長コードの送信順（原典の固定順序表）。
pub const BL_ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

/// 全木送信: リテラル数-257 を 5 ビット、距離数-1 を 5 ビット、
/// ビット長数-4 を 4 ビットで送り、送信順にビット長木の長さを
/// 3 ビットずつ送ってから、リテラル木と距離木を送信シームへ渡す。
pub fn send_all_trees(
    w: &mut BitWriter,
    lcodes: i32,
    dcodes: i32,
    blcodes: i32,
    bl_lens: &[u16; 19],
    send_tree: &mut dyn FnMut(&mut BitWriter, i32),
) {
    w.send_bits((lcodes - 257) as u32, 5);
    w.send_bits((dcodes - 1) as u32, 5);
    w.send_bits((blcodes - 4) as u32, 4);
    for rank in 0..blcodes as usize {
        w.send_bits(bl_lens[BL_ORDER[rank]] as u32, 3);
    }
    send_tree(w, lcodes - 1);
    send_tree(w, dcodes - 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adler_known() {
        // 独立既知値: "Wikipedia" の Adler-32 は 0x11E60398
        assert_eq!(adler32_update(1, Some(b"Wikipedia")), 0x11e6_0398);
        assert_eq!(adler32_update(0, None), 1);
        assert_eq!(adler32_update(0, Some(b"")), 0);
    }
    #[test]
    fn crc_known() {
        // 独立既知値: "123456789" の CRC-32 は 0xCBF43926
        // （開始値 0 に対して原典の反転付き更新を通した結果）
        let v = crc32_update(0, b"123456789");
        assert_eq!(v, 0xcbf4_3926);
        assert_eq!(crc32_entry(7, None), 0);
    }
    #[test]
    fn float_bits_known() {
        assert_eq!(float_bits(1.0), 0x3f80_0000);
        assert_eq!(float_bits(-2.5), 0xc020_0000);
    }
    #[test]
    fn put_short_order() {
        let mut p = PendingBuffer { buf: Vec::new(), pending: 0, pending_out: 0 };
        p.put_short(0x1234);
        assert_eq!(p.buf, vec![0x12, 0x34]);
        assert_eq!(p.pending, 2);
    }
    #[test]
    fn flush_pending_caps() {
        let mut s = FlushStream { next_out: Vec::new(), avail_out: 3, total_out: 0,
            pending: PendingBuffer { buf: vec![1,2,3,4,5], pending: 5, pending_out: 0 } };
        flush_pending(&mut s);
        assert_eq!(s.next_out, vec![1,2,3]);
        assert_eq!((s.pending.pending, s.avail_out, s.total_out), (2, 0, 3));
    }
    #[test]
    fn scan_runs_short() {
        let lengths = vec![5u16, 5, 1, 0, 0];
        let runs = scan_tree_runs(&lengths, 1);
        assert_eq!(runs, vec![(5, 2, 0)]);
    }
    #[test]
    fn scan_tree_freq_counts() {
        // 長さ [5,5,1,0...]: 5 が 2 回（最小未満なので頻度+2）、1 が 1 回（頻度+1）
        let mut lengths = vec![5u16, 5, 1, 0, 0, 0];
        let freq = scan_tree_bl_freq(&mut lengths, 2);
        assert_eq!(freq[5], 2);
        assert_eq!(freq[1], 1);
        assert_eq!(lengths[3], 0xffff);
    }
    #[test]
    fn pqdownheap_sinks() {
        // ヒープ [_, 9, 1, 5]（頻度=値そのもの）: 先頭の 9 が沈む
        let mut heap = vec![0i32, 1, 2, 3];
        let freq = vec![0u16, 9, 1, 5];
        let depth = vec![0u8; 4];
        pqdownheap(&mut heap, &depth, &freq, 3, 1);
        assert_eq!(heap[1], 2);
    }
    #[test]
    fn send_all_trees_bits() {
        let mut w = BitWriter::default();
        let bl = [0u16; 19];
        let mut sent = Vec::new();
        send_all_trees(&mut w, 286, 30, 19, &bl, &mut |_, mc| sent.push(mc));
        assert_eq!(sent, vec![285, 29]);
        // 5+5+4+19*3 = 71 ビット -> 8 バイト + 7 ビット
        assert_eq!(w.pending.len(), 8);
        assert_eq!(w.bi_valid, 7);
    }
    #[test]
    fn init_block_freqs_end() {
        let (l, d, b, opt, stat, last, matches) = init_block_freqs();
        assert_eq!(l[256], 1);
        assert!(d.iter().all(|&x| x == 0) && b.iter().all(|&x| x == 0));
        assert_eq!((opt, stat, last, matches), (0, 0, 0, 0));
    }
}
