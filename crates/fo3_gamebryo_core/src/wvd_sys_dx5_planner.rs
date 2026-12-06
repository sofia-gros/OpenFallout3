// Planner expansion body (DX5). See sys_dx5.rs for the
// family note and MAPPING.md for the layout premises.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam, SEAM_CONSTRUCT};

pub use crate::wvd_sys_dx5::POOL_ALLOC;

// ---- 0x007aa5f0: planner expansion -------------------------------------
//
// Layout premises (MAPPING.md): input block { cost +0x00, state
// +0x08, parent +0x10 }; state block (batch layout) { pair item ids
// at +0x5c + 8*i, pair source ids at +0x60 + 8*i, remap table at
// +0x50, count at +0xdc, flag word at +0xe0 }; pair item block
// { key +0x00, value +0x04 }; goal block { flags byte +0x28 };
// node block { cost +0x04, state +0x08, record +0x0c }; record block
// { goal +0x00, source +0x04, param +0x08, scratch +0x0c }; output
// array block { data premise, size +0x08, capacity +0x0c } with its
// elements in the caller-bound `out_items` slice. Goal links and the
// three goal item lists are bound as slices in list order.

fn remap_index(v: i64) -> Option<usize> {
    let shifted = (v as u32).wrapping_add(0xffea);
    if shifted <= 2 {
        Some(shifted as usize)
    } else {
        None
    }
}

fn batch_add(state: &mut Obj, item_id: i64, source_id: i64) {
    let count = state.word(0xdc) as usize;
    state.set_word(0x5c + count * 8, item_id as u32);
    state.set_word(0x60 + count * 8, source_id as u32);
    state.set_word(0xdc, (count + 1) as u32);
}

fn array_set_capacity(
    seam: Seam,
    output: &mut Obj,
    out_items: &mut [i64],
    count: i64,
) {
    if count as u32 != output.word(0x0c) {
        if (count as u32) < output.word(0x08) {
            output.set_word(0x08, count as u32);
        }
        let keep = output.word(0x08) as i64;
        seam_call(seam, 0x0079_9ae0, output, &[count, keep]);
        output.set_word(0x0c, count as u32);
        let _ = out_items;
    }
}

fn array_append(seam: Seam, output: &mut Obj, out_items: &mut [i64], item: i64) {
    if output.word(0x08) == output.word(0x0c) {
        if output.word(0x0c) == 0 {
            vdispatch(seam, output, 0x04, &[4]);
            output.set_word(0x0c, 4);
        } else {
            let capacity = output.word(0x0c);
            let grown = if capacity > 0x400 {
                capacity + 0x400
            } else {
                capacity * 2
            };
            let keep = output.word(0x08) as i64;
            seam_call(seam, 0x0079_9ae0, output, &[grown as i64, keep]);
            output.set_word(0x0c, grown);
        }
    }
    let size = output.word(0x08);
    if let Some(slot) = out_items.get_mut(size as usize) {
        *slot = item;
    }
    output.set_word(0x08, size + 1);
}

fn array_clear(output: &mut Obj, has_data: bool) {
    if has_data {
        output.set_word(0x08, 0);
    }
}

/// 0x007aa5f0 - planner expansion (see the layout premises above):
/// for every pair of the input state, walk the goal links for the
/// pair key (global table premise: caller binds the link slice);
/// skip flagged goals on non-initial inputs; test eligibility
/// through 0x007bb290 on the goal's first list, remap the pair value
/// through the input state's remap table when it falls in the
/// -0x16..-0x14 window, publish the scratch cell through the
/// target's scratch pointer at +0xa4, test the goal through its
/// virtual at byte offset 0x00 and its cost through byte offset
/// 0x0c (costs at or above the float maximum are rejected); build a
/// new state (pool allocation of 0xe4 with the tag premise, batch
/// construction), fold the goal's first/second/requirement items and
/// the input pairs into it (allocating 8-byte pair items when
/// missing), hash it through 0x007a9b80, and insert through
/// 0x005dbc20: result 0 stores the state and zeroes the node cost
/// and falls into result 1, which records (goal, pair source,
/// param, scratch) and appends the node to the output. A pair with
/// no successful goal clears the output and fails the call.
#[allow(clippy::too_many_arguments)]
pub fn sys_7aa5f0(
    seam: Seam,
    obj: &mut Obj,
    input: &Obj,
    input_state: &Obj,
    pair_items: &[Obj],
    links: &[Obj],
    goals: &mut [Obj],
    first_items: &[Obj],
    second_items: &[Obj],
    requirement_items: &[Obj],
    new_state: &mut Obj,
    new_item: &mut Obj,
    record: &mut Obj,
    node: &mut Obj,
    output: &mut Obj,
    out_items: &mut [i64],
    pool: &mut Obj,
    target: &mut Obj,
    target_scratch: &mut Obj,
    scratch_cell: &mut Obj,
    ctx_id: i64,
    target_id: i64,
    pool_tag: i64,
    output_has_data: bool,
    scratch_ptr_id: i64,
    node_id: i64,
) -> bool {
    let base_cost = input.f32_at(0x00);
    let initial = input.word(0x10) == 0;
    if initial {
        array_set_capacity(seam, output, out_items, 16);
    }
    let pair_count = input_state.word(0xdc) as usize;
    for i in 0..pair_count {
        let item_id = input_state.word(0x5c + i * 8);
        let item = &pair_items[i];
        let key = item.word(0x00) as i32 as i64;
        let mut any = false;
        for (link, goal) in links.iter().zip(goals.iter_mut()) {
            let goal_id = link.word(0x00);
            if goal_id == 0 {
                break;
            }
            if goal.byte(0x28) & 1 != 0 && !initial {
                continue;
            }
            let value = item.word(0x04) as i32 as i64;
            let eligible = seam_call(seam, 0x007b_b290, goal, &[key, value]) != 0;
            let mut param = value;
            if let Some(idx) = remap_index(param) {
                param = input_state.word(0x50 + idx * 4) as i32 as i64;
            }
            scratch_cell.set_word(0x00, (-1i32) as u32);
            target_scratch.set_word(0x04, scratch_ptr_id as u32);
            let _ = target;
            if !eligible {
                continue;
            }
            if vdispatch(seam, goal, 0x00, &[target_id, ctx_id, param]) == 0 {
                continue;
            }
            let cost = f32::from_bits(vdispatch(seam, goal, 0x0c, &[target_id, param]) as u32);
            if !(cost < 3.4028234663852886e38_f32) {
                continue;
            }
            let state_id = seam_call(seam, POOL_ALLOC, pool, &[0xe4, pool_tag]);
            seam_call(seam, SEAM_CONSTRUCT, new_state, &[ctx_id]);
            new_state.set_word(0xdc, 0);
            new_state.set_word(0xe0, (-1i32) as u32);
            for list in [first_items, second_items] {
                for it in list {
                    let mut ty = it.word(0x04) as i32 as i64;
                    if ty == -1 {
                        ty = param;
                    }
                    if let Some(idx) = remap_index(ty) {
                        ty = new_state.word(0x50 + idx * 4) as i32 as i64;
                    }
                    let k1 = it.word(0x00) as i32 as i64;
                    seam_call(seam, 0x007b_b0f0, new_state, &[k1, ty]);
                }
            }
            for j in 0..pair_count {
                let src = &pair_items[j];
                let mut ty = src.word(0x04) as i32 as i64;
                if ty == -1 {
                    ty = param;
                }
                if let Some(idx) = remap_index(ty) {
                    ty = new_state.word(0x50 + idx * 4) as i32 as i64;
                }
                let k1 = src.word(0x00) as i32 as i64;
                if seam_call(seam, 0x007b_b0b0, new_state, &[k1, ty]) == 0 {
                    let new_id = seam_call(seam, POOL_ALLOC, pool, &[8, pool_tag]);
                    seam_call(seam, SEAM_CONSTRUCT, new_item, &[k1, ty]);
                    new_item.set_word(0x00, k1 as u32);
                    new_item.set_word(0x04, ty as u32);
                    let source = input_state.word(0x60 + j * 8) as i64;
                    batch_add(new_state, new_id, source);
                }
            }
            for it in requirement_items {
                let mut ty = it.word(0x04) as i32 as i64;
                if ty == -1 {
                    ty = param;
                }
                if let Some(idx) = remap_index(ty) {
                    ty = new_state.word(0x50 + idx * 4) as i32 as i64;
                }
                let k1 = it.word(0x00) as i32 as i64;
                if seam_call(seam, 0x007b_b0b0, new_state, &[k1, ty]) == 0 {
                    let new_id = seam_call(seam, POOL_ALLOC, pool, &[8, pool_tag]);
                    seam_call(seam, SEAM_CONSTRUCT, new_item, &[k1, ty]);
                    new_item.set_word(0x00, k1 as u32);
                    new_item.set_word(0x04, ty as u32);
                    batch_add(new_state, new_id, state_id);
                }
            }
            any = true;
            let hash = seam_call(seam, 0x007a_9b80, new_state, &[]);
            let total_cost = cost + base_cost;
            let result = seam_call(
                seam,
                0x005d_bc20,
                obj,
                &[hash, total_cost.to_bits() as i64],
            );
            match result {
                0 => {
                    node.set_word(0x08, state_id as u32);
                    node.set_f32(0x04, 0.0);
                    let record_id = seam_call(seam, POOL_ALLOC, pool, &[0x10, pool_tag]);
                    let source = input_state.word(0x60 + i * 8) as i64;
                    seam_call(seam, SEAM_CONSTRUCT, record, &[goal_id as i64, source, param]);
                    record.set_word(0x00, goal_id);
                    record.set_word(0x04, source as u32);
                    record.set_word(0x08, param as u32);
                    record.set_word(0x0c, scratch_cell.word(0x00));
                    node.set_word(0x0c, record_id as u32);
                    array_append(seam, output, out_items, node_id);
                }
                1 => {
                    let record_id = seam_call(seam, POOL_ALLOC, pool, &[0x10, pool_tag]);
                    let source = input_state.word(0x60 + i * 8) as i64;
                    seam_call(seam, SEAM_CONSTRUCT, record, &[goal_id as i64, source, param]);
                    record.set_word(0x00, goal_id);
                    record.set_word(0x04, source as u32);
                    record.set_word(0x08, param as u32);
                    record.set_word(0x0c, scratch_cell.word(0x00));
                    node.set_word(0x0c, record_id as u32);
                    array_append(seam, output, out_items, node_id);
                }
                _ => {}
            }
            let _ = item_id;
        }
        if !any {
            array_clear(output, output_has_data);
            return false;
        }
    }
    true
}
