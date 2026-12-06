//! Core state, readers and deflate bit helpers (B119).

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }

/// VA 00ba10b0
pub fn vec3_zero(v: &mut Vec3) { v.x = 0.0; v.y = 0.0; v.z = 0.0; }
/// VA 00ba11a0: b = a + (b - a) * t, returns new b
pub fn lerp(mut b: f32, a: f32, t: f32) -> f32 { b = a + (b - a) * t; b }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State1200 { pub f10: i32, pub f14: i32, pub f18: i32, pub f24: i32, pub f28: i32, pub f2c: i32, pub f30: i32, pub f1c: i32, pub f20: i32, pub f34: i32, pub f38: i32 }
/// VA 00ba1200 (assignment order as in trace)
pub fn state1200_zero(s: &mut State1200) {
    s.f10 = 0; s.f14 = 0; s.f18 = 0; s.f24 = 0; s.f28 = 0; s.f2c = 0; s.f30 = 0; s.f1c = 0; s.f20 = 0; s.f34 = 0; s.f38 = 0;
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block1230 { pub f: [i32; 7] }
/// VA 00ba1230
pub fn block1230_zero(b: &mut Block1230) { for i in 0..7 { b.f[i] = 0; } }
/// VA 00ba1290: empty destructor body
pub fn empty_dtor_1290() {}
/// VA 00bbec80: empty destructor body
pub fn empty_dtor_ec80() {}
/// VA 00ba9c20: empty constructor body
pub fn empty_ctor_9c20() {}
/// VA 00ba12f0
pub fn deref_or_zero(p: Option<&i32>) -> i32 { let mut result = 0; if let Some(p) = p { result = *p; } result }
/// VA 00ba1370
pub fn set_flag_1370(target: Option<&mut u8>, flag: u8) { if let Some(t) = target { *t = flag; } }
/// VA 00ba1380
pub fn set_value_1380(imp: Option<&mut f32>, value: f32) { if let Some(i) = imp { *i = value; } }
/// VA 00ba13a0: target->Value() = value, modelled as a mutable slot
pub fn set_value_13a0(target: Option<&mut f32>, value: f32) { if let Some(t) = target { *t = value; } }
/// VA 00ba13c0: impl -> sub (offset 0x5c) -> float (offset 0x18)
pub fn nested_float_13c0(sub_value: Option<Option<f32>>) -> f32 {
    if let Some(sub) = sub_value { if let Some(v) = sub { return v; } }
    0.0
}
/// VA 00ba13e0: this -> p (0x00) -> q (0x5c) -> float (0x1c); same shape, distinct offset modelled by caller data
pub fn nested_float_13e0(sub_value: Option<Option<f32>>) -> f32 {
    if let Some(sub) = sub_value { if let Some(v) = sub { return v; } }
    0.0
}
/// VA 00ba1400 / 00ba1420: guarded float slot assignment
pub fn set_slot_1400(imp: Option<&mut f32>, v: f32) { if let Some(i) = imp { *i = v; } }
pub fn set_slot_1420(imp: Option<&mut f32>, v: f32) { if let Some(i) = imp { *i = v; } }
/// VA 00ba1440
pub fn branch_float_1440(unk34: Option<f32>, unk00_f14: f32) -> f32 {
    if let Some(v) = unk34 { v } else { unk00_f14 }
}
/// VA 00ba1470: forward call through seam
pub fn forward_1470<F: FnMut(f32, f32)>(imp: &mut F, a: f32, b: f32) { imp(a, b); }
/// VA 00ba1490 (HELD, trivial getter included): node->unk70
pub fn held_getter_1490(node_unk70: i16) -> i16 { node_unk70 }
/// VA 00ba14a0 (HELD, trivial getter included): slot at offset 0xc0
pub fn held_getter_14a0(slot_c0: u16) -> u16 { slot_c0 }
/// VA 00bb45c0 (HELD ACC-LOADRET, trivial getter included)
pub fn held_getter_45c0(m: u8) -> u8 { m }
/// VA 00ba14b0: guarded call through seam
pub fn guarded_call_14b0<F: FnMut()>(other: Option<&mut F>) { if let Some(o) = other { o(); } }
/// VA 00ba1a50
pub fn triangle_count(indices_len: usize) -> usize { indices_len / 3 }
/// VA 00ba1940
pub fn list_size(len: usize) -> usize { len }
/// VA 00ba1960
pub fn ptr_diff_1960(first: Option<usize>, last: usize) -> i32 {
    match first { None => 0, Some(f) => (last as isize - f as isize) as i32 }
}
/// VA 00ba1a80
pub struct Reader1a80 { pub data: Vec<u8>, pub position: usize }
pub fn reader_next_nonzero(r: &mut Reader1a80) -> bool { let i = r.position; r.position += 1; r.data[i] != 0 }
/// VA 00ba1ab0
pub fn reader_at_end(offset: usize, data_len: usize) -> bool { offset >= data_len }
/// VA 00ba1f20
pub fn level_index<F: FnMut() -> f32>(mut level: f32, get_level: &mut F, count: i32) -> i16 {
    let mut index: i16 = 0;
    if level == -1.0 { level = get_level(); }
    let size = count;
    index = ((1.0 - level) * size as f32) as i16;
    if index as i32 == size { index -= 1; }
    index
}
/// VA 00ba29a0
pub fn list_size_at(lists: &[Vec<u8>], index: i16) -> u32 {
    if index > -1 { return lists[index as usize].len() as u32; }
    0
}
/// VA 00ba2a00
pub fn table_entry_first<'a>(table: &'a [Vec<u8>], count20: i16, index: u16) -> Option<&'a u8> {
    let i = index as i16;
    if i >= 0 && i < count20 && !table[i as usize].is_empty() { return Some(&table[i as usize][0]); }
    None
}
/// VA 00baecf0 (no bounds check in trace beyond empty check)
pub fn list_first_ecf0(lists: &[Vec<i32>], index: u16) -> Option<&i32> {
    if !lists[index as usize].is_empty() { return Some(&lists[index as usize][0]); }
    None
}
/// VA 00baee70
pub fn vertex_offset(vertices_len_base: usize, index: i32) -> usize { vertices_len_base + index as usize * 3 }
/// VA 00baeea0
pub fn paired_item_index<F: FnMut()>(items_len: usize, index: u32, on_error: &mut F) -> usize {
    let position = (index + index) as usize;
    if position >= items_len { on_error(); }
    position
}
/// VA 00baf1d0
pub struct ObjF1d0 { pub index: u16, pub count: u32, pub slots: Vec<u32> }
pub fn set_slot_f1d0(o: &mut ObjF1d0, v: u16) { o.index = v; o.count = 0; o.slots[v as usize] = 0; }
/// VA 00ba92a0
pub struct ByteReader { pub buf: Vec<u8>, pub pos: usize, pub offset: usize, pub data: Vec<u8> }
pub fn read_float_92a0(r: &mut ByteReader) -> f32 {
    let c = &r.buf[r.pos]; let _ = c; let bytes = [r.buf[r.pos], r.buf[r.pos + 1], r.buf[r.pos + 2], r.buf[r.pos + 3]];
    r.pos += 4; f32::from_le_bytes(bytes)
}
/// VA 00ba92d0
pub fn read_u32_92d0(r: &mut ByteReader) -> u32 {
    let index = r.offset; let cur = index; r.offset += 4;
    u32::from_le_bytes([r.data[cur], r.data[cur + 1], r.data[cur + 2], r.data[cur + 3]])
}
/// VA 00ba9300: offset advances by 8, value read at original offset
pub fn read_u32_9300(r: &mut ByteReader) -> u32 {
    let index = r.offset; let cur = index; r.offset += 8;
    u32::from_le_bytes([r.data[cur], r.data[cur + 1], r.data[cur + 2], r.data[cur + 3]])
}
/// VA 00ba9380: no advance
pub fn read_i32_9380(r: &ByteReader) -> i32 {
    i32::from_le_bytes([r.data[r.offset], r.data[r.offset + 1], r.data[r.offset + 2], r.data[r.offset + 3]])
}
/// VA 00ba9330
pub fn read_vec3_9330<F: FnMut() -> f32>(read_float: &mut F) -> Vec3 {
    let mut v = Vec3::default();
    v.x = 0.0; v.y = 0.0; v.z = 0.0;
    let mut comps = [0.0f32; 3];
    for i in 0..3 { comps[i] = read_float(); }
    v.x = comps[0]; v.y = comps[1]; v.z = comps[2]; v
}
/// VA 00ba9460
pub fn read_text_9460<FI: FnMut() -> i32, FC: FnMut() -> u8>(read_int: &mut FI, read_char: &mut FC) -> Vec<u8> {
    let mut result = Vec::new();
    let count = read_int();
    for _ in 0..count { let ch = read_char(); result.push(ch); }
    result
}
/// VA 00bab1a0: new Object(read_text) modelled as constructing from the text value
pub fn make_object_bab1a0(text: Vec<u8>) -> Vec<u8> { text }
/// VA 00ba0640
pub fn detect_data_type(freq: &[u32; 256]) -> u8 {
    let mut n = 0usize; let mut ascii_freq: u32 = 0; let mut bin_freq: u32 = 0;
    while n < 7 { bin_freq = bin_freq.wrapping_add(freq[n]); n += 1; }
    while n < 128 { ascii_freq = ascii_freq.wrapping_add(freq[n]); n += 1; }
    while n < 256 { bin_freq = bin_freq.wrapping_add(freq[n]); n += 1; }
    if bin_freq > (ascii_freq >> 2) { 0 } else { 1 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeflateBits { pub pending: Vec<u8>, pub bi_buf: u32, pub bi_valid: i32, pub last_eob_len: u32 }
/// VA 00ba06d0
pub fn flush_bits_06d0(s: &mut DeflateBits) {
    if s.bi_valid == 16 {
        s.pending.push((s.bi_buf & 0xff) as u8);
        s.pending.push(((s.bi_buf as u16) >> 8) as u8);
        s.bi_buf = 0; s.bi_valid = 0;
    } else if s.bi_valid >= 8 {
        s.pending.push(s.bi_buf as u8);
        s.bi_buf >>= 8; s.bi_valid -= 8;
    }
}
/// VA 00ba0750
pub fn flush_bits_0750(s: &mut DeflateBits) {
    if s.bi_valid > 8 {
        s.pending.push((s.bi_buf & 0xff) as u8);
        s.pending.push(((s.bi_buf as u16) >> 8) as u8);
    } else if s.bi_valid > 0 {
        s.pending.push(s.bi_buf as u8);
    }
    if s.bi_valid > 0 || s.bi_valid > 8 { /* assignments below follow trace tail */ }
    // Trace tail assignments (bi_buf=0, bi_valid=0) are reached after either branch;
    // for bi_valid==0 the values are already zero.
    s.bi_buf = 0; s.bi_valid = 0;
}
/// VA 00ba07d0
pub fn stored_block_07d0(s: &mut DeflateBits, buf: &[u8], header: i32) {
    flush_bits_0750(s);
    s.last_eob_len = 8;
    let mut len = buf.len() as u32;
    if header != 0 {
        s.pending.push(((len as u16) & 0xff) as u8);
        s.pending.push(((len as u16) >> 8) as u8);
        s.pending.push((( !len as u16) & 0xff) as u8);
        s.pending.push((( !len as u16) >> 8) as u8);
    }
    let mut i = 0usize;
    while { let old = len; len = len.wrapping_sub(1); old != 0 } {
        s.pending.push(buf[i]); i += 1;
    }
}
/// VA 00ba08d0: bi_reverse supplied as seam
pub struct CtData { pub code: u16, pub len: u16 }
pub fn gen_codes_08d0<F: FnMut(u16, u16) -> u16>(tree: &mut [CtData], max_code: usize, bl_count: &[u16; 16], bi_reverse: &mut F) {
    let mut next_code = [0u16; 16];
    let mut code: u16 = 0;
    for bits in 1..=15usize { code = code.wrapping_add(bl_count[bits - 1]) << 1; next_code[bits] = code; }
    for n in 0..=max_code {
        let len = tree[n].len;
        if len == 0 { continue; }
        tree[n].code = bi_reverse(next_code[len as usize], len);
        next_code[len as usize] = next_code[len as usize].wrapping_add(1);
    }
}
