//! Image-space modifier reset / apply, serializer, chunk loader (0x004c4f00 family).
use crate::reatk_b1_4c0000d::{push, Ev};

/// 0x004c4f00: reset the modifier. Header zeroed, flag byte 0, scale 1.0,
/// center (0.5, 0.5). For i in 0..21, j in 0..2: count=2, two scalar keys
/// with time from the time-table seam and value from the value-table seam
/// indexed by j, then the curve is set (count, 1). Then 14 named curves in
/// the body's exact order: two colour curves (keys coloured (1,1,1,0)) and
/// twelve scalar curves (value 0.0), each count=2 and set with flag 1.
/// `times`/`values` are the unidentified global tables (named seam).
pub fn reset_modifier(ev: &mut Ev, times: [f32; 2], values: [f32; 2]) {
    push(ev, "zero_header".into());
    push(ev, "scale:1".into());
    push(ev, "center:0.5:0.5".into());
    for i in 0..21 {
        for j in 0..2 {
            for k in 0..2 {
                push(ev, format!("grid_key:{i}:{j}:{k}:t={}:v={}", times[k], values[j]));
            }
            push(ev, format!("grid_curve:{i}:{j}:2:1"));
        }
    }
    // (name, is_colour) in body order: 6fc, 700 colour; then scalar curves.
    let order: [(&str, bool); 14] = [
        ("c6fc", true), ("c700", true), ("c6f4", false), ("c6f8", false),
        ("c704", false), ("c708", false), ("c70c", false), ("c710", false),
        ("c714", false), ("c718", false), ("c71c", false), ("c720", false),
        ("c724", false), ("c6cc_placeholder_never", false),
    ];
    // The body order after the two colour curves is: 6f4, 6f8, 704, 708,
    // 70c, 710, 714, 718, 71c, 720, 724 — eleven scalar curves (the 14th
    // slot above is unused; see the take(13) below matching 2 + 11).
    for (name, colour) in order.iter().take(13) {
        for k in 0..2 {
            if *colour {
                push(ev, format!("key:{name}:{k}:t={}:col=1,1,1,0", times[k]));
            } else {
                push(ev, format!("key:{name}:{k}:t={}:v=0", times[k]));
            }
        }
        push(ev, format!("curve:{name}:2:1"));
    }
}

/// 0x004c58b0: clear the 21x2 entry pointers in row order, then the 13
/// standalone pointers in body order, then call the tail seam.
pub fn clear_pointers(ev: &mut Ev, grid: &mut [[bool; 2]; 21], singles: &mut [bool; 13]) {
    for i in 0..21 { for j in 0..2 { grid[i][j] = false; } }
    for s in singles.iter_mut() { *s = false; }
    push(ev, "tail_call".into());
}

/// 0x004c7800: apply the effect. Time is normalised only when animated:
/// (global_now - input) / duration, else 0; clamped to [0, 1] in the
/// body's order (upper check first). 21x2 scalar pairs are sampled, then
/// routed: i<=13 -> group 1 slot i; (i-14)<=2 -> group 0 slot i-14;
/// (i-17)<=3 -> group 3 slot i-17 (unsigned comparisons). Two colours are
/// sampled, alpha scaled by strength and clamped. Eleven scalars are
/// sampled in body order; blur is scaled, clamped to 7.0 when above the
/// threshold seam value and to 0 below 0. The two source blocks follow
/// the body's three-way branch (source / flag-only / direct).
#[allow(clippy::too_many_arguments)]
pub fn apply_effect(ev: &mut Ev, animated: bool, now: f32, input: f32, duration: f32,
                    strength: f32, blur_limit: f32, use_src_a: bool, use_src_b: bool,
                    has_source: bool, mode_b: i32,
                    pair_sample: &dyn Fn(i32, i32, f32) -> f32,
                    colour_sample: &dyn Fn(i32, f32) -> [f32; 4],
                    scalar_sample: &dyn Fn(i32, f32) -> f32) {
    let mut time = if animated { (now - input) / duration } else { 0.0 };
    if time > 1.0 { time = 1.0; } else if time < 0.0 { time = 0.0; }
    for i in 0..21i32 {
        let mut vals = [0.0f32; 2];
        for j in 0..2i32 { vals[j as usize] = pair_sample(i, j, time); }
        if (i as u32) <= 13 { push(ev, format!("pair:1:{i}:{}:{}", vals[0], vals[1])); }
        if ((i - 14) as u32) <= 2 { push(ev, format!("pair:0:{}:{}:{}", i - 14, vals[0], vals[1])); }
        if ((i - 17) as u32) <= 3 { push(ev, format!("pair:3:{}:{}:{}", i - 17, vals[0], vals[1])); }
    }
    for (slot, name) in [(0, "colour_a"), (1, "colour_b")] {
        let mut c = colour_sample(slot, time);
        c[3] *= strength;
        if c[3] > 1.0 { c[3] = 1.0; } else if c[3] < 0.0 { c[3] = 0.0; }
        push(ev, format!("{name}:{}", c[3]));
    }
    let mut s = [0.0f32; 11];
    for (k, v) in s.iter_mut().enumerate() { *v = scalar_sample(k as i32, time); }
    let mut blur = s[0] * strength;
    if blur > blur_limit { blur = 7.0; } else if blur < 0.0 { blur = 0.0; }
    push(ev, format!("blur:{blur}"));
    push(ev, format!("other:{}", s[1] * strength));
    match (use_src_a, has_source) {
        (true, true) => push(ev, format!("five_ctx:{}:{}:{}:{}:{}", s[2] * strength, s[3], s[4], s[5], s[6])),
        (true, false) => push(ev, format!("five_direct_center:{}:{}:{}:{}:{}", s[2] * strength, s[3], s[4], s[5], s[6])),
        _ => push(ev, format!("five_direct_stored:{}:{}:{}:{}:{}", s[2] * strength, s[3], s[4], s[5], s[6])),
    }
    match (use_src_b, has_source) {
        (true, true) => push(ev, format!("mode_ctx:{}:{mode_b}:0", s[7] * strength)),
        (true, false) => push(ev, format!("mode_direct:{}:{mode_b}:0:0:1", s[7] * strength)),
        _ => push(ev, format!("mode_direct_stored:{}:{mode_b}:0:{}:{}", s[7] * strength, s[8], s[9])),
    }
    push(ev, format!("final:{}", s[10]));
}

/// 0x004c6700: serialise. Header chunk 0x4d414e44 (244 bytes) is written
/// between two conditional endian swaps; then the 13 data chunks in body
/// order with byte sizes count*8 (scalar) or count*20 (colour); then the
/// 21x2 grid chunks with tag ((col | 0x1110524) << 6) | row.
pub fn serialize_modifier(ev: &mut Ev, endian: bool, counts: [u32; 13], grid_counts: [[u32; 2]; 21]) {
    push(ev, "begin".into());
    push(ev, "prepare_curves".into());
    if endian { push(ev, "swap_header".into()); }
    push(ev, "write:4d414e44:244".into());
    if endian { push(ev, "swap_header".into()); }
    let tags: [u32; 13] = [0x4d414e42, 0x4d414e56, 0x4d414e54, 0x334d414e, 0x4d414e52,
        0x4d414e53, 0x4d414e55, 0x314d414e, 0x324d414e, 0x4d414e57, 0x4d414e58, 0x4d414e59, 0x344d414e];
    let mult: [u32; 13] = [8, 8, 20, 20, 8, 8, 8, 8, 8, 8, 8, 8, 8];
    for k in 0..13 { push(ev, format!("write:{:x}:{}", tags[k], counts[k] * mult[k])); }
    for row in 0..21u32 {
        for col in 0..2u32 {
            let tag = ((col | 0x1110524) << 6) | row;
            push(ev, format!("write:{tag:x}:{}", grid_counts[row as usize][col as usize] * 8));
        }
    }
    push(ev, "end".into());
}

/// 0x004c5ae0: image-space modifier chunk loader. Form type must be
/// 0x54, else false with no further calls. Then begin/end bookkeeping
/// wraps a chunk loop: editor-id and bounds chunks, the header chunk
/// (with conditional header swap), 13 key chunks (read keys, optional
/// per-word byte swap when endian, set curve with flag 1), and the
/// default grid range 0x44414900..=0x444149ff decoded as
/// row = tag & 0x3f, column = (tag & 0xc0) >> 6. The loop stops when the
/// stream seam reports no next chunk.
pub fn load_modifier(ev: &mut Ev, form_type: u8, endian: bool,
                     chunks: &[u32], counts: &[u32; 15], grid_counts: &[[u32; 2]; 64],
                     has_next: &dyn Fn(usize) -> bool) -> bool {
    if form_type != 0x54 { return false; }
    push(ev, "begin".into());
    push(ev, "end_bookkeeping_first".into());
    let mut idx = 0usize;
    loop {
        if idx >= chunks.len() { break; }
        let chunk = chunks[idx];
        match chunk {
            0x44494445 => push(ev, "editor_id".into()),
            0x444e424f => push(ev, "bounds".into()),
            0x4d414e44 => { push(ev, "header".into()); if endian { push(ev, "swap_header".into()); } }
            0x4d414e42 | 0x4d414e56 | 0x4d414e52 | 0x4d414e53 | 0x4d414e55 | 0x314d414e
            | 0x324d414e | 0x4d414e57 | 0x4d414e58 | 0x4d414e59 | 0x344d414e => {
                let slot = [0x4d414e42, 0x4d414e56, 0x4d414e52, 0x4d414e53, 0x4d414e55,
                    0x314d414e, 0x324d414e, 0x4d414e57, 0x4d414e58, 0x4d414e59, 0x344d414e]
                    .iter().position(|&t| t == chunk).unwrap();
                push(ev, format!("keys:{chunk:x}:{}", counts[slot]));
                if endian { push(ev, format!("swap_words:{}", counts[slot] * 2)); }
                push(ev, format!("set_curve:{chunk:x}:1"));
            }
            0x4d414e54 | 0x334d414e => {
                let slot = if chunk == 0x4d414e54 { 11 } else { 12 };
                push(ev, format!("colour_keys:{chunk:x}:{}", counts[slot]));
                if endian { push(ev, format!("swap_words:{}", counts[slot] * 5)); }
                push(ev, format!("set_colour_curve:{chunk:x}:1"));
            }
            _ if (0x44414900..=0x444149ff).contains(&chunk) => {
                let row = (chunk & 0x3f) as usize;
                let col = ((chunk & 0xc0) >> 6) as usize;
                push(ev, format!("grid_keys:{row}:{col}:{}", grid_counts[row][col]));
                if endian { push(ev, "swap_words_grid".into()); }
                push(ev, format!("set_grid_curve:{row}:{col}:1"));
            }
            _ => {}
        }
        idx += 1;
        if !has_next(idx) { break; }
    }
    true
}
