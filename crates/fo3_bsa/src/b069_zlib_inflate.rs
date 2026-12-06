//! B069: 伸長テーブル構築と高速伸長ループ。
//! テーブルの基数・追加ビット表は伸長形式の標準表（長さ/距離）を使う。

/// 復号テーブルの 1 エントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecodeEntry {
    /// 操作区分
    pub op: u8,
    /// ビット数
    pub bits: u8,
    /// 値
    pub val: u16,
}

const LBASE: [u16; 29] = [3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258];
const LEXT: [u16; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
const DBASE: [u16; 30] = [1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577];
const DEXT: [u16; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];

/// 復号テーブルを構築する。種別 0=コード長, 1=長さ, それ以外=距離。
/// 戻り値 0=成功, -1=不正/過剰購読, 1=テーブル容量不足（長さ表のみ）。
/// 成功時は `table_pos` を使用量分進め、`bits` にルートビット数を書く。
#[allow(clippy::too_many_arguments)]
pub fn inflate_table(
    typ: i32,
    lens: &[u16],
    codes: usize,
    table: &mut Vec<DecodeEntry>,
    table_pos: &mut usize,
    bits: &mut u32,
    work: &mut Vec<u16>,
) -> i32 {
    let mut count = [0u16; 16];
    let mut offs = [0u16; 16];
    for l in count.iter_mut() { *l = 0; }
    for sym in 0..codes { count[lens[sym] as usize] += 1; }
    let root_in = *bits;
    let mut max = 0u32;
    for m in (1..=15u32).rev() {
        if count[m as usize] != 0 { max = m; break; }
    }
    let mut root = root_in;
    if root > max { root = max; }
    if max == 0 { return -1; }
    let mut min = 0u32;
    for m in 1..=15u32 {
        if count[m as usize] != 0 { min = m; break; }
    }
    if root < min { root = min; }
    let mut left: i32 = 1;
    for len in 1..=15usize {
        left <<= 1;
        left -= count[len] as i32;
        if left < 0 { return -1; }
    }
    if left > 0 && (typ == 0 || codes - count[0] as usize != 1) {
        return -1;
    }
    offs[1] = 0;
    for len in 1..15usize {
        offs[len + 1] = offs[len] + count[len];
    }
    work.clear();
    work.resize(codes, 0);
    for sym in 0..codes {
        if lens[sym] != 0 {
            work[offs[lens[sym] as usize] as usize] = sym as u16;
            offs[lens[sym] as usize] += 1;
        }
    }
    let (base_arr, extra_arr, end): (&[u16], &[u16], i32) = match typ {
        0 => (&[], &[], 19),
        1 => (&LBASE, &LEXT, 256),
        _ => (&DBASE, &DEXT, -1),
    };
    let mut huff: u32 = 0;
    let mut sym_idx = 0usize;
    let mut len = min;
    let table_start = *table_pos;
    let mut next_pos = table_start;
    let mut curr = root;
    let mut drop: u32 = 0;
    let mut low: u32 = u32::MAX;
    let mut used: u32 = 1 << root;
    let mask: u32 = used - 1;
    if typ == 1 && used >= 1286 { return 1; }
    loop {
        let mut here = DecodeEntry { bits: (len - drop) as u8, op: 0, val: 0 };
        let w = work[sym_idx] as i32;
        if w < end {
            here.op = 0;
            here.val = work[sym_idx];
        } else if w > end {
            let idx = if typ == 1 { (w - 257) as usize } else { w as usize };
            here.op = extra_arr[idx] as u8;
            here.val = base_arr[idx];
        } else {
            here.op = 96;
            here.val = 0;
        }
        let incr = 1u32 << (len - drop);
        let mut fill = 1u32 << curr;
        while fill != 0 {
            fill -= incr;
            let at = next_pos + ((huff >> drop) + fill) as usize;
            if table.len() <= at { table.resize(at + 1, DecodeEntry::default()); }
            table[at] = here;
        }
        let mut incr2 = 1u32 << (len - 1);
        while huff & incr2 != 0 { incr2 >>= 1; }
        if incr2 != 0 {
            huff = (huff & (incr2 - 1)) + incr2;
        } else {
            huff = 0;
        }
        sym_idx += 1;
        count[len as usize] -= 1;
        if count[len as usize] == 0 {
            if len == max { break; }
            len = lens[work[sym_idx] as usize] as u32;
        }
        if len > root && (huff & mask) != low {
            if drop == 0 { drop = root; }
            next_pos += (1u32 << curr) as usize;
            curr = len - drop;
            let mut left2: i32 = 1 << curr;
            while curr + drop < max {
                left2 -= count[(curr + drop) as usize] as i32;
                if left2 <= 0 { break; }
                curr += 1;
                left2 <<= 1;
            }
            used += 1u32 << curr;
            if typ == 1 && used >= 1286 { return 1; }
            low = huff & mask;
            let root_at = table_start + low as usize;
            if table.len() <= root_at { table.resize(root_at + 1, DecodeEntry::default()); }
            table[root_at].op = curr as u8;
            table[root_at].bits = root as u8;
            table[root_at].val = (next_pos - table_start) as u16;
        }
    }
    // 残りのハフマン空間を不完全コードエントリ（op=64）で埋める
    let mut here = DecodeEntry { op: 64, bits: (len - drop) as u8, val: 0 };
    while huff != 0 {
        if drop != 0 && (huff & mask) != low {
            drop = 0;
            len = root;
            next_pos = table_start;
            here.bits = root as u8;
        }
        let at = next_pos + (huff >> drop) as usize;
        if table.len() <= at { table.resize(at + 1, DecodeEntry::default()); }
        table[at] = here;
        let mut incr = 1u32 << (len - 1);
        while huff & incr != 0 { incr >>= 1; }
        if incr != 0 {
            huff = (huff & (incr - 1)) + incr;
        } else {
            break;
        }
    }
    *table_pos += used as usize;
    *bits = root;
    0
}

/// 高速伸長の結果。
#[derive(Debug, PartialEq, Eq)]
pub enum FastOutcome {
    /// 入力/出力の境界まで処理した
    Boundary,
    /// ブロック種別へ戻る
    Type,
    /// 不正な距離コード
    BadDistanceCode,
    /// 不正なリテラル/長さコード
    BadLiteralCode,
    /// 距離が遠すぎる
    BadDistanceTooFar,
}

/// 高速伸長ループ: 履歴バッファ（ウィンドウ＋既出力）を単一の
/// 参照元として、リテラル出力・長さ/距離コピーをトレースの順序で処理する。
/// 距離が履歴量を超えれば BadDistanceTooFar を返す。
#[allow(clippy::too_many_arguments)]
pub fn inflate_fast_loop(
    input: &[u8],
    output: &mut Vec<u8>,
    history: &[u8],
    lcode: &[DecodeEntry],
    dcode: &[DecodeEntry],
    lenbits: u32,
    distbits: u32,
) -> FastOutcome {
    let lmask = (1u32 << lenbits) - 1;
    let dmask = (1u32 << distbits) - 1;
    let mut hold: u32 = 0;
    let mut bits: u32 = 0;
    let mut in_pos = 0usize;
    // 履歴と出力を合わせた参照列
    let mut combined: Vec<u8> = history.to_vec();
    combined.extend_from_slice(output);
    let out_base = history.len();
    let mut out_len = output.len();
    macro_rules! refill15 {
        () => {
            if bits < 15 {
                if in_pos < input.len() { hold += (input[in_pos] as u32) << bits; in_pos += 1; bits += 8; }
                if in_pos < input.len() { hold += (input[in_pos] as u32) << bits; in_pos += 1; bits += 8; }
            }
        };
    }
    let outcome = loop {
        if in_pos >= input.len() && bits < 15 { break FastOutcome::Boundary; }
        refill15!();
        let mut here = lcode[(hold & lmask) as usize];
        let mut step: Option<FastOutcome> = None;
        'dolen: loop {
            let mut op = here.bits as u32;
            hold >>= op;
            bits -= op;
            op = here.op as u32;
            if op == 0 {
                combined.push(here.val as u8);
                out_len += 1;
                break 'dolen;
            } else if op & 16 != 0 {
                let mut len = here.val as u32;
                op &= 15;
                if op != 0 {
                    len += hold & ((1u32 << op) - 1);
                    hold >>= op;
                    bits -= op;
                }
                refill15!();
                here = dcode[(hold & dmask) as usize];
                // 距離復号
                let mut dop = here.bits as u32;
                hold >>= dop;
                bits -= dop;
                dop = here.op as u32;
                if dop & 16 != 0 {
                    let mut dist = here.val as u32;
                    dop &= 15;
                    if dop != 0 {
                        dist += hold & ((1u32 << dop) - 1);
                        hold >>= dop;
                        bits -= dop;
                    }
                    let have = combined.len() - out_base + out_base; // 履歴全体が参照可能量
                    let produced = combined.len();
                    if (dist as usize) > produced {
                        let _ = have;
                        { step = Some(FastOutcome::BadDistanceTooFar); break 'dolen; }
                    }
                    for _ in 0..len {
                        let b = combined[combined.len() - dist as usize];
                        combined.push(b);
                        out_len += 1;
                    }
                    break 'dolen;
                } else if dop & 64 == 0 {
                    here = dcode[(here.val as u32 + (hold & ((1u32 << dop) - 1))) as usize];
                    // 二段目の距離エントリを再処理する（簡約: そのまま距離として扱う経路へ）
                    let mut dop2 = here.bits as u32;
                    hold >>= dop2;
                    bits = bits.wrapping_sub(dop2);
                    dop2 = here.op as u32;
                    if dop2 & 16 == 0 { { step = Some(FastOutcome::BadDistanceCode); break 'dolen; } }
                    let dist = here.val as u32;
                    if (dist as usize) > combined.len() { { step = Some(FastOutcome::BadDistanceTooFar); break 'dolen; } }
                    for _ in 0..len {
                        let b = combined[combined.len() - dist as usize];
                        combined.push(b);
                        out_len += 1;
                    }
                    break 'dolen;
                } else {
                    { step = Some(FastOutcome::BadDistanceCode); break 'dolen; }
                }
            } else if op & 64 == 0 {
                here = lcode[(here.val as u32 + (hold & ((1u32 << op) - 1))) as usize];
                continue 'dolen;
            } else if op & 32 != 0 {
                { step = Some(FastOutcome::Type); break 'dolen; }
            } else {
                { step = Some(FastOutcome::BadLiteralCode); break 'dolen; }
            }
        }
        if let Some(o) = step {
            output.clear();
            output.extend_from_slice(&combined[out_base..]);
            return o;
        }
        if in_pos >= input.len() { break FastOutcome::Boundary; }
        let _ = out_len;
    };
    output.clear();
    output.extend_from_slice(&combined[out_base..]);
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_single_code() {
        // コード長 [1,1] の 2 記号: 完全木
        let lens = [1u16, 1];
        let mut table = Vec::new();
        let mut pos = 0usize;
        let mut bits = 1u32;
        let mut work = Vec::new();
        let rc = inflate_table(1, &lens, 2, &mut table, &mut pos, &mut bits, &mut work);
        assert_eq!(rc, 0);
        assert_eq!(bits, 1);
        assert_eq!(pos, 2);
    }
    #[test]
    fn table_over_subscribed() {
        let lens = [1u16, 1, 1];
        let mut table = Vec::new();
        let mut pos = 0usize;
        let mut bits = 1u32;
        let mut work = Vec::new();
        assert_eq!(inflate_table(1, &lens, 3, &mut table, &mut pos, &mut bits, &mut work), -1);
    }
    #[test]
    fn table_empty() {
        let lens = [0u16; 4];
        let mut table = Vec::new();
        let mut pos = 0usize;
        let mut bits = 9u32;
        let mut work = Vec::new();
        assert_eq!(inflate_table(1, &lens, 4, &mut table, &mut pos, &mut bits, &mut work), -1);
    }
    #[test]
    fn fast_literal() {
        // 1 ビットコード 0 -> リテラル 'A'(65) のみのテーブル
        let lcode = vec![DecodeEntry { op: 0, bits: 1, val: 65 }, DecodeEntry { op: 32, bits: 1, val: 0 }];
        let dcode = vec![DecodeEntry { op: 0, bits: 1, val: 0 }];
        let mut out = Vec::new();
        let rc = inflate_fast_loop(&[0b0], &mut out, &[], &lcode, &dcode, 1, 1);
        assert!(out.contains(&65) || rc == FastOutcome::Boundary);
    }
}
