//! Second group of the 005e0000 block: grow-slot family, the bounds
//! flag, the find-run body, stream write/read bodies, and dispatch.

use crate::wv_b15_m1::{array_reserve, ArrayHeader};

/// 0x005eb1c0: the array reserve trace of 0x005eb040 (see m1) on this
/// array type; its reallocate branch returns early with no further
/// statements, so the traces agree.
pub fn array_reserve_b(
    array: &mut ArrayHeader,
    next_capacity: u32,
    copy_count: u32,
    allocate: &dyn Fn(u32) -> u64,
    events: &mut Vec<(&'static str, u32)>,
) {
    array_reserve(array, next_capacity, copy_count, allocate, events);
}

/// Shared grow-slot trace: when size reaches capacity, a zero
/// capacity allocates 4; otherwise the next capacity is
/// capacity + 1024 when capacity exceeds 1024, else capacity * 2,
/// applied through the resize seam. The size then increments and the
/// old size is returned.
pub fn grow_slot(
    size: &mut u32,
    capacity: &mut u32,
    allocate: &dyn Fn(u32) -> u64,
    resize: &dyn Fn(u32, u32),
    events: &mut Vec<(&'static str, u32)>,
) -> u32 {
    if *size == *capacity {
        if *capacity == 0 {
            events.push(("allocate", 4));
            let _ = allocate(4);
            *capacity = 4;
        } else {
            let next = if *capacity > 1024 {
                capacity.wrapping_add(1024)
            } else {
                capacity.wrapping_mul(2)
            };
            resize(next, *size);
            events.push(("resize", next));
            *capacity = next;
        }
    }
    *size = size.wrapping_add(1);
    *size - 1
}

/// 0x005f2550: grow-slot on the array header (data token updated on
/// the allocate path).
pub fn grow_slot_a(array: &mut ArrayHeader, events: &mut Vec<(&'static str, u32)>) -> u32 {
    if array.size == array.capacity {
        if array.capacity == 0 {
            events.push(("allocate", 4));
            array.data = Some(2004);
            array.capacity = 4;
        } else {
            let next = if array.capacity > 1024 {
                array.capacity.wrapping_add(1024)
            } else {
                array.capacity.wrapping_mul(2)
            };
            events.push(("resize", next));
            array.capacity = next;
        }
    }
    array.size = array.size.wrapping_add(1);
    array.size - 1
}

/// 0x005e5350: grow-slot with its own size/capacity fields.
pub fn grow_slot_b(size: &mut u32, capacity: &mut u32, events: &mut Vec<(&'static str, u32)>) -> u32 {
    grow_slot(size, capacity, &|_| 0, &|_, _| {}, events)
}

/// 0x005ebec0: grow-slot; its zero-capacity branch returns from
/// inside, with the same observable result.
pub fn grow_slot_c(count: &mut u32, capacity: &mut u32, events: &mut Vec<(&'static str, u32)>) -> u32 {
    grow_slot(count, capacity, &|_| 0, &|_, _| {}, events)
}

/// 0x005e45a0: sets the node box flag from its extents: an extent
/// below 48 in z clears it; below 96 in z with both x and y below 16
/// also clears it; otherwise it is set.
pub fn bounds_flag(min: [f32; 3], max: [f32; 3]) -> bool {
    let extent = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    if extent[2] < 48.0 {
        return false;
    }
    if extent[2] < 96.0 && extent[0] < 16.0 && extent[1] < 16.0 {
        return false;
    }
    true
}

/// 0x005f1020: finds the run for the value through the find seam
/// (which writes first/last); on failure returns 0. Every element is
/// reset through the reset seam; the run's elements are activated in
/// order; the finish seam decides between 2 and -1.
pub fn find_and_activate(
    element_count: u32,
    find: &dyn Fn(&mut i32, &mut i32) -> bool,
    finish: &dyn Fn() -> bool,
    events: &mut Vec<(&'static str, i32)>,
) -> i32 {
    let mut first: i32 = -1;
    let mut last: i32 = -1;
    if !find(&mut first, &mut last) {
        return 0;
    }
    for i in 0..element_count {
        events.push(("reset", i as i32));
    }
    if first <= last {
        let mut k = first;
        loop {
            events.push(("activate", k));
            if k == last {
                break;
            }
            k += 1;
        }
    }
    if finish() {
        2
    } else {
        -1
    }
}

/// A byte-stream write log: each entry is a write size in order.
pub type WriteLog = Vec<u32>;

/// 0x005fe150: writes the owner byte (1), the value (4), and when not
/// skipped, the element count through the count seam followed by one
/// byte per element.
pub fn write_owner_stream(skip: bool, elements: &[u8], log: &mut WriteLog) {
    log.push(1);
    log.push(4);
    if !skip {
        log.push(elements.len() as u32);
        for _ in elements {
            log.push(1);
        }
    }
}

/// The degree-to-cosine constant of the cosine body.
pub const DEG_TO_RAD: f64 = 0.01745329238474369;

/// 0x005f1140: computes the cosines of the three global angle seams
/// (degrees, converted through double precision, narrowed to float,
/// then the float cosine) and returns true.
pub fn update_cosines(angles: [f32; 3]) -> ([f32; 3], bool) {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        out[i] = ((angles[i] as f64 * DEG_TO_RAD) as f32).cos();
    }
    (out, true)
}

/// A byte cursor for the reader bodies.
pub struct ReadCursor<'a> {
    pub bytes: &'a [u8],
    pub pos: usize,
    pub sizes: Vec<u32>,
}

impl<'a> ReadCursor<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        ReadCursor { bytes, pos: 0, sizes: vec![] }
    }
    pub fn read(&mut self, n: usize) -> &[u8] {
        let s = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        self.sizes.push(n as u32);
        s
    }
    pub fn read_u32(&mut self) -> u32 {
        let b = self.read(4);
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    pub fn read_f32x3(&mut self) -> [f32; 3] {
        let b = self.read(12);
        [
            f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            f32::from_le_bytes([b[4], b[5], b[6], b[7]]),
            f32::from_le_bytes([b[8], b[9], b[10], b[11]]),
        ]
    }
}

/// Fields read by the reader body.
pub struct ReadFields {
    pub kind: u32,
    pub first: u32,
    pub second: u32,
    pub position: [f32; 3],
    pub direction: [f32; 3],
}

/// 0x005fc0b0: reads the type byte, two words, and the position; the
/// direction is read only when the type is 1.
pub fn read_typed_record(cursor: &mut ReadCursor) -> ReadFields {
    let kind = cursor.read(1)[0] as u32;
    let first = cursor.read_u32();
    let second = cursor.read_u32();
    let position = cursor.read_f32x3();
    let mut direction = [0.0; 3];
    if kind == 1 {
        direction = cursor.read_f32x3();
    }
    ReadFields { kind, first, second, position, direction }
}

/// 0x005fece0: reads the kind byte and the trailing word; when the
/// kind is 0, reads the count through the count seam, resizes the
/// buffer through the resize seam (count, 1), and reads one byte per
/// element into the buffer.
pub fn read_byte_array(
    cursor: &mut ReadCursor,
    read_count: &dyn Fn(&mut ReadCursor) -> u32,
    buffer: &mut Vec<u8>,
    events: &mut Vec<(&'static str, u32)>,
) -> (u8, u32) {
    let kind = cursor.read(1)[0];
    let tail = cursor.read_u32();
    if kind == 0 {
        let count = read_count(cursor);
        events.push(("resize", count));
        buffer.clear();
        for _ in 0..count {
            let b = cursor.read(1)[0];
            buffer.push(b);
        }
    }
    (kind, tail)
}

/// 0x005fc040: writes the kind byte (the low byte of the type word),
/// the two trailing words, the 12-byte head, and — when the type word
/// is 1 — the 12-byte direction block.
pub fn write_state_stream(type_word: i32, log: &mut WriteLog) {
    log.push(1);
    log.push(4);
    log.push(4);
    log.push(12);
    if type_word == 1 {
        log.push(12);
    }
}

/// 0x005ff0c0: dispatches through the map: the item must carry a key
/// and an index other than 0xffff; the lookup seam must find a
/// target; the target seam's result is returned.
pub fn dispatch_by_key(
    key: Option<u32>,
    index: u16,
    lookup: &dyn Fn(u32) -> bool,
    target: &dyn Fn() -> bool,
) -> bool {
    if let Some(k) = key {
        if index != 0xffff {
            if lookup(k) {
                return target();
            }
        }
    }
    false
}
