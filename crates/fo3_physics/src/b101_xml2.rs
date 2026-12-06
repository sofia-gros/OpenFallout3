//! B101: 警告出力・トークン読み・Base64・XML エスケープ (台帳 G031、VA 00a49aa0〜00a4b160)。
//! 未モデル化 callee は名前つきシームとして分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

/// VA 00a49aa0: 未警告なら警告文を組み立ててログシームへ渡す。
pub fn warn_once(
    already: &mut dyn FnMut() -> bool,
    name: &str,
    parts: (&str, &str, &str, &str),
    log: &mut dyn FnMut(i32, i32, String, i32),
) {
    if !already() {
        let mut buffer = String::new();
        buffer.push_str(parts.0);
        buffer.push_str(name);
        buffer.push_str(parts.1);
        buffer.push_str(parts.2);
        buffer.push_str(parts.3);
        log(1, 0x7aef_6c06, buffer, 118);
    }
}

/// VA 00a4a360: 空白区切りのトークンを 1 つ読む。読み取りシームは
/// (文字, 末尾か) を返す列としてモデル化する。
pub fn read_token(chars: &[i32]) -> String {
    let mut buf = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == -1 || c == ' ' as i32 || c == '\t' as i32 || c == '\r' as i32 || c == '\n' as i32 {
            break;
        }
        buf.push(char::from_u32(c as u32).unwrap_or('\0'));
        i += 1;
    }
    buf
}

/// VA 00a4a9c0: 変換シームを挟んでマップへ登録し、その結果を返す。
pub fn map_insert_convert(
    a: i32,
    b: i32,
    convert: &mut dyn FnMut(i32) -> i32,
    insert: &mut dyn FnMut(i32, i32) -> i32,
) -> i32 {
    let v = convert(b);
    insert(a, v)
}

/// VA 00a4aa20 (コンストラクタ骨格): 3 つの静的クラスを -1 で登録する。
pub fn tracker_ctor(register: &mut dyn FnMut(i32, i32), statics: [i32; 3]) {
    for s in statics {
        register(s, -1);
    }
}

/// VA 00a4ae40: 本体シームを呼んだ後、a1/a2 のハッシュ引き結果を 2 フィールドへ書く。
pub fn init_class_fields(
    args: (i32, i32, i32, i32),
    body: &mut dyn FnMut(i32, i32, i32, i32),
    lookup: &mut dyn FnMut(i32) -> i32,
    out: &mut (i32, i32),
) {
    body(args.0, args.1, args.2, args.3);
    out.0 = lookup(args.0);
    out.1 = lookup(args.1);
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// VA 00a4aeb0: Base64 符号化。3 バイト単位で 4 文字へ変換し、19 グループごとに
/// 改行シーム相当の区切りを挿入し、余りは '=' で埋める。
/// ok 判定シームが false の時点で 1 を返す。出力は文字列モデルで返す。
pub fn base64_encode(source: &[u8], is_ok: &mut dyn FnMut() -> bool, out: &mut String) -> i32 {
    let mut count = source.len() as i32;
    let mut pos = 0usize;
    let mut groups_remaining = 19;
    while count > 0 {
        let amount = if count >= 3 { 3 } else { count };
        let mut input = [0u8; 3];
        input[..amount as usize].copy_from_slice(&source[pos..pos + amount as usize]);
        let mut encoded = [0u8; 4];
        encoded[0] = B64[(input[0] >> 2) as usize];
        encoded[1] = B64[(((input[1] >> 4) | ((input[0] & 3) << 4))) as usize];
        encoded[2] = B64[(((input[2] >> 6) | ((input[1] & 15) << 2))) as usize];
        encoded[3] = B64[(input[2] & 63) as usize];
        pos += amount as usize;
        count -= amount;
        if amount >= 3 {
            for c in encoded {
                out.push(c as char);
            }
            groups_remaining -= 1;
            if groups_remaining == 0 {
                out.push('\n');
                groups_remaining = 19;
            }
            if !is_ok() {
                return 1;
            }
            if count <= 0 {
                return 0;
            }
        } else {
            match amount {
                1 => {
                    encoded[2] = b'=';
                    encoded[3] = b'=';
                }
                _ => {
                    encoded[3] = b'=';
                }
            }
            for c in encoded {
                out.push(c as char);
            }
            break;
        }
    }
    0
}

/// VA 00a4b160: XML テキストのエスケープ。特殊文字は実体参照へ、
/// 制御文字は数値参照へ置換し、None 要素は "&#9216;" を出す。
pub fn xml_escape(names: &[Option<&str>], out: &mut String) -> i32 {
    for name in names {
        match name {
            None => out.push_str("&#9216;"),
            Some(start) => {
                let bytes = start.as_bytes();
                let mut seg_start = 0usize;
                let mut p = 0usize;
                while p < bytes.len() {
                    let c = bytes[p];
                    if c > 0x14 && c < 0x7f {
                        let repl = match c {
                            b'"' => Some("&quot;"),
                            b'&' => Some("&amp;"),
                            b'\'' => Some("&apos;"),
                            b'<' => Some("&lt;"),
                            b'>' => Some("&gt;"),
                            _ => None,
                        };
                        if let Some(r) = repl {
                            out.push_str(&start[seg_start..p]);
                            out.push_str(r);
                            seg_start = p + 1;
                        }
                    } else {
                        out.push_str(&start[seg_start..p]);
                        out.push_str(&format!("&#{};", c));
                        seg_start = p + 1;
                    }
                    p += 1;
                }
                out.push_str(&start[seg_start..]);
            }
        }
    }
    0
}

/// VA 00a4b730: 見出し書式→Base64 本体→末尾書式の順で書き、Base64 の結果を返す。
/// 書式文字列はシーム値で受ける。
pub fn write_binary_block(
    size_field: i32,
    source: &[u8],
    is_ok: &mut dyn FnMut() -> bool,
    out: &mut String,
) -> i32 {
    out.push_str(&format!("[binary size={} ", size_field));
    let result = base64_encode(source, is_ok, out);
    out.push_str(" ]");
    result
}

/// VA 00a4b7a0: マップに無ければ (現在の要素数+1) を登録し、書式化シームで書く。
pub fn name_for_key(
    key: i32,
    map: &mut Vec<(i32, i32)>,
    format: &mut dyn FnMut(i32) -> String,
) -> String {
    let mut result = map.iter().find(|(k, _)| *k == key).map(|(_, v)| *v).unwrap_or(0);
    if result == 0 {
        let c = map.len() as i32;
        result = c;
        map.push((key, c + 1));
    }
    format(result)
}

/// VA 00a4b800: バッファ末尾へ count+1 個のタブを書き、最後の 1 文字を 0 にして
/// size を 1 戻す (実質 count 個のタブ追加)。負の count は末尾を削る動作になる。
pub fn indent_tabs(buf: &mut Vec<u8>, capacity_and_flags: &mut u32, count: i32) {
    let old_size = buf.len() as i32;
    let s = old_size + count + 1;
    if s > old_size {
        let mut cap = (*capacity_and_flags & 0x3fff_ffff) as i32;
        if cap < s {
            cap += cap;
            if s >= cap {
                cap = s;
            }
            *capacity_and_flags = (*capacity_and_flags & 0xc000_0000) | (cap as u32 & 0x3fff_ffff);
        }
        for _ in old_size..s {
            buf.push(b'\t');
        }
    } else if s >= 0 && (s as usize) < buf.len() {
        buf.truncate(s as usize);
        buf.push(b'\t');
    }
    if !buf.is_empty() {
        let last = buf.len() - 1;
        buf[last] = 0;
        buf.truncate(last);
    }
}

/// VA 00a4b860: グローバルインデントバッファへ 1 段追加する (モデルでは引数版へ委譲)。
pub fn indent_global(buf: &mut Vec<u8>, cap: &mut u32) {
    indent_tabs(buf, cap, 1);
}

/// VA 00a4b870: インデントを 1 段追加した結果を返す (原典は -1 オブジェクト経由の
/// 同一関数再呼び出しで、戻り値はその呼び出し結果)。
pub fn indent_this(buf: &mut Vec<u8>, cap: &mut u32) -> i32 {
    indent_tabs(buf, cap, 1);
    buf.len() as i32
}
