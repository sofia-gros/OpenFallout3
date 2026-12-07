//! NB5 segment E drafts, core side: the character listener init,
//! the sky entry table update, entry setup, the texture map copy
//! constructor, the smart-pointer copy-from-source, the holder
//! target processing, and the vendor-word check recovered from the
//! instruction trace. Unported callees are seam closures.

/// The character listener record.
#[derive(Clone, Copy, Default)]
pub struct CharListener {
    pub table: u32,
    pub pos: [f32; 4],
    pub m20: f32,
    pub m04: i32,
    pub m28: i32,
    pub m60: f32,
    pub m24: i32,
    pub v30: [f32; 4],
    pub m68: u8,
    pub m5c: f32,
    pub m6c: i32,
    pub m58: f32,
    pub m69: u8,
    pub m54: f32,
    pub m50: f32,
    pub m64: f32,
}

const MIN_POSITIVE: f32 = 1.17549435e-38;

/// Initializes the listener: position copy, cosine of the angle
/// difference, radius, the 0x20 marker, a zeroed vector, the
/// min-positive sentinels, and the derived reach
/// radius / sin(angle) * cos(angle) — in that assignment order.
pub fn char_listener_init(l: &mut CharListener, pos: &[f32; 4], angle_diff: f32, radius: f32, table_token: u32) {
    l.table = table_token;
    l.pos = *pos;
    l.m20 = (angle_diff as f64).cos() as f32;
    l.m04 = 0;
    l.m28 = 0;
    l.m60 = radius;
    l.m24 = 0x20;
    l.v30 = [0.0; 4];
    l.m68 = 0;
    l.m5c = MIN_POSITIVE;
    l.m6c = 0;
    l.m58 = MIN_POSITIVE;
    l.m69 = 0;
    l.m54 = MIN_POSITIVE;
    l.m50 = MIN_POSITIVE;
    l.m64 = l.m60 / (angle_diff as f64).sin() as f32 * l.m20;
}

/// Recomputes the 31 sky entries: each entry's angle sweeps from
/// -pi in steps of pi/15; negative angles mirror, filling the entry
/// from the clamped difference to the first parameter, while
/// non-negative angles fill from the angle itself and the clamped
/// sum, with the -1/0 tail.
pub fn update_sky_entries(entries: &mut [[f32; 6]; 31], a: f32, b: f32) {
    const PI: f32 = 3.1415927;
    for i in 0..31 {
        let mut angle = (i as f64 * 0.20943951606750488 - 3.1415927410125732) as f32;
        let e = &mut entries[i];
        if angle < 0.0 {
            angle = PI - angle.abs();
            let diff = angle - a;
            e[0] = 1.0;
            e[1] = 0.0;
            if diff > b {
                e[2] = (b as f64).cos() as f32;
            } else {
                e[2] = ((if diff > 0.0 { diff } else { 0.0 }) as f64).cos() as f32;
            }
            e[3] = ((if diff > 0.0 { diff } else { 0.0 }) as f64).cos() as f32;
            e[4] = (angle as f64).cos() as f32;
            e[5] = (angle as f64).sin() as f32;
        } else {
            e[0] = (angle as f64).cos() as f32;
            e[1] = (angle as f64).sin() as f32;
            let sum = angle + a;
            e[2] = ((if sum < PI { sum } else { PI }) as f64).cos() as f32;
            let min = PI - b;
            if sum < min {
                e[3] = (min as f64).cos() as f32;
            } else {
                e[3] = ((if sum < PI { sum } else { PI }) as f64).cos() as f32;
            }
            e[4] = -1.0;
            e[5] = 0.0;
        }
    }
}

/// One sky/atmosphere entry.
#[derive(Clone, Copy, Default)]
pub struct SkyEntry {
    pub vector_y: f32,
    pub vector_z: f32,
    pub scalar: f32,
    pub scale: f32,
    pub cos: f32,
    pub sin: f32,
}

/// Fills one entry: the vector parts and scale directly, then the
/// cosine and sine of the angle difference.
pub fn set_sky_entry(e: &mut SkyEntry, x: f32, y: f32, z: f32, angle_diff: f32, scale: f32) {
    e.vector_y = x;
    e.vector_z = y;
    e.scalar = z;
    e.scale = scale;
    e.cos = (angle_diff as f64).cos() as f32;
    e.sin = (angle_diff as f64).sin() as f32;
}

/// A texture transform record: translation, rotation, scale and
/// the navigation/method words.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct TextureTransform {
    pub translate: [f32; 3],
    pub rotate: [f32; 9],
    pub scale: f32,
    pub nav_data: i32,
    pub method: i32,
}

/// A texture property map: flags, texture token and an optional
/// transform.
#[derive(Clone, Copy, Default)]
pub struct TextureMap {
    pub flags: u16,
    pub texture: i32,
    pub transform: Option<TextureTransform>,
}

/// The map copy constructor: flags and texture carry over; the
/// transform is deep-copied when present.
pub fn texture_map_copy(src: &TextureMap) -> TextureMap {
    TextureMap {
        flags: src.flags,
        texture: src.texture,
        transform: src.transform,
    }
}

/// A reference block with owner, size and reference count.
#[derive(Clone, Copy, Default)]
pub struct RefBlock {
    pub owner: i32,
    pub size: i32,
    pub references: i32,
}

/// The destination record of the copy-from-source operation.
#[derive(Clone, Copy, Default)]
pub struct CopyDest {
    pub node: i32,
    pub value0c: i32,
    pub value10: i32,
    pub kind: i32,
    pub reference: Option<RefBlock>,
}

/// Copies from the source object when both this and the source
/// exist (node setup, then the two values and the kind); otherwise
/// detaches the destination's reference (clearing its owner and
/// deleting it when the count reaches zero with nonzero size) and
/// zeroes the two values.
pub fn copy_from_source(
    dest: &mut CopyDest,
    this_present: bool,
    source: Option<(i32, i32, i32, i32)>,
    setup_node: &mut dyn FnMut(i32),
    delete_block: &mut dyn FnMut(),
) {
    if this_present {
        if let Some((node, v14, v18, kind)) = source {
            setup_node(node);
            dest.node = node;
            dest.value0c = v14;
            dest.value10 = v18;
            dest.kind = kind;
            return;
        }
    }
    if let Some(mut reference) = dest.reference {
        reference.owner = 0;
        dest.reference = Some(reference);
        if reference.size != 0 {
            reference.references -= 1;
            dest.reference = Some(reference);
            if reference.references == 0 {
                delete_block();
            }
        }
    }
    dest.reference = None;
    dest.value0c = 0;
    dest.value10 = 0;
}

/// Processes the holder's target when both the holder and the
/// target exist.
pub fn process_target(has_target: bool, arg: i32, process: &mut dyn FnMut(i32)) {
    if has_target {
        process(arg);
    }
}

/// The vendor state words written by the vendor-word check.
#[derive(Clone, Copy, Default)]
pub struct VendorState {
    pub level_a: u32,
    pub level_b: u32,
    pub level_c: u32,
    pub flag: u8,
}

/// The vendor-word check, transcribed from the instruction trace:
/// the input word's low half, OR-ed with 0x2020, is compared
/// against 0x6769. On a match the second level is set to 3 and the
/// count argument decides the remaining levels (above 0x60 the
/// third level becomes 5 and the first follows, with the flag set
/// above 0xff; at or below, the first is 5 and the third keeps 3).
/// On a miss both the first and third levels become 2.
pub fn vendor_word_check(word: u32, count: i32, state: &mut VendorState) {
    let lowered = (word as u16) | 0x2020;
    if lowered == 0x6769 {
        let mut eax: u32 = 3;
        state.level_b = eax;
        if count > 0x60 {
            eax = 5;
            state.level_c = eax;
            state.level_a = eax;
            if count > 0xff {
                state.flag = 1;
            }
        } else {
            state.level_a = 5;
            state.level_c = eax;
        }
    } else {
        let eax: u32 = 2;
        state.level_a = eax;
        state.level_c = eax;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendor_paths() {
        let mut s = VendorState::default();
        vendor_word_check(0x6769, 0x40, &mut s);
        assert_eq!((s.level_a, s.level_b, s.level_c, s.flag), (5, 3, 3, 0));
        let mut s2 = VendorState::default();
        vendor_word_check(0x6769, 0x100, &mut s2);
        assert_eq!((s2.level_a, s2.level_b, s2.level_c, s2.flag), (5, 3, 5, 1));
        let mut s3 = VendorState::default();
        vendor_word_check(0x1234, 0x100, &mut s3);
        assert_eq!((s3.level_a, s3.level_c), (2, 2));
    }
}
