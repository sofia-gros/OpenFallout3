//! Input-device and low-level dispatch helpers. Device operations, tick
//! counts, and critical-section hooks are named seams; offsets, constants,
//! and branch order follow the modelled bodies.

/// Owner block A: a 0x14278-byte buffer followed by one int field.
pub struct BlockA {
    pub field: i32,
}

/// Owner block B: a 0x1b08-byte buffer followed by one int field.
pub struct BlockB {
    pub field: i32,
}

/// Returns block A's trailing field (a plain load-and-return body).
pub fn held_field_getter_a(block: &BlockA) -> i32 {
    block.field
}

/// Returns block B's trailing field (a plain load-and-return body).
pub fn held_field_getter_b(block: &BlockB) -> i32 {
    block.field
}

/// Offset of the entry table inside the owner block.
pub const ENTRY_TABLE_OFFSET: usize = 0x1768;
/// Byte stride of one entry in that table.
pub const ENTRY_STRIDE: usize = 0x2c;

/// Reads the first word of the entry at `index` in a flat owner image whose
/// entry table starts at ENTRY_TABLE_OFFSET.
pub fn entry_value(image: &[u8], index: usize) -> i32 {
    let at = ENTRY_TABLE_OFFSET + index * ENTRY_STRIDE;
    i32::from_le_bytes(image[at..at + 4].try_into().unwrap())
}

/// Force-feedback style record sent to a device: size 0x14, flags 0x10,
/// value scaled by the shared scale constant (a named seam value).
pub struct FeedbackRecord {
    pub size: u32,
    pub flags: u32,
    pub first: u32,
    pub second: u32,
    pub value: u32,
}

pub fn feedback_record(value: f32, scale: f64) -> FeedbackRecord {
    FeedbackRecord {
        size: 0x14,
        flags: 0x10,
        first: 0,
        second: 0,
        value: (value * scale as f32) as u32,
    }
}

/// Drains buffered device data: only when a device is present, with an
/// object size of 0x14, a null buffer, an in/out count starting at
/// u32::MAX, and flags 0. The seam receives exactly those arguments.
pub fn drain_device_data(
    has_device: bool,
    get_device_data: &mut dyn FnMut(u32, bool, &mut u32, u32),
) {
    if has_device {
        let mut count = 0xffff_ffffu32;
        get_device_data(0x14, false, &mut count, 0);
    }
}

/// Recreates a device: unacquire and release the old one, create a
/// replacement through the root, then set cooperative level 6 (exclusive,
/// flag bit 3 set) or 5 (non-exclusive, bit 3 cleared), and finally apply
/// the data format. When creation fails nothing further happens and the
/// old device pointer stays in place (modelled by the seam state).
pub struct DeviceSeams<'a> {
    pub unacquire: &'a mut dyn FnMut(),
    pub release: &'a mut dyn FnMut(),
    /// Returns true on successful creation.
    pub create: &'a mut dyn FnMut() -> bool,
    pub cooperative: &'a mut dyn FnMut(u32),
    pub format: &'a mut dyn FnMut(),
    pub foreground_window: &'a mut dyn FnMut(),
}

pub fn recreate_device(
    has_device: bool,
    exclusive: bool,
    flags: &mut u32,
    seams: &mut DeviceSeams,
) {
    if has_device {
        (seams.unacquire)();
        (seams.release)();
        if (seams.create)() {
            if exclusive {
                (seams.foreground_window)();
                (seams.cooperative)(6);
                *flags |= 8;
            } else {
                (seams.foreground_window)();
                (seams.cooperative)(5);
                *flags &= !8;
            }
            (seams.format)();
        }
    }
}

/// Clears every byte equal to `value` in the 0x1c-byte block row at
/// `block_index`, writing 0xff over matches. The row area starts at
/// offset 0x1b94 in the owner image.
pub fn clear_block_bytes(image: &mut [u8], block_index: usize, value: u8) {
    for i in 0..0x1cusize {
        let at = block_index * 0x1c + i + 0x1b94;
        if image[at] == value {
            image[at] = 0xff;
        }
    }
}

/// Assembles a 24-bit value from three scattered bytes of the owner image.
pub fn assemble_scattered_word(image: &[u8], index: usize) -> u32 {
    let word = ((image[index + 0x1b94] as u16) << 8) | image[index + 0x1bb0] as u16;
    ((word as u32) << 8) | image[index + 0x1be8] as u32
}

/// Sets one byte in the block area, with the special case: index 0 with a
/// value of 0xb7, 1, or 0x29 skips the clear pass and writes directly at
/// the computed slot; all other inputs run the clear pass first and then
/// write through the same slot computation.
pub fn set_block_byte(
    image: &mut [u8],
    base: usize,
    index: i32,
    value: u8,
    clear_pass: &mut dyn FnMut(&mut [u8], i32, u8),
) {
    if index != 0 || (value != 0xb7 && value != 1 && value != 0x29) {
        clear_pass(image, index, value);
        let scaled = index * 8 - index;
        let address = base as i32 + scaled * 4;
        let at = (address + 0x1b94) as usize;
        image[at] = value;
    }
}

/// Merges a masked update into the low half of a shared mask word:
/// low = (~mask & bits) | (source & mask), truncated to u16.
pub fn merge_mask(bits: u32, source: u32, mask: u32) -> u16 {
    ((!mask & bits) | (source & mask)) as u16
}

/// Forwards a scaled value to the rumble device when the global enable and
/// the per-object active byte (offset 0x1b88) are both set. The device
/// pointer lives at offset 0x1b80 and is modelled by the seam's presence.
pub fn forward_scaled_input(
    global_enabled: bool,
    active: bool,
    has_device: bool,
    value: f32,
    send: &mut dyn FnMut(i32),
) {
    if global_enabled && active {
        if has_device {
            let scaled = (value * 1000.0) as i32;
            send(scaled);
        }
    }
}

/// Cached language detection. Returns the cached id when it is not -1;
/// otherwise compares the locale name case-insensitively against the known
/// names and caches the result. No match leaves the cache untouched.
pub fn language_id(cache: &mut i32, locale_name: &[u8]) -> i32 {
    if *cache != -1 {
        return *cache;
    }
    let cmp = |name: &[u8], len: usize| -> bool {
        locale_name.len() >= len
            && locale_name[..len]
                .iter()
                .zip(name.iter())
                .all(|(a, b)| a.eq_ignore_ascii_case(b))
    };
    if cmp(b"ENGLISH", 7) {
        *cache = 0;
        return *cache;
    }
    if cmp(b"FRENCH", 6) {
        *cache = 2;
        return *cache;
    }
    if cmp(b"ITALIAN", 7) {
        *cache = 4;
        return *cache;
    }
    if cmp(b"GERMAN", 6) {
        *cache = 1;
        return *cache;
    }
    if cmp(b"SPANISH", 7) {
        *cache = 3;
        return *cache;
    }
    *cache
}

/// Per-slot key dispatch. Slot 0xff is inert; slots 0, 1, and 3 have
/// dedicated handlers; slot 2 and above index into the counted handler set.
pub struct KeyHandlers<'a> {
    pub keyboard: &'a mut dyn FnMut(u8, i32) -> i32,
    pub mouse: &'a mut dyn FnMut(u8, i32) -> i32,
    pub stick: &'a mut dyn FnMut(u8, i32) -> i32,
    pub key_in_range: &'a mut dyn FnMut(i32, u8, i32) -> i32,
    pub pov: &'a mut dyn FnMut(i32, u16) -> i32,
}

pub fn dispatch_key(
    count: i32,
    slot: i32,
    key: u8,
    state: i32,
    handlers: &mut KeyHandlers,
) -> i32 {
    match slot {
        0xff => return 0,
        0 => return (handlers.keyboard)(key, state),
        1 => return (handlers.mouse)(key, state),
        3 => return (handlers.stick)(key, state),
        _ => {}
    }
    if slot - 2 >= count {
        return 0;
    }
    if key < 0x20 {
        return (handlers.key_in_range)(slot - 2, key, state);
    }
    let pov = (handlers.pov)(slot - 2, 0);
    let value = key as u16;
    if pov == value as i32 {
        return 1;
    }
    0
}

/// Calls the per-index reset seam for indices 0..28 in order.
pub fn reset_all_blocks(reset: &mut dyn FnMut(i32)) {
    for i in 0..28 {
        reset(i);
    }
}

/// Construction stamp: stores the id at offset 0 and the current tick
/// count at offset 0x38 of a 0x3c-byte record.
pub fn stamp_record(id: u32, tick: u32) -> [u8; 0x3c] {
    let mut record = [0u8; 0x3c];
    record[0..4].copy_from_slice(&id.to_le_bytes());
    record[0x38..0x3c].copy_from_slice(&tick.to_le_bytes());
    record
}

/// Sends a two-axis pair update: only for counts of at least 1; fills the
/// pair through axis 0 then axis 1, then emits it once.
pub fn send_pair_update(
    count: i32,
    fill_axis: &mut dyn FnMut(i32, &mut (u16, u16), i32),
    emit: &mut dyn FnMut(&(u16, u16)),
) {
    if count >= 1 {
        let mut pair = (0u16, 0u16);
        fill_axis(0, &mut pair, count);
        fill_axis(1, &mut pair, count);
        emit(&pair);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_value_reads_first_word() {
        let mut image = vec![0u8; 0x2000];
        image[0x1768 + 0x2c..0x1768 + 0x2c + 4].copy_from_slice(&(-7i32).to_le_bytes());
        assert_eq!(entry_value(&image, 1), -7);
    }

    #[test]
    fn feedback_record_shape() {
        let r = feedback_record(2.0, 100.0);
        assert_eq!((r.size, r.flags, r.first, r.second, r.value), (0x14, 0x10, 0, 0, 200));
    }

    #[test]
    fn drain_only_with_device() {
        let mut calls = Vec::new();
        drain_device_data(false, &mut |a, b, c, d| calls.push((a, b, *c, d)));
        assert!(calls.is_empty());
        drain_device_data(true, &mut |a, b, c, d| calls.push((a, b, *c, d)));
        assert_eq!(calls, vec![(0x14, false, 0xffff_ffff, 0)]);
    }

    #[test]
    fn clear_and_assemble() {
        let mut image = vec![0u8; 0x2000];
        image[0x1b94 + 3] = 9;
        image[0x1b94 + 4] = 8;
        clear_block_bytes(&mut image, 0, 9);
        assert_eq!(image[0x1b94 + 3], 0xff);
        assert_eq!(image[0x1b94 + 4], 8);
        let mut img2 = vec![0u8; 0x2000];
        img2[0x1b94] = 0x12;
        img2[0x1bb0] = 0x34;
        img2[0x1be8] = 0x56;
        assert_eq!(assemble_scattered_word(&img2, 0), 0x123456);
    }

    #[test]
    fn mask_merge() {
        assert_eq!(merge_mask(0b1111, 0b1010, 0b0110), 0b1011u16);
        assert_eq!(merge_mask(0xffff_0000, 0, 0), 0u16);
    }

    #[test]
    fn language_detection() {
        let mut cache = -1;
        assert_eq!(language_id(&mut cache, b"english"), 0);
        assert_eq!(cache, 0);
        let mut cache = -1;
        assert_eq!(language_id(&mut cache, b"German"), 1);
        let mut cache = -1;
        assert_eq!(language_id(&mut cache, b"KLINGON"), -1);
        assert_eq!(cache, -1);
        let mut cache = 3;
        assert_eq!(language_id(&mut cache, b"FRENCH"), 3);
    }

    #[test]
    fn dispatch_slots() {
        let mut h = KeyHandlers {
            keyboard: &mut |k, s| 100 + k as i32 + s,
            mouse: &mut |_, _| 200,
            stick: &mut |_, _| 300,
            key_in_range: &mut |slot, k, _| 400 + slot * 10 + k as i32,
            pov: &mut |_, _| 0x41,
        };
        assert_eq!(dispatch_key(5, 0xff, 1, 0, &mut h), 0);
        assert_eq!(dispatch_key(5, 0, 1, 2, &mut h), 103);
        assert_eq!(dispatch_key(5, 1, 1, 0, &mut h), 200);
        assert_eq!(dispatch_key(5, 3, 1, 0, &mut h), 300);
        assert_eq!(dispatch_key(2, 4, 1, 0, &mut h), 0);
        assert_eq!(dispatch_key(5, 4, 0x10, 0, &mut h), 400 + 20 + 0x10);
        assert_eq!(dispatch_key(5, 4, 0x41, 0, &mut h), 1);
        assert_eq!(dispatch_key(5, 4, 0x42, 0, &mut h), 0);
    }

    #[test]
    fn reset_loop_and_stamp_and_pair() {
        let mut seen = Vec::new();
        reset_all_blocks(&mut |i| seen.push(i));
        assert_eq!(seen, (0..28).collect::<Vec<_>>());
        let rec = stamp_record(7, 99);
        assert_eq!(&rec[0..4], &7u32.to_le_bytes());
        assert_eq!(&rec[0x38..0x3c], &99u32.to_le_bytes());
        let mut fills = Vec::new();
        let mut emits = 0;
        send_pair_update(0, &mut |a, _, _| fills.push(a), &mut |_| emits += 1);
        assert!(fills.is_empty());
        assert_eq!(emits, 0);
        send_pair_update(2, &mut |a, _, _| fills.push(a), &mut |_| emits += 1);
        assert_eq!(fills, vec![0, 1]);
        assert_eq!(emits, 1);
    }
}
