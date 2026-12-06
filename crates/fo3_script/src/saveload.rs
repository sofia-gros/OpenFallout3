// Save/load buffer reader + variable-length encoder rows (canon
// f3blk_006e0000_o2.cpp). The debug-log callee (canon 0x006cd570,
// landed in wave A6) is a named seam recorded in `errors`.
// The triplet decode (canon 0x006d6cd0) is a named seam (closure).

pub struct Reader {
    pub data: Vec<u8>,
    pub position: usize,
    pub errors: Vec<&'static str>,
}
impl Reader {
    pub fn new(data: Vec<u8>) -> Self { Reader { data, position: 0, errors: Vec::new() } }
    fn check_spacer(&mut self) {
        if self.data[self.position] != 0x7c { self.errors.push("invalid_spacer"); }
        self.position += 1;
    }
}

// 0x006e0670
pub fn read_encoded_a(r: &mut Reader, decode: &dyn Fn([u8; 3]) -> i32) -> i32 {
    let t = [r.data[r.position], r.data[r.position + 1], r.data[r.position + 2]];
    r.position += 3;
    r.check_spacer();
    decode(t)
}

// 0x006e06d0
pub fn read_encoded_b(r: &mut Reader, decode: &dyn Fn([u8; 3]) -> i32) -> (i32, i32) {
    let t = [r.data[r.position], r.data[r.position + 1], r.data[r.position + 2]];
    r.position += 3;
    r.check_spacer();
    let decoded = decode(t);
    let flag = if (t[0] != 0 || t[1] != 0 || t[2] != 0) && decoded == 0 { 1 } else { 0 };
    (decoded, flag)
}

// 0x006e0750
pub fn read_block(r: &mut Reader, size: usize) -> Vec<u8> {
    let out = r.data[r.position..r.position + size].to_vec();
    r.position += size;
    r.check_spacer();
    out
}

// 0x006e0840: record = 4 u32, element size 4 bytes, little-endian
// (canon platform memory image). Canon assigns record.fourth = last
// in BOTH spacer branches (quirk preserved: the only effect of a bad
// spacer is the log call).
pub fn read_record(r: &mut Reader) -> [u32; 4] {
    let mut rec = [0u32; 4];
    for i in 0..4 {
        let p = r.position + i * 4;
        rec[i] = u32::from_le_bytes([r.data[p], r.data[p + 1], r.data[p + 2], r.data[p + 3]]);
    }
    r.position += 16;
    r.check_spacer();
    rec
}

// 0x006e18e0: variable-length value encoding written through the
// byte/word/dword writer seam (little-endian memory image).
#[derive(Clone, Debug, PartialEq)]
pub enum WriteEvent {
    Byte(u8),
    Word([u8; 2]),
    Dword([u8; 4]),
    Error(u32),
}
pub fn encode_value(value: u32, events: &mut Vec<WriteEvent>) {
    if value < 64 {
        events.push(WriteEvent::Byte((value << 2) as u8));
    } else if value < 16384 {
        events.push(WriteEvent::Word((((value << 2) | 1) as u16).to_le_bytes()));
    } else if value < 0x4000_0000 {
        events.push(WriteEvent::Dword((((value << 2) | 2) as u32).to_le_bytes()));
    } else {
        events.push(WriteEvent::Error(value));
    }
}
