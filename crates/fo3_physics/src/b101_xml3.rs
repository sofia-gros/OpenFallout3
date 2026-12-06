//! B101: XML 書き出し群 (台帳 G031、VA 00a4b880〜00a4c6e0)。
//! 書式文字列はバイナリ側定数のためシーム値/モデル文字列で受ける。
//! 未モデル化 callee は名前つきシームとして分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_xml2::indent_tabs;

/// VA 00a4b900: サブバッファのインデント段数を変える。
pub fn indent_sub(buf: &mut Vec<u8>, cap: &mut u32, count: i32) {
    indent_tabs(buf, cap, count);
}

/// VA 00a4b880: 開始タグを書き、インデントを深くして全メンバーを書き、
/// インデントを戻して終了タグを書く。戻り値は常に 0。
pub fn write_object(
    indent: &mut Vec<u8>,
    cap: &mut u32,
    member_count: i32,
    out: &mut String,
    write_member: &mut dyn FnMut(i32, &mut String),
) -> i32 {
    out.push_str("<object>");
    indent_tabs(indent, cap, 1);
    for i in 0..member_count {
        write_member(i, out);
    }
    indent_tabs(indent, cap, -1);
    out.push_str("</object>");
    0
}

/// VA 00a4b980: 改行指定時は改行+インデントを書き、開始タグと属性列を書いて
/// インデントを 1 段深くする。
pub fn write_open_tag(
    out: &mut String,
    indent: &str,
    name: &str,
    attributes: Option<&[String]>,
    newline: bool,
    indent_buf: &mut Vec<u8>,
    cap: &mut u32,
) {
    if newline {
        out.push('\n');
        out.push_str(indent);
    }
    out.push_str(&format!("<{}", name));
    if let Some(attrs) = attributes {
        let mut i = 0;
        while i + 1 < attrs.len() {
            out.push_str(&format!(" {}=\"{}\"", attrs[i], attrs[i + 1]));
            i += 2;
        }
    }
    out.push('>');
    indent_tabs(indent_buf, cap, 1);
}

/// VA 00a4ba40: インデントを 1 段戻し、改行指定時は改行+インデントを書いて
/// 終了タグを書く。
pub fn write_close_tag(
    out: &mut String,
    indent: &str,
    name: &str,
    newline: bool,
    indent_buf: &mut Vec<u8>,
    cap: &mut u32,
) {
    indent_tabs(indent_buf, cap, -1);
    if newline {
        out.push('\n');
        out.push_str(indent);
    }
    out.push_str("</");
    out.push_str(name);
    out.push('>');
}

/// メンバー種別ごとの値書き出し (VA 00a4bac0 の骨格)。
/// kind 1..=18,20,29,30 は要素列挙、19 は型名、25 はオブジェクト列挙、
/// 28 はペア列挙、それ以外は何もしない。要素書き出しはシーム。
#[allow(clippy::too_many_arguments)]
pub fn write_array_values(
    indent: &mut Vec<u8>,
    cap: &mut u32,
    kind: i32,
    count: i32,
    out: &mut String,
    type_name: &str,
    write_elem: &mut dyn FnMut(i32, &mut String),
    write_obj: &mut dyn FnMut(i32, &mut String),
    write_pair: &mut dyn FnMut(i32, &mut String),
) {
    if count == 0 {
        return;
    }
    indent_tabs(indent, cap, 1);
    match kind {
        1..=18 | 20 | 29 | 30 => {
            let step = if ((kind - 12) as u32) > 6 { 16 } else { 1 };
            for i in 0..count {
                if i % step != 0 && kind != 29 {
                    out.push(' ');
                } else {
                    out.push('\n');
                }
                write_elem(i, out);
            }
        }
        19 => {
            out.push_str(type_name);
        }
        25 => {
            for i in 0..count {
                write_obj(i, out);
            }
        }
        28 => {
            for i in 0..count {
                write_pair(i, out);
            }
        }
        _ => {}
    }
    indent_tabs(indent, cap, -1);
}

/// VA 00a4bd40 (骨格): メンバー書き出しの分岐骨格。flags&0x400 は注記のみ、
/// 型 20 かつ subtype 2 で値が null なら空注記、それ以外は型別シームへ委ねる。
#[allow(clippy::too_many_arguments)]
pub fn write_member(
    indent: &[u8],
    flags: i32,
    ty: i32,
    subtype: i32,
    value_is_null: bool,
    member_name: &str,
    out: &mut String,
    write_typed: &mut dyn FnMut(i32, &mut String),
    write_array: &mut dyn FnMut(&mut String),
) {
    let _ = indent;
    if flags & 0x400 != 0 {
        out.push_str(&format!("<!-- {} -->", member_name));
        return;
    }
    if ty == 20 && subtype == 2 && value_is_null {
        out.push_str(&format!("<!-- {} (null) -->", member_name));
        return;
    }
    out.push_str(&format!("<member name=\"{}\">", member_name));
    match ty {
        22 | 23 | 26 | 27 => write_array(out),
        _ => write_typed(ty, out),
    }
    out.push_str("</member>");
}

/// VA 00a4c480: 属性列 (version, class 名, extras) を組み立てて開始タグを書き、
/// オブジェクト本体シームを書き、終了タグを書く。戻り値は stream の異常有無。
#[allow(clippy::too_many_arguments)]
pub fn write_packfile_object(
    out: &mut String,
    indent: &str,
    version: Option<&str>,
    class_name: &str,
    extras: Option<&[String]>,
    write_body: &mut dyn FnMut(&mut String),
    stream_ok: &mut dyn FnMut() -> bool,
    indent_buf: &mut Vec<u8>,
    cap: &mut u32,
) -> i32 {
    let mut attributes: Vec<String> = Vec::new();
    if let Some(v) = version {
        attributes.push("name".to_string());
        attributes.push(v.to_string());
    }
    attributes.push("class".to_string());
    attributes.push(class_name.to_string());
    if let Some(ex) = extras {
        attributes.extend(ex.iter().cloned());
    }
    write_open_tag(out, indent, "hkobject", Some(&attributes), true, indent_buf, cap);
    write_body(out);
    write_close_tag(out, indent, "hkobject", true, indent_buf, cap);
    if stream_ok() {
        0
    } else {
        1
    }
}

/// VA 00a4c650: ローカル出力へ全メンバーを書き、書き込み位置が 0 かを結果とする。
pub fn match_members(
    member_count: i32,
    write_member: &mut dyn FnMut(i32, &mut String) -> usize,
) -> i32 {
    let mut local = String::new();
    for i in 0..member_count {
        write_member(i, &mut local);
    }
    let result = if local.len() == 0 { 1 } else { 0 };
    result
}

/// VA 00a4c6e0 (HELD→下書き: 恒等関数で自明なため): 引数をそのまま返す。
pub fn identity_i32(p0: i32) -> i32 {
    p0
}
