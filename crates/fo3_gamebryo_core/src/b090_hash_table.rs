//! 文字列ハッシュと汎用ハッシュ表の走査に関する下書き。

/// 安全な文字列連結。容量付きバッファの末尾（最初の 0 バイト位置）へ
/// 供給文字列を連結し、連結後の長さを返す。容量を超える分は切り捨てる
/// （安全版連結関数の計算順序：既存終端を探し、残り容量の範囲で写す）。
pub fn safe_strcat(destination: &mut [u8], source: &[u8]) -> usize {
    let mut end = 0usize;
    while end < destination.len() && destination[end] != 0 {
        end += 1;
    }
    let mut written = 0usize;
    // 終端の 0 を残すため、書けるのは容量-1 の位置まで。
    while written < source.len() && end + written + 1 < destination.len() {
        destination[end + written] = source[written];
        written += 1;
    }
    if !destination.is_empty() {
        let nul = (end + written).min(destination.len() - 1);
        destination[nul] = 0;
    }
    end + written
}

/// バイト列に対する 33 倍ハッシュを、符号付きバイトとして加算しながら
/// 計算し、法で割った余りを返す。文字列は 0 バイトで終端する。
pub fn hash_string_modulo(bytes: &[u8], modulus: u8) -> u32 {
    let mut h: u32 = 0;
    let mut i = 0usize;
    while i < bytes.len() && bytes[i] != 0 {
        let c = bytes[i] as i8;
        h = h.wrapping_mul(33).wrapping_add(c as i32 as u32);
        i += 1;
    }
    h % (modulus as u32)
}

/// 長さ付きハッシュ。まず長さを 4 の倍数へ切り捨て、4 バイトずつ
/// 33 倍ハッシュを進め、その後は終端 0 まで 1 バイトずつ進める。
/// 最後に 513 で割った余りを返す。
pub fn hash_string_513(bytes: &[u8], length: u32) -> u32 {
    let mut h: u32 = 0u32;
    let masked = length & 0xffff_fffc;
    let mut idx = 0usize;
    if masked > 0 {
        let mut count = (masked - 1) / 4 + 1;
        loop {
            for k in 0..4usize {
                let c = bytes.get(idx + k).copied().unwrap_or(0) as i8;
                h = h.wrapping_mul(33).wrapping_add(c as i32 as u32);
            }
            idx += 4;
            count -= 1;
            if count == 0 {
                break;
            }
        }
    }
    while bytes.get(idx).copied().unwrap_or(0) != 0 {
        let c = bytes[idx] as i8;
        h = h.wrapping_mul(33).wrapping_add(c as i32 as u32);
        idx += 1;
    }
    h % 513
}

/// ハッシュ表のノード。キーとフラグと次ポインタ（インデックス）を持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HashNode {
    /// ノードのキー。
    pub key: u32,
    /// ノードのフラグバイト。
    pub flag: u8,
    /// 次ノードのインデックス。無しは `None`。
    pub next: Option<usize>,
}

/// 走査対象のハッシュ表。スロット配列と要素数を持つ。
pub struct HashTableView<'a> {
    /// スロット配列（各スロットはノードへのインデックス）。
    pub slots: &'a [Option<usize>],
    /// ノード一覧。
    pub nodes: &'a [HashNode],
}

/// カーソルが指すノードのキーとフラグを読み取り、カーソルを次へ進める。
/// 次ノードがあればそれへ、無ければキーのスロット番号+1 から後方を
/// 走査して最初に見つかったスロットへ進み、無ければカーソルを空にする。
/// スロット番号の算出はシーム（引数のクロージャ）。
pub fn get_next_entry(
    table: &HashTableView,
    cursor: &mut Option<usize>,
    slot_of: impl Fn(u32) -> u32,
) -> (u32, u8) {
    let node = table.nodes[cursor.expect("カーソルは有効なノードを指す")];
    let key_out = node.key;
    let flag_out = node.flag;
    if let Some(next) = node.next {
        *cursor = Some(next);
        return (key_out, flag_out);
    }
    let mut i = (slot_of(node.key) + 1) as usize;
    if i >= table.slots.len() {
        *cursor = None;
        return (key_out, flag_out);
    }
    loop {
        if let Some(item) = table.slots[i] {
            *cursor = Some(item);
            return (key_out, flag_out);
        }
        i += 1;
        if i >= table.slots.len() {
            break;
        }
    }
    *cursor = None;
    (key_out, flag_out)
}

/// バッファ解放シームを持つ配列バッファ。解放は所有権の放棄として表す。
pub struct ArrayBuffer {
    /// 保持するバッファ。解放で空になる。
    pub buffer: Option<Vec<u8>>,
}

impl ArrayBuffer {
    /// バッファを解放する（解放シームへの 1 回の呼出に相当）。
    pub fn release_buffer(&mut self) {
        self.buffer = None;
    }
}

/// 単一仮想呼出シーム。呼出回数を数えるだけの記録用シーム。
#[derive(Default)]
pub struct VCallSeam {
    /// 呼出回数。
    pub calls: u32,
}

impl VCallSeam {
    /// 仮想呼出を 1 回行う。
    pub fn call_once(&mut self) {
        self.calls += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strcat_appends() {
        let mut buf = [0u8; 8];
        buf[0] = b'a';
        buf[1] = b'b';
        let n = safe_strcat(&mut buf, b"cd");
        assert_eq!(n, 4);
        assert_eq!(&buf[..4], b"abcd");
    }

    #[test]
    fn hash_modulo_known() {
        // "" -> 0, "A"(65) -> 65 % m, "AB": 65*33+66=2211
        assert_eq!(hash_string_modulo(b"", 10), 0);
        assert_eq!(hash_string_modulo(b"A", 7), 65 % 7);
        assert_eq!(hash_string_modulo(b"AB", 100), 2211 % 100);
        // 符号付き: 0xFF は -1 として加算される
        assert_eq!(hash_string_modulo(&[0xff], 200), u32::MAX % 200);
    }

    #[test]
    fn hash513_known() {
        assert_eq!(hash_string_513(b"", 0), 0);
        // "A" 長さ0扱いでは後段ループが 'A' を読む: 65 % 513
        assert_eq!(hash_string_513(b"A", 0), 65);
        // 4バイト "ABCD": ((65*33+66)*33+67)*33+68 = 237,? 計算は実装と独立に手計算
        let expect = (((65u32 * 33 + 66) * 33 + 67) * 33 + 68) % 513;
        assert_eq!(hash_string_513(b"ABCD", 4), expect);
    }

    #[test]
    fn next_entry_chain_and_scan() {
        let nodes = vec![
            HashNode { key: 10, flag: 1, next: Some(1) },
            HashNode { key: 11, flag: 2, next: None },
            HashNode { key: 30, flag: 3, next: None },
        ];
        let slots: Vec<Option<usize>> = vec![Some(0), None, Some(2)];
        let table = HashTableView { slots: &slots, nodes: &nodes };
        let mut cur = Some(0usize);
        let (k, f) = get_next_entry(&table, &mut cur, |key| key % 3);
        assert_eq!((k, f), (10, 1));
        assert_eq!(cur, Some(1));
        // node1: next無し, slot=11%3=2, +1=3 >= len -> None
        let (k, f) = get_next_entry(&table, &mut cur, |key| key % 3);
        assert_eq!((k, f), (11, 2));
        assert_eq!(cur, None);
    }
}
