//! B129 下書き (f): 保存列への書き出し列・一覧保存のモデル。
//!
//! 書き出し先ストリームはシームとして分離し、書き出す値と順序・
//! バイト幅はトレースどおりに保つ。文字列書き出しと長さつき
//! 書き出しは別シームとして区別する。

/// ポインタの代替トークン (0 = 無効)。
pub type Token = usize;

/// 保存ストリームのシーム。
pub trait SaveStream {
    /// 固定幅書き出し (値トークン, バイト数, 旗)。
    fn write_fixed(&mut self, value: Token, size: u32, flag: i32);
    /// 文字列書き出し。
    fn write_text(&mut self, value: Token, flag: i32);
    /// 長さつき書き出し。
    fn write_len_prefixed(&mut self, value: Token, flag: i32);
    /// 現在位置を返す。
    fn tell(&mut self) -> u32;
    /// 位置へ件数を書き戻す。
    fn patch_count(&mut self, count: u32, mark: u32);
}

/// 原典 0x006c7910: 二つの文字列、2 数値、1 旗、3 つの長さつき値の順で書く。
pub struct TripleRecord {
    /// 第一文字列。
    pub first: Token,
    /// 第二文字列。
    pub second: Token,
    /// 数値 1。
    pub value08: u32,
    /// 数値 2。
    pub value0c: u32,
    /// 旗。
    pub flag: u8,
    /// 長さつき値 1。
    pub third: Token,
    /// 長さつき値 2。
    pub fourth: Token,
    /// 長さつき値 3。
    pub fifth: Token,
}

impl TripleRecord {
    /// トレースの順序どおりに書き出す。
    pub fn save(&self, stream: &mut dyn SaveStream) {
        stream.write_text(self.first, 0);
        stream.write_text(self.second, 0);
        stream.write_fixed(self.value08 as Token, 4, 0);
        stream.write_fixed(self.value0c as Token, 4, 0);
        stream.write_fixed(self.flag as Token, 1, 0);
        stream.write_len_prefixed(self.third, 0);
        stream.write_len_prefixed(self.fourth, 0);
        stream.write_len_prefixed(self.fifth, 0);
    }
}

/// 原典 0x006c8180: 文字列 1 つ、旗バイト 5 つ、長さつき値 4 つの順で書く。
pub struct FlagRecord {
    /// 文字列。
    pub text: Token,
    /// バイト群 (書き出し順)。
    pub bytes: [u8; 5],
    /// 長さつき値群 (書き出し順)。
    pub parts: [Token; 4],
}

impl FlagRecord {
    /// トレースの順序どおりに書き出す。
    pub fn save(&self, stream: &mut dyn SaveStream) {
        stream.write_text(self.text, 0);
        for b in self.bytes {
            stream.write_fixed(b as Token, 1, 0);
        }
        for p in self.parts {
            stream.write_len_prefixed(p, 0);
        }
    }
}

/// 原典 0x006c6880: 一覧の保存。要素を数えながら書き、件数を書き戻し、
/// 選択番号 (無ければ -1) を 2 バイトで書く。
/// 要素の保存と選択番号の取得はシーム。
pub fn save_list(
    items: &[Token],
    selected: Option<Token>,
    stream: &mut dyn SaveStream,
    save_item: &mut dyn FnMut(&mut dyn SaveStream, Token),
    index_of: &dyn Fn(Token) -> i16,
) {
    let mut count: u32 = 0;
    let mark = stream.tell();
    for &item in items {
        save_item(stream, item);
        count += 1;
    }
    stream.patch_count(count, mark);
    let sel: i16 = match selected {
        Some(tok) => index_of(tok),
        None => -1,
    };
    stream.write_fixed(sel as u16 as Token, 2, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Rec {
        log: Vec<(u8, Token, u32)>,
        mark: u32,
        patched: Option<(u32, u32)>,
    }
    impl SaveStream for Rec {
        fn write_fixed(&mut self, value: Token, size: u32, _f: i32) {
            self.log.push((b'f', value, size));
        }
        fn write_text(&mut self, value: Token, _f: i32) {
            self.log.push((b't', value, 0));
        }
        fn write_len_prefixed(&mut self, value: Token, _f: i32) {
            self.log.push((b'l', value, 0));
        }
        fn tell(&mut self) -> u32 { self.mark }
        fn patch_count(&mut self, count: u32, mark: u32) {
            self.patched = Some((count, mark));
        }
    }

    #[test]
    fn triple_order() {
        let r = TripleRecord { first: 1, second: 2, value08: 3, value0c: 4, flag: 5, third: 6, fourth: 7, fifth: 8 };
        let mut s = Rec::default();
        r.save(&mut s);
        let kinds: Vec<u8> = s.log.iter().map(|e| e.0).collect();
        assert_eq!(kinds, vec![b't', b't', b'f', b'f', b'f', b'l', b'l', b'l']);
        assert_eq!(s.log[2].2, 4);
        assert_eq!(s.log[4].2, 1);
    }

    #[test]
    fn list_save_counts() {
        let mut s = Rec { mark: 42, ..Default::default() };
        let mut saved = Vec::new();
        save_list(&[10, 20], None, &mut s, &mut |_st, t| saved.push(t), &|_| 0i16);
        assert_eq!(saved, vec![10, 20]);
        assert_eq!(s.patched, Some((2, 42)));
        // 選択なしでは -1 (u16 では 0xFFFF) が 2 バイトで書かれる
        assert_eq!(s.log.last().unwrap().1, 0xFFFF);
        assert_eq!(s.log.last().unwrap().2, 2);
    }
}
