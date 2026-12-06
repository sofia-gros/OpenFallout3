//! XML 実体デコード、属性列パース、型付き値の読み取りと数え上げの下書き。

/// 実体デコード（G032:243）。戻り値はデコード済みバイト列、壊れた実体は None。
/// 数値実体は '#' の後の文字列を数値として解釈するシーム（parse_number）で読む。
pub fn decode_entities(source: &[u8], parse_number: &dyn Fn(&[u8]) -> u8) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < source.len() && source[i] != 0 {
        let c = source[i];
        i += 1;
        if c == b'&' {
            let start = i;
            loop {
                if i >= source.len() || source[i] == 0 { return None; }
                if source[i] == b';' { break; }
                i += 1;
            }
            i += 1; // ';' を進める
            if source[start] == b'#' {
                let len = (i - start) as i32 - 2;
                if len >= 10 { return None; }
                let buf = &source[start + 1..start + 1 + len.max(0) as usize];
                out.push(parse_number(buf));
            } else {
                let entities: [(u8, &[u8]); 5] = [
                    (b'<', b"lt"), (b'>', b"gt"), (b'&', b"amp"), (b'"', b"quot"), (b'\'', b"apos"),
                ];
                let name = &source[start..i - 1];
                let mut found = None;
                for (ch, ename) in entities {
                    if name == ename { found = Some(ch); break; }
                }
                match found { Some(ch) => out.push(ch), None => return None }
            }
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// 空白を飛ばした位置を返す（属性パースの下請け）。
pub fn skip_space(text: &[u8], mut p: usize) -> usize {
    while p < text.len() && (text[p] as char).is_whitespace() { p += 1; }
    p
}

/// 属性列のパース結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseResult { /// 成功。
    Success, /// 失敗。
    Failure }

/// 属性列を (名前, 値) の列へ解釈する（G032:258）。
/// 形式は 名前 = "値" の繰り返し。途中で壊れていれば Failure。
pub fn parse_attributes(buffer: &[u8]) -> (ParseResult, Vec<(String, String)>) {
    let mut attributes = Vec::new();
    let mut p = skip_space(buffer, 0);
    while p < buffer.len() && buffer[p] != 0 {
        let start = p;
        loop {
            if p >= buffer.len() || buffer[p] == 0 { return (ParseResult::Failure, attributes); }
            if (buffer[p] as char).is_whitespace() || buffer[p] == b'=' { break; }
            p += 1;
        }
        let name = String::from_utf8_lossy(&buffer[start..p]).into_owned();
        p = skip_space(buffer, p);
        if p >= buffer.len() || buffer[p] != b'=' { return (ParseResult::Failure, attributes); }
        p = skip_space(buffer, p + 1);
        if p >= buffer.len() || buffer[p] != b'"' { return (ParseResult::Failure, attributes); }
        p += 1;
        let vstart = p;
        loop {
            if p >= buffer.len() || buffer[p] == 0 { return (ParseResult::Failure, attributes); }
            if buffer[p] == b'"' { break; }
            p += 1;
        }
        let value = String::from_utf8_lossy(&buffer[vstart..p]).into_owned();
        attributes.push((name, value));
        p += 1;
        p = skip_space(buffer, p);
    }
    (ParseResult::Success, attributes)
}

/// 本体テキスト変換（G032:255 の中核）。変換シームが -1 以外を返せば置き換えて 0、-1 なら 1。
pub fn transform_body_text(current: &mut String, convert: &dyn Fn(&str, i32) -> Option<String>, arg: i32) -> i32 {
    match convert(current, arg) {
        Some(new_text) => { *current = new_text; 0 }
        None => 1,
    }
}

/// トークン読み取りシーム: 型付き値を順に供給する。
pub trait TokenReader {
    /// 次の真偽値を読む。
    fn read_bool(&mut self) -> bool;
    /// 次のバイト列（長さ指定）を読む。
    fn read_bytes(&mut self, dst: &mut [u8]);
    /// 次の整数系トークンを i64 で読む。
    fn read_int(&mut self) -> i64;
    /// 次の浮動小数を読む。
    fn read_float(&mut self) -> f32;
    /// 読み取り位置が正常かどうか。
    fn is_ok(&self) -> bool;
}

/// 型番号に従って値を書き出す（G032:290）。
/// dst は f32 換算の領域として扱い、整数系はビット表現ではなく値変換で写す
/// ——ただし原典は生メモリ書き込みであり、ここでは呼び出し側が用意した
/// 型付きスロット列 `slots` へ順に格納する形に分離する。
/// 戻り値: 読み取りが正常なら 0、そうでなければ 1。
pub fn read_typed_value<R: TokenReader>(reader: &mut R, value_type: i32, floats: &mut [f32; 16], ints: &mut [i64; 4]) -> i32 {
    match value_type {
        1 => { ints[0] = reader.read_bool() as i64; }
        2 => { let mut b = [0u8; 1]; reader.read_bytes(&mut b); ints[0] = b[0] as i64; }
        3 => { ints[0] = reader.read_int(); ints[1] = ints[0] as i8 as i64; }
        4 => { ints[0] = reader.read_int(); ints[1] = ints[0] as u8 as i64; }
        5 => { ints[0] = reader.read_int() as i16 as i64; }
        6 => { ints[0] = reader.read_int() as u16 as i64; }
        7 => { ints[0] = reader.read_int() as i32 as i64; }
        8 => { ints[0] = reader.read_int() as u32 as i64; }
        9 => { ints[0] = reader.read_int(); }
        10 => { ints[0] = reader.read_int(); }
        30 => { let t = reader.read_int(); ints[0] = t as u32 as i64; }
        11 => { floats[0] = reader.read_float(); }
        12 | 13 => { for f in floats.iter_mut().take(4) { *f = reader.read_float(); } }
        14 | 15 => {
            for f in floats.iter_mut() { *f = 0.0; }
            for idx in [0usize, 1, 2, 4, 5, 6, 8, 9, 10] { floats[idx] = reader.read_float(); }
        }
        16 => {
            for idx in [0usize, 1, 2, 4, 5, 6, 7, 8, 9, 10] { floats[idx] = reader.read_float(); }
            floats[3] = 0.0; floats[11] = 0.0;
        }
        17 => { for f in floats.iter_mut() { *f = reader.read_float(); } }
        18 => {
            for idx in [0usize, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14] { floats[idx] = reader.read_float(); }
            floats[3] = 0.0; floats[7] = 0.0; floats[11] = 0.0; floats[15] = 1.0;
        }
        _ => { /* 未知の型はログシーム側の責務として読み進めない */ }
    }
    if reader.is_ok() { 0 } else { 1 }
}

/// メンバ文字列の要素数え上げ（G032:295）。
/// 数値系サブタイプ (1..=18, 30) は要素サイズごとに読み取りシームを繰り返し数える。
/// 文字列系 (20, 21, 28) は空白区切りの語数を数え、28 では半分にする。
/// 戻り値は (要素数, 16 境界へ切り上げた消費サイズ)。
pub fn count_member_elements(
    sub_type: i32,
    text: &[u8],
    elem_size: i32,
    read_one: &mut dyn FnMut() -> bool,
    state_size: i32,
) -> (i32, i32) {
    let mut count = 0i32;
    match sub_type {
        1..=18 | 30 => {
            while read_one() { count += 1; }
            let _ = elem_size;
        }
        20 | 21 | 28 => {
            // text は末尾の終端を除いた本体として渡される前提。
            let mut start = 0usize;
            for i in 0..text.len() {
                if (text[i] as char).is_whitespace() {
                    if start != i { count += 1; }
                    start = i + 1;
                }
            }
            if start != text.len() { count += 1; }
            if sub_type == 28 { count /= 2; }
        }
        _ => {}
    }
    let consumed = match sub_type {
        1..=18 | 30 => count * elem_size,
        20 | 21 | 28 => count * 4,
        _ => state_size,
    };
    (count, (consumed + 15) & !15)
}

/// XML 要素の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XmlElementKind { /// 開始要素。
    Start, /// 本体要素。
    Body, /// その他。
    Other }

/// XML オブジェクト読み取りの分岐（G032:296）。
/// 次要素が無ければ 1、開始要素で名前が対象名なら配置シームを呼んでその結果、
/// 本体要素なら本体変換シーム、それ以外は 1 を返す。
pub fn read_xml_object(
    next: Option<(XmlElementKind, String)>,
    allocate_and_read: &mut dyn FnMut() -> i32,
    convert_body: &mut dyn FnMut(),
) -> i32 {
    let mut res = 1;
    if let Some((kind, name)) = next {
        match kind {
            XmlElementKind::Start => {
                if name == "hkobject" { res = allocate_and_read(); }
            }
            XmlElementKind::Body => { convert_body(); }
            XmlElementKind::Other => {}
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entities_decode_named_and_numeric() {
        let parse = |buf: &[u8]| std::str::from_utf8(buf).unwrap().parse::<u32>().unwrap() as u8;
        assert_eq!(decode_entities(b"a&lt;b&#65;", &parse), Some(b"a<bA".to_vec()));
        assert_eq!(decode_entities(b"&unknown;", &parse), None);
        assert_eq!(decode_entities(b"&amp", &parse), None);
        assert_eq!(decode_entities(b"&#1234567890;", &parse), None);
    }
    #[test]
    fn attributes_parse_pairs() {
        let (r, attrs) = parse_attributes(b"a=\"1\" b = \"x y\"");
        assert_eq!(r, ParseResult::Success);
        assert_eq!(attrs, vec![("a".to_string(), "1".to_string()), ("b".to_string(), "x y".to_string())]);
        assert_eq!(parse_attributes(b"a=1").0, ParseResult::Failure);
        assert_eq!(parse_attributes(b"a=\"1").0, ParseResult::Failure);
    }
    #[test]
    fn count_string_elements_halves_for_28() {
        let mut none = || true;
        assert_eq!(count_member_elements(28, b"a b c d", 4, &mut none, 0).0, 2);
        assert_eq!(count_member_elements(20, b"a  b ", 4, &mut none, 0).0, 2);
    }
    struct SeqReader { values: Vec<f32>, pos: usize, ok: bool }
    impl TokenReader for SeqReader {
        fn read_bool(&mut self) -> bool { true }
        fn read_bytes(&mut self, dst: &mut [u8]) { dst[0] = 9; }
        fn read_int(&mut self) -> i64 { 300 }
        fn read_float(&mut self) -> f32 { let v = self.values[self.pos]; self.pos += 1; v }
        fn is_ok(&self) -> bool { self.ok }
    }
    #[test]
    fn typed_read_type16_zeroes_slots() {
        let mut r = SeqReader { values: (0..10).map(|i| i as f32).collect(), pos: 0, ok: true };
        let mut f = [99.0f32; 16]; let mut ints = [0i64; 4];
        assert_eq!(read_typed_value(&mut r, 16, &mut f, &mut ints), 0);
        assert_eq!(f[3], 0.0); assert_eq!(f[11], 0.0); assert_eq!(f[0], 0.0); assert_eq!(f[7], 6.0);
        let mut r2 = SeqReader { values: vec![], pos: 0, ok: true };
        assert_eq!(read_typed_value(&mut r2, 3, &mut f, &mut ints), 0);
        assert_eq!(ints[1], 44); // 300 を i8 へ切り詰め
    }
}
