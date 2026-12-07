//! Eleventh group: format sniffing, a setup with lookups, base64
//! encoding, XML escaping, the raw-data writer and key interning.

/// 00a49950: format sniff: marks and reads the 0x40-byte header,
/// rewinds, and classifies: short read 0, binary magic 2, an XML
/// tag at the first '<' 3, anything else 1.
pub fn sniff_format(
    header: &[u8],
    events: &mut Vec<&'static str>,
) -> i32 {
    events.push("set_mark");
    if header.len() < 0x40 {
        return 0;
    }
    events.push("rewind");
    if header[0..4] == 0x57e0e057i32.to_le_bytes() && header[4..8] == 0x10c0c010i32.to_le_bytes() {
        return 2;
    }
    if let Some(pos) = header.iter().position(|byte| *byte == b'<') {
        let rest = &header[pos..];
        for tag in ["<?xml", "<hkpackfile", "<hksection"] {
            let n = tag.len().min(rest.len());
            if &rest[..n] == &tag.as_bytes()[..n] {
                return 3;
            }
        }
    }
    1
}

/// 00a4ae40: runs the setup with the global extra value, then
/// stores the two hash lookups (hint -1) into the fields.
pub fn setup_lookups(
    a1: i32,
    a2: i32,
    find: &dyn Fn(i32, i32) -> i32,
    events: &mut Vec<(&'static str, i32)>,
) -> (i32, i32) {
    events.push(("setup", a1));
    (find(a1, -1), find(a2, -1))
}

const BASE64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// 00a4aeb0: base64-encodes into the writer: full groups of three
/// become four characters; every 19 groups a separator byte is
/// written; a failing context aborts with 1 after closing; a
/// final partial group is '=' padded. Returns 0 on success.
pub fn base64_write(
    source: &[u8],
    context_ok: &dyn Fn() -> bool,
    out: &mut Vec<u8>,
    events: &mut Vec<&'static str>,
) -> i32 {
    events.push("writer_construct");
    let mut groups_remaining = 19;
    let mut count = source.len() as i32;
    let mut pos = 0usize;
    while count > 0 {
        let amount = if count >= 3 { 3 } else { count };
        let mut input = [0u8; 3];
        input[..amount as usize].copy_from_slice(&source[pos..pos + amount as usize]);
        let mut encoded = [0u8; 4];
        encoded[0] = BASE64_ALPHABET[(input[0] >> 2) as usize];
        encoded[1] = BASE64_ALPHABET[(((input[1] >> 4) | ((input[0] & 3) << 4))) as usize];
        encoded[2] = BASE64_ALPHABET[(((input[2] >> 6) | ((input[1] & 15) << 2))) as usize];
        encoded[3] = BASE64_ALPHABET[(input[2] & 63) as usize];
        pos += amount as usize;
        count -= amount;
        if amount >= 3 {
            out.extend_from_slice(&encoded);
            groups_remaining -= 1;
            if groups_remaining == 0 {
                out.push(b'\n');
                groups_remaining = 19;
            }
            if !context_ok() {
                events.push("writer_close");
                return 1;
            }
            if count <= 0 {
                events.push("writer_close");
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
            out.extend_from_slice(&encoded);
            break;
        }
    }
    events.push("writer_close");
    0
}

/// 00a4b160: XML-escapes each name into the buffer: null names
/// become the placeholder entity; the five special characters
/// become their entities; bytes outside (0x14, 0x7f) become
/// numeric character references; plain runs are appended as-is.
pub fn xml_escape(names: &[Option<&str>], out: &mut String) {
    for name in names {
        match name {
            None => out.push_str("&#9216;"),
            Some(text) => {
                let bytes = text.as_bytes();
                let mut start = 0usize;
                let mut p = 0usize;
                while p < bytes.len() {
                    let c = bytes[p];
                    if c > 0x14 && c < 0x7f {
                        let replacement = match c {
                            b'"' => Some("&quot;"),
                            b'&' => Some("&amp;"),
                            b'\'' => Some("&apos;"),
                            b'<' => Some("&lt;"),
                            b'>' => Some("&gt;"),
                            _ => None,
                        };
                        if let Some(replacement) = replacement {
                            out.push_str(&text[start..p]);
                            out.push_str(replacement);
                            start = p + 1;
                        }
                    } else {
                        out.push_str(&text[start..p]);
                        out.push_str(&format!("&#{};", c));
                        start = p + 1;
                    }
                    p += 1;
                }
                out.push_str(&text[start..]);
            }
        }
    }
}

/// 00a4b730: raw-data write: the local writer is initialized, the
/// CDATA header is printed with the size field and third argument,
/// the base64 body runs, the closing tag is printed, and the
/// writer closes; the encode result is returned.
pub fn raw_data_write(
    size_field: i32,
    third: i32,
    encode: &dyn Fn() -> i32,
    events: &mut Vec<(&'static str, i32)>,
) -> i32 {
    events.push(("writer_init", 0));
    events.push(("print_header", size_field));
    events.push(("print_header_b", third));
    let result = encode();
    events.push(("print_close", 0));
    events.push(("writer_close", 0));
    result
}

/// 00a4b7a0: interns the key: an existing value is reused; a miss
/// assigns the current size (masked) and inserts size + 1; the
/// formatted name is produced with the result either way.
pub fn intern_key(
    map: &mut Vec<(i32, i32)>,
    key: i32,
    formatted: &mut Vec<i32>,
) {
    let existing = map.iter().find(|(k, _)| *k == key).map(|(_, v)| *v).unwrap_or(0);
    let mut result = existing;
    if result == 0 {
        let c = (map.len() as i32) & 0x7fff_ffff;
        result = c;
        map.push((key, c + 1));
    }
    formatted.push(result);
}
