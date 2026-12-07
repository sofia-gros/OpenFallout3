//! Twelfth batch: pair spawning, spline spec parse, buffered read,
//! matrix subtract, rotated quad, and archive search collection.

/// Spawn entry fields used by the pair spawner.
pub struct SpawnEntry {
    pub f34: f32,
    pub f4c: f32,
}

/// Pair spawning: for each pair, the spawn block runs only when a
/// uniform draw is above the chance (draws at or below it skip the
/// pair). A spawn is made from the first thing; the
/// midpoint of the two positions (component * 0.5 in double) is
/// raised by (entry.f4c * scale * 0.5) * (entry.f34 - 0.5), with
/// the 0.5 multiply and the subtraction evaluated in double — the
/// entry indexed by the first thing's flags byte shifted right 1 —
/// stored directly, then the midpoint of the two fetched positions
/// is set through the seam with flag 0, and the spawn is collected.
#[allow(clippy::too_many_arguments)]
pub fn spawn_pairs(
    pairs: &[(usize, usize)],
    chance: f32,
    scale: f32,
    entries: &[SpawnEntry],
    range: &mut dyn FnMut(f32, f32) -> f32,
    make: &mut dyn FnMut(usize) -> usize,
    pos_of: &mut dyn FnMut(usize) -> [f32; 3],
    flags_of: &mut dyn FnMut(usize) -> u8,
    get_pos: &mut dyn FnMut(usize) -> [f32; 3],
    store_pos: &mut dyn FnMut(usize, [f32; 3]),
    set_pos: &mut dyn FnMut(usize, [f32; 3], i32),
) -> Vec<usize> {
    let mut result = Vec::new();
    for &(a, b) in pairs {
        if range(0.0, 1.0) <= chance {
            continue;
        }
        let first = a;
        let spawn = make(first);
        let pa = pos_of(a);
        let pb = pos_of(b);
        let mut mid = [
            ((pa[0] + pb[0]) as f64 * 0.5) as f32,
            ((pa[1] + pb[1]) as f64 * 0.5) as f32,
            ((pa[2] + pb[2]) as f64 * 0.5) as f32,
        ];
        let entry = &entries[(flags_of(a) >> 1) as usize];
        let t = (((entry.f4c * scale) as f64) * 0.5 * ((entry.f34 as f64) - 0.5)) as f32;
        mid[2] += t;
        store_pos(spawn, mid);
        let ga = get_pos(a);
        let gb = get_pos(b);
        let m2 = [
            ((ga[0] + gb[0]) as f64 * 0.5) as f32,
            ((ga[1] + gb[1]) as f64 * 0.5) as f32,
            ((ga[2] + gb[2]) as f64 * 0.5) as f32,
        ];
        set_pos(spawn, m2, 0);
        result.push(spawn);
    }
    result
}

/// Audio forward with a caller-chosen code (3 or 4 in the two
/// original wrappers), the parameter in the second slot, the global
/// origin point, and a false return.
pub fn audio_call_typed_false(
    call: crate::wv_b03::batch9::AudioCall,
    origin: [f32; 3],
    code: i32,
    param: i32,
) -> bool {
    call(code, param, 0, 0, None, origin);
    false
}

/// Whitespace tokeniser matching the original's skip-space + %s
/// scan: returns the token and the position just past it.
fn next_token<'a>(s: &'a str, pos: &mut usize) -> &'a str {
    let bytes = s.as_bytes();
    let mut i = *pos;
    while i < bytes.len() && (bytes[i] as char).is_whitespace() {
        i += 1;
    }
    let start = i;
    while i < bytes.len() && !(bytes[i] as char).is_whitespace() {
        i += 1;
    }
    *pos = i;
    &s[start..i]
}

fn atof(token: &str) -> f32 {
    token.parse::<f64>().unwrap_or(0.0) as f32
}

/// Spline spec parse: only a leading "BezierSpline" token engages —
/// three floats become x/y/z; a "{" token then introduces a count
/// and that many (pair, pair, t) groups, each handed to the add
/// seam in order.
pub struct SplineSpec {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub fn parse_spline_spec(
    state: &mut SplineSpec,
    text: &str,
    add_segment: &mut dyn FnMut((f32, f32), (f32, f32), f32),
) {
    let mut pos = 0usize;
    let buf = next_token(text, &mut pos);
    if buf == "BezierSpline" {
        state.x = atof(next_token(text, &mut pos));
        state.y = atof(next_token(text, &mut pos));
        state.z = atof(next_token(text, &mut pos));
        let brace = next_token(text, &mut pos);
        if brace.starts_with('{') {
            let n: i32 = next_token(text, &mut pos).parse().unwrap_or(0);
            for _ in 0..n {
                let a = (
                    atof(next_token(text, &mut pos)),
                    atof(next_token(text, &mut pos)),
                );
                let b = (
                    atof(next_token(text, &mut pos)),
                    atof(next_token(text, &mut pos)),
                );
                let t = atof(next_token(text, &mut pos));
                add_segment(a, b, t);
            }
        }
    }
}

/// Buffered stream read: the buffered remainder is drained first
/// when the request exceeds it; an oversized remainder goes through
/// the direct-read seam (its count plus what was drained), otherwise
/// the buffer refills through the seam and the request clamps to
/// the fill. The final copy comes from the buffer at the position,
/// which then advances.
pub struct ReadBuffer {
    pub data: Vec<u8>,
    pub buffer_size: u32,
    pub fill: u32,
    pub pos: u32,
}

pub fn buffered_read(
    state: &mut ReadBuffer,
    dst: &mut Vec<u8>,
    size: u32,
    read_direct: &mut dyn FnMut(&mut Vec<u8>, u32, u32) -> u32,
    refill: &mut dyn FnMut(&mut Vec<u8>, u32, u32) -> u32,
) -> u32 {
    let mut done = 0u32;
    let mut size = size;
    let avail = state.fill - state.pos;
    if size > avail {
        if avail > 0 {
            let start = state.pos as usize;
            dst.extend_from_slice(&state.data[start..start + avail as usize]);
            size -= avail;
            done = avail;
        }
        state.fill = 0;
        state.pos = 0;
        if size > state.buffer_size {
            return read_direct(dst, size, done) + done;
        } else {
            state.fill = refill(&mut state.data, state.buffer_size, done);
            if state.fill < size {
                size = state.fill;
            }
        }
    }
    let start = state.pos as usize;
    dst.extend_from_slice(&state.data[start..start + size as usize]);
    state.pos += size;
    done + size
}

/// Resolve-then-play: the resolver is fetched from the audio
/// system; when the system is not ready, there is no resolver, or
/// the resolver fails (it may rewrite the flags copy and the
/// extra), nothing happens; otherwise the play seam runs with the
/// resolved path, the ORIGINAL flags, and the extra.
pub fn resolve_and_play(
    name: &str,
    flags: u32,
    is_ready: &mut dyn FnMut() -> bool,
    resolver: Option<
        &mut dyn FnMut(&str, &mut String, &mut u32, &mut u32) -> bool,
    >,
    play: &mut dyn FnMut(&str, u32, u32),
) {
    let mut flags_copy = flags;
    let mut extra = 0u32;
    let mut resolver = resolver;
    if !is_ready() {
        return;
    }
    let resolve = match resolver.as_deref_mut() {
        Some(r) => r,
        None => return,
    };
    let mut path = String::new();
    if !resolve(name, &mut path, &mut flags_copy, &mut extra) {
        return;
    }
    play(&path, flags, extra);
}

/// Object assignment with self-check: the base assignment seam
/// runs, then the fields copy in the original's exact order
/// (note unk28/2C/30 and unk34 copy after unk48).
#[derive(Clone, PartialEq, Default)]
pub struct AssignState {
    pub byte_at_10: u8,
    pub word_at_14: i32,
    pub flag_at_18: bool,
    pub word_at_1c: i32,
    pub word_at_20: i32,
    pub word_at_24: i32,
    pub word_at_28: i32,
    pub word_at_2c: i32,
    pub word_at_30: i32,
    pub vec_at_34: [i32; 3],
    pub byte_at_40: u8,
    pub float_at_44: f32,
    pub word_at_48: i32,
}

pub fn assign_object_checked(
    dest: &mut AssignState,
    dest_token: usize,
    src: &AssignState,
    src_token: usize,
    base_assign: &mut dyn FnMut(),
) {
    if src_token != dest_token {
        base_assign();
        dest.byte_at_10 = src.byte_at_10;
        dest.word_at_14 = src.word_at_14;
        dest.flag_at_18 = src.flag_at_18;
        dest.word_at_1c = src.word_at_1c;
        dest.word_at_20 = src.word_at_20;
        dest.word_at_24 = src.word_at_24;
        dest.byte_at_40 = src.byte_at_40;
        dest.float_at_44 = src.float_at_44;
        dest.word_at_48 = src.word_at_48;
        dest.word_at_28 = src.word_at_28;
        dest.word_at_2c = src.word_at_2c;
        dest.word_at_30 = src.word_at_30;
        dest.vec_at_34 = src.vec_at_34;
    }
}

/// Matrix subtract: a shape mismatch reports through the assert
/// seam (file token, line 0x1ca) and continues; the destination is
/// resized through the seam to this shape, then each element
/// becomes lhs - rhs in order.
pub fn matrix_subtract(
    lhs: &crate::wv_b03::batch10::Matrix,
    rhs: &crate::wv_b03::batch10::Matrix,
    dst: &mut crate::wv_b03::batch10::Matrix,
    assert_fail: &mut dyn FnMut(i32),
    resize: &mut dyn FnMut(&mut crate::wv_b03::batch10::Matrix, u32, u32),
) {
    if lhs.rows != rhs.rows || lhs.cols != rhs.cols {
        assert_fail(0x1ca);
    }
    resize(dst, lhs.rows, lhs.cols);
    let n = (lhs.rows * lhs.cols) as usize;
    for i in 0..n {
        dst.data[i] = lhs.data[i] - rhs.data[i];
    }
}

/// Rotated quad build: the heading of the direction is atan2(y, x)
/// scaled by the unit factor; the four static corner points are
/// copied to the static vertex array, a Z-rotation matrix is built
/// (sin/cos of the angle), and each rotated corner lands in the
/// global output array. The rotation uses the transposed multiply
/// from the original helper.
pub fn build_rotated_quad(dir: [f32; 2], unit_factor: f64, out: &mut [[f32; 3]; 4]) {
    // Heading is cast to float first, then scaled by the unit factor in
    // double and cast back to float; the rotation callee divides the
    // scaled angle by the same factor (in double, cast to float) before
    // taking sine and cosine in float.
    let heading = (dir[1] as f64).atan2(dir[0] as f64) as f32;
    let angle = ((heading as f64) * unit_factor) as f32;
    let corners: [[f32; 3]; 4] = [
        [0.0, 0.5, 1.0],
        [0.0, -0.5, 1.0],
        [0.0, -0.5, 0.0],
        [0.0, 0.5, 0.0],
    ];
    let r = ((angle as f64) / unit_factor) as f32;
    let s = r.sin();
    let c = r.cos();
    // m[row][col]: row0 = (c, s, 0), row1 = (-s, c, 0), row2 = (0,0,1)
    let m = [[c, s, 0.0f32], [-s, c, 0.0], [0.0, 0.0, 1.0]];
    for (i, p) in corners.iter().enumerate() {
        out[i] = [
            m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2],
            m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2],
            m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2],
        ];
    }
}

/// Archive search collection: with no archive list nothing happens.
/// The path is normalised through the seam; the directory is the
/// argument truncated just past its last backslash; a flags value
/// of 0xffff is derived from the path's last three characters
/// through the seam. The directory and file hashes are computed
/// from the normalised path through the hash seam. The item count
/// is the number of list entries with data. Each archive holding
/// the flags contributes through the collect seam, which receives
/// the archive, the count, the running results array (token plus
/// elements), both hashes, the list token, and the directory. A
/// non-null result array is freed element by element (count
/// entries) and then the array token itself.
#[allow(clippy::too_many_arguments)]
pub fn collect_archive_matches(
    has_archive_list: bool,
    path: &str,
    directory: &str,
    flags: u32,
    list: usize,
    list_has_data: &[bool],
    archives: &[usize],
    normalise: &mut dyn FnMut(&str) -> String,
    type_from_extension: &mut dyn FnMut(&str) -> u32,
    create_hashes: &mut dyn FnMut(&str) -> (u64, u64),
    has_flags: &mut dyn FnMut(usize, u32) -> bool,
    collect: &mut dyn FnMut(usize, u32, Option<(usize, Vec<usize>)>, u64, u64, usize, &str) -> Option<(usize, Vec<usize>)>,
    heap_free: &mut dyn FnMut(usize),
) {
    if !has_archive_list {
        return;
    }
    let path = normalise(path);
    let mut dir = directory.to_string();
    if let Some(slash) = dir.rfind('\\') {
        dir.truncate(slash + 1);
    }
    let mut flags = flags;
    if flags == 0xffff {
        let tail = &path[path.len().saturating_sub(3)..];
        flags = type_from_extension(tail);
    }
    let (dir_hash, file_hash) = create_hashes(&path);
    let count = list_has_data.iter().filter(|&&d| d).count() as u32;
    let mut results: Option<(usize, Vec<usize>)> = None;
    for &archive in archives {
        if has_flags(archive, flags) {
            results = collect(archive, count, results, dir_hash, file_hash, list, &dir);
        }
    }
    if let Some((array_token, elements)) = results {
        for i in 0..count as usize {
            heap_free(elements[i]);
        }
        heap_free(array_token);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spline_parse() {
        let mut state = SplineSpec {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let mut segments = Vec::new();
        parse_spline_spec(
            &mut state,
            "BezierSpline 1 2 3 { 1 0 0 1 1 0.5 }",
            &mut |a, b, t| segments.push((a, b, t)),
        );
        assert_eq!((state.x, state.y, state.z), (1.0, 2.0, 3.0));
        assert_eq!(segments, vec![((0.0, 0.0), (1.0, 1.0), 0.5)]);
    }

    #[test]
    fn buffered_read_paths() {
        let mut state = ReadBuffer {
            data: vec![1, 2, 3, 4],
            buffer_size: 4,
            fill: 4,
            pos: 0,
        };
        let mut dst = Vec::new();
        // Request within buffer.
        let n = buffered_read(&mut state, &mut dst, 3, &mut |_, _, _| 0, &mut |_, _, _| 0);
        assert_eq!(n, 3);
        assert_eq!(dst, vec![1, 2, 3]);
        assert_eq!(state.pos, 3);
        // Request beyond remainder (1): drain 1, refill to 2, take 2.
        let n2 = buffered_read(
            &mut state,
            &mut dst,
            3,
            &mut |_, _, _| 0,
            &mut |data, _, _| {
                *data = vec![9, 8];
                2
            },
        );
        assert_eq!(n2, 3);
        assert_eq!(dst, vec![1, 2, 3, 4, 9, 8]);
    }

    #[test]
    fn quad_rotation() {
        let mut out = [[0.0; 3]; 4];
        build_rotated_quad([1.0, 0.0], 1.0, &mut out);
        // angle 0: identity rotation.
        assert_eq!(out[0], [0.0, 0.5, 1.0]);
        assert_eq!(out[2], [0.0, -0.5, 0.0]);
        let mut out2 = [[0.0; 3]; 4];
        build_rotated_quad([0.0, 1.0], 1.0, &mut out2);
        // angle pi/2: s=1, c=0 → x' = m00*x + m10*y = -y; y' = m01*x + m11*y = x
        assert!(out2[0][0] < -0.49 && out2[0][1].abs() < 0.01);
    }

    #[test]
    fn quad_rotation_unit_factor() {
        // With a degrees-style unit factor the scaled angle must be
        // divided back inside the rotation: dir (0,1) is a quarter
        // turn regardless of the factor. The pre-fix draft took the
        // sine of the already-scaled angle and failed this.
        let unit = 180.0f64 / std::f64::consts::PI;
        let mut out = [[0.0; 3]; 4];
        build_rotated_quad([0.0, 1.0], unit, &mut out);
        assert!(out[0][0] < -0.49 && out[0][1].abs() < 0.01, "out={:?}", out[0]);
        assert_eq!(out[0][2], 1.0);
    }

    #[test]
    fn spawn_only_above_chance() {
        let entries = [SpawnEntry { f34: 1.5, f4c: 2.0 }];
        let run = |draw: f32| {
            let mut stored = Vec::new();
            let result = spawn_pairs(
                &[(10, 20)],
                0.5,
                3.0,
                &entries,
                &mut |_, _| draw,
                &mut |a| a + 100,
                &mut |_| [0.0, 0.0, 0.0],
                &mut |_| 0,
                &mut |_| [0.0, 0.0, 0.0],
                &mut |s, p| stored.push((s, p)),
                &mut |_, _, _| {},
            );
            (result, stored)
        };
        // Draw above chance spawns; draw at/below chance does not.
        // The pre-fix draft had the condition inverted.
        let (spawned, stored) = run(0.9);
        assert_eq!(spawned, vec![110]);
        // t = ((2.0*3.0) as f64 * 0.5 * (1.5-0.5)) as f32 = 3.0
        assert_eq!(stored, vec![(110, [0.0, 0.0, 3.0])]);
        let (skipped, stored2) = run(0.5);
        assert!(skipped.is_empty() && stored2.is_empty());
    }

    #[test]
    fn spawn_raise_uses_double_intermediates() {
        // Bit-exact discriminator: with these fields the all-float
        // computation gives -11.937513 while the canon double
        // intermediate gives -11.937514.
        let entries = [SpawnEntry { f34: 0.13369362, f4c: 7.8722763 }];
        let mut stored = Vec::new();
        spawn_pairs(
            &[(10, 20)],
            0.5,
            8.279404,
            &entries,
            &mut |_, _| 0.9,
            &mut |a| a,
            &mut |_| [0.0, 0.0, 0.0],
            &mut |_| 0,
            &mut |_| [0.0, 0.0, 0.0],
            &mut |s, p| stored.push((s, p)),
            &mut |_, _, _| {},
        );
        assert_eq!(stored[0].1[2], -11.937514);
    }

    #[test]
    fn collect_passes_hashes_and_frees_array() {
        let mut seen = Vec::new();
        let mut freed = Vec::new();
        collect_archive_matches(
            true,
            "dir\\file.bsa",
            "dir\\sub\\",
            0xffff,
            777,
            &[true, false, true],
            &[42],
            &mut |p| p.to_string(),
            &mut |_| 7,
            &mut |p| {
                assert_eq!(p, "dir\\file.bsa");
                (111, 222)
            },
            &mut |_, flags| flags == 7,
            &mut |archive, count, prev, dh, fh, list, dir| {
                seen.push((archive, count, prev.is_none(), dh, fh, list, dir.to_string()));
                Some((999, vec![5, 6]))
            },
            &mut |token| freed.push(token),
        );
        assert_eq!(seen, vec![(42, 2, true, 111, 222, 777, "dir\\sub\\".to_string())]);
        // Elements freed first (count entries), then the array token
        // itself — the pre-fix draft freed 0 instead of the array.
        assert_eq!(freed, vec![5, 6, 999]);
    }

    #[test]
    fn resolve_gates() {
        let mut played = Vec::new();
        resolve_and_play(
            "n",
            5,
            &mut || true,
            Some(&mut |_, path, flags, extra| {
                *path = "p".to_string();
                *flags = 9;
                *extra = 3;
                true
            }),
            &mut |path, flags, extra| played.push((path.to_string(), flags, extra)),
        );
        // Original flags (5), not the resolver's rewritten copy (9).
        assert_eq!(played, vec![("p".to_string(), 5, 3)]);
    }
}
