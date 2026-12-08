//! Field-level operations drafted from canon bodies (bundle B140).
//! Unidentified callees and globals are named seams (closure arguments).

/// VA 006e2820: six fields assigned 0 in order.
pub struct SixFields { pub a: i32, pub b: i32, pub c: i32, pub d: i32, pub e: i32, pub f: i32 }
pub fn reset_six(o: &mut SixFields) { o.a = 0; o.b = 0; o.c = 0; o.d = 0; o.e = 0; o.f = 0; }

/// VA 006e0650: first=a, second=b, third=c (head field untouched).
pub struct ThreeValues { pub head: u32, pub first: u32, pub second: u32, pub third: u32 }
pub fn set_three(o: &mut ThreeValues, a: u32, b: u32, c: u32) { o.first = a; o.second = b; o.third = c; }

/// VA 006e0520: difference = total - amount; only if nonzero, pass it to the seam.
pub fn apply_difference(total: i32, amount: i32, sink: &dyn Fn(i32)) {
    let difference = total - amount;
    if difference != 0 { sink(difference); }
}

/// VA 006e0500: forward (a, field_at_0x20) to the sibling method seam.
pub fn forward_pair(a: i32, field20: i32, sink: &dyn Fn(i32, i32)) { sink(a, field20); }

/// VA 006e0540: if not cached and flag bit 1 is set, fill cache from source seam; return cache.
pub struct LazyCache { pub source: u32, pub cached: Option<u32>, pub flags: u32 }
pub fn lazy_get(o: &mut LazyCache, load: &dyn Fn() -> u32) -> Option<u32> {
    if o.cached.is_none() && ((o.flags >> 1) & 1) != 0 { o.cached = Some(load()); }
    o.cached
}

/// VA 006f0a00: index=(y<<4)+x; word=index>>5; bit=index-(word<<5); test words[word] bit.
pub fn bit_test(words: &[u32], x: u32, y: u32) -> bool {
    let index = (y << 4) + x;
    let word = index >> 5;
    let bit = index - (word << 5);
    (words[word as usize] & (1u32 << bit)) != 0
}

/// VA 006e2b60: value = source value or 1.0 when absent; return (unsigned)value % 7.
pub fn scaled_mod_seven(source_value: Option<f32>) -> u32 {
    let value = source_value.unwrap_or(1.0);
    (value as u32) % 7
}

/// VA 006f43c0: return active && count > 0. The count field is unsigned in
/// the original (binary: `cmpl $0` + `jbe`, an unsigned above-zero test), so
/// values with the high bit set are positive here, not negative.
pub fn active_and_positive(active: bool, count: u32) -> bool { active && count > 0 }

/// VA 006f48c0: five flag fields all assigned the same value, in order.
pub struct FiveFlags { pub a: u8, pub b: u8, pub c: u8, pub d: u8, pub e: u8 }
pub fn set_five_flags(o: &mut FiveFlags, value: u8) { o.a = value; o.b = value; o.c = value; o.d = value; o.e = value; }

/// VA 006f4950: copy quaternion components x, y, z, w in order.
#[derive(Clone, Copy)]
pub struct Quat { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
pub fn copy_quat(dst: &mut Quat, value: &Quat) { dst.x = value.x; dst.y = value.y; dst.z = value.z; dst.w = value.w; }

/// VA 006f7670: out.x=0, out.y=0, out.z=stored value.
#[derive(Clone, Copy)]
pub struct Point3 { pub x: f32, pub y: f32, pub z: f32 }
pub fn write_point_z(out: &mut Point3, value: f32) { out.x = 0.0; out.y = 0.0; out.z = value; }

/// VA 006f9960: value=input; time = the float constant 5.0 stored at +0x148
/// (binary: `flds` of the .rdata float at file offset 0xb5c4f0, bytes
/// 00 00 a0 40 = 5.0f, then `fstps` to +0x148). It is not a clock input.
pub struct Stamp { pub value: i32, pub time: f32 }
pub fn stamp_input(o: &mut Stamp, input: i32) { o.value = input; o.time = STAMP_TIME; }

/// VA 006f3760: if pending>0 and started<=0, started = tick seam.
pub struct Timer { pub pending: i32, pub started: i32 }
pub fn start_timer(o: &mut Timer, tick: &dyn Fn() -> i32) {
    if o.pending > 0 && o.started <= 0 { o.started = tick(); }
}

/// VA 006e4ef0: if the source slot holds a value, copy it into the destination slot.
pub struct OptPair { pub dst: Option<u32>, pub src: Option<u32> }
pub fn copy_if_present(o: &mut OptPair) { if o.src.is_some() { o.dst = o.src; } }

/// VA 006e2a40: if data present return (char)data value, else 7.
pub fn value_or_default(data_value: Option<i32>) -> i32 {
    match data_value { Some(v) => v as i8 as i32, None => 7 }
}

/// VA 006e2a90: (float)(input value as double, or global constant as double when absent).
pub fn float_source_or_global(input_value: Option<f32>, global_value: f32) -> f32 {
    match input_value { Some(v) => (v as f64) as f32, None => (global_value as f64) as f32 }
}

/// VA 006e13e0: return size seam + 9.
pub fn size_plus_nine(size: &dyn Fn() -> u32) -> u32 { size() + 9 }

/// VA 006e0a80: total=length+1; total += encode seam(total, &mut encoded);
/// then ensure seam(encoded); then write seam(total, encoded, mode=1).
pub fn stream_value_write(length: u32, encode: &dyn Fn(u32, &mut u32) -> u32,
    ensure: &mut dyn FnMut(u32), write: &mut dyn FnMut(u32, u32, i32)) {
    let mut encoded: u32 = 0;
    let mut total = length + 1;
    total += encode(total, &mut encoded);
    ensure(encoded);
    write(total, encoded, 1);
}

/// VA 006f0580: write the 8-word record (0x20 bytes) through the global writer seam.
pub fn write_record(record: &[u32; 8], writer: &dyn Fn(&[u32; 8], usize)) { writer(record, core::mem::size_of::<[u32; 8]>()); }

/// VA 006f05a0: write the member block with explicit size 0x20 through the writer seam.
pub fn write_member32(member: &[u8; 32], writer: &dyn Fn(&[u8; 32], usize)) { writer(member, 0x20); }

/// VA 006f05c0: stream seam(data, 0x20, 0).
pub fn stream_data(data: &[u8; 32], stream: &dyn Fn(&[u8; 32], usize, i32)) { stream(data, 0x20, 0); }

/// VA 006f05e0: reader seam(&mut field, 32).
pub fn read_into(field: &mut [u8; 32], reader: &dyn Fn(&mut [u8; 32], usize)) { reader(field, 32); }

/// VA 006e17a0: decode key into a 3-byte color via seam, then write seam(bytes, 3, position, false).
pub fn color_write(key: u32, position: u32, decode: &dyn Fn(u32) -> [u8; 3],
    write: &dyn Fn(&[u8; 3], usize, u32, bool)) {
    let color = decode(key);
    write(&color, 3, position, false);
}

/// VA 006f5640: stamp field = clock seam result.
pub fn stamp_from_clock(stamp: &mut u32, clock: &dyn Fn() -> u32) { *stamp = clock(); }

pub const STAMP_TIME: f32 = 5.0;