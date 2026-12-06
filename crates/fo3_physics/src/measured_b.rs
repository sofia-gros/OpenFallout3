// Module B: factories, stream read, casts and dispatch helpers.
use crate::measured_a::Vec4;

// --- 0x00950af0: optionally scale the produced vertex/plane sets, then base.
pub fn scale_then_base(scale: f32, has_result: bool,
    scale_vertices: &mut dyn FnMut(f32), scale_planes: &mut dyn FnMut(f32), base: &mut dyn FnMut()) {
    if has_result && scale != 1.0 { scale_vertices(scale); scale_planes(scale); }
    base();
}
// --- 0x00951a30: copy source field into obtained data, then base.
pub fn copy_data_field(has_data: bool, source_field: Option<i32>, data_field: &mut i32, base: &mut dyn FnMut()) {
    if has_data { *data_field = source_field.unwrap_or(0); }
    base();
}
// --- 0x0094d0e0: read two vec4s, optional byteswap, copy to destination.
pub struct ReadDest { pub first: [u32;4], pub second: [u32;4] }
pub fn read_two_vec4(record: Option<([u32;4],[u32;4])>, endian: u8,
    prepare: &mut dyn FnMut(), read: &mut dyn FnMut(&mut [u32;4]) -> usize) -> (ReadDest, usize) {
    let mut rec = record.unwrap_or(([0;4],[0;4]));
    if record.is_none() { prepare(); }
    let mut pos = 0usize;
    pos += read(&mut rec.0);
    pos += read(&mut rec.1);
    if endian != 1 {
        for w in rec.0.iter_mut().chain(rec.1.iter_mut()) { *w = w.swap_bytes(); }
    }
    (ReadDest { first: rec.0, second: rec.1 }, pos)
}
// --- 0x00945ea0: base copy, then field block copy when source present.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct CopySrc { pub f30: i32, pub f34: i32, pub f38: i32, pub f3c: i32, pub f40: i32, pub f44: i32, pub f48: i32, pub f4c: i32, pub f50: i32, pub f54: i32, pub f58: i32, pub f5c: i32, pub f5d: bool }
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct CopyDst { pub f10: i32, pub f14: i32, pub f18: i32, pub f1c: i32, pub f20: i32, pub f24: i32, pub f28: i32, pub f2c: i32, pub f30: i32, pub f34: i32, pub f38: i32, pub f3c: i32, pub f3d: bool }
pub fn copy_block(src: Option<&CopySrc>, dst: &mut CopyDst, base: &mut dyn FnMut(&mut CopyDst)) {
    base(dst);
    if let Some(s) = src {
        dst.f30 = s.f50; dst.f34 = s.f54; dst.f38 = s.f58;
        dst.f10 = s.f30; dst.f14 = s.f34; dst.f18 = s.f38; dst.f1c = s.f3c;
        dst.f20 = s.f40; dst.f24 = s.f44; dst.f28 = s.f48; dst.f2c = s.f4c;
        dst.f3c = s.f5c; dst.f3d = s.f5d;
    }
}
// --- 0x00950300 / 0x0094e010 / 0x009517c0 / 0x0094f250: locked factory pattern.
pub fn locked_factory<T: Default>(arg: i32, lock: &mut dyn FnMut(bool), init: &mut dyn FnMut(&mut T, i32)) -> T {
    lock(true);
    let mut obj = T::default();
    init(&mut obj, arg);
    lock(false);
    obj
}
// --- 0x009524a0: resolve container entries, then base.
// subs[i] = entry i's sub-entry handle (None = entry or sub absent).
// resolve(sub) returns the resolved entry's sub-slot value, or None.
pub fn resolve_entries(entries: &mut [Option<usize>], subs: &[Option<usize>],
    skip: &mut dyn FnMut(usize) -> bool, resolve: &mut dyn FnMut(usize) -> Option<usize>, base: &mut dyn FnMut()) {
    for i in 0..entries.len() {
        let Some(sub) = subs[i] else { continue; };
        if skip(sub) { continue; }
        entries[i] = resolve(sub);
    }
    base();
}
// --- 0x0095bbe0: capsule-style cast sweep.
pub type V3 = [f32;3];
fn add_mul(a: V3, b: V3, s: f32) -> V3 { [a[0]+b[0]*s, a[1]+b[1]*s, a[2]+b[2]*s] }
fn sub(a: V3, b: V3) -> V3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: V3, b: V3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub struct CastHit { pub hit: bool, pub fraction: f32, pub normal: V3 }
pub fn sweep_cast(radius: f32, depth: f32, direction: V3, from: V3, to: V3,
    cast: &mut dyn FnMut(V3, V3) -> CastHit) -> Option<(V3, V3)> {
    let extent = radius + depth;
    let from_pos = add_mul(from, direction, radius);
    let from_neg = add_mul(from, direction, -depth);
    let first = cast(from_pos, from_neg);
    let mut second = CastHit { hit: false, fraction: f32::from_bits(0x7f7fffff), normal: [0.0;3] };
    // Canon firstFraction/secondFraction initialise from an unidentified global; seam: caller presets via cast result fraction for first, and f32::MAX-like sentinel above for second (recorded in MAPPING).
    let delta_abs = { let d = sub(to, from); [d[0].abs(), d[1].abs(), d[2].abs()] };
    let le_mask = (if delta_abs[0] <= 0.001 {1} else {0}) | (if delta_abs[1] <= 0.001 {2} else {0}) | (if delta_abs[2] <= 0.001 {4} else {0});
    if le_mask & 14 != 14 {
        let to_neg = add_mul(to, direction, -depth);
        let to_pos = add_mul(to, direction, radius);
        let s = cast(to_pos, to_neg);
        if s.hit {
            let d = dot(direction, s.normal);
            if d > 0.0 {
                let segment = sub(to_neg, to_pos);
                let intersection = add_mul(to_pos, segment, s.fraction);
                let start_pos = add_mul(from, direction, radius);
                let plane = -dot(intersection, s.normal);
                let numerator = -(dot(start_pos, s.normal) + plane);
                let denominator = -extent * d;
                second = CastHit { hit: true, fraction: numerator / denominator, normal: s.normal };
            }
        }
    }
    if !first.hit && !second.hit { return None; }
    let (fraction, normal) = if first.hit && !(first.fraction > second.fraction) { (first.fraction, first.normal) } else { (second.fraction, second.normal) };
    let scaled = fraction * extent - radius;
    Some((add_mul(from, direction, -scaled), normal))
}
// --- 0x00950fe0: base, then copy child vectors with capacity growth.
pub fn copy_child_vectors(child: Option<&Vec<Vec4>>, out_capacity_flags: &mut i32, out: &mut Vec<Vec4>,
    base: &mut dyn FnMut(), child_fill: &mut dyn FnMut(), realloc: &mut dyn FnMut(i32)) {
    base();
    if let Some(src) = child {
        child_fill();
        let raw = *out_capacity_flags;
        let capacity = raw & 0x3fff_ffff;
        if capacity < src.len() as i32 {
            if raw & (1 << 31) == 0 { realloc(capacity * 16); }
            realloc(src.len() as i32 * 16);
            *out_capacity_flags = (*out_capacity_flags & 0x4000_0000) | src.len() as i32;
        }
        out.clear(); out.extend_from_slice(src);
    }
}
// --- 0x00947f00: link update branch by source kind.
pub fn link_update(kind: i32, has_link: bool, get_src: &mut dyn FnMut() -> bool,
    build_info: &mut dyn FnMut(), apply_info: &mut dyn FnMut(), cleanup: &mut dyn FnMut(),
    alt: &mut dyn FnMut(), detach: &mut dyn FnMut()) {
    if kind < 6 {
        if has_link {
            if get_src() { build_info(); apply_info(); }
            cleanup();
        }
    } else { alt(); detach(); let _ = get_src(); let _ = get_src(); }
}
// --- 0x00944650: collision agent creation dispatch.
pub struct CollInfo { pub motion_a: i32, pub motion_b: i32, pub island_a: usize, pub island_b: usize, pub flag_a: u16, pub flag_b: u16, pub quality_a: usize, pub quality_b: usize }
pub fn collision_dispatch(info: &CollInfo, pair: &mut (usize, usize),
    add_pair: &mut dyn FnMut(usize, usize), prepare: &mut dyn FnMut(&mut (usize, usize)) -> bool,
    create_agent: &mut dyn FnMut(usize, usize), register: &mut dyn FnMut(usize, usize, usize)) -> usize {
    if info.motion_a != 7 && info.motion_b != 7 && info.island_a != info.island_b { add_pair(info.island_a, info.island_b); }
    let island = if info.flag_a == 0xffff && info.flag_b != 0xffff { info.island_b } else { info.island_a };
    if prepare(pair) { std::mem::swap(&mut pair.0, &mut pair.1); }
    create_agent(pair.0, pair.1);
    register(island, pair.0, pair.1);
    island
}
// --- 0x00951d50: build a node from the body transform (or a default global transform).
pub const SCALE_951: f64 = 6.999040126800537;
pub fn node_translation(components: &[f64; 15]) -> [f64;3] {
    [components[12] * SCALE_951, components[13] * SCALE_951, components[14] * SCALE_951]
}
pub fn build_node(has_body: bool, body_components: &[f64;15], default_components: &[f64;15],
    convert: &mut dyn FnMut(&[f64;15]) -> [f64;3], attach: &mut dyn FnMut([f64;3]), notify: &mut dyn FnMut([f64;3])) -> [f64;3] {
    let source = if has_body { body_components } else { default_components };
    let mut translation = convert(source);
    translation = node_translation(source);
    attach(translation);
    notify(translation);
    translation
}
// --- 0x00951900: stream fixup of four trailing words.
pub fn stream_fixup(flag: u8, block: Option<&mut [u32]>, base1: &mut dyn FnMut(), base2: &mut dyn FnMut(), finish: &mut dyn FnMut(&[u32])) {
    base1(); base2();
    if let Some(b) = block {
        if flag != 1 {
            for i in 12..=15 { b[i] = b[i].swap_bytes(); }
            finish(b);
        }
    }
}
// --- 0x0095ade0: profiled effect application.
pub fn profiled_effect(has_holder: bool, has_effect: bool,
    target_init: &mut dyn FnMut(), profile: &mut dyn FnMut(&str), add_effect: &mut dyn FnMut()) {
    if !has_holder { return; }
    target_init();
    profile("TtSetSurfVisc");
    if !has_effect { add_effect(); }
    profile("Et");
}
