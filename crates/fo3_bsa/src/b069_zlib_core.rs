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
pub fn crc32_update(crc: u32, buf: &[u8]) -> u32 {
    let table = crc_table();
    let mut c = crc;
    for &b in buf {
        c = table[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    c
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
        // 独立既知値: "123456789" の CRC-32 は 0xCBF43926（初期値 0xFFFFFFFF・最終反転ありの慣例とは別に、
        // ここでは中核更新のみを検証するため初期 0xFFFFFFFF から反転なしで比較する）
        let v = crc32_update(0xffff_ffff, b"123456789");
        assert_eq!(v ^ 0xffff_ffff, 0xcbf4_3926);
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
}
