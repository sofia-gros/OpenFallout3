//! Fifth group of the 004a0000 block: string bodies, the chunk-name
//! load, the value-assign body, and the blend variant.

use crate::wv_f4a_g2::{blend_value_kind, BlendSource, BlendValue};

/// A game string: optional text plus stored length fields. A stored
/// length of 0xffff means the length is taken from the text itself.
pub struct GameString {
    pub text: Option<String>,
    pub stored_len: u16,
    pub capacity: u16,
}

impl GameString {
    pub fn length(&self) -> u32 {
        if self.stored_len == 0xffff {
            self.text.as_ref().map(|t| t.len() as u32).unwrap_or(0)
        } else {
            self.stored_len as u32
        }
    }
}

/// 0x004a0290: prepares, then when the string length is non-zero,
/// writes the string as a chunk with tag 0x504d4452 and size
/// length + 1 (a memory-barrier instruction sits between the length
/// test and the write in the original; it has no data effect).
pub fn write_string_chunk(s: &GameString, events: &mut Vec<(&'static str, u32)>) {
    events.push(("prepare", 0));
    let len = s.length();
    if len != 0 {
        events.push(("write_chunk", len + 1));
    }
}

/// 0x004a0300: loads the map name from the file chunk: the file must
/// exist and its chunk id must be 0x504d4452; the chunk data (read
/// through the seam with size argument 0, as in the original) becomes
/// the map name through the string-set seam with capacity 0.
pub fn load_map_name(
    file: Option<(u32, &str)>,
    name: &mut GameString,
    events: &mut Vec<&'static str>,
) -> bool {
    let (chunk_id, data) = match file {
        None => return false,
        Some(v) => v,
    };
    if chunk_id != 0x504d_4452 {
        return false;
    }
    events.push("read_chunk_data");
    name.text = Some(data.to_string());
    events.push("set_name");
    true
}

/// 0x004a0390: assigns a value through the inner object. The find seam
/// runs only for a non-zero value with a present inner pointer; the
/// fallback result is 1 for a zero value and -1 otherwise; a non-zero
/// result assigns (value, 0) through the inner seam and returns true.
pub fn assign_value(
    inner_present: bool,
    value: i32,
    find: &dyn Fn(i32) -> i32,
    events: &mut Vec<i32>,
) -> bool {
    let result;
    if value != 0 {
        if inner_present {
            result = find(value);
            if result != 0 {
                events.push(value);
                return true;
            }
            return false;
        }
    } else if !inner_present {
        return false;
    }
    result = if value == 0 { 1 } else { -1 };
    if result != 0 {
        events.push(value);
        return true;
    }
    false
}

/// 0x004a03e0: construction sets the name string to the default
/// region name through the string-set seam (length argument 0).
pub fn construct_region_name(events: &mut Vec<&'static str>) -> GameString {
    events.push("set_name");
    GameString {
        text: Some("Default Region Name".to_string()),
        stored_len: 0,
        capacity: 0,
    }
}

/// Case-insensitive ASCII comparison, mirroring the C library compare
/// the original uses: both absent -> 0, text only -> -1, data only -> 1.
pub fn compare_name(data: &Option<String>, text: Option<&str>) -> i32 {
    match (data, text) {
        (Some(d), Some(t)) => {
            let a = d.to_ascii_lowercase();
            let b = t.to_ascii_lowercase();
            if a < b {
                -1
            } else if a > b {
                1
            } else {
                0
            }
        }
        (None, None) => 0,
        (None, Some(_)) => -1,
        (Some(_), None) => 1,
    }
}

/// 0x004a0450: the copy construction assigns the source's name through
/// the name-assignment rule: the text is set only when the comparison
/// against the current (empty) name is non-zero.
pub fn copy_name_from(source_name: Option<&str>, events: &mut Vec<&'static str>) -> GameString {
    let mut name = GameString { text: None, stored_len: 0, capacity: 0 };
    if compare_name(&name.text, source_name) != 0 {
        name.text = source_name.map(|s| s.to_string());
        events.push("set_name");
    }
    name
}

/// 0x004a0670: obtains the product through the factory seam, sets its
/// value with mode 2, and returns the product token.
pub fn make_product(value: u32, product: u64, events: &mut Vec<(u32, u32)>) -> u64 {
    events.push((value, 2));
    product
}

/// 0x004a0690: the blend body with required kind 7 (see g2).
pub fn blend_value_7(
    this: &mut BlendValue,
    source: Option<&BlendSource>,
    enable: i32,
    scale: f64,
    reshape: &dyn Fn(f32) -> f32,
) {
    blend_value_kind(this, source, enable, scale, reshape, 7);
}
