//! Fourteenth batch: compressed-archive construction, sound-handle
//! resolution, substream read, manager initialisation, audio calls.

/// Inflate-stream state fields touched by the archive constructor.
#[derive(Default)]
pub struct InflateStreamState {
    pub allocate: usize,
    pub release: usize,
    pub opaque: usize,
    pub input_available: u32,
    pub next_input: usize,
    pub state_offset: usize,
}

/// Compressed archive state after construction.
pub struct CompressedArchive {
    pub read_fn: usize,
    pub write_fn: usize,
    pub compressed_size: u32,
    pub stream: Option<usize>,
    pub stream_state: InflateStreamState,
    pub buffer: Option<usize>,
    pub capacity: u32,
    pub compressed_pos: u32,
    pub uncompressed_pos: u32,
}

/// Compressed archive construction: the base is constructed through
/// the seam; the read/write function pointers install; the
/// compressed size is read through the header seam (which clamps to
/// the buffered limit and advances the position, per the base's
/// inline reader over the drafted buffered read); the inflate
/// stream block of 0x1be0 bytes is allocated and its fields zeroed
/// with the state pointer set just past the 0x38-byte header. A
/// failed initialise ends and frees the stream and leaves it null;
/// otherwise the capacity is the smaller of the compressed size and
/// the global limit, the buffer is allocated, and both positions
/// zero.
#[allow(clippy::too_many_arguments)]
pub fn construct_compressed_archive(
    read_fn_token: usize,
    write_fn_token: usize,
    global_limit: u32,
    base_construct: &mut dyn FnMut(),
    read_header: &mut dyn FnMut(&mut u32),
    alloc: &mut dyn FnMut(u32) -> usize,
    inflate_init: &mut dyn FnMut(usize) -> i32,
    inflate_end: &mut dyn FnMut(usize),
    heap_free: &mut dyn FnMut(usize),
) -> CompressedArchive {
    base_construct();
    let mut out = CompressedArchive {
        read_fn: read_fn_token,
        write_fn: write_fn_token,
        compressed_size: 0,
        stream: None,
        stream_state: InflateStreamState::default(),
        buffer: None,
        capacity: 0,
        compressed_pos: 0,
        uncompressed_pos: 0,
    };
    read_header(&mut out.compressed_size);
    let allocation = alloc(0x1be0);
    out.stream = Some(allocation);
    out.stream_state.allocate = 0;
    out.stream_state.release = 0;
    out.stream_state.opaque = 0;
    out.stream_state.input_available = 0;
    out.stream_state.next_input = 0;
    out.stream_state.state_offset = allocation + 0x38;
    if inflate_init(allocation) != 0 {
        inflate_end(allocation);
        heap_free(allocation);
        out.stream = None;
    } else {
        out.capacity = if out.compressed_size < global_limit {
            out.compressed_size
        } else {
            global_limit
        };
        out.buffer = Some(alloc(out.capacity));
        out.compressed_pos = 0;
        out.uncompressed_pos = 0;
    }
    out
}

/// Key presence check: the lookup seam yields a node; presence
/// requires the node's key to equal the query key.
pub fn key_present(
    key: u32,
    lookup: &mut dyn FnMut(u32) -> Option<u32>,
) -> bool {
    match lookup(key) {
        Some(node_key) => node_key == key,
        None => false,
    }
}

/// Audio forward with code 0x3c and the second argument repeated.
pub fn audio_call_repeat_second(call: crate::wv_b03::batch9::AudioCall, origin: [f32; 3], a: i32, b: i32) {
    call(0x3c, a, b, b, None, origin);
}

/// Audio forward with code 0x18 and rotated arguments (c, a, b).
pub fn audio_call_rotated(
    call: crate::wv_b03::batch9::AudioCall,
    origin: [f32; 3],
    a: i32,
    b: i32,
    c: i32,
) {
    call(0x18, c, a, b, None, origin);
}

/// Sound handle value (default: id -1, flag false, state 0).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SoundHandleValue {
    pub id: i32,
    pub flag: bool,
    pub state: i32,
}

pub const DEFAULT_HANDLE: SoundHandleValue = SoundHandleValue {
    id: -1,
    flag: false,
    state: 0,
};

/// Sound-handle resolution by name: only when the global byte is
/// set and a lookup function exists and it succeeds do the flags
/// adjust — bit 0x8000000 adds 0x8000001; bit 0x2000000 replaces the
/// low nibble region with (flags & ~0x10) | 0x2000000; else bit
/// 0x4000000 does the same with 0x4000000 — and the create seam
/// produces the handle from (path, flags, value). All other paths
/// return the default handle.
pub fn resolve_sound_handle(
    name: &str,
    flags: u32,
    global_enabled: u8,
    lookup: Option<
        &mut dyn FnMut(&str, &mut String, &mut u32, &mut i32) -> bool,
    >,
    create: &mut dyn FnMut(&str, u32, i32) -> SoundHandleValue,
) -> SoundHandleValue {
    let mut out_flags = 0u32;
    if global_enabled != 0 {
        if let Some(lookup) = lookup {
            let mut value = 0i32;
            let mut path = String::new();
            if lookup(name, &mut path, &mut out_flags, &mut value) {
                let mut flags = flags;
                if (out_flags & 0x8000000) != 0 {
                    flags |= 0x8000001;
                }
                if (out_flags & 0x2000000) != 0 {
                    flags = (flags & !0x10) | 0x2000000;
                } else if (out_flags & 0x4000000) != 0 {
                    flags = (flags & !0x10) | 0x4000000;
                }
                return create(&path, flags, value);
            }
        }
    }
    DEFAULT_HANDLE
}

/// Parent stream state for the substream read.
pub struct ParentStream {
    pub buffered_pos: i32,
    pub pos: i32,
}

impl ParentStream {
    pub fn position(&self) -> i32 {
        if self.buffered_pos == -1 {
            self.pos
        } else {
            self.buffered_pos
        }
    }
}

/// Substream read: the parent's lock is taken (the original takes
/// it only when a parent exists but then dereferences the parent
/// unconditionally, so a parent is required here); the target
/// position is this stream's position plus its base offset; the
/// parent seeks when its position differs; the read fills through
/// the seam for this stream's size; this position advances by the
/// read count; the lock releases.
pub fn substream_read(
    own: &ParentStream,
    base_offset: i32,
    size: u32,
    parent: &mut ParentStream,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    parent_seek: &mut dyn FnMut(&mut ParentStream, i32, i32),
    parent_read: &mut dyn FnMut(&mut ParentStream, u32) -> u32,
    own_pos: &mut i32,
) -> u32 {
    lock();
    let pos = own.position() + base_offset;
    if parent.position() != pos {
        parent_seek(parent, pos, 0);
    }
    let read = parent_read(parent, size);
    *own_pos += read as i32;
    unlock();
    read
}

/// Audio forward with code 0x3b and rotated arguments (a, c, b);
/// always returns true.
pub fn audio_call_rotated_true(
    call: crate::wv_b03::batch9::AudioCall,
    origin: [f32; 3],
    a: i32,
    b: i32,
    c: i32,
) -> bool {
    call(0x3b, a, c, b, None, origin);
    true
}

/// Audio forward with code 0x10 and the seconds scaled by 1000
/// (double multiply, int truncation); always returns true.
pub fn audio_call_seconds(
    call: crate::wv_b03::batch9::AudioCall,
    origin: [f32; 3],
    a: i32,
    seconds: f32,
) -> bool {
    call(0x10, a, (seconds as f64 * 1000.0) as i32, 0, None, origin);
    true
}

/// Audio forward with code 0x38, no values, and an explicit
/// position (the sound pointer argument is null).
pub fn audio_call_at_position(call: crate::wv_b03::batch9::AudioCall, position: [f32; 3]) {
    call(0x38, 0, 0, 0, None, position);
}

/// Audio manager field initialisation (member constructions are
/// implicit): the assignments run in the original's order, with the
/// tick seam providing last_tick.
#[derive(Default)]
pub struct ManagerFields {
    pub volume_a: f32,
    pub volume_b: f32,
    pub unknown_114: u32,
    pub precache_completed: bool,
    pub volume_c: f32,
    pub volume_d: f32,
    pub initialized: u32,
    pub volume_e: f32,
    pub state: u32,
    pub volume_f: f32,
    pub enabled: u32,
    pub elapsed: f32,
    pub pending_flags: u32,
    pub unknown_118: u32,
    pub unknown_134: u32,
    pub updating: bool,
    pub unknown_a4: u32,
    pub last_tick: u32,
    pub muted: bool,
    pub paused: bool,
}

pub fn initialise_manager_fields(tick: &mut dyn FnMut() -> u32) -> ManagerFields {
    let mut f = ManagerFields::default();
    f.volume_a = 0.0;
    f.volume_b = 0.0;
    f.unknown_114 = 0;
    f.precache_completed = false;
    f.volume_c = 0.0;
    f.volume_d = 0.0;
    f.initialized = 1;
    f.volume_e = 0.0;
    f.state = 0;
    f.volume_f = 0.0;
    f.enabled = 1;
    f.elapsed = 0.0;
    f.pending_flags = 0;
    f.unknown_118 = 0;
    f.unknown_134 = 0;
    f.updating = false;
    f.unknown_a4 = 0;
    f.last_tick = tick();
    f.muted = false;
    f.paused = false;
    f
}

/// Position store with child forward: the position field takes the
/// value; a present child receives it with update flag 1.
pub fn set_position_forward(
    position: &mut [f32; 3],
    value: [f32; 3],
    child: Option<usize>,
    child_set: &mut dyn FnMut(usize, [f32; 3], i32),
) {
    *position = value;
    if let Some(child) = child {
        child_set(child, value, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_ctor_failure_path() {
        let mut freed = Vec::new();
        let out = construct_compressed_archive(
            11,
            22,
            1000,
            &mut || {},
            &mut |size| *size = 500,
            &mut |n| {
                assert_eq!(n, 0x1be0);
                64
            },
            &mut |_| 1,
            &mut |_| {},
            &mut |p| freed.push(p),
        );
        assert_eq!(out.stream, None);
        assert_eq!(freed, vec![64]);
        assert_eq!(out.stream_state.state_offset, 64 + 0x38);
    }

    #[test]
    fn handle_resolution() {
        let default = resolve_sound_handle("n", 0x10, 0, None, &mut |_, _, _| SoundHandleValue {
            id: 5,
            flag: true,
            state: 2,
        });
        assert_eq!(default, DEFAULT_HANDLE);
        let resolved = resolve_sound_handle(
            "n",
            0x10,
            1,
            Some(&mut |_, path, out_flags, value| {
                *path = "p".to_string();
                *out_flags = 0x2000000;
                *value = 7;
                true
            }),
            &mut |path, flags, value| {
                assert_eq!(path, "p");
                assert_eq!(flags, 0x2000000);
                assert_eq!(value, 7);
                SoundHandleValue {
                    id: 5,
                    flag: true,
                    state: 2,
                }
            },
        );
        assert_eq!(resolved.id, 5);
    }

    #[test]
    fn substream_positions() {
        let own = ParentStream {
            buffered_pos: -1,
            pos: 40,
        };
        let mut parent = ParentStream {
            buffered_pos: -1,
            pos: 0,
        };
        let mut own_pos = 40;
        let mut seeks = Vec::new();
        let read = substream_read(
            &own,
            100,
            30,
            &mut parent,
            &mut || {},
            &mut || {},
            &mut |p, pos, whence| {
                seeks.push((pos, whence));
                p.pos = pos;
            },
            &mut |_, size| size,
            &mut own_pos,
        );
        assert_eq!(read, 30);
        assert_eq!(seeks, vec![(140, 0)]);
        assert_eq!(own_pos, 70);
    }

    #[test]
    fn manager_init() {
        let f = initialise_manager_fields(&mut || 4242);
        assert_eq!(f.initialized, 1);
        assert_eq!(f.enabled, 1);
        assert_eq!(f.last_tick, 4242);
        assert!(!f.muted && !f.paused);
    }
}
