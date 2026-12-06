// Projectile update body (DX5). See sys_dx5.rs for the
// family note and MAPPING.md for the premise list.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT, SEAM_UNRESOLVED};

pub use crate::wvd_sys_dx5::RUNTIME_CAST;

// ---- 0x007bf770: projectile update -------------------------------------
//
// Premises (MAPPING.md): the many global objects and constants of the
// canon body are caller-bound blocks / scalar premises. `pos_first`
// and `pos_second` are the position blocks returned by the position
// virtual (byte offset 0x1f4) on this and on the global character
// object; each later re-call of that virtual returns the same block.
// The scene chain blocks, the notify target's dispatch entry, and the
// list globals (head at +0x00, tail at +0x04, count in the allocator
// block at +0x00) are premises of the same kind.

#[allow(clippy::too_many_arguments)]
pub struct ProjBlocks<'a> {
    pub other: &'a mut Obj,
    pub owner: &'a mut Obj,
    pub ref_obj: &'a mut Obj,
    pub scene: &'a mut Obj,
    pub parent_scene: &'a mut Obj,
    pub scene_a: &'a mut Obj,
    pub scene_a2: &'a mut Obj,
    pub region: &'a mut Obj,
    pub mid: &'a mut Obj,
    pub world: &'a mut Obj,
    pub manager: &'a mut Obj,
    pub flags_data: &'a Obj,
    pub data_obj: &'a Obj,
    pub target_obj: &'a mut Obj,
    pub parent_chain: &'a Obj,
    pub debug_node: &'a mut Obj,
    pub handle_block: &'a mut Obj,
    pub handle_global: &'a mut Obj,
    pub rot: &'a mut Obj,
    pub register_obj: &'a mut Obj,
    pub list_alloc: &'a mut Obj,
    pub list_node: &'a mut Obj,
    pub head_node: &'a mut Obj,
    pub list_globals: &'a mut Obj,
    pub sound_cache: &'a mut Obj,
    pub pos_first: &'a Obj,
    pub pos_second: &'a Obj,
    pub slot_a: &'a mut Obj,
    pub slot_b: &'a mut Obj,
}

#[allow(clippy::too_many_arguments)]
pub struct ProjGlobals {
    pub this_id: i64,
    pub skip: bool,
    pub threshold: f32,
    pub scale_factor: f32,
    pub size_factor: f32,
    pub size_divisor: f32,
    pub effect_value: f32,
    pub debug_count: i64,
    pub list_flag: bool,
    pub notify_fn: u32,
    pub desc_a: i64,
    pub desc_b: i64,
    pub name_id: i64,
    pub color_id: i64,
    pub str_a: i64,
    pub str_b: i64,
}

/// 0x007bf770 - projectile update (field offsets are the canon
/// projectile layout: owner +0x1c, anchor +0x20, reference +0x3c,
/// timer sub-object +0x40, created object +0x60, stored value +0x88,
/// radius +0x8c, slots +0xa4/+0xb0, mark +0xc4, flag bytes +0xd0).
/// The full call order follows the canon body; see MAPPING.md for
/// the premise list.
pub fn sys_7bf770(seam: Seam, obj: &mut Obj, b: ProjBlocks, g: ProjGlobals) {
    let ProjBlocks {
        other,
        owner,
        ref_obj,
        scene,
        parent_scene,
        scene_a,
        scene_a2,
        region,
        mid,
        world,
        manager,
        flags_data,
        data_obj,
        target_obj,
        parent_chain,
        debug_node,
        handle_block,
        handle_global,
        rot,
        register_obj,
        list_alloc,
        list_node,
        head_node,
        list_globals,
        sound_cache,
        pos_first,
        pos_second,
        slot_a,
        slot_b,
    } = b;
    let fresh = obj.word(0x60) == 0;
    if fresh {
        let raw = seam_call(seam, SEAM_UNRESOLVED, obj, &[]);
        seam_call(seam, SEAM_CONSTRUCT, obj, &[raw]);
        obj.set_word(0x60, raw as u32);
    }
    let first_id = vdispatch(seam, obj, 0x1f4, &[]);
    let second_id = vdispatch(seam, other, 0x1f4, &[]);
    let _ = (first_id, second_id);
    let dx = pos_second.f32_at(0x00) - pos_first.f32_at(0x00);
    let dy = pos_second.f32_at(0x04) - pos_first.f32_at(0x04);
    let dz = pos_second.f32_at(0x08) - pos_first.f32_at(0x08);
    let radius = obj.f32_at(0x8c);
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    let amount = f32::from_bits(
        seam_call(
            seam,
            0x0058_3800,
            obj,
            &[radius.to_bits() as i64, distance.to_bits() as i64],
        ) as u32,
    );
    if amount > g.threshold && obj.byte(0xd0) == 0 {
        if sound_cache.word(0x00) == 0 {
            let found = seam_call(seam, 0x0045_5190, obj, &[0x166]);
            let cast = seam_call(seam, RUNTIME_CAST, obj, &[found, 0, g.desc_a, g.desc_b, 0]);
            sound_cache.set_word(0x00, cast as u32);
        }
        let cache_id = sound_cache.word(0x00) as i64;
        seam_call(seam, 0x004c_2700, obj, &[cache_id, 1.0f32.to_bits() as i64, 0]);
    }
    seam_call(seam, 0x007b_e5c0, obj, &[]);
    seam_call(seam, 0x007b_e880, obj, &[]);
    let mut ref_id = obj.word(0x3c);
    if ref_id == 0 {
        let scene_id = vdispatch(seam, obj, 0x1d0, &[]);
        if scene_id != 0 {
            let r_id = seam_call(seam, 0x00b3_5640, world, &[]);
            if r_id != 0 {
                let mid_id = seam_call(seam, 0x0050_1cc0, region, &[]);
                let _ = mid_id;
                let parent_id = mid.word(0x08);
                if parent_id != 0 {
                    vdispatch(seam, parent_scene, 0xdc, &[scene_id, 1]);
                }
            }
        }
    } else {
        if !g.skip {
            let data_id = owner.word(0x70);
            if data_id != 0 {
                let a = seam_call(seam, 0x004e_8880, obj, &[0, 0, 0]);
                let pos_id = vdispatch(seam, obj, 0x1f4, &[]);
                seam_call(
                    seam,
                    0x0043_def0,
                    manager,
                    &[data_id as i64, pos_id, g.this_id + 0x20, ref_id as i64, a],
                );
            }
            let flags_id = seam_call(seam, 0x004a_4bc0, owner, &[]);
            let _ = flags_id;
            let flags = flags_data.word(0x00);
            let scale = if flags & 1 != 0 {
                owner.f32_at(0xa0)
            } else {
                owner.f32_at(0xa0) * g.scale_factor
            };
            if scale > 0.0 && owner.f32_at(0x98) > 0.0 {
                seam_call(seam, 0x007b_bcb0, obj, &[]);
                let tick = f32::from_bits(seam_call(seam, 0x007b_bf30, owner, &[]) as u32);
                seam_call(seam, 0x0040_db80, obj, &[tick.to_bits() as i64]);
                vdispatch(seam, obj, 0x48, &[0x4000_0000]);
            }
        }
        seam_call(seam, 0x007b_ca40, obj, &[]);
        vdispatch(seam, obj, 0x1c4, &[]);
        ref_id = obj.word(0x3c);
        if ref_id != 0 {
            if !g.skip {
                seam_call(seam, 0x004d_e880, ref_obj, &[g.this_id]);
            }
            seam_call(seam, 0x004e_52d0, ref_obj, &[g.this_id, 0]);
        }
        let scene_id = vdispatch(seam, obj, 0x1d0, &[]);
        if scene_id != 0 {
            if amount > g.threshold && obj.byte(0xd0) == 0 {
                let f = scene.word(0x30);
                scene.set_word(0x30, f | 1);
            } else {
                let f = scene.word(0x30);
                scene.set_word(0x30, f & !1);
            }
            let r_id = seam_call(seam, 0x004d_5230, ref_obj, &[]);
            if r_id != 0 && parent_chain.word(0x10) != 0 {
                vdispatch(seam, parent_scene, 0xdc, &[scene_id, 1]);
            }
            let a_id = vdispatch(seam, scene, 0x0c, &[]);
            if a_id != 0 {
                let a2_id = vdispatch(seam, scene_a, 0x10, &[]);
                if a2_id != 0 {
                    let f = scene_a2.word(0x30);
                    scene_a2.set_word(0x30, f | 0x4000);
                    scene_a2.set_f32(0xb4, 1.0);
                    scene_a2.set_f32(0xb8, 1.0);
                }
            }
        }
        let stored = seam_call(seam, 0x0047_84f0, obj, &[scene_id, g.str_a, g.str_b]);
        obj.set_f32(0x88, f32::from_bits(stored as u32));
    }
    if !g.skip {
        let pointee_id = vdispatch(seam, obj, 0x168, &[]);
        if pointee_id != 0 {
            let target_id = data_obj.word(0x60);
            if target_id != 0 {
                let a = obj.word(0xc4) as i64;
                let pos_id = vdispatch(seam, obj, 0x1f4, &[]);
                let _ = pos_id;
                let notify_arg = seam_call(seam, 0x004a_52b0, owner, &[]);
                seam_call(
                    seam,
                    g.notify_fn,
                    target_obj,
                    &[
                        pointee_id,
                        pos_first.f32_at(0x00).to_bits() as i64,
                        pos_first.f32_at(0x04).to_bits() as i64,
                        pos_first.f32_at(0x08).to_bits() as i64,
                        notify_arg,
                        2,
                        a,
                    ],
                );
            }
        }
        seam_call(seam, 0x007b_c9b0, obj, &[]);
        let slot_hit = seam_call(seam, 0x00bd_0390, slot_a, &[]) != 0
            || seam_call(seam, 0x00bd_0390, slot_b, &[]) != 0;
        if slot_hit {
            vdispatch(seam, obj, 0x1f4, &[]);
            let size = g.size_factor * obj.f32_at(0x8c);
            seam_call(seam, 0x0072_7dd0, obj, &[size.to_bits() as i64, first_id]);
        }
        if obj.word(0x3c) != 0 && obj.byte(0xd1) != 0 {
            vdispatch(seam, obj, 0x1f4, &[]);
            let px = pos_first.f32_at(0x00);
            let py = pos_first.f32_at(0x04);
            let pz = f32::from_bits(seam_call(seam, 0x004d_5350, ref_obj, &[]) as u32);
            let size = obj.f32_at(0x8c) / g.size_divisor;
            let seed = seam_call(seam, 0x0046_8fd0, obj, &[]);
            seam_call(seam, 0x0046_8d80, rot, &[seed]);
            seam_call(
                seam,
                0x005b_4ef0,
                obj,
                &[
                    other.word(0x3c) as i64,
                    1.0f32.to_bits() as i64,
                    g.effect_value.to_bits() as i64,
                    0,
                    px.to_bits() as i64,
                    py.to_bits() as i64,
                    pz.to_bits() as i64,
                    size.to_bits() as i64,
                    7,
                    0,
                ],
            );
            let handle_id = seam_call(seam, 0x00bc_fcd0, handle_global, &[g.name_id, 0x102]);
            let _ = handle_id;
            if seam_call(seam, 0x00bd_0390, handle_block, &[]) != 0 {
                seam_call(
                    seam,
                    0x00bd_0290,
                    handle_block,
                    &[
                        px.to_bits() as i64,
                        py.to_bits() as i64,
                        pz.to_bits() as i64,
                    ],
                );
                seam_call(seam, 0x00bd_00c0, handle_block, &[0]);
            }
        }
    }
    if g.debug_count > 0 {
        let node_id = seam_call(
            seam,
            0x0047_9c00,
            obj,
            &[2.5f32.to_bits() as i64, g.color_id, 1],
        );
        seam_call(seam, 0x0082_68a0, debug_node, &[]);
        vdispatch(seam, obj, 0x1f4, &[]);
        debug_node.set_f32(0x58, pos_first.f32_at(0x00));
        debug_node.set_f32(0x5c, pos_first.f32_at(0x04));
        debug_node.set_f32(0x60, pos_first.f32_at(0x08));
        seam_call(seam, 0x0043_3df0, world, &[node_id, 10.0f32.to_bits() as i64]);
    }
    if fresh {
        seam_call(seam, 0x0078_bce0, register_obj, &[g.this_id, 0, 0, 0, 0]);
    }
    if g.list_flag {
        let node_id = seam_call(seam, 0x0042_3640, list_alloc, &[]);
        list_node.set_word(0x00, g.this_id as u32);
        list_node.set_word(0x04, 0);
        list_node.set_word(0x08, list_globals.word(0x00));
        if list_globals.word(0x00) != 0 {
            head_node.set_word(0x04, node_id as u32);
        } else {
            list_globals.set_word(0x04, node_id as u32);
        }
        let count = list_alloc.word(0x00);
        list_alloc.set_word(0x00, count + 1);
        list_globals.set_word(0x00, node_id as u32);
    }
}
