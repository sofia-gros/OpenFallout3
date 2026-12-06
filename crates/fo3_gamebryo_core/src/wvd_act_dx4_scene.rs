// Action family, scene/projectile part (DX4). See act_dx4.rs
// for the family note and MAPPING.md.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// 0x00780e90 - remove a perk: a null perk does nothing. Walk the
/// perk chain embedded at this +0x7b4 (caller binds it in list order;
/// node layout: item at +0x00, next at +0x04; item layout: perk at
/// +0x00) for the first item whose perk word equals the perk id;
/// when found, run the perk's remove call 0x00547180 with this, then
/// the list removal 0x00421610 on the chain head with the found item,
/// then the free call 0x006863b0.
pub fn act_780e90(
    seam: Seam,
    obj: &mut Obj,
    perk: &mut Obj,
    items: &[Obj],
    item_ids: &[i64],
    perk_id: i64,
    this_id: i64,
) {
    if perk_id == 0 {
        return;
    }
    let mut found = 0i64;
    for (item, item_id) in items.iter().zip(item_ids.iter()) {
        if *item_id != 0 && item.word(0x00) as i64 == perk_id {
            found = *item_id;
            break;
        }
    }
    if found == 0 {
        return;
    }
    seam_call(seam, 0x0054_7180, perk, &[this_id]);
    seam_call(seam, 0x0042_1610, obj, &[found]);
    seam_call(seam, 0x0068_63b0, obj, &[]);
}

/// 0x00780f00 - route an object into the typed table: a null object
/// does nothing; when the object's virtual at byte offset 0x10 does
/// not return 2, nothing happens; the type byte at object +0x08 must
/// be below 0x25; the table element (element size 8, table premise:
/// the caller binds the element block) then runs the removal/insert
/// call 0x00421610 with the object.
pub fn act_780f00(seam: Seam, obj: &mut Obj, target: &mut Obj, element: &mut Obj, object_id: i64, object_present: bool) {
    let _ = obj;
    if !object_present {
        return;
    }
    if vdispatch(seam, target, 0x10, &[]) != 2 {
        return;
    }
    let index = target.byte(0x08);
    if index >= 0x25 {
        return;
    }
    seam_call(seam, 0x0042_1610, element, &[object_id]);
}

/// 0x00795030 - reachability/distance update: when both gate words
/// at +0x84 and +0x80 are zero and the free test 0x007c8ac0 with
/// (a, d, this, word at +0x1c) passes, run the member call
/// 0x007ca9f0 with (a, point, c, d, e, f); when that succeeds, the
/// distance between the point block and the point returned by the
/// vtable getter at byte offset 0x1f4 (caller binds the returned
/// block) is stored as a float at +0xcc and the result is true.
pub fn act_795030(
    seam: Seam,
    obj: &mut Obj,
    point: &Obj,
    other_point: &Obj,
    a: i64,
    point_id: i64,
    c: i64,
    d: i64,
    e: i64,
    f: i64,
    this_id: i64,
) -> bool {
    if obj.word(0x84) == 0 && obj.word(0x80) == 0 {
        if seam_call(seam, 0x007c_8ac0, obj, &[a, d, this_id, obj.word(0x1c) as i64]) != 0 {
            let called = seam_call(seam, 0x007c_a9f0, obj, &[a, point_id, c, d, e, f]);
            if called != 0 {
                vdispatch(seam, obj, 0x1f4, &[]);
                let dx = point.f32_at(0x00) - other_point.f32_at(0x00);
                let dy = point.f32_at(0x04) - other_point.f32_at(0x04);
                let dz = point.f32_at(0x08) - other_point.f32_at(0x08);
                obj.set_f32(0xcc, (dx * dx + dy * dy + dz * dz).sqrt());
                return true;
            }
        }
    }
    false
}

/// 0x00794ec0 - projectile transform update (projectile layout:
/// flags word +0x08, data pointer +0x1c, present byte +0x88, matrix
/// +0x8c, timer float +0xd0, value float +0xd8, source +0xf4, target
/// +0x140; node layout: flags +0x30, matrix +0x34, point +0x58,
/// matrix +0x68, point +0x8c): when flag bit 5 is set, nothing
/// happens. A zero timer runs 0x007cb030 with dt. The source node's
/// transform (source virtual get-node at byte offset 0x20c) and this
/// node's (byte offset 0x1d0) combine: when the source is the global
/// character premise (`player_id`), the node matrix at +0x34 becomes
/// this matrix times the source matrix and 0x007c7fd0 runs with the
/// product (the product travels in the seam args as its nine
/// component bit patterns); the node point at +0x58 is copied from
/// the source point and 0x004eeae0 runs with it. The target at +0x140
/// receives this float at +0xd8 into its +0x6c. A timer above 5 runs
/// 0x007c8650; the present byte with a timer at or past the data
/// threshold (float at data +0x90) sets the node flag bit 0 (through
/// two further get-node calls) and runs 0x007c8650 again.
#[allow(clippy::too_many_arguments)]
pub fn act_794ec0(
    seam: Seam,
    obj: &mut Obj,
    source: &mut Obj,
    source_node: &mut Obj,
    node: &mut Obj,
    data: &Obj,
    target: &mut Obj,
    dt: f32,
    player_id: i64,
) {
    if (obj.word(0x08) >> 5) & 1 != 0 {
        return;
    }
    if obj.f32_at(0xd0) == 0.0 {
        seam_call(seam, 0x007c_b030, obj, &[dt.to_bits() as i64]);
    }
    let src_id = obj.word(0xf4);
    let owner_id = if src_id != 0 {
        vdispatch(seam, source, 0x20c, &[])
    } else {
        0
    };
    let node_id = vdispatch(seam, obj, 0x1d0, &[]);
    if owner_id != 0 && node_id != 0 {
        if src_id as i64 == player_id {
            let mut product = [0f32; 9];
            for r in 0..3 {
                for c in 0..3 {
                    let mut acc = 0.0f32;
                    for k in 0..3 {
                        acc += obj.f32_at(0x8c + (r * 3 + k) * 4)
                            * source_node.f32_at(0x68 + (k * 3 + c) * 4);
                    }
                    product[r * 3 + c] = acc;
                }
            }
            for i in 0..9 {
                node.set_f32(0x34 + i * 4, product[i]);
            }
            let args: Vec<i64> = product.iter().map(|v| v.to_bits() as i64).collect();
            seam_call(seam, 0x007c_7fd0, obj, &args);
        }
        for i in 0..3 {
            let v = source_node.f32_at(0x8c + i * 4);
            node.set_f32(0x58 + i * 4, v);
        }
        seam_call(seam, 0x004e_eae0, obj, &[owner_id + 0x8c]);
    }
    if obj.word(0x140) != 0 {
        let v = obj.f32_at(0xd8);
        target.set_f32(0x6c, v);
    }
    if obj.f32_at(0xd0) > 5.0 {
        seam_call(seam, 0x007c_8650, obj, &[]);
    }
    if obj.byte(0x88) != 0 && obj.f32_at(0xd0) >= data.f32_at(0x90) {
        if vdispatch(seam, obj, 0x1d0, &[]) != 0 {
            vdispatch(seam, obj, 0x1d0, &[]);
            let flags = node.word(0x30);
            node.set_word(0x30, flags | 1);
        }
        seam_call(seam, 0x007c_8650, obj, &[]);
    }
}

/// 0x007957f0 - node rotation refresh: resolve this node's object
/// through the get-node virtual at byte offset 0x1d0; when the
/// process at +0xf4 exists and its node (virtual at byte offset
/// 0x20c) exists, update the node downward (virtual at byte offset
/// 0x00 with a zeroed update block premise), extract the source
/// rotation (embedded at source +0x68) into a matrix through
/// 0x00475380 (on failure the matrix is zeroed), and set this
/// rotation at +0x8c from the current node's rotation conversion
/// 0x00424020 (the result matrix travels in the caller-bound result
/// block). Finally run 0x007955e0 with (node, max(scale at +0xcc,
/// 1.0), 0.0).
#[allow(clippy::too_many_arguments)]
pub fn act_7957f0(
    seam: Seam,
    obj: &mut Obj,
    process: &mut Obj,
    source: &mut Obj,
    node: &mut Obj,
    matrix: &mut Obj,
    converted: &Obj,
    update_id: i64,
    matrix_id: i64,
) {
    let node_id = vdispatch(seam, obj, 0x1d0, &[]);
    if node_id == 0 {
        return;
    }
    if obj.word(0xf4) != 0 {
        let source_id = vdispatch(seam, process, 0x20c, &[]);
        if source_id != 0 {
            vdispatch(seam, node, 0x00, &[update_id]);
            let ok = seam_call(seam, 0x0047_5380, source, &[matrix_id]);
            if ok == 0 {
                for i in 0..9 {
                    matrix.set_f32(i * 4, 0.0);
                }
            }
            let current_id = vdispatch(seam, obj, 0x1d0, &[]);
            let _ = current_id;
            seam_call(seam, 0x0042_4020, node, &[matrix_id]);
            for i in 0..9 {
                let v = converted.f32_at(i * 4);
                obj.set_f32(0x8c + i * 4, v);
            }
        }
    }
    let mut s = obj.f32_at(0xcc);
    if s < 1.0 {
        s = 1.0;
    }
    seam_call(seam, 0x0079_55e0, obj, &[node_id, s.to_bits() as i64, 0]);
}

/// 0x00787de0 - player state save (player layout: position +0x2c,
/// cell +0x3c, data +0x1cc, actor +0x598, kind +0x59c, value +0x5a4,
/// state bytes +0x5a8/+0x5ab, fov +0x5bc, mode +0x5f0, saved position
/// +0x6ec, saved cell +0x6f8, tail sub-object +0x7b0): run the member
/// call 0x007007c0 with (a1, a2); in mode, run 0x00775430 with
/// (state byte A == 0) and, when state byte D is set, 0x00775570
/// with 1; run the free call 0x006a21c0 with (data, this); when the
/// actor exists and the kind is not 3, run 0x007841a0 with (actor,
/// kind, value); run 0x006a7210 and 0x006b8760; save the position;
/// save the cell resolved through 0x004d3780 on the cell (called
/// twice when it resolves, once for the test and once for the
/// value), or the cell itself when either is null; apply the fov
/// (renderer premise call 0x00aaeaf0 with (fov, 0, 0, 0) on the
/// renderer block, then the free call 0x00ada410 with the fov);
/// finally the tail call 0x00634f80 with (a1, a2).
#[allow(clippy::too_many_arguments)]
pub fn act_787de0(
    seam: Seam,
    obj: &mut Obj,
    cell: &mut Obj,
    renderer: &mut Obj,
    this_id: i64,
    a1: i64,
    a2: i64,
) {
    seam_call(seam, 0x0070_07c0, obj, &[a1, a2]);
    if obj.word(0x5f0) != 0 {
        let state_a = obj.byte(0x5a8);
        seam_call(seam, 0x0077_5430, obj, &[(state_a == 0) as i64]);
        if obj.byte(0x5ab) != 0 {
            seam_call(seam, 0x0077_5570, obj, &[1]);
        }
    }
    seam_call(seam, 0x006a_21c0, obj, &[obj.word(0x1cc) as i64, this_id]);
    let actor = obj.word(0x598);
    if actor != 0 && obj.word(0x59c) as i32 != 3 {
        let value = obj.f32_at(0x5a4);
        seam_call(
            seam,
            0x0078_41a0,
            obj,
            &[actor as i64, obj.word(0x59c) as i64, value.to_bits() as i64],
        );
    }
    seam_call(seam, 0x006a_7210, obj, &[]);
    seam_call(seam, 0x006b_8760, obj, &[]);
    for i in 0..3 {
        let v = obj.f32_at(0x2c + i * 4);
        obj.set_f32(0x6ec + i * 4, v);
    }
    let cell_id = obj.word(0x3c);
    if cell_id != 0 {
        let resolved = seam_call(seam, 0x004d_3780, cell, &[]);
        if resolved != 0 {
            let resolved2 = seam_call(seam, 0x004d_3780, cell, &[]);
            obj.set_word(0x6f8, resolved2 as u32);
        } else {
            obj.set_word(0x6f8, cell_id);
        }
    } else {
        obj.set_word(0x6f8, cell_id);
    }
    let fov = obj.f32_at(0x5bc);
    seam_call(seam, 0x00aa_eaf0, renderer, &[fov.to_bits() as i64, 0, 0, 0]);
    seam_call(seam, 0x00ad_a410, obj, &[fov.to_bits() as i64]);
    seam_call(seam, 0x0063_4f80, obj, &[a1, a2]);
}
