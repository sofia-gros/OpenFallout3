// WV-D3 bundle A continued: set copy, region blend, colour-object
// construction and light creation (0x004axxxx-0x004bxxxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

pub const HEAP_ALLOC: u32 = 0x0086_b930;
pub const HEAP_FREE: u32 = 0x0086_ba60;
pub const MEM_ALLOC: u32 = 0x0089_eb90;
/// List append used by the set copy.
pub const LIST_APPEND: u32 = 0x0061_c430;
/// Region cache test / point-to-cache store.
pub const CACHE_TEST: u32 = 0x004a_26c0;
pub const CACHE_STORE: u32 = 0x004a_2370;
/// Region inside test.
pub const REGION_INSIDE: u32 = 0x004a_2a70;
/// Squared distance / distance between points.
pub const DIST2: u32 = 0x004a_23b0;
pub const DIST: u32 = 0x004a_2670;
/// Named seam: allocate the colour object.
pub const SEAM_ALLOC_COLOUR_OBJ: u32 = 0xFFFF_0040;
/// Named seams for the light-creation row (methods named but not
/// addressed in the canon body).
pub const SEAM_GET_POSITION_Z: u32 = 0xFFFF_0041;
pub const SEAM_IS_PERSISTENT: u32 = 0xFFFF_0042;
pub const SEAM_GET_EXTRA: u32 = 0xFFFF_0043;
pub const SEAM_EXTRA_GET_SCENE: u32 = 0xFFFF_0044;
pub const SEAM_ATTACH: u32 = 0xFFFF_0045;
pub const SEAM_IS_SPECIAL: u32 = 0xFFFF_0046;
pub const SEAM_SET_EFFECT_COLOUR: u32 = 0xFFFF_0047;

/// Reference-counted pointer assignment shared by 0x004ac9e0: when the
/// stored pointer differs, decrement the old object's count (at +0x08)
/// and dispatch its destroy slot (byte offset 0x04) at zero, store the
/// new pointer, and increment the new object's count.
fn ref_assign(seam: Seam, slot_obj: &mut Obj, slot_off: usize, new_id: i64, old_obj: &mut Obj, new_obj: &mut Obj) {
    let old_id = slot_obj.word(slot_off) as i64;
    if old_id != new_id {
        if old_id != 0 {
            let refs = (old_obj.word(0x08) as i32).wrapping_sub(1);
            old_obj.set_word(0x08, refs as u32);
            if refs == 0 {
                vdispatch(seam, old_obj, 0x04, &[]);
            }
        }
        slot_obj.set_word(slot_off, new_id as u32);
        if new_id != 0 {
            let refs = (new_obj.word(0x08) as i32).wrapping_add(1);
            new_obj.set_word(0x08, refs as u32);
        }
    }
}

/// 0x004a19f0 - set copy: the destination is the `out` object when one
/// is supplied, otherwise a newly allocated set whose deep flag copies
/// this set's (byte at +0x0c), whose list vtable is the premise table
/// address and whose count starts at 0. Set layout: vtable +0x00,
/// embedded head node at +0x04 (item +0x04, next +0x08), deep +0x0c,
/// count +0x10. For each source node (a null item ends the walk): in
/// deep mode, clone the item through its virtual at byte offset 0x14
/// with 0; when the clone exists, scan the destination list - a match
/// dispatches the clone at byte offset 0x08 with 1, otherwise append
/// the clone and increment the count. In shallow mode, append each
/// item that is not already present and increment the count. Returns
/// the destination set id.
#[allow(clippy::too_many_arguments)]
pub fn und_4a19f0(
    seam: Seam,
    this: &mut Obj,
    this_present: bool,
    src_nodes: &[Obj],
    items: &mut [Obj],
    dest: &mut Obj,
    dest_nodes: &mut Vec<Obj>,
    dest_supplied: bool,
    dest_id: i64,
    list_vtable: u32,
) -> i64 {
    let out_id = if dest_supplied {
        dest_id
    } else {
        let id = seam_call(seam, HEAP_ALLOC, this, &[0x14]);
        seam_call(seam, SEAM_CONSTRUCT, dest, &[]);
        dest.set_word(0x00, list_vtable);
        dest.set_byte(0x0c, this.byte(0x0c));
        dest.set_word(0x10, 0);
        id
    };
    if dest_nodes.is_empty() {
        dest_nodes.push(Obj::new(None));
    }
    if !this_present {
        return out_id;
    }
    let deep = dest.byte(0x0c) != 0;
    let mut idx = 0usize;
    loop {
        let node = &src_nodes[idx];
        let item = node.word(0x00 + 0x04) as i64;
        // src_nodes[0] models the embedded head: item at +0x04 of the set
        // block, i.e. word index 1 of the first node block; subsequent
        // nodes carry item at +0x00.
        let item = if idx == 0 { node.word(0x04) as i64 } else { item };
        if item == 0 {
            break;
        }
        if deep {
            let clone = vdispatch(seam, &mut items[(item - 1) as usize], 0x14, &[0]);
            if clone != 0 {
                if list_contains(dest_nodes, clone) {
                    vdispatch(seam, &mut items[(clone - 1) as usize], 0x08, &[1]);
                } else {
                    seam_call(seam, LIST_APPEND, dest, &[clone]);
                    push_node(dest_nodes, clone as u32);
                    let c = dest.word(0x10) + 1;
                    dest.set_word(0x10, c);
                }
            }
        } else if !list_contains(dest_nodes, item) {
            seam_call(seam, LIST_APPEND, dest, &[item]);
            push_node(dest_nodes, item as u32);
            let c = dest.word(0x10) + 1;
            dest.set_word(0x10, c);
        }
        let next = if idx == 0 { node.word(0x08) } else { node.word(0x04) };
        if next == 0 {
            break;
        }
        idx = (next - 1) as usize;
    }
    out_id
}

fn list_contains(nodes: &[Obj], item: i64) -> bool {
    // nodes[0] is the embedded head (item at +0x00 of the node block in
    // this module's model), the rest are heap nodes.
    nodes.iter().any(|n| n.word(0x00) as i64 == item)
}

fn push_node(nodes: &mut Vec<Obj>, item: u32) {
    if nodes.len() == 1 && nodes[0].word(0x00) == 0 {
        nodes[0].set_word(0x00, item);
        return;
    }
    let mut node = Obj::new(None);
    node.set_word(0x00, item);
    nodes.push(node);
    let nid = nodes.len() as u32;
    let tail = nodes.len() - 2;
    nodes[tail].set_word(0x04, nid);
}

/// 0x004a2c20 - region blend weight for a point. When this node's
/// cache (word at +0x08) exists and its test (0x004a26c0 with the
/// point and range) passes, return the cached value (float at cache
/// +0x0c). Compute the inside test (0x004a2a70); a null point or a
/// failed test returns 0, and range below 1.0 with a passed test
/// returns 1.0. Otherwise walk the closed edge loop (the last node's
/// next wraps to this node): for each edge, with squared distances j
/// (point to current), a (point to next) and b (current to next) from
/// 0x004a23b0 and the edge length c from 0x004a2670, all evaluated in
/// that order, project e = (b - a + j) / (2c); the edge's squared
/// distance is a when e >= c, j when e <= 0, else j - e*e; keep the
/// minimum. The weight is 1.0 when sqrt(min) >= range, else
/// sqrt(min) / range. Finally replace the cache: free the old one,
/// allocate and construct a new one, store the point into it
/// (0x004a2370), and set its range (+0x08) and value (+0x0c).
#[allow(clippy::too_many_arguments)]
pub fn und_4a2c20(
    seam: Seam,
    nodes: &[Obj],
    this_index: usize,
    points: &mut [Obj],
    point_index: usize,
    point_present: bool,
    cache: &mut Obj,
    range: f32,
) -> f32 {
    let this_node = &nodes[this_index];
    if this_node.word(0x08) != 0 {
        let hit = seam_call(seam, CACHE_TEST, cache, &[point_index as i64, range.to_bits() as i64]);
        if hit != 0 {
            return cache.f32_at(0x0c);
        }
    }
    let point_id = (point_index + 1) as i64;
    let inside = {
        let mut host = Obj::new(None);
        seam_call(seam, REGION_INSIDE, &mut host, &[point_id])
    };
    if !point_present || inside == 0 {
        return 0.0;
    }
    if range < 1.0 {
        return 1.0;
    }
    let mut f = f32::MAX;
    let mut g = this_index;
    let mut done = false;
    while !done {
        let l = {
            let next = nodes[g].word(0x04);
            if next == 0 {
                done = true;
                this_index
            } else {
                (next - 1) as usize
            }
        };
        let g_item = nodes[g].word(0x00) as usize;
        let l_item = nodes[l].word(0x00) as usize;
        let j = dist2(seam, points, point_index, g_item);
        let a = dist2(seam, points, point_index, l_item);
        let c = {
            let r = seam_call(seam, DIST, &mut points[g_item - 1], &[l_item as i64]);
            f32::from_bits(r as u32)
        };
        let b = dist2(seam, points, g_item - 1, l_item);
        let e = (b - a + j) / (2.0 * c);
        let k = if e >= c {
            a
        } else if e <= 0.0 {
            j
        } else {
            j - e * e
        };
        if k < f {
            f = k;
        }
        g = l;
    }
    let f = f.sqrt();
    let i = if f >= range { 1.0 } else { f / range };
    if this_node.word(0x08) != 0 {
        seam_call(seam, HEAP_FREE, cache, &[this_node.word(0x08) as i64]);
    }
    seam_call(seam, HEAP_ALLOC, cache, &[0x10]);
    seam_call(seam, SEAM_CONSTRUCT, cache, &[]);
    seam_call(seam, CACHE_STORE, &mut points[point_index], &[point_id]);
    cache.set_f32(0x08, range);
    cache.set_f32(0x0c, i);
    i
}

/// Squared distance from the point at `from_index` (0-based) to the
/// point with id `to_id` (1-based), through the 0x004a23b0 seam.
fn dist2(seam: Seam, points: &mut [Obj], from_index: usize, to_id: usize) -> f32 {
    let r = seam_call(seam, DIST2, &mut points[from_index], &[to_id as i64]);
    f32::from_bits(r as u32)
}

/// 0x004ac9e0 - build a colour/effect object from an owner. Owner
/// fields: flags word at +0x18 (bit 4 is tested), words at
/// +0x1c/+0x20/+0x24, colour words at
/// +0x28 and +0x50, float at +0x4c, word at +0x74, float at +0x118.
/// The new object (allocated through the named seam, constructed):
/// its ref pointer at +0x08 is first assigned null; colour at +0x2c
/// is the owner's +0x28 colour unpacked to (r, g, b, 0) / 255, colour
/// at +0x3c likewise from +0x50; floats at +0x4c and +0x50 are zeroed;
/// float at +0x54 copies the owner's +0x4c; float at +0x58 is the
/// bound's radius (bound pointer at arg +0x20, radius float at bound
/// +0x0c; the premise default bound when null) times 2; words at
/// +0x5c/+0x60/+0x64/+0x68 copy owner +0x1c/+0x74/+0x20/+0x24; the ref
/// at +0x08 is assigned `a` and the ref at +0x6c assigned `b` (with
/// the reference-count assignment semantics); word at +0x70 is the
/// owner's +0x118 float converted to unsigned; when flags bit 4 (16)
/// is set, 1.0 is subtracted from the second colour's r, g and b.
#[allow(clippy::too_many_arguments)]
pub fn und_4ac9e0(
    seam: Seam,
    owner: &Obj,
    out: &mut Obj,
    arg: &Obj,
    bound: &Obj,
    default_bound: &Obj,
    a_obj: &mut Obj,
    b_obj: &mut Obj,
    a_id: i64,
    b_id: i64,
    empty: &mut Obj,
) -> i64 {
    let id = seam_call(seam, SEAM_ALLOC_COLOUR_OBJ, out, &[0x74]);
    seam_call(seam, SEAM_CONSTRUCT, out, &[]);
    // fresh construction leaves the ref null (premise): direct store
    out.set_word(0x08, 0);
    let _ = empty;
    let c1 = owner.word(0x28);
    let c2 = owner.word(0x50);
    unpack_colour(out, 0x2c, c1);
    unpack_colour(out, 0x3c, c2);
    out.set_f32(0x4c, 0.0);
    out.set_f32(0x50, 0.0);
    out.set_f32(0x54, owner.f32_at(0x4c));
    let bnd = if arg.word(0x20) != 0 { bound } else { default_bound };
    out.set_f32(0x58, bnd.f32_at(0x0c) * 2.0);
    out.set_word(0x5c, owner.word(0x1c));
    out.set_word(0x60, owner.word(0x74));
    out.set_word(0x64, owner.word(0x20));
    out.set_word(0x68, owner.word(0x24));
    ref_assign(seam, out, 0x08, a_id, empty, a_obj);
    ref_assign(seam, out, 0x6c, b_id, empty, b_obj);
    out.set_word(0x70, owner.f32_at(0x118) as u32);
    if owner.word(0x18) & 16 != 0 {
        for off in [0x3c, 0x40, 0x44] {
            let v = out.f32_at(off) - 1.0;
            out.set_f32(off, v);
        }
    }
    id
}

fn unpack_colour(out: &mut Obj, off: usize, c: u32) {
    let parts = [
        (c & 0xff) as f64,
        ((c >> 8) & 0xff) as f64,
        ((c >> 16) & 0xff) as f64,
        0.0f64,
    ];
    for (k, p) in parts.iter().enumerate() {
        out.set_f32(off + k * 4, (p / 255.0) as f32);
    }
}

/// 0x004b1140 - create or fetch the scene light for a light form.
/// Form fields: radius +0xa0, colour +0xa4, flags +0xa8, fade +0xb4.
/// With no scene, returns 0. With a reference: resolve its base form
/// (0x007af430); when the form flags have bit 0x20 or the reference is
/// below its threshold (0x008d6f30 true and position z below
/// 0x004e9080), then when the base type (0x00401170) is 30 and the
/// scene check (0x004ef350) passes, mark the reference (0x00454220
/// with true) and run 0x004b0f60 on the scene; a non-persistent
/// reference with flag 0x20 returns 0. The tint is the colour
/// unpacked over the premise divisor, negated when flag 4 is set. The
/// root is the scene's extra's scene when present, else the scene.
/// The light comes from 0x004b0fe0 on the root; when missing, format
/// the name (0x00403230), allocate and construct the light, set its
/// name (0x008245d0) and attach it to the root (named seam). Then:
/// reference hook 0x004f2e80, light calls 0x004bc280 and 0x0050dd50
/// with the premise global, 0x0050dd50 again with the radius colour
/// (the radius word as float, or the reference's 0x004e73d0), the
/// effect-colour seam with the tint, the parent walk (0x0043b230 /
/// 0x004a8a90) setting this form's flag bit 0 at the first special
/// parent, the manager registration (0x00450b80 then 0x00ae3160 with
/// force or flag bit 0) under the chained condition, and finally
/// 0x004b0ce0 and the fade call 0x0050dd20. Returns the light id.
#[allow(clippy::too_many_arguments)]
pub fn und_4b1140(
    seam: Seam,
    form: &mut Obj,
    reference: &mut Obj,
    reference_present: bool,
    scene: &mut Obj,
    scene_present: bool,
    base: &mut Obj,
    extra: &mut Obj,
    root: &mut Obj,
    light: &mut Obj,
    parents: &mut [Obj],
    manager: &mut Obj,
    chain_a: &mut Obj,
    chain_b: &mut Obj,
    force: bool,
    divisor: f32,
    global_arg: i64,
) -> i64 {
    if !scene_present {
        return 0;
    }
    let flags = form.word(0xa8);
    if reference_present {
        let base_id = seam_call(seam, 0x007a_f430, reference, &[]);
        let _ = base_id;
        let flagged = flags & 0x20 != 0;
        let below = if flagged {
            false
        } else {
            let t = seam_call(seam, 0x008d_6f30, reference, &[]);
            t != 0 && {
                let z = seam_call(seam, SEAM_GET_POSITION_Z, reference, &[]);
                let lim = seam_call(seam, 0x004e_9080, reference, &[]);
                (z as f32) < lim as f32
            }
        };
        if flagged || below {
            let bt = seam_call(seam, 0x0040_1170, base, &[]);
            if bt == 30 {
                let ok = seam_call(seam, 0x004e_f350, scene, &[]);
                if ok != 0 {
                    seam_call(seam, 0x0045_4220, reference, &[1]);
                    seam_call(seam, 0x004b_0f60, scene, &[]);
                }
            }
            if flags & 0x20 != 0 {
                let persistent = seam_call(seam, SEAM_IS_PERSISTENT, reference, &[]);
                if persistent == 0 {
                    return 0;
                }
            }
        }
    }
    let colour = form.word(0xa4);
    let mut tint = [
        (colour & 0xff) as f32 / divisor,
        ((colour >> 8) & 0xff) as f32 / divisor,
        ((colour >> 16) & 0xff) as f32 / divisor,
    ];
    if flags & 4 != 0 {
        for t in tint.iter_mut() {
            *t = -*t;
        }
    }
    let extra_id = seam_call(seam, SEAM_GET_EXTRA, scene, &[]);
    let root_id = if extra_id != 0 {
        let s = seam_call(seam, SEAM_EXTRA_GET_SCENE, extra, &[]);
        if s != 0 {
            s
        } else {
            -1
        }
    } else {
        -1
    };
    let root_obj: &mut Obj = if root_id == -1 { scene } else { root };
    let mut light_id = seam_call(seam, 0x004b_0fe0, root_obj, &[]);
    if light_id == 0 {
        seam_call(seam, 0x0040_3230, form, &[260, global_arg]);
        light_id = seam_call(seam, MEM_ALLOC, form, &[0x100]);
        seam_call(seam, SEAM_CONSTRUCT, light, &[]);
        seam_call(seam, 0x0082_45d0, light, &[light_id]);
        seam_call(seam, SEAM_ATTACH, root_obj, &[light_id, 1]);
    }
    if reference_present {
        seam_call(seam, 0x004f_2e80, reference, &[light_id]);
    }
    seam_call(seam, 0x004b_c280, light, &[global_arg]);
    seam_call(seam, 0x0050_dd50, light, &[global_arg]);
    let mut radius_value = form.word(0xa0) as f32;
    if reference_present {
        let r = seam_call(seam, 0x004e_73d0, reference, &[]);
        radius_value = f32::from_bits(r as u32);
    }
    let rb = radius_value.to_bits() as i64;
    seam_call(seam, 0x0050_dd50, light, &[rb, rb, rb]);
    seam_call(
        seam,
        SEAM_SET_EFFECT_COLOUR,
        light,
        &[
            tint[0].to_bits() as i64,
            tint[1].to_bits() as i64,
            tint[2].to_bits() as i64,
        ],
    );
    // parent walk
    let mut parent = seam_call(seam, 0x0043_b230, scene, &[]);
    while parent != 0 {
        let pobj = &mut parents[(parent - 1) as usize];
        let special = seam_call(seam, SEAM_IS_SPECIAL, pobj, &[]);
        if special != 0 {
            let f = form.word(0xa8) | 1;
            form.set_word(0xa8, f);
            break;
        }
        parent = seam_call(seam, 0x004a_8a90, pobj, &[]);
    }
    // chained registration condition: register unless a list head
    // exists and is not the empty-list state. Canon form:
    // !(reference && provider && head) ||
    // (reference && provider && head && head_is_empty), so a null
    // head (or no reference / no provider) still registers; only a
    // present head whose empty check fails suppresses registration.
    let mut register = true;
    if reference_present {
        let a = seam_call(seam, 0x005d_43c0, reference, &[]);
        if a != 0 {
            let b = seam_call(seam, 0x0040_cd60, chain_a, &[]);
            if b != 0 {
                let c = seam_call(seam, 0x0082_56d0, chain_b, &[]);
                register = c != 0;
            }
        }
    }
    if register {
        seam_call(seam, 0x0045_0b80, form, &[0]);
        let flag_arg = if force {
            1
        } else {
            (form.word(0xa8) & 1) as i64
        };
        seam_call(seam, 0x00ae_3160, manager, &[light_id, flag_arg]);
    }
    if light_id != 0 {
        seam_call(seam, 0x004b_0ce0, form, &[light_id, radius_value as u32 as i64]);
        seam_call(
            seam,
            0x0050_dd20,
            light,
            &[form.f32_at(0xb4).to_bits() as i64],
        );
    }
    light_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_unpack_and_flag() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 5 };
        let mut owner = Obj::new(None);
        owner.set_word(0x28, 0x00ff_8040);
        owner.set_word(0x50, 0);
        owner.set_word(0x18, 16);
        owner.set_f32(0x118, 3.9);
        let mut out = Obj::new(None);
        let arg = Obj::new(None);
        let bound = Obj::new(None);
        let default_bound = Obj::new(None);
        let (mut a, mut b, mut e) = (Obj::new(None), Obj::new(None), Obj::new(None));
        let id = und_4ac9e0(
            &mut seam,
            &owner,
            &mut out,
            &arg,
            &bound,
            &default_bound,
            &mut a,
            &mut b,
            0,
            0,
            &mut e,
        );
        assert_eq!(id, 5);
        assert!((out.f32_at(0x2c) - 64.0 / 255.0).abs() < 1e-6);
        assert!((out.f32_at(0x30) - 128.0 / 255.0).abs() < 1e-6);
        assert!((out.f32_at(0x34) - 1.0).abs() < 1e-6);
        // flag 16 subtracts 1 from second colour (all zero -> -1)
        assert_eq!(out.f32_at(0x3c), -1.0);
        assert_eq!(out.word(0x70), 3);
    }

    #[test]
    fn colour_flag_offset_and_bound_selection() {
        // flags は owner+0x18 の bit4 であり、+0x00 の bit4 では発火しない。
        // bound 選択は arg+0x20 のポインタ有無であり、arg+0x00 では選ばない。
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 5 };
        let mut owner = Obj::new(None);
        owner.set_word(0x00, 16);
        owner.set_word(0x50, 0);
        let mut out = Obj::new(None);
        let mut arg = Obj::new(None);
        arg.set_word(0x00, 1);
        let mut bound = Obj::new(None);
        bound.set_f32(0x0c, 3.0);
        let mut default_bound = Obj::new(None);
        default_bound.set_f32(0x0c, 5.0);
        let (mut a, mut b, mut e) = (Obj::new(None), Obj::new(None), Obj::new(None));
        und_4ac9e0(
            &mut seam,
            &owner,
            &mut out,
            &arg,
            &bound,
            &default_bound,
            &mut a,
            &mut b,
            0,
            0,
            &mut e,
        );
        // +0x18 が 0 なので減算なし、arg+0x20 が 0 なので既定 bound (5.0*2)
        assert_eq!(out.f32_at(0x3c), 0.0);
        assert_eq!(out.f32_at(0x58), 10.0);
        // arg+0x20 を立てると bound (3.0*2) が選ばれる
        arg.set_word(0x20, 1);
        let mut out2 = Obj::new(None);
        und_4ac9e0(
            &mut seam,
            &owner,
            &mut out2,
            &arg,
            &bound,
            &default_bound,
            &mut a,
            &mut b,
            0,
            0,
            &mut e,
        );
        assert_eq!(out2.f32_at(0x58), 6.0);
    }

    #[test]
    fn light_no_scene() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let (mut form, mut reference, mut scene, mut base, mut extra, mut root, mut light) = (
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
            Obj::new(None),
        );
        let mut parents: Vec<Obj> = Vec::new();
        let (mut manager, mut ca, mut cb) = (Obj::new(None), Obj::new(None), Obj::new(None));
        let id = und_4b1140(
            &mut seam,
            &mut form,
            &mut reference,
            false,
            &mut scene,
            false,
            &mut base,
            &mut extra,
            &mut root,
            &mut light,
            &mut parents,
            &mut manager,
            &mut ca,
            &mut cb,
            false,
            255.0,
            0,
        );
        assert_eq!(id, 0);
    }

    #[test]
    fn light_registration_head_conditions() {
        use std::cell::RefCell;
        // (head, head_is_empty, expect_register)
        for (head, empty, expect) in [(0i64, 0i64, true), (9, 0, false), (9, 1, true)] {
            let calls = RefCell::new(Vec::new());
            let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
                calls.borrow_mut().push(c);
                match c {
                    0x004b_0fe0 => 7, // existing light
                    0x005d_43c0 => 1, // provider present
                    0x0040_cd60 => head,
                    0x0082_56d0 => empty,
                    _ => 0,
                }
            };
            let (mut form, mut reference, mut scene, mut base, mut extra, mut root, mut light) = (
                Obj::new(None),
                Obj::new(None),
                Obj::new(None),
                Obj::new(None),
                Obj::new(None),
                Obj::new(None),
                Obj::new(None),
            );
            let mut parents: Vec<Obj> = Vec::new();
            let (mut manager, mut ca, mut cb) = (Obj::new(None), Obj::new(None), Obj::new(None));
            let id = und_4b1140(
                &mut seam,
                &mut form,
                &mut reference,
                true,
                &mut scene,
                true,
                &mut base,
                &mut extra,
                &mut root,
                &mut light,
                &mut parents,
                &mut manager,
                &mut ca,
                &mut cb,
                false,
                255.0,
                0,
            );
            assert_eq!(id, 7);
            assert_eq!(calls.borrow().contains(&0x00ae_3160), expect, "head={head} empty={empty}");
        }
    }
}
