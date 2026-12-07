//! Eleventh batch: token-stream leaf parse, archive file open,
//! listener apply, colour packing, and file open with create retry.

/// Reader seams for the token-stream formats.
pub struct TokenReader<'a> {
    pub read_token: &'a mut dyn FnMut() -> i32,
    pub read_int: &'a mut dyn FnMut() -> i32,
    pub read_byte: &'a mut dyn FnMut() -> u8,
    pub read_float: &'a mut dyn FnMut() -> f32,
    pub read_vec3: &'a mut dyn FnMut() -> [f32; 3],
}

/// Billboard leaf fields, default-constructed before parsing.
#[derive(Default, PartialEq)]
pub struct BillboardLeaf {
    pub vec_at_04: [f32; 3],
    pub byte_at_10: u8,
    pub word_at_14: i32,
    pub byte_at_18: u8,
    pub vec_at_1c: [f32; 3],
    pub byte_at_40: u8,
    pub float_at_44: f32,
    pub word_at_48: i32,
}

/// Billboard leaf parse: tokens dispatch until the terminator
/// 0x1b5d; each known token reads one field of its kind; an unknown
/// token is a malformed-leaf error.
pub fn parse_billboard_leaf(reader: &mut TokenReader) -> Result<BillboardLeaf, &'static str> {
    let mut result = BillboardLeaf::default();
    let mut token = (reader.read_token)();
    loop {
        match token {
            0x1b5e => result.word_at_14 = (reader.read_int)(),
            0x1b5f => result.byte_at_10 = (reader.read_byte)(),
            0x1b60 => result.byte_at_18 = (reader.read_byte)(),
            0x1b62 => result.vec_at_1c = (reader.read_vec3)(),
            0x1b63 => result.byte_at_40 = (reader.read_byte)(),
            0x1b64 => result.float_at_44 = ((reader.read_byte)() as f64 / 255.0) as f32,
            0x1b65 => result.word_at_48 = (reader.read_token)(),
            0x1b67 => result.vec_at_04 = (reader.read_vec3)(),
            0x1b68 => {
                (reader.read_float)();
            }
            _ => return Err("malformed billboard leaf"),
        }
        token = (reader.read_token)();
        if token == 0x1b5d {
            break;
        }
    }
    Ok(result)
}

/// Archive entry with packed size/offset flag bits.
#[derive(Clone, Copy)]
pub struct ArchiveEntry {
    pub size: u32,
    pub offset: u32,
}

impl ArchiveEntry {
    pub fn compression_toggled(&self) -> bool {
        (self.size & 0x4000_0000) != 0
    }
    pub fn size_value(&self) -> u32 {
        self.size & 0x3fff_ffff
    }
    pub fn offset_flag(&self) -> bool {
        (self.offset & 0x8000_0000) != 0
    }
    pub fn offset_value(&self) -> u32 {
        self.offset & 0x7fff_ffff
    }
}

/// Archive file open: the entry is valid when its offset flag
/// matches the archive flag and its offset is non-zero; a valid
/// entry constructs file type A when the archive compression equals
/// the entry toggle, otherwise file type B — both with
/// (b, offset, size, a) argument order.
pub fn open_archive_file(
    folders: &[Vec<ArchiveEntry>],
    archive_flags: u32,
    archive_state: u8,
    folder: usize,
    index: usize,
    a: u32,
    b: u32,
    create_a: &mut dyn FnMut(u32, u32, u32, u32) -> usize,
    create_b: &mut dyn FnMut(u32, u32, u32, u32) -> usize,
) -> Option<usize> {
    let entry = &folders[folder][index];
    let archive_flag = (archive_state & 8) != 0;
    let valid = entry.offset_flag() == archive_flag && entry.offset_value() != 0;
    if !valid {
        return None;
    }
    let offset = entry.offset_value();
    let is_compressed = (archive_flags & 4) != 0;
    if is_compressed == entry.compression_toggled() {
        Some(create_a(b, offset, entry.size_value(), a))
    } else {
        Some(create_b(b, offset, entry.size_value(), a))
    }
}

/// Listener state in storage order (top/front store Z before Y).
pub struct ListenerState {
    pub pos: [f32; 3],
    pub top_x: f32,
    pub top_z: f32,
    pub top_y: f32,
    pub front_x: f32,
    pub front_z: f32,
    pub front_y: f32,
}

/// Listener apply: with a listener present, the scaled position is
/// set as (x, z, y) — each component a double multiply by the unit
/// constant cast back to float — then the orientation in
/// (front xyz, top xyz) order, then deferred settings commit.
pub fn apply_listener(
    state: &ListenerState,
    has_listener: bool,
    set_position: &mut dyn FnMut(f32, f32, f32, u32),
    set_orientation: &mut dyn FnMut(f32, f32, f32, f32, f32, f32, u32),
    commit: &mut dyn FnMut(),
) {
    const K: f64 = 0.014287755824625492;
    if has_listener {
        set_position(
            (state.pos[0] as f64 * K) as f32,
            (state.pos[2] as f64 * K) as f32,
            (state.pos[1] as f64 * K) as f32,
            1,
        );
        set_orientation(
            state.front_x,
            state.front_y,
            state.front_z,
            state.top_x,
            state.top_y,
            state.top_z,
            1,
        );
        commit();
    }
}

/// Audio forward with code 9 and the point built from one unsigned
/// argument cast to float in x.
pub fn audio_call_code9(call: crate::wv_b03::batch9::AudioCall, a: i32, b: i32, c: u32) {
    call(9, a, 0, b, None, [c as f32, 0.0, 0.0]);
}

/// Buffered conversion write: a zero size returns 0 at once; the
/// scratch buffer is allocated, filled through the seam, optionally
/// converted when extra data is present, passed to the target's
/// write slot, freed, and the slot's result returned.
pub fn buffered_convert_write(
    size: u32,
    fill_arg: u32,
    extra: Option<(usize, usize)>,
    alloc: &mut dyn FnMut(u32) -> usize,
    fill: &mut dyn FnMut(usize, u32, u32),
    convert: &mut dyn FnMut(usize, u32, usize, usize),
    write_slot: &mut dyn FnMut(usize, u32) -> i32,
    heap_free: &mut dyn FnMut(usize),
) -> i32 {
    if size == 0 {
        return 0;
    }
    let buffer = alloc(size);
    fill(buffer, fill_arg, size);
    if let Some((extra_data, a4)) = extra {
        convert(buffer, size, extra_data, a4);
    }
    let result = write_slot(buffer, size);
    heap_free(buffer);
    result
}

/// Colour packing: the input vector optionally scales by the byte
/// over 255, each component clamps to [0, 1], and the packed word
/// builds from 0xff00 by subtracting each scaled component (z, then
/// y, then x) with shifts between.
pub fn pack_colour(
    scale_byte: u8,
    values: [f32; 3],
    scaled: bool,
    unit: f64,
    out: &mut u32,
) {
    let mut v = values;
    if scaled {
        let s = (scale_byte as f64 / 255.0) as f32;
        v[0] *= s;
        v[1] *= s;
        v[2] *= s;
    }
    for component in v.iter_mut() {
        if *component > 1.0 {
            *component = 1.0;
        }
        if *component < 0.0 {
            *component = 0.0;
        }
    }
    let mut packed: u32 = 0xff00;
    packed = (packed.wrapping_sub((v[2] as f64 * unit) as u32)) << 8;
    packed = (packed.wrapping_sub((v[1] as f64 * unit) as u32)) << 8;
    packed = packed.wrapping_sub((v[0] as f64 * unit) as u32);
    *out = packed;
}

/// Split path parts returned by the split seam.
pub struct SplitParts {
    pub drive: String,
    pub dir: String,
    pub fname: String,
    pub ext: String,
}

/// Name-hash key construction: mode 2 skips the split entirely.
/// Mode 0 keys on the file name with the extension passed along;
/// other modes key on drive+dir ("." when empty, trailing backslash
/// stripped) with no extension. The insert seam receives
/// (path, extension).
pub fn build_hash_key(
    path: &str,
    mode: i32,
    split: &mut dyn FnMut(&str) -> SplitParts,
    insert: &mut dyn FnMut(&str, Option<&str>),
) {
    let mut key_path: String;
    let mut ext: Option<String> = None;
    if mode != 2 {
        let parts = split(path);
        if mode == 0 {
            ext = Some(parts.ext);
            key_path = parts.fname;
        } else {
            key_path = format!("{}{}", parts.drive, parts.dir);
            if key_path.is_empty() {
                key_path = ".".to_string();
            }
            if key_path.ends_with('\\') {
                key_path.pop();
            }
        }
        insert(&key_path, ext.as_deref());
        return;
    }
    key_path = path.to_string();
    insert(&key_path, None);
    let _ = &mut key_path;
}

/// File open: an already-open file returns true. The counters zero;
/// the mode string follows the mode field (0 read, 1 update, other
/// append) and the text flag; an update-mode open failure retries
/// by creating the file (open write, close) and reopening; finally
/// the buffer-setup seam runs and the good flag is returned.
pub struct FileOpen {
    pub file: Option<usize>,
    pub mode_field: i32,
    pub good: bool,
    pub counter_a: i32,
    pub counter_b: i32,
    pub counter_c: i32,
    pub path: String,
}

pub fn open_file(
    state: &mut FileOpen,
    text: bool,
    fopen: &mut dyn FnMut(&str, &str) -> Option<usize>,
    fclose: &mut dyn FnMut(usize),
    setup_buffer: &mut dyn FnMut(&mut FileOpen),
) -> bool {
    if state.file.is_some() {
        return true;
    }
    state.counter_b = 0;
    state.counter_a = 0;
    state.counter_c = 0;
    let mode = match state.mode_field {
        0 => {
            if text {
                "rt"
            } else {
                "rb"
            }
        }
        1 => {
            if text {
                "r+t"
            } else {
                "r+b"
            }
        }
        _ => {
            if text {
                "a+t"
            } else {
                "a+b"
            }
        }
    };
    state.file = fopen(&state.path.clone(), mode);
    if state.file.is_none() && state.mode_field == 1 {
        state.file = fopen(&state.path.clone(), if text { "wt" } else { "wb" });
        if let Some(file) = state.file {
            fclose(file);
        }
        state.file = None;
        state.file = fopen(&state.path.clone(), mode);
    }
    setup_buffer(state);
    state.good
}

/// Audio branch call: code 0x1d when the flag is set, else 0x1b,
/// with the value in the third slot and the global origin point.
pub fn audio_call_branch(call: crate::wv_b03::batch9::AudioCall, origin: [f32; 3], a1: i32, flag: bool) {
    if flag {
        call(0x1d, 0, a1, 0, None, origin);
    } else {
        call(0x1b, 0, a1, 0, None, origin);
    }
}

/// Curve jitter lookup: only with exactly 500 keys — the index is
/// (t * factor + 0.5) truncated; the key value is jittered uniformly
/// between -scale*value and scale*value through the seam.
pub fn curve_jitter(
    keys: &[f32],
    scale: f32,
    t: f32,
    factor: f64,
    uniform: &mut dyn FnMut(f32, f32) -> f32,
) -> f32 {
    let mut result = 0.0f32;
    if keys.len() == 500 {
        let index = (t as f64 * factor + 0.5) as i32;
        result = keys[index as usize];
        result = uniform(result * -scale, scale * result);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convert_write_forwards_extra_and_a4() {
        let seen = std::cell::RefCell::new(Vec::new());
        let r = buffered_convert_write(
            4,
            9,
            Some((555, 666)),
            &mut |size| size as usize + 1000,
            &mut |buf, arg, size| seen.borrow_mut().push((buf, arg, size)),
            &mut |buf, size, extra, a4| {
                seen.borrow_mut()
                    .push((buf, size, extra as u32 + a4 as u32))
            },
            &mut |buf, _| buf as i32,
            &mut |_| {},
        );
        assert_eq!(r, 1004);
        // Fill receives (buffer, fill arg, size); convert receives
        // (buffer, size, extra token, a4) — recorded here as the sum
        // 555 + 666 of the last two. The pre-fix draft passed only
        // (buffer, size) to convert.
        assert_eq!(*seen.borrow(), vec![(1004, 9, 4), (1004, 4, 1221)]);
    }

    #[test]
    fn convert_write_without_extra_skips_convert() {
        let r = buffered_convert_write(
            2,
            0,
            None,
            &mut |size| size as usize,
            &mut |_, _, _| {},
            &mut |_, _, _, _| panic!("convert must not run without extra data"),
            &mut |_, _| 7,
            &mut |_| {},
        );
        assert_eq!(r, 7);
    }

    #[test]
    fn billboard_parse() {
        let tokens = [0x1b5f, 0x1b64, 0x1b5d];
        let mut ti = 0;
        let bytes = [7u8, 255];
        let mut bi = 0;
        let mut reader = TokenReader {
            read_token: &mut || {
                let t = tokens[ti];
                ti += 1;
                t
            },
            read_int: &mut || 0,
            read_byte: &mut || {
                let b = bytes[bi];
                bi += 1;
                b
            },
            read_float: &mut || 0.0,
            read_vec3: &mut || [0.0; 3],
        };
        let leaf = parse_billboard_leaf(&mut reader).unwrap();
        assert_eq!(leaf.byte_at_10, 7);
        assert_eq!(leaf.float_at_44, 1.0);
    }

    #[test]
    fn archive_open_validation() {
        let folders = vec![vec![ArchiveEntry {
            size: 0x4000_0010,
            offset: 0x8000_0020,
        }]];
        // archive flag (state bit3) = true matches offset flag true.
        // archive not compressed (flags bit2 = 0), entry toggled → B.
        let r = open_archive_file(
            &folders,
            0,
            8,
            0,
            0,
            1,
            2,
            &mut |_, _, _, _| 42,
            &mut |b, off, size, a| {
                assert_eq!((b, off, size, a), (2, 0x20, 0x10, 1));
                99
            },
        );
        assert_eq!(r, Some(99));
        let r2 = open_archive_file(
            &folders,
            0,
            0,
            0,
            0,
            1,
            2,
            &mut |_, _, _, _| 42,
            &mut |_, _, _, _| 99,
        );
        assert_eq!(r2, None);
    }

    #[test]
    fn colour_packing() {
        let mut out = 0;
        pack_colour(255, [1.0, 0.0, 0.0], false, 255.0, &mut out);
        // packed = ((0xff00 - 0) << 8 - 0) << 8 - 255
        assert_eq!(out, 0xff00_0000 - 255);
        let mut out2 = 0;
        pack_colour(255, [2.0, -1.0, 0.5], false, 100.0, &mut out2);
        // clamped (1, 0, 0.5): z: (0xff00-50)<<8; y: (-0)<<8; x: -100
        assert_eq!(out2, ((0xff00u32 - 50) << 16) - 100);
    }

    #[test]
    fn open_retry() {
        let mut state = FileOpen {
            file: None,
            mode_field: 1,
            good: false,
            counter_a: 5,
            counter_b: 6,
            counter_c: 7,
            path: "x.bin".to_string(),
        };
        let mut modes: Vec<String> = Vec::new();
        let ok = open_file(
            &mut state,
            false,
            &mut |_, mode| {
                modes.push(mode.to_string());
                if mode == "wb" {
                    Some(3)
                } else if modes.len() >= 3 {
                    Some(4)
                } else {
                    None
                }
            },
            &mut |_| {},
            &mut |s| s.good = true,
        );
        assert!(ok);
        assert_eq!(modes, vec!["r+b", "wb", "r+b"]);
        assert_eq!(state.file, Some(4));
        assert_eq!((state.counter_a, state.counter_b, state.counter_c), (0, 0, 0));
    }

    #[test]
    fn jitter_gate() {
        let keys = vec![2.0f32; 500];
        let v = curve_jitter(&keys, 3.0, 0.0, 499.0, &mut |lo, hi| {
            assert_eq!((lo, hi), (-6.0, 6.0));
            1.5
        });
        assert_eq!(v, 1.5);
        let short = vec![2.0f32; 10];
        assert_eq!(curve_jitter(&short, 3.0, 0.0, 499.0, &mut |_, _| 9.0), 0.0);
    }
}
