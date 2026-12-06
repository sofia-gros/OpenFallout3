//! Small field-access and flag functions of the 004a0000 block.
//! Records are modelled as word/byte slices or small structs carrying the
//! exact fields the canon body touches, in canon offset order.

/// 0x004add30: returns bit 30 of the flags word at offset 0x84.
pub fn flag_bit30(flags: u32) -> u8 {
    ((flags >> 30) & 1) as u8
}

/// 0x004ae450: returns whether bit 1 of the byte at offset 0x64 is set.
pub fn flag_byte64_bit1(byte: u8) -> bool {
    (byte & 2) != 0
}

/// 0x004ae480: returns whether bit 2 of the byte at offset 0x64 is set.
pub fn flag_byte64_bit2(byte: u8) -> bool {
    (byte & 4) != 0
}

/// 0x004b3a80: returns 1 when bit 28 of the word at offset 0x08 is set.
pub fn flag_word08_bit28(word: u32) -> i32 {
    ((word & 0x1000_0000) != 0) as i32
}

/// 0x004b3a90: returns 1 when bit 13 of the word at offset 0x08 is set.
pub fn flag_word08_bit13(word: u32) -> i32 {
    ((word & 0x2000) != 0) as i32
}

/// 0x004b7c20: flag is bit 2 of the byte at offset 0x84.
pub fn flag_byte84_bit2(byte: u8) -> bool {
    (byte >> 2) & 1 != 0
}

/// 0x004b7c30: flag is bit 3 of the byte at offset 0x84.
pub fn flag_byte84_bit3(byte: u8) -> bool {
    (byte >> 3) & 1 != 0
}

/// 0x004b7c60: flag is bit 4 of the byte at offset 0x84.
pub fn flag_byte84_bit4(byte: u8) -> bool {
    (byte >> 4) & 1 != 0
}

/// 0x004b7c40: sets or clears bit 3 (mask 8) of the byte at offset 0x84.
pub fn set_byte84_bit3(byte: &mut u8, enable: bool) {
    if enable {
        *byte |= 8;
    } else {
        *byte &= !8;
    }
}

/// 0x004bfea0: zeroes the 0x2c payload bytes starting at offset 0x18.
pub struct PayloadBlock {
    pub payload: [u8; 0x2c],
}

pub fn clear_payload(block: &mut PayloadBlock) {
    block.payload = [0; 0x2c];
}

/// A text sink seam: receives (text, length) pairs in call order.
#[derive(Default)]
pub struct TextSink {
    pub assigned: Vec<(String, u32)>,
}

/// 0x004a0370: assigns the source text to the output with length 0
/// (the canon body passes the literal 0, not the text length).
pub fn assign_text(output: &mut TextSink, text: &str) {
    output.assigned.push((text.to_string(), 0));
}

/// Seam log for global-object lifetime events.
#[derive(Default)]
pub struct GlobalEvents {
    pub destroyed: Vec<&'static str>,
}

/// 0x004a7e10: destroys the global object (a single destructor call).
pub fn destroy_global_object(events: &mut GlobalEvents) {
    events.destroyed.push("global_object");
}
