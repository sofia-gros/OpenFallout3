//! Buffer transforms drafted from the 0x00de0000 canon block
//! (ledger G351): bounds splitting, nearest-entry scan, registry
//! insertion, and the copy/advance transforms.

/// One bounds entry for the 0x00df33b0 trace: unsigned-short minimum
/// and maximum per axis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BndEntry {
    pub minimum: [u16; 3],
    pub maximum: [u16; 3],
}

/// Split result of the 0x00df33b0 trace.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BndSplit {
    pub right_minimum: u16,
    pub left_maximum: u16,
    pub axis: u32,
    pub middle: i32,
}

/// Buffer identity pair written by the 0x00df33b0 trace: the swapped
/// descriptor's destination becomes the source buffer and its source
/// becomes the destination buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwappedBuffers {
    pub destination: usize,
    pub source: usize,
}

/// Original address 0x00df33b0: pick the axis with the largest extent
/// (ties resolve toward z), compute the mean of the per-entry axis
/// midpoints, count entries whose minimum <= mean (left) and whose
/// maximum >= mean (right); when every entry is on both sides,
/// return 1 without writing anything. Otherwise partition the
/// entries into the destination buffer (degenerate splits copy the
/// first half left and the rest right; otherwise entries go left or
/// right by the branch rules), tracking the left maximum and right
/// minimum, then fill the split record and swap the buffer
/// identities. Returns 0.
#[allow(clippy::too_many_arguments)]
pub fn split_bounds(
    source: &[BndEntry],
    destination: &mut [BndEntry],
    source_id: usize,
    destination_id: usize,
    begin: i32,
    end: i32,
    split: &mut BndSplit,
    swapped: &mut SwappedBuffers,
    bounds: &BndEntry,
) -> i32 {
    let count = end - begin;
    let extent_x = bounds.maximum[0].wrapping_sub(bounds.minimum[0]);
    let extent_y = bounds.maximum[1].wrapping_sub(bounds.minimum[1]);
    let extent_z = bounds.maximum[2].wrapping_sub(bounds.minimum[2]);
    let axis: usize = if extent_x > extent_y {
        if extent_z < extent_x {
            0
        } else {
            2
        }
    } else if extent_z < extent_y {
        1
    } else {
        2
    };
    let input = begin as usize;
    let mut left_count: i32 = 0;
    let mut right_count: i32 = 0;
    let mut sum: i32 = 0;
    for i in 0..count {
        let e = &source[input + i as usize];
        sum += ((e.minimum[axis] as i32 + e.maximum[axis] as i32) >> 1) as i32;
    }
    let mean = sum / count;
    for i in 0..count {
        let e = &source[input + i as usize];
        if (e.minimum[axis] as i32) <= mean {
            left_count += 1;
        }
        if (e.maximum[axis] as i32) >= mean {
            right_count += 1;
        }
    }
    let degenerate = left_count == 0 || right_count == 0;
    if left_count == right_count && left_count == count {
        return 1;
    }
    let mut right_minimum: u16 = bounds.maximum[axis];
    let mut left_maximum: u16 = bounds.minimum[axis];
    let middle: i32;
    let mut left = begin as usize;
    if degenerate {
        middle = begin + (count >> 1);
        let mut i: i32 = 0;
        while i < (count >> 1) {
            let e = source[input + i as usize];
            destination[left] = e;
            if left_maximum <= e.maximum[axis] {
                left_maximum = e.maximum[axis];
            }
            i += 1;
            left += 1;
        }
        while i < count {
            let e = source[input + i as usize];
            destination[left] = e;
            if right_minimum >= e.minimum[axis] {
                right_minimum = e.minimum[axis];
            }
            i += 1;
            left += 1;
        }
    } else if left_count < right_count {
        middle = begin + left_count;
        let mut right = middle as usize;
        for i in 0..count {
            let e = source[input + i as usize];
            let minimum = e.minimum[axis];
            let maximum = e.maximum[axis];
            if (minimum as i32) > mean {
                destination[right] = e;
                right += 1;
                if right_minimum >= minimum {
                    right_minimum = minimum;
                }
            } else {
                destination[left] = e;
                left += 1;
                if left_maximum <= maximum {
                    left_maximum = maximum;
                }
            }
        }
    } else {
        middle = begin + (count - right_count);
        let mut right = middle as usize;
        for i in 0..count {
            let e = source[input + i as usize];
            let minimum = e.minimum[axis];
            let maximum = e.maximum[axis];
            if (maximum as i32) >= mean {
                destination[right] = e;
                right += 1;
                if right_minimum >= minimum {
                    right_minimum = minimum;
                }
            } else {
                destination[left] = e;
                left += 1;
                if left_maximum <= maximum {
                    left_maximum = maximum;
                }
            }
        }
    }
    split.right_minimum = right_minimum;
    split.left_maximum = left_maximum;
    split.axis = axis as u32;
    split.middle = middle;
    swapped.destination = source_id;
    swapped.source = destination_id;
    0
}

/// One distance entry for the nearest-entry scan.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DistanceEntry {
    pub distance: f32,
}

/// Original address 0x00a7ff40: scan from the second entry onward
/// (the loop counter runs num_entries - 2 down to 0), keeping the
/// entry with the strictly smallest distance; returns the index of
/// the nearest entry. The original reads the first entry's distance
/// unconditionally, so an empty list has no defined result there;
/// here an empty list returns 0.
pub fn nearest_entry(entries: &[DistanceEntry]) -> usize {
    if entries.is_empty() {
        return 0;
    }
    let mut best: usize = 0;
    let mut best_dist = entries[0].distance;
    let mut i: i32 = entries.len() as i32 - 2;
    let mut e: usize = 0;
    while i >= 0 {
        e += 1;
        let d = entries[e].distance;
        if d < best_dist {
            best_dist = d;
            best = e;
        }
        i -= 1;
    }
    best
}

/// Key/value registry pair (value is an opaque token).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegistryPair {
    pub value: usize,
    pub key: i32,
}

/// Original address 0x00de30a0: scan the pairs in order and return
/// at the first key match; when no key matches, append the new pair
/// at the back.
pub fn registry_add_unique(pairs: &mut Vec<RegistryPair>, value: usize, key: i32) {
    for p in pairs.iter() {
        if p.key == key {
            return;
        }
    }
    pairs.push(RegistryPair { value, key });
}

/// Advance state read and updated by the 0x00df9880 trace.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AdvanceState {
    pub kind: i32,
    pub unk20: i32,
    pub unk24: i32,
    pub unk28: i32,
    pub unk30: i32,
}

/// Original address 0x00df9880: copy 32 ints from source to
/// destination in groups of four (8 iterations), then by kind:
/// kind 0, when unk28 > unk20, stores unk20 into dst[10], subtracts
/// it from unk28, adds unk20 * 80 to unk24, and returns 1 (else 0);
/// kind 1 does the same with * 64 and also zeroes unk30; any other
/// kind returns 0.
pub fn copy_and_advance(src: &[i32; 32], dst: &mut [i32; 32], state: &mut AdvanceState) -> u32 {
    let mut s: usize = 0;
    let mut d: usize = 0;
    let mut i: i32 = 8;
    loop {
        dst[d] = src[s];
        dst[d + 1] = src[s + 1];
        dst[d + 2] = src[s + 2];
        dst[d + 3] = src[s + 3];
        s += 4;
        d += 4;
        i -= 1;
        if i <= 0 {
            break;
        }
    }
    match state.kind {
        0 => {
            if state.unk28 > state.unk20 {
                dst[0x28 / 4] = state.unk20;
                state.unk28 -= state.unk20;
                state.unk24 += state.unk20 * 80;
                return 1;
            }
            0
        }
        1 => {
            if state.unk28 > state.unk20 {
                dst[0x28 / 4] = state.unk20;
                state.unk28 -= state.unk20;
                state.unk24 += state.unk20 * 64;
                state.unk30 = 0;
                return 1;
            }
            0
        }
        _ => 0,
    }
}

/// Original address 0x00df7d00: copy the twelve int fields at
/// offsets 0x14, 0x1c, 0x10, 0x20, 0x24, 0x38, 0x28, 0x2c, 0x30,
/// 0x3c, 0x34, 0x40 (word indices 5, 7, 4, 8, 9, 14, 10, 11, 12,
/// 15, 13, 16) from source to destination, in that order.
pub fn copy_fields_12(src: &[i32; 17], dst: &mut [i32; 17]) {
    dst[5] = src[5];
    dst[7] = src[7];
    dst[4] = src[4];
    dst[8] = src[8];
    dst[9] = src[9];
    dst[14] = src[14];
    dst[10] = src[10];
    dst[11] = src[11];
    dst[12] = src[12];
    dst[15] = src[15];
    dst[13] = src[13];
    dst[16] = src[16];
}

/// Original addresses 0x00a7e080 and 0x00df9b20 (same trace at
/// both): take t from the random-value seam, compute
/// a = (t + a) * (b - a) with the original a on both sides, and
/// store the result into out[0], out[1], out[2] in order.
pub fn write_float_to_vector(a: f32, b: f32, next_t: &dyn Fn() -> f32, out: &mut [f32]) {
    let t = next_t();
    let a = (t + a) * (b - a);
    out[0] = a;
    out[1] = a;
    out[2] = a;
}

/// Original address 0x00df9b20: identical trace to 0x00a7e080.
pub fn write_float_to_vector_twin(a: f32, b: f32, next_t: &dyn Fn() -> f32, out: &mut [f32]) {
    write_float_to_vector(a, b, next_t, out);
}
