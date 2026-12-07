// WV-D3 bundle A continued: ray collector, smart-pointer assign and
// the two recursive position setters (0x0056fxxx-0x00570xxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Query an object's handle word.
pub const HANDLE_QUERY: u32 = 0x0076_6b00;
/// Get the collision holder for an object.
pub const GET_HOLDER: u32 = 0x0042_4fe0;
/// Get / set a body's position vector.
pub const BODY_GET_POS: u32 = 0x004e_6140;
pub const BODY_SET_POS: u32 = 0x004e_6280;
/// Set a holder extra's vector.
pub const EXTRA_SET_VEC: u32 = 0x004e_62c0;

/// 0x0056f770 - specific ray-collector constructor: the base
/// construction resets the output (fraction 1.0 at +0x20, extra info
/// -1 at +0x24, first shape key 0xffffffff at +0x30, key index 0 at
/// +0x50, collidable 0 at +0x60) and the early-out float at +0x08 to
/// 1.0 (premises). When the reference object exists: query its handle
/// (0x00766b00; the seam returns the handle), store 0.0 at +0x74 and
/// the handle at +0x70; an index below 0x23 becomes 0x27; the global
/// 64-bit table entry at that index becomes
/// (1 << (handle & 0x7f)) | 0x22757 - the shift is taken modulo 64,
/// matching the hardware shift behaviour for counts above 63 (the
/// source shift is undefined there). The table is modelled as word
/// pairs in the globals block.
pub fn und_56f770(
    seam: Seam,
    obj: &mut Obj,
    globals: &mut Obj,
    ref_obj: &mut Obj,
    ref_present: bool,
    index: i64,
) {
    obj.set_f32(0x08, 1.0);
    obj.set_f32(0x20, 1.0);
    obj.set_word(0x24, (-1i32) as u32);
    obj.set_word(0x30, 0xffff_ffff);
    obj.set_word(0x50, 0);
    obj.set_word(0x60, 0);
    if !ref_present {
        return;
    }
    let handle = seam_call(seam, HANDLE_QUERY, ref_obj, &[]) as u32;
    obj.set_f32(0x74, 0.0);
    obj.set_word(0x70, handle);
    let index = if index < 0x23 { 0x27 } else { index };
    let shift = (handle & 0x7f) & 63;
    let value: u64 = ((1u64 << shift) | 0x22757) as u64;
    let off = index as usize * 8;
    globals.set_word(off, value as u32);
    globals.set_word(off + 4, (value >> 32) as u32);
}

/// 0x0056ff10 - assign a reference-counted target to the holder at
/// +0x1c: when the previous target differs, decrement its count (at
/// target +0x04) and dispatch its slot at byte offset 0x04 when it
/// reaches zero; store the new target and increment its count. Then,
/// when the current target exists and its owner word (at +0x08) is
/// not this holder, dispatch its owner-set slot at byte offset 0x8c
/// with this holder's id.
pub fn und_56ff10(
    seam: Seam,
    holder: &mut Obj,
    holder_id: i64,
    previous: &mut Obj,
    target: &mut Obj,
    target_id: i64,
) {
    let previous_id = holder.word(0x1c) as i64;
    if previous_id != target_id {
        if previous_id != 0 {
            let refs = (previous.word(0x04) as i32).wrapping_sub(1);
            previous.set_word(0x04, refs as u32);
            if refs == 0 {
                vdispatch(seam, previous, 0x04, &[]);
            }
        }
        holder.set_word(0x1c, target_id as u32);
        if target_id != 0 {
            let refs = (target.word(0x04) as i32).wrapping_add(1);
            target.set_word(0x04, refs as u32);
        }
    }
    if target_id != 0 && target.word(0x08) as i64 != holder_id {
        vdispatch(seam, target, 0x8c, &[holder_id]);
    }
}

/// 0x005703a0 - recursive set-position: with a null object, return.
/// Resolve the collision holder (0x00424fe0); when it has a body
/// (holder +0x10) with a rigid body (body +0x00), read the motion
/// type byte (at rigid +0xd8): when it is below 6 or equal to 8,
/// build the vector from the position (x, y, z, 0); when not
/// absolute, add the body's current vector (0x004e6140, filled into
/// the scratch block by the seam) component-wise for x/y/z and set w
/// to the current w plus 0.0; then set the body vector (0x004e6280).
/// Finally, when the object is a node (virtual at byte offset 0x00
/// returns a node index plus one), recurse into each child (child
/// count unsigned short at node +0x06; child ids are words from node
/// +0x08 in this model).
#[allow(clippy::too_many_arguments)]
pub fn und_5703a0(
    seam: Seam,
    arena: &mut [Obj],
    nodes: &mut [Obj],
    holder: &mut Obj,
    body: &mut Obj,
    rigid: &Obj,
    scratch: &mut Obj,
    index: usize,
    pos: [f32; 3],
    absolute: bool,
) {
    let holder_id = {
        let obj = &mut arena[index];
        seam_call(seam, GET_HOLDER, obj, &[])
    };
    if holder_id != 0 && holder.word(0x10) != 0 && body.word(0x00) != 0 {
        let ty = rigid.byte(0xd8);
        if ty < 6 || ty == 8 {
            let mut p = [pos[0], pos[1], pos[2], 0.0f32];
            if !absolute {
                seam_call(seam, BODY_GET_POS, scratch, &[]);
                p[0] += scratch.f32_at(0x00);
                p[1] += scratch.f32_at(0x04);
                p[2] += scratch.f32_at(0x08);
                p[3] = scratch.f32_at(0x0c) + 0.0;
            }
            seam_call(
                seam,
                BODY_SET_POS,
                body,
                &[
                    p[0].to_bits() as i64,
                    p[1].to_bits() as i64,
                    p[2].to_bits() as i64,
                    p[3].to_bits() as i64,
                ],
            );
        }
    }
    let node_id = {
        let obj = &mut arena[index];
        vdispatch(seam, obj, 0x00, &[])
    };
    if node_id != 0 {
        let ni = (node_id - 1) as usize;
        let count = nodes[ni].u16_at(0x06) as usize;
        for i in 0..count {
            let child = nodes[ni].word(0x08 + i * 4) as usize;
            if child != 0 {
                und_5703a0(
                    seam,
                    arena,
                    nodes,
                    holder,
                    body,
                    rigid,
                    scratch,
                    child - 1,
                    pos,
                    absolute,
                );
            }
        }
    }
}

/// 0x00570490 - recursive set-vector (variant): with a null object,
/// return. Resolve the holder (0x00424fe0); when it has an extra
/// (holder +0x00), build the vector from b (x, y, z, 0); when `c` is
/// false, take the extra's transform (extra +0x00): when present, the
/// effective vector sits 0x1b0 bytes into the transform block; when
/// absent, the premise default transform block is used; add its x/y/z
/// and set w to its w plus the premise double constant (converted to
/// float). Set the extra's vector (0x004e62c0). Then, when the
/// object's virtual at byte offset 0x0c returns a node, recurse into
/// its children (array block words; count unsigned short at node
/// +0x06).
#[allow(clippy::too_many_arguments)]
pub fn und_570490(
    seam: Seam,
    arena: &mut [Obj],
    nodes: &mut [Obj],
    child_blocks: &mut [Obj],
    holder: &mut Obj,
    extra: &mut Obj,
    transform: &Obj,
    default_transform: &Obj,
    index: usize,
    b: [f32; 3],
    c: bool,
    w_const: f64,
) {
    let holder_id = {
        let obj = &mut arena[index];
        seam_call(seam, GET_HOLDER, obj, &[])
    };
    if holder_id != 0 && holder.word(0x00) != 0 {
        let mut v = [b[0], b[1], b[2], 0.0f32];
        if !c {
            let t = if extra.word(0x00) != 0 {
                &transform_words(transform, 0x1b0)
            } else {
                &transform_words(default_transform, 0)
            };
            v[0] += t[0];
            v[1] += t[1];
            v[2] += t[2];
            v[3] = t[3] + w_const as f32;
        }
        seam_call(
            seam,
            EXTRA_SET_VEC,
            extra,
            &[
                v[0].to_bits() as i64,
                v[1].to_bits() as i64,
                v[2].to_bits() as i64,
                v[3].to_bits() as i64,
            ],
        );
    }
    let node_id = {
        let obj = &mut arena[index];
        vdispatch(seam, obj, 0x0c, &[])
    };
    if node_id != 0 {
        let ni = (node_id - 1) as usize;
        let count = nodes[ni].u16_at(0x06) as usize;
        let block_id = nodes[ni].word(0x00) as usize;
        for i in 0..count {
            let child = child_blocks[block_id - 1].word(i * 4) as usize;
            if child != 0 {
                und_570490(
                    seam,
                    arena,
                    nodes,
                    child_blocks,
                    holder,
                    extra,
                    transform,
                    default_transform,
                    child - 1,
                    b,
                    c,
                    w_const,
                );
            }
        }
    }
}

fn transform_words(t: &Obj, byte_off: usize) -> [f32; 4] {
    [
        t.f32_at(byte_off),
        t.f32_at(byte_off + 4),
        t.f32_at(byte_off + 8),
        t.f32_at(byte_off + 12),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f770_table_entry() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == HANDLE_QUERY {
                0x85
            } else {
                0
            }
        };
        let (mut obj, mut g, mut r) = (Obj::new(None), Obj::new(None), Obj::new(None));
        und_56f770(&mut seam, &mut obj, &mut g, &mut r, true, 0x10);
        // index 0x10 < 0x23 -> 0x27; shift = (0x85 & 0x7f) & 63 = 5
        let off = 0x27 * 8;
        let lo = g.word(off);
        let hi = g.word(off + 4);
        let value = (lo as u64) | ((hi as u64) << 32);
        assert_eq!(value, (1u64 << 5) | 0x22757);
        assert_eq!(obj.word(0x70), 0x85);
    }
}
