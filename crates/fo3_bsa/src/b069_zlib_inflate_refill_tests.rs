//! B069 高速伸長の追加ビット補充に対する回帰テスト。
//! 長さ追加ビット直前と距離追加ビット直前で、ビットバッファの残量が
//! 追加ビット数より少ないケースを実際に通す（補充が無い実装では
//! ビット数が不足し、長さ・距離が異なる値になる）。

use crate::b069_zlib_inflate::{inflate_fast_loop, DecodeEntry, FastOutcome};

fn entry(op: u8, bits: u8, val: u16) -> DecodeEntry {
    DecodeEntry { op, bits, val }
}

#[test]
fn fast_length_extra_bits_refill() {
    // 二段長さコード: ルート(9ビット, op=6 で二段目へ) -> 二段目(6ビット,
    // 基底 131, 追加 5ビット)。コード消費後は残り 1 ビットしかなく、
    // 追加ビット 5 個のうち 4 個は次の入力バイトから補充される。
    // 追加値 21 -> 長さ 152。距離は追加ビットなしの 1。
    let mut lcode = vec![DecodeEntry::default(); 32];
    lcode[0] = entry(6, 9, 16);
    lcode[16] = entry(16 | 5, 6, 131);
    let dcode = vec![entry(16, 1, 1)];
    // ビット列(LSB 優先): ルート指標 0(9) / 二段指標 0(6) / 追加値 21(5) /
    // 距離コード 0(1)。追加値の最下位ビットが第2バイトの最上位に来る。
    let input = [0x00u8, 0x80, 0x2A, 0x00, 0x00];
    let history = [b'A'; 4];
    let mut out = Vec::new();
    let rc = inflate_fast_loop(&input, &mut out, &history, &lcode, &dcode, 9, 1);
    assert_eq!(rc, FastOutcome::Boundary);
    assert_eq!(out, vec![b'A'; 152]);
}

#[test]
fn fast_distance_extra_bits_refill() {
    // 長さ 10(追加ビットなし, 15ビット消費) の後に二段距離コード:
    // ルート(9ビット) -> 二段目(6ビット, 基底 24577, 追加 13ビット)。
    // 距離コード消費後は残り 2 ビットしかなく、追加ビット 13 個は
    // 2 回の 1 バイト補充で賄われる。追加値 100 -> 距離 24677。
    let mut lcode = vec![DecodeEntry::default(); 512];
    lcode[0] = entry(16, 15, 10);
    let mut dcode = vec![DecodeEntry::default(); 64];
    dcode[0] = entry(6, 9, 32);
    dcode[32] = entry(16 | 13, 6, 24577);
    // ビット列(LSB 優先): 長さコード 0(15) / 距離ルート指標 0(9) /
    // 二段指標 0(6) / 追加値 100(13)。追加値のビット 2,5,6 が立つ。
    let input = [0x00u8, 0x00, 0x00, 0x00, 0x19, 0x00];
    let history: Vec<u8> = (0..25000).map(|i| (i % 251) as u8).collect();
    let mut out = Vec::new();
    let rc = inflate_fast_loop(&input, &mut out, &history, &lcode, &dcode, 9, 9);
    assert_eq!(rc, FastOutcome::Boundary);
    // 距離 24677 は履歴末尾から 24677 バイト前 = 先頭から 323 バイト目。
    let expected: Vec<u8> = (0..10).map(|k| history[323 + k]).collect();
    assert_eq!(out, expected);
}
