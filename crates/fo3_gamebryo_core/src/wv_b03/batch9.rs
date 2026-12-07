//! Ninth batch: vector clear, stream sizing, rejection sampling,
//! audio-call forwards, queue drain, and the fractal-header reader.

/// Vector clear: when storage exists, each element's destructor seam
/// runs in order, then the storage is freed; all three pointers
/// clear either way.
pub fn clear_vector(
    elements: &[usize],
    storage: Option<usize>,
    elem_destroy: &mut dyn FnMut(usize),
    heap_free: &mut dyn FnMut(usize),
    begin: &mut Option<usize>,
    end: &mut Option<usize>,
    cap: &mut Option<usize>,
) {
    if let Some(storage) = storage {
        for &elem in elements {
            elem_destroy(elem);
        }
        heap_free(storage);
    }
    *begin = None;
    *end = None;
    *cap = None;
}

/// Stream size measurement: the size field zeroes; mode 1 flushes
/// through the seam first; the stream seeks to 0; when a file is
/// present, the position is saved, the end is sought and measured,
/// and the position restored. Returns the size field.
pub fn measure_stream_size(
    mode: i32,
    has_file: bool,
    size: &mut i64,
    flush: &mut dyn FnMut(),
    seek_to: &mut dyn FnMut(i64, i32),
    tell: &mut dyn FnMut() -> i64,
) -> i64 {
    *size = 0;
    if mode == 1 {
        flush();
    }
    seek_to(0, 0);
    if has_file {
        let pos = tell();
        seek_to(0, 2);
        *size = tell();
        seek_to(pos, 0);
    }
    *size
}

/// Generator destructor with a global use count: the table token
/// steps through two intermediate values while the count decrements;
/// when the count reaches zero the flag stays clear and both
/// allocations are freed; the final table token installs last.
pub struct GeneratorDtor {
    pub table: usize,
    pub alloc_a: usize,
    pub alloc_b: usize,
    pub last_flag: u8,
}

pub fn destroy_generator(
    state: &mut GeneratorDtor,
    global_count: &mut i32,
    table_step1: usize,
    table_step2: usize,
    table_final: usize,
    heap_free: &mut dyn FnMut(usize),
) {
    state.table = table_step1;
    *global_count -= 1;
    if *global_count != 0 {
        state.last_flag = 1;
    }
    state.table = table_step2;
    if state.last_flag == 0 {
        heap_free(state.alloc_a);
        heap_free(state.alloc_b);
    }
    state.table = table_final;
}

/// Rejection sampling over the density tables: a set rebuild flag
/// triggers the build seam with 0 first. Each round draws a table
/// index from a uniform draw times the scale, interpolates the
/// coordinate, and accepts when a scaled draw falls below the next
/// value entry; otherwise the density seam arbitrates — at or above
/// it the round repeats, below it the sample returns.
pub struct Sampler {
    pub rebuild: u8,
    pub scale: f32,
    pub coords: Vec<f32>,
    pub values: Vec<f32>,
}

pub fn sample_distribution(
    state: &mut Sampler,
    build: &mut dyn FnMut(i32),
    next_unit: &mut dyn FnMut() -> f32,
    density: &mut dyn FnMut(f32) -> f32,
) -> f32 {
    if state.rebuild != 0 {
        build(0);
    }
    loop {
        let draw = next_unit();
        let idx = (draw * state.scale) as i32 as usize;
        let mut sample = state.coords[idx];
        sample = sample + (state.coords[idx + 1] - sample) * next_unit();
        let v = next_unit() * state.values[idx];
        if !(v >= state.values[idx + 1]) {
            return sample;
        }
        let dv = v as f64;
        let r = density(sample);
        if dv >= r as f64 {
            continue;
        }
        return sample;
    }
}

/// Context-scaled value: the base factor always applies; unless the
/// 0x800000 context bit is set, the first matching context bit picks
/// one more factor (8, 4, 0x800, 0x100000 in that order), and no bit
/// falls back to the default factor.
pub struct ScaleFactors {
    pub base: f32,
    pub by_bit3: f32,
    pub by_bit2: f32,
    pub default: f32,
    pub by_bit11: f32,
    pub by_bit20: f32,
}

pub fn scale_by_context(factors: &ScaleFactors, value: f32, ctx: i32) -> f32 {
    let mut result = factors.base * value;
    if (ctx & 0x800000) == 0 {
        if (ctx & 8) != 0 {
            result = factors.by_bit3 * result;
            return result;
        }
        if (ctx & 4) != 0 {
            result = factors.by_bit2 * result;
            return result;
        }
        if (ctx & 0x800) != 0 {
            result = factors.by_bit11 * result;
            return result;
        }
        if (ctx & 0x100000) != 0 {
            result = factors.by_bit20 * result;
            return result;
        }
        result = factors.default * result;
    }
    result
}

/// Queue drain: nodes leave the head one by one — the count
/// decrements, the head advances, the node's link clears, its
/// teardown seam runs, and the node is freed.
pub fn drain_queue(
    count: &mut i32,
    head: &mut Option<usize>,
    next_of: &mut dyn FnMut(usize) -> Option<usize>,
    clear_link: &mut dyn FnMut(usize),
    teardown: &mut dyn FnMut(usize),
    heap_free: &mut dyn FnMut(usize),
) {
    while let Some(node) = *head {
        let next = next_of(node);
        *count -= 1;
        *head = next;
        clear_link(node);
        teardown(node);
        heap_free(node);
    }
}

/// Shared audio-call seam shape: (code, id, a, b, object, point).
pub type AudioCall<'a> =
    &'a mut dyn FnMut(i32, i32, i32, i32, Option<usize>, [f32; 3]) -> bool;

/// Audio forward with code 0x3e and the global origin point.
pub fn audio_call_flag_pair(
    call: AudioCall,
    origin: [f32; 3],
    id: i32,
    a: bool,
    b: bool,
) {
    call(0x3e, id, a as i32, b as i32, None, origin);
}

/// Audio forward with code 0x19, id 0, and the global origin point.
pub fn audio_call_pair(call: AudioCall, origin: [f32; 3], a: i32, b: i32) {
    call(0x19, 0, a, b, None, origin);
}

/// Audio forward with code 0x1e and an explicit point; always
/// returns false.
pub fn audio_call_at_point(
    call: AudioCall,
    id: i32,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    call(0x1e, id, 0, 0, None, [x, y, z]);
    false
}

/// Guarded target call: only with a target present does its slot
/// run with (amount, 1).
pub fn call_target_amount(
    target: Option<usize>,
    amount: f32,
    slot: &mut dyn FnMut(usize, f32, i32),
) {
    if let Some(target) = target {
        slot(target, amount, 1);
    }
}

/// Fractal-header read: a scoped reader is constructed (enter seam)
/// and destroyed at scope exit (exit seam, on every path). The file
/// opens in binary mode; a 6-word header reads; the first two words
/// go to the scalar outs and the next four into the box; two parser
/// seams then run against the box in order.
#[allow(clippy::too_many_arguments)]
pub fn read_fractal_header(
    path: &str,
    a_out: &mut i32,
    b_out: &mut i32,
    box_out: &mut [i32; 4],
    enter: &mut dyn FnMut(),
    exit: &mut dyn FnMut(),
    open: &mut dyn FnMut(&str, bool) -> bool,
    read_header: &mut dyn FnMut(&mut [i32; 6]) -> bool,
    parse_first: &mut dyn FnMut(&mut [i32; 4]) -> bool,
    parse_second: &mut dyn FnMut(&mut [i32; 4]) -> bool,
) -> bool {
    enter();
    let result = (|| {
        if !open(path, true) {
            return false;
        }
        let mut header = [0i32; 6];
        if !read_header(&mut header) {
            return false;
        }
        *a_out = header[0];
        *b_out = header[1];
        for i in 0..4 {
            box_out[i] = header[2 + i];
        }
        if !parse_first(box_out) {
            return false;
        }
        if !parse_second(box_out) {
            return false;
        }
        true
    })();
    exit();
    result
}

/// Clone: a fresh object is created through the seam, the copy seam
/// fills it from this object, and it is returned.
pub fn clone_object(create: &mut dyn FnMut() -> usize, copy_from: &mut dyn FnMut(usize)) -> usize {
    let fresh = create();
    copy_from(fresh);
    fresh
}

/// File search entry: null pattern or directory yields null. A
/// pattern without wildcards goes straight to the direct seam.
/// Otherwise the list is the existing one or a fresh node; when the
/// first global is clear or the second set, the scan seam runs; the
/// collect seam always runs; an empty result list is deleted and
/// reported as null.
#[allow(clippy::too_many_arguments)]
pub fn search_files(
    pattern: Option<&str>,
    directory: Option<&str>,
    flags: u32,
    existing: Option<usize>,
    global_a: bool,
    global_b: bool,
    direct: &mut dyn FnMut(&str, &str, u32, Option<usize>) -> Option<usize>,
    create_list: &mut dyn FnMut() -> usize,
    scan: &mut dyn FnMut(&str, &str, usize),
    collect: &mut dyn FnMut(usize, &str, &str, u32),
    is_empty: &mut dyn FnMut(usize) -> bool,
    delete_list: &mut dyn FnMut(usize),
) -> Option<usize> {
    let pattern = pattern?;
    let directory = directory?;
    if !pattern.contains('*') && !pattern.contains('?') {
        return direct(pattern, directory, flags, existing);
    }
    let mut matches = existing;
    if matches.is_none() {
        matches = Some(create_list());
    }
    let list = matches.unwrap();
    if !global_a || global_b {
        scan(pattern, directory, list);
    }
    collect(list, pattern, directory, flags);
    if is_empty(list) {
        delete_list(list);
        matches = None;
    }
    matches
}

/// Callback dispatch: when the global byte is clear and a callback
/// exists it fires with (value, 0) first; then a member other than
/// -1 goes through the dispatch seam — which receives the member,
/// the callback token, and the value — and the effect seam runs on
/// its result.
pub fn dispatch_callback(
    member: i32,
    global_blocked: u8,
    callback: Option<&mut dyn FnMut(i32, i32)>,
    callback_token: usize,
    value: i32,
    dispatch: &mut dyn FnMut(i32, usize, i32) -> i32,
    effect: &mut dyn FnMut(i32),
) {
    let mut callback = callback;
    if global_blocked == 0 {
        if let Some(cb) = callback.as_deref_mut() {
            cb(value, 0);
        }
    }
    if member != -1 {
        let result = dispatch(member, callback_token, value);
        effect(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_forwards_callback_token() {
        let mut cb_seen = Vec::new();
        let mut disp_seen = Vec::new();
        let mut effects = Vec::new();
        let mut cb = |v: i32, z: i32| cb_seen.push((v, z));
        dispatch_callback(
            5,
            0,
            Some(&mut cb),
            4242,
            77,
            &mut |member, token, value| {
                disp_seen.push((member, token, value));
                value + 1
            },
            &mut |r| effects.push(r),
        );
        // Callback fires first with (value, 0); the dispatch seam
        // receives (member, callback token, value) — the pre-fix
        // draft dropped the callback token.
        assert_eq!(cb_seen, vec![(77, 0)]);
        assert_eq!(disp_seen, vec![(5, 4242, 77)]);
        assert_eq!(effects, vec![78]);
    }

    #[test]
    fn stream_size_roundtrip() {
        use std::cell::Cell;
        let mut size = 99i64;
        let mut seeks = Vec::new();
        let pos = Cell::new(40i64);
        let r = measure_stream_size(
            1,
            true,
            &mut size,
            &mut || {},
            &mut |off, origin| {
                seeks.push((off, origin));
                if origin == 2 {
                    pos.set(500);
                } else if origin == 0 {
                    pos.set(off);
                }
            },
            &mut || pos.get(),
        );
        assert_eq!(r, 500);
        // The initial seek-to-0 makes the saved position 0.
        assert_eq!(seeks, vec![(0, 0), (0, 2), (0, 0)]);
    }

    #[test]
    fn context_scaling() {
        let f = ScaleFactors {
            base: 2.0,
            by_bit3: 3.0,
            by_bit2: 5.0,
            default: 7.0,
            by_bit11: 11.0,
            by_bit20: 13.0,
        };
        assert_eq!(scale_by_context(&f, 10.0, 0x800000), 20.0);
        assert_eq!(scale_by_context(&f, 10.0, 8), 60.0);
        assert_eq!(scale_by_context(&f, 10.0, 4), 100.0);
        assert_eq!(scale_by_context(&f, 10.0, 0x800), 220.0);
        assert_eq!(scale_by_context(&f, 10.0, 0x100000), 260.0);
        assert_eq!(scale_by_context(&f, 10.0, 0), 140.0);
    }

    #[test]
    fn header_read_paths() {
        let (mut a, mut b) = (0, 0);
        let mut bx = [0; 4];
        let mut exits = 0;
        let ok = read_fractal_header(
            "x",
            &mut a,
            &mut b,
            &mut bx,
            &mut || {},
            &mut || exits += 1,
            &mut |_, binary| {
                assert!(binary);
                true
            },
            &mut |h| {
                *h = [1, 2, 3, 4, 5, 6];
                true
            },
            &mut |_| true,
            &mut |_| true,
        );
        assert!(ok);
        assert_eq!((a, b, bx), (1, 2, [3, 4, 5, 6]));
        assert_eq!(exits, 1);
        let mut exits2 = 0;
        let fail = read_fractal_header(
            "x",
            &mut a,
            &mut b,
            &mut bx,
            &mut || {},
            &mut || exits2 += 1,
            &mut |_, _| false,
            &mut |_| true,
            &mut |_| true,
            &mut |_| true,
        );
        assert!(!fail);
        assert_eq!(exits2, 1);
    }

    #[test]
    fn search_branches() {
        let mut direct_calls = 0;
        let r = search_files(
            Some("plain.txt"),
            Some("dir"),
            0,
            None,
            false,
            false,
            &mut |_, _, _, _| {
                direct_calls += 1;
                Some(9)
            },
            &mut || 1,
            &mut |_, _, _| {},
            &mut |_, _, _, _| {},
            &mut |_| false,
            &mut |_| {},
        );
        assert_eq!(r, Some(9));
        assert_eq!(direct_calls, 1);
        assert_eq!(
            search_files(
                None,
                Some("dir"),
                0,
                None,
                false,
                false,
                &mut |_, _, _, _| None,
                &mut || 1,
                &mut |_, _, _| {},
                &mut |_, _, _, _| {},
                &mut |_| false,
                &mut |_| {},
            ),
            None
        );
    }

    #[test]
    fn sampler_accepts() {
        let mut s = Sampler {
            rebuild: 0,
            scale: 1.0,
            coords: vec![0.0, 10.0, 20.0],
            values: vec![1.0, 5.0, 9.0],
        };
        let draws = [0.0f32, 0.5, 0.1];
        let mut i = 0;
        let v = sample_distribution(
            &mut s,
            &mut |_| {},
            &mut || {
                let d = draws[i];
                i += 1;
                d
            },
            &mut |_| 1.0,
        );
        // idx 0: sample = 0 + (10-0)*0.5 = 5; v = 0.1*1 = 0.1 < 5 → accept.
        assert_eq!(v, 5.0);
    }
}
