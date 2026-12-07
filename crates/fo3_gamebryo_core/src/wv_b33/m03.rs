//! Third group: dispatch helpers, colour sampling, object
//! construction, block comparison/copying, key-data load/save
//! plumbing and small vector helpers.

use crate::wv_b33::model::{Vec3, Vec4};

/// Canon line 1509: run the animation callback, then call the
/// inner object at byte offset +4 of the source.
pub fn dispatch_to_source_inner(
    target: u32,
    source: u32,
    call_callback: &mut dyn FnMut(u32, u32),
    inner_call: &mut dyn FnMut(u32, u32),
) {
    call_callback(target, source);
    inner_call(source + 4, target);
}

fn read_f32(buf: &[u8], off: usize) -> f32 {
    f32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}

/// Canon line 5022: sample a colour key. Keys are strided records
/// with the time at +0 and the four colour components at +4.
/// Out-of-range times clamp; count zero yields the seam-supplied
/// default colour; otherwise the interpolation seam runs with a
/// zero-initialised index passed by value.
#[allow(clippy::too_many_arguments)]
pub fn sample_color_key(
    keys: &[u8],
    time: f32,
    key_type: u32,
    count: u32,
    key_size: u8,
    default_color: [f32; 4],
    interpolate: &mut dyn FnMut(f32, &[u8], u32, u32, u32, u8) -> [f32; 4],
) -> [f32; 4] {
    if count != 0 {
        let stride = key_size as usize;
        let color_at = |off: usize| {
            [
                read_f32(keys, off + 4),
                read_f32(keys, off + 8),
                read_f32(keys, off + 12),
                read_f32(keys, off + 16),
            ]
        };
        if time < read_f32(keys, 0) {
            return color_at(0);
        }
        let last = (count as usize - 1) * stride;
        if time > read_f32(keys, last) {
            return color_at(last);
        }
        let idx = 0u32;
        return interpolate(time, keys, key_type, count, idx, key_size);
    }
    default_color
}

/// A 0x48-byte object initialised by the constructor below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitState {
    pub bytes: [u8; 0x48],
}

impl Default for InitState {
    fn default() -> Self {
        Self { bytes: [0; 0x48] }
    }
}

impl InitState {
    pub fn set_word(&mut self, offset: usize, value: u32) {
        self.bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
}

/// Canon line 274: construction — the inner four-vector at +4 is
/// set to all zeros through the seam, then the word stores run in
/// canon order (0x14, 0x18, 0x1c, 0x30, 0x34, 0x38, 0x20, 0x24,
/// 0x28, 0x3c, 0x40, 0x44), then the three byte stores at
/// 0x2c..0x2e.
pub fn construct_init_state(
    state: &mut InitState,
    set_inner_zero: &mut dyn FnMut(&mut InitState),
) {
    set_inner_zero(state);
    for off in [
        0x14usize, 0x18, 0x1c, 0x30, 0x34, 0x38, 0x20, 0x24, 0x28, 0x3c, 0x40, 0x44,
    ] {
        state.set_word(off, 0);
    }
    state.bytes[0x2c] = 0;
    state.bytes[0x2d] = 0;
    state.bytes[0x2e] = 0;
}

/// One euler channel descriptor for the rotation interpolation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EulerChannel {
    pub keys_handle: u32,
    pub stride: u32,
    pub count: u32,
    pub index: u32,
    pub key_type: u32,
}

/// Canon line 5063: interpolate the three euler channels (a null
/// key pointer yields angle 0.0 for that channel), then build the
/// result quaternion from the three angles through the seam.
pub fn interpolate_euler_channels(
    channels: &mut [EulerChannel; 3],
    time: f32,
    result: u32,
    interpolate_channel: &mut dyn FnMut(f32, u32, u32, u32, &mut u32, u32) -> f32,
    from_angle_axes: &mut dyn FnMut(u32, f32, f32, f32),
) {
    let mut angles = [0.0f32; 3];
    for i in 0..3 {
        if channels[i].keys_handle == 0 {
            angles[i] = 0.0;
        } else {
            let ch = &mut channels[i];
            angles[i] = interpolate_channel(
                time,
                ch.stride,
                ch.count,
                ch.keys_handle,
                &mut ch.index,
                ch.key_type,
            );
        }
    }
    from_angle_axes(result, angles[0], angles[1], angles[2]);
}

/// The block compared by the block-equality helper: three channels
/// of (count, type index, point word, base word).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompareBlock {
    pub count: [u32; 3],
    pub index: [u32; 3],
    pub point: [u32; 3],
    pub base: [u32; 3],
}

/// Canon line 5094: block equality. Per channel: count, index and
/// point words must match; then, when the count is positive, the
/// per-element comparison runs through the table seam with
/// wrapping arithmetic, left value first.
pub fn compare_blocks(
    left: &CompareBlock,
    right: &CompareBlock,
    compare_element: &mut dyn FnMut(u32, u32, u32) -> bool,
) -> bool {
    for i in 0..3 {
        if left.count[i] != right.count[i] {
            return false;
        }
        if left.index[i] != right.index[i] {
            return false;
        }
        if left.point[i] != right.point[i] {
            return false;
        }
        if left.count[i] > 0 {
            for j in 0..left.count[i] {
                let right_value = right
                    .point[i]
                    .wrapping_mul(j)
                    .wrapping_add(right.base[i]);
                let left_value = left.point[i].wrapping_mul(j).wrapping_add(left.base[i]);
                if !compare_element(left.index[i], left_value, right_value) {
                    return false;
                }
            }
        }
    }
    true
}

/// Key-data header shared by the copy and load helpers: per-channel
/// counts, type indices, key sizes and data handles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyDataHeader {
    pub num_keys: [u32; 3],
    pub key_type: [u32; 3],
    pub key_size: [u8; 3],
    pub key_data: [u32; 3],
}

/// Canon line 4799: copy key data. Per channel: copy count and
/// type; when the count is positive, create the destination array
/// through the create-table seam and copy each element through the
/// copy-table seam with the two sides' own key sizes.
pub fn copy_key_data(
    dest: &mut KeyDataHeader,
    src: &KeyDataHeader,
    create_keys: &mut dyn FnMut(u32, u32) -> u32,
    copy_key: &mut dyn FnMut(u32, u32, u32),
) {
    for i in 0..3 {
        dest.num_keys[i] = src.num_keys[i];
        dest.key_type[i] = src.key_type[i];
        let num = src.num_keys[i];
        if num != 0 {
            let ty = src.key_type[i];
            dest.key_data[i] = create_keys(ty, num);
            for j in 0..num {
                copy_key(
                    ty,
                    dest.key_data[i] + j * dest.key_size[i] as u32,
                    src.key_data[i] + j * src.key_size[i] as u32,
                );
            }
        }
    }
}

/// Canon line 4491: dispatch up to three entry callbacks from a
/// data block. Entries are words at +0x30; for each nonzero entry,
/// the value word is seven words before the entry, the slot word
/// four words before it, and the flag byte sits at +0x2c + index.
/// The callback is selected from the table seam by slot.
pub fn dispatch_entry_callbacks(
    data: &[u8],
    call_entry: &mut dyn FnMut(u32, u32, i32, u8),
) {
    let word = |off: usize| u32::from_le_bytes(data[off..off + 4].try_into().unwrap());
    let mut index = 0usize;
    loop {
        let entry_off = 0x30 + index * 4;
        let target = word(entry_off);
        if target != 0 {
            let flag = data[0x2c + index];
            let value = word(entry_off - 28) as i32;
            let slot = word(entry_off - 16);
            call_entry(slot, target, value, flag);
        }
        index += 1;
        if index >= 3 {
            break;
        }
    }
}

/// The four int arrays of the lazily-built update element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UpdateElement {
    pub a14: [i32; 3],
    pub a20: [i32; 3],
    pub a30: [i32; 3],
    pub a3c: [i32; 3],
}

/// Canon line 1561: lazily build the update element on first use
/// (allocation seam supplies it, or yields none), then run the
/// three channel updates. A channel with a zero count word is
/// skipped; otherwise its update function runs through the table
/// seam and both words are stored back, with the third array
/// cleared for that channel. Returns whether any update fired.
pub fn update_array_elements(
    holder: &mut Option<UpdateElement>,
    flag: &mut i32,
    time: f32,
    allocate_element: &mut dyn FnMut() -> Option<UpdateElement>,
    update_channel: &mut dyn FnMut(i32, f32, &mut i32, &mut i32) -> bool,
) -> bool {
    if *flag == 0 {
        *holder = allocate_element();
        *flag = 1;
    }
    let arr = match holder.as_mut() {
        Some(a) => a,
        None => return false,
    };
    let mut fired = false;
    for i in 0..3usize {
        let mut f = arr.a30[i];
        let mut n = arr.a14[i];
        if n != 0 {
            let r = update_channel(arr.a20[i], time, &mut f, &mut n);
            if r {
                fired = true;
            }
            arr.a14[i] = n;
            arr.a30[i] = f;
            arr.a3c[i] = 0;
        }
    }
    fired
}

/// Canon line 1794: load key data. Streams older than the pinned
/// version word 0x0A010068 first skip one unused word. Per channel:
/// load the count; when positive, load the type, take the key size
/// from the size-table seam and load the array through the
/// load-table seam.
pub fn load_key_data(
    header: &mut KeyDataHeader,
    file_version: u32,
    load_u32: &mut dyn FnMut(&mut u32),
    key_size_of: &mut dyn FnMut(u32) -> u8,
    load_keys: &mut dyn FnMut(u32, u32) -> u32,
) {
    if file_version < 0x0A01_0068 {
        let mut unused = 0u32;
        load_u32(&mut unused);
    }
    for i in 0..3 {
        load_u32(&mut header.num_keys[i]);
        if header.num_keys[i] > 0 {
            let mut ty = 0u32;
            load_u32(&mut ty);
            header.key_type[i] = ty;
            header.key_size[i] = key_size_of(ty);
            header.key_data[i] = load_keys(ty, header.num_keys[i]);
        }
    }
}

/// Canon line 1999: read one block of three channels (18 words).
/// Per channel: read the count word; when positive, read the type
/// word three words later and run the load seam with the data word
/// seven words after the count.
pub fn read_block_entries(
    block: &mut [u32; 18],
    read_word: &mut dyn FnMut(&mut u32),
    load_entry: &mut dyn FnMut(u32, u32, u32),
) {
    for i in 0..3usize {
        read_word(&mut block[i]);
        if block[i] > 0 {
            read_word(&mut block[i + 3]);
            let ty = block[i + 3];
            let data_word = block[i + 7];
            let count = block[i];
            load_entry(ty, data_word, count);
        }
    }
}

/// Canon line 32: read `count` consecutive 0x48-byte blocks (18
/// words each) starting at the given block index.
pub fn read_block_range(
    blocks: &mut [u32],
    first_block: usize,
    count: u32,
    read_word: &mut dyn FnMut(&mut u32),
    load_entry: &mut dyn FnMut(u32, u32, u32),
) {
    for i in 0..count as usize {
        let start = (first_block + i) * 18;
        let mut block: [u32; 18] = blocks[start..start + 18].try_into().unwrap();
        read_block_entries(&mut block, read_word, load_entry);
        blocks[start..start + 18].copy_from_slice(&block);
    }
}

/// Canon line 2037: quaternion interpolation —
/// out = second * t + first * (1 - t), in that store order.
pub fn interpolate_quaternion(t: f32, first: Vec4, second: Vec4) -> Vec4 {
    let inverse = 1.0 - t;
    let left = first * inverse;
    let right = second * t;
    right + left
}

/// Canon line 4850: dispatch to successive 20-byte records,
/// `count` times.
pub fn dispatch_byte_records(
    target: u32,
    mut source: u32,
    count: u32,
    call_callback: &mut dyn FnMut(u32, u32),
    inner_call: &mut dyn FnMut(u32, u32),
) {
    let mut remaining = count;
    while remaining > 0 {
        dispatch_to_source_inner(target, source, call_callback, inner_call);
        source += 20;
        remaining -= 1;
    }
}

/// Canon line 79: copy two floats.
pub fn copy_float2(dest: &mut [f32; 2], src: &[f32; 2]) {
    dest[0] = src[0];
    dest[1] = src[1];
}

/// Canon line 2056: scalar helper over the two points' y
/// components only.
pub fn evaluate_point_y(
    s: f32,
    a: Vec3,
    b: Vec3,
    helper: &mut dyn FnMut(f32, f32, f32) -> f32,
) -> f32 {
    helper(s, a.y, b.y)
}

/// Canon line 2074: create `count` elements through the allocation
/// seam and initialise each with `x`, in index order.
pub fn create_initialized_elems(
    x: i32,
    count: u32,
    allocate_array: &mut dyn FnMut(u32) -> u32,
    init_element: &mut dyn FnMut(u32, u32, i32),
) -> u32 {
    let items = allocate_array(count);
    for i in 0..count {
        init_element(items, i, x);
    }
    items
}

/// Canon line 3610: write the enabled flag of each of `count`
/// entries, in index order.
pub fn write_entry_flags(
    entries: u32,
    count: u32,
    entry_size: u32,
    write_flag: &mut dyn FnMut(u32),
) {
    for i in 0..count {
        write_flag(entries + i * entry_size);
    }
}

/// An 8-byte float key: time and value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatKey8 {
    pub time: f32,
    pub value: f32,
}

/// Canon line 4526: insert an 8-byte float key. The byte-copy steps
/// of canon are the Vec moves here; the value comes from the
/// interpolation seam (type word 1). The old array is released
/// through the seam after the count grows.
pub fn insert_float_key(
    keys: &mut Vec<FloatKey8>,
    time: f32,
    find_index: &mut dyn FnMut(f32, &[FloatKey8]) -> Option<usize>,
    value_at_time: &mut dyn FnMut(f32, &[FloatKey8]) -> f32,
    release_old_array: &mut dyn FnMut(),
) -> bool {
    let old_count = keys.len();
    let idx = match find_index(time, keys) {
        Some(i) => i,
        None => return false,
    };
    let mut new_keys: Vec<FloatKey8> = Vec::with_capacity(old_count + 1);
    new_keys.extend_from_slice(&keys[..idx]);
    new_keys.push(FloatKey8::default());
    new_keys.extend_from_slice(&keys[idx..]);
    let value = value_at_time(time, keys);
    new_keys[idx].time = time;
    new_keys[idx].value = value;
    release_old_array();
    *keys = new_keys;
    true
}

/// Two-word copy record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CopyBlk16 {
    pub word0: u32,
    pub word1: u32,
}

/// Canon line 2094: copy both words.
pub fn copy_blk16(dest: &mut CopyBlk16, src: &CopyBlk16) {
    dest.word0 = src.word0;
    dest.word1 = src.word1;
}

/// Canon line 21: write the three words of the zero-point global
/// (seam value) into the output.
pub fn write_zero_point(out: &mut [i32; 3], zero_point_words: [u32; 3]) {
    out[0] = zero_point_words[0] as i32;
    out[1] = zero_point_words[1] as i32;
    out[2] = zero_point_words[2] as i32;
}

/// Canon line 5135: vector interpolation — out = to * t + from *
/// (1 - t). (Canon stores the complement into its own pointer
/// local and reads it back; the value is the complement.)
pub fn interpolate_vec3(t: f32, from: Vec3, to: Vec3) -> Vec3 {
    let s = 1.0 - t;
    to * t + from * s
}

/// Canon line 2117: key value difference — result = key1 - key0.
/// The time argument is unused, as in canon.
pub fn key_value_difference(key0: Vec3, key1: Vec3) -> Vec3 {
    key1 - key0
}
