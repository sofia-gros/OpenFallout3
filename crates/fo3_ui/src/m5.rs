// 0x00be8e80: load 28 RGB colours from a profile file into three byte planes
// at owner offsets +0x1b94 (red), +0x1bb0 (green), +0x1be8 (blue), 1 byte per
// element, 28 elements each. All strings and OS/profile access are seams.

pub struct ColorReadSeams<'a> {
    pub base: &'a str,
    pub mid: &'a str,
    pub dir_suffix: &'a str,
    pub file_suffix: &'a str,
    // Byte read at config_base + config_offset (offset field at config+0x68).
    pub config_byte: u8,
    // Get-directory seam: Some(dir) models a 0 return with dir filled.
    pub dir: Option<&'a str>,
    pub keys: [&'a str; 28],
}

pub struct ColorReadOut {
    pub red: [u8; 28],
    pub green: [u8; 28],
    pub blue: [u8; 28],
    pub path: String,
    // Seam: directory passed to the create-directory call, if it happened.
    pub dir_created: Option<String>,
}

// Base-16 strtoul model: skip whitespace, optional sign, optional 0x prefix
// (only when a hex digit follows), consume hex digits; no digits -> 0;
// overflow saturates to u32::MAX; a minus sign negates modulo 2^32.
pub fn parse_hex_u32(text: &str) -> u32 {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && (bytes[i] as char).is_ascii_whitespace() {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    if i + 2 < bytes.len()
        && bytes[i] == b'0'
        && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X')
        && (bytes[i + 2] as char).is_ascii_hexdigit()
    {
        i += 2;
    }
    let mut value: u32 = 0;
    let mut any = false;
    let mut overflow = false;
    while i < bytes.len() {
        let digit = match bytes[i] {
            b'0'..=b'9' => (bytes[i] - b'0') as u32,
            b'a'..=b'f' => (bytes[i] - b'a') as u32 + 10,
            b'A'..=b'F' => (bytes[i] - b'A') as u32 + 10,
            _ => break,
        };
        any = true;
        if !overflow {
            match value.checked_mul(16).and_then(|v| v.checked_add(digit)) {
                Some(v) => value = v,
                None => overflow = true,
            }
        }
        i += 1;
    }
    if !any {
        return 0;
    }
    if overflow {
        value = u32::MAX;
    }
    if negative {
        value = 0u32.wrapping_sub(value);
    }
    value
}

pub fn read_colors<F: FnMut(&str, &str) -> Option<String>>(
    seams: &ColorReadSeams,
    mut read: F,
) -> ColorReadOut {
    let mut out = ColorReadOut {
        red: [0; 28],
        green: [0; 28],
        blue: [0; 28],
        path: seams.base.to_string(),
        dir_created: None,
    };
    if seams.config_byte != 0 {
        if let Some(directory) = seams.dir {
            out.path.push_str(seams.mid);
            out.path.push_str(directory);
            out.path.push_str(seams.dir_suffix);
            out.dir_created = Some(out.path.clone());
        }
    }
    out.path.push_str(seams.file_suffix);
    for i in 0..28usize {
        if let Some(text) = read(seams.keys[i], &out.path) {
            let value = parse_hex_u32(&text);
            out.red[i] = (value >> 16) as u8;
            out.green[i] = (value >> 8) as u8;
            out.blue[i] = value as u8;
        }
    }
    out
}
