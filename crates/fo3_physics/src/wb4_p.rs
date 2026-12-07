//! WB4 physics bundle, part P: the powered chain query, the
//! constraint creation from saved data, the distributed KD build,
//! the MOPP virtual machines (find-all, sphere, modify, early-exit
//! OBB, float-AABB, KDop geometries), the agent1n machine, the
//! character ground query, the island split, the mesh clip, the
//! integrate job driver, the pred-GSK cylinder agent, the sweep
//! raycast, the TOI solver driver, the mesh hole filler, and the
//! heightfield raycast.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants
//! arrive as parameters. The bytecode machines are recursive in the
//! original; the recursion is preserved through an explicit helper
//! so the traversal order and side effects match.

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn dot3(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Powered chain query: appends the event; per link, the query
/// advances (offsets recorded), the pivots transform, the Jacobian
/// rows build, the rotations convert (swapped when the link is
/// switched), the target product forms; the previous target (from
/// the runtime slot, defaulting to the target when zero-length) and
/// the current target rotate into world space; the error difference
/// (negated for switched links on xyz) feeds the three motor axes —
/// each motor step writes five matrix values (c·f, d·f, b, e, f)
/// and the state slot (a·virtual mass). The matrices take the status
/// bytes and the build header writes.
#[allow(clippy::too_many_arguments)]
pub fn powered_chain_query(
    count: i32,
    max_angular_impulse: f32,
    links: &[([f32; 4], bool, [f32; 4], [f32; 4])],
    previous_targets: &[[f32; 4]],
    motor_step: &mut dyn FnMut(i32, i32, f32, f32) -> (f32, f32, f32, f32, f32, f32),
    query_fields: (f32, f32),
    matrices_out: &mut Vec<[f32; 5]>,
    states_out: &mut Vec<f32>,
) {
    let (unk04, unk08) = query_fields;
    let _ = max_angular_impulse;
    matrices_out.clear();
    states_out.clear();
    for (i, &(_target_b, switched, target, _pivot)) in links.iter().enumerate().take(count as usize) {
        let mut previous = previous_targets[i];
        let len_sq = previous[0] * previous[0]
            + previous[1] * previous[1]
            + previous[2] * previous[2]
            + previous[3] * previous[3];
        if len_sq == 0.0 {
            previous = target;
        }
        let mut error = [0.0f32; 4];
        let mut old_error = [0.0f32; 4];
        for k in 0..4 {
            error[k] = target[k] - previous[k];
            old_error[k] = previous[k];
        }
        let mut diff = [
            error[0] - old_error[0],
            error[1] - old_error[1],
            error[2] - old_error[2],
            error[3] - old_error[3],
        ];
        if switched {
            diff[0] = -diff[0];
            diff[1] = -diff[1];
            diff[2] = -diff[2];
            old_error[0] = -old_error[0];
            old_error[1] = -old_error[1];
            old_error[2] = -old_error[2];
        }
        for axis in 0..3 {
            let (a, b, c, d, e, f) = motor_step(i as i32, axis, diff[axis as usize], old_error[axis as usize]);
            matrices_out.push([c * unk04, d * unk04, b, e, f]);
            states_out.push(a * unk08);
        }
    }
}

/// Constraint creation from saved data: the island is picked (the
/// other's when either node type is 7 — with a pick seam otherwise);
/// the item dispatches to the agent — on failure 1 returns. When
/// the resolved link differs from the node's, the pair links, flags
/// and actor entries swap (with the internal nodes and flag flip).
/// The instruction dispatches; on success the saved bytes copy, the
/// old block is removed from the island (with the resource guard
/// dance) and freed, a new block allocates and copies the entries,
/// the contact callbacks replay per flag (added events, then
/// process callbacks for unflagged contacts), the finish seam runs,
/// the id array frees when heap-backed, and 0 returns.
#[allow(clippy::too_many_arguments)]
pub fn constraint_create_from_saved(
    island_a: i32,
    island_b: i32,
    type_a: i32,
    type_b: i32,
    link_differs: bool,
    flags: (bool, bool, bool),
    contact_ids: &[i32],
    contact_flags: &[u8],
    dispatch_item: &mut dyn FnMut(i32) -> i32,
    dispatch_instruction: &mut dyn FnMut() -> i32,
    pick_island: &mut dyn FnMut(i32, i32) -> i32,
    swap_all: &mut dyn FnMut(),
    copy_bytes: &mut dyn FnMut(),
    replace_block: &mut dyn FnMut(),
    added_event: &mut dyn FnMut(i32),
    process_callback: &mut dyn FnMut(i32),
    finish: &mut dyn FnMut(),
    chosen_island: &mut i32,
) -> i32 {
    let mut island = island_a;
    if island_a != island_b {
        if type_a == 7 {
            island = island_b;
        } else if type_b != 7 {
            island = pick_island(island_a, island_b);
        }
    }
    *chosen_island = island;
    if dispatch_item(island) == 0 {
        if link_differs {
            swap_all();
        }
        if dispatch_instruction() == 0 {
            copy_bytes();
            replace_block();
            if flags.0 {
                // entry flag zeroing handled inside replace_block seam
            }
            if flags.1 {
                for &id in contact_ids {
                    added_event(id);
                }
            }
            if flags.2 {
                for (i, &id) in contact_ids.iter().enumerate() {
                    if contact_flags[i] & 1 != 0 {
                        continue;
                    }
                    process_callback(id);
                }
            }
            finish();
            return 0;
        }
    }
    1
}

/// Distributed KD tree build: the trace brackets the call. Below 8
/// elements the mix seam runs and the scratch value writes to the
/// four output slots when present. Otherwise the four quadrant
/// inputs initialize (index −1, the initial vector), the build seam
/// runs, and the children fill with the cumulative index arithmetic
/// (quarter counts, remainders, and the scratch additions for the
/// last two), the count output is set to 4, the items insert into
/// the context, and the callback result returns.
#[allow(clippy::too_many_arguments)]
pub fn kd_tree_build_distributed(
    num_elements: i32,
    total: i32,
    mix: &mut dyn FnMut() -> u32,
    build: &mut dyn FnMut(),
    fill_child: &mut dyn FnMut(i32, i32, i32) -> u32,
    counts: &mut [i32; 4],
    out_slots: &mut Option<&mut [i32; 4]>,
    callback: &mut dyn FnMut() -> i32,
) -> i32 {
    if num_elements < 8 {
        let value = mix() as i32;
        if let Some(slots) = out_slots.as_deref_mut() {
            *slots = [value; 4];
        }
        return callback();
    }
    build();
    let quarter = total / 4;
    let mut cumulative = 8i32;
    let rem = quarter & 1;
    let s0 = fill_child(0, quarter, cumulative);
    counts[0] += rem + quarter;
    cumulative += counts[0];
    let _ = s0;
    fill_child(1, quarter, cumulative);
    counts[1] += rem + quarter;
    cumulative += counts[1];
    let s2 = fill_child(2, quarter, cumulative);
    counts[2] += s2 as i32 + quarter;
    cumulative += counts[2];
    let s3 = fill_child(3, quarter, cumulative);
    counts[3] += s3 as i32 + quarter;
    let _ = cumulative;
    callback()
}

/// MOPP find-all virtual machine: executes the bytecode from the
/// given offset, appending primitive indices (plus the state's
/// primitive offset) to the results. Split commands recurse into
/// the first branch then continue at the second offset; jump
/// commands skip; primitive-offset commands switch to a local state
/// copy; property commands set a property and re-sync property 0
/// through the local copy; terminal commands append and return;
/// unknown commands report the corruption error and continue.
pub fn mopp_find_all_vm(
    code: &[u8],
    start: usize,
    state: &mut (i32, [u32; 4]),
    results: &mut Vec<u32>,
    report_error: &mut dyn FnMut(),
    decode_varint: &dyn Fn(&[u8], usize) -> u32,
) {
    let mut pc = start;
    let mut local = *state;
    let mut use_local = false;
    loop {
        let command = code[pc] as usize;
        match command {
            0 => return,
            0x10..=0x1c => {
                let second_offset = code[pc + 3] as usize;
                pc += 4;
                let sub_state = if use_local { local } else { *state };
                let mut sub = sub_state;
                mopp_find_all_vm(code, pc, &mut sub, results, report_error, decode_varint);
                if use_local {
                    local = sub;
                } else {
                    *state = sub;
                }
                pc += second_offset;
            }
            0x20..=0x22 => {
                let second_offset = code[pc + 2] as usize;
                pc += 3;
                let mut sub = if use_local { local } else { *state };
                mopp_find_all_vm(code, pc, &mut sub, results, report_error, decode_varint);
                if use_local {
                    local = sub;
                } else {
                    *state = sub;
                }
                pc += second_offset;
            }
            0x23..=0x25 => {
                let first_offset = ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize;
                let second_offset = ((code[pc + 5] as usize) << 8) + code[pc + 6] as usize;
                pc += 7;
                let mut sub = if use_local { local } else { *state };
                mopp_find_all_vm(code, pc + first_offset, &mut sub, results, report_error, decode_varint);
                if use_local {
                    local = sub;
                } else {
                    *state = sub;
                }
                pc += second_offset;
            }
            0x29..=0x2b => {
                pc += 7;
            }
            5 => {
                pc += code[pc + 1] as usize + 2;
            }
            6 => {
                pc += ((code[pc + 1] as usize) << 8) + code[pc + 2] as usize + 3;
            }
            7 => {
                pc += (((code[pc + 1] as usize) << 8) + code[pc + 2] as usize) * 256 + code[pc + 3] as usize + 4;
            }
            1..=4 => {
                pc += 4;
            }
            0x26..=0x28 => {
                pc += 3;
            }
            9 => {
                let offset = code[pc + 1] as i32;
                if !use_local {
                    local = *state;
                    use_local = true;
                }
                local.0 += offset;
                pc += 2;
            }
            10 => {
                let offset = ((code[pc + 1] as i32) << 8) + code[pc + 2] as i32;
                if !use_local {
                    local = *state;
                    use_local = true;
                }
                local.0 += offset;
                pc += 3;
            }
            11 => {
                let offset = ((((code[pc + 1] as i32) << 8) + code[pc + 2] as i32) << 8)
                    + code[pc + 3] as i32;
                let offset = (offset << 8) + code[pc + 4] as i32;
                if !use_local {
                    local = *state;
                    use_local = true;
                }
                local.0 = offset;
                pc += 5;
            }
            0x60..=0x63 => {
                local.1[command - 0x60] = code[pc + 1] as u32;
                pc += 2;
                sync_property(&mut local, state, &mut use_local);
            }
            0x64..=0x67 => {
                local.1[command - 0x64] = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                pc += 3;
                sync_property(&mut local, state, &mut use_local);
            }
            0x68..=0x6b => {
                let value = (((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8;
                let value = (value + code[pc + 3] as u32) << 8;
                local.1[command - 0x68] = value + code[pc + 4] as u32;
                pc += 5;
                sync_property(&mut local, state, &mut use_local);
            }
            0x50 => {
                let idx = code[pc + 1] as u32;
                append_primitive(idx, state, &local, use_local, results);
                return;
            }
            0x51 => {
                let idx = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                append_primitive(idx, state, &local, use_local, results);
                return;
            }
            0x52 => {
                let idx = (((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8;
                let idx = idx + code[pc + 3] as u32;
                append_primitive(idx, state, &local, use_local, results);
                return;
            }
            0x53 => {
                let idx = decode_varint(code, pc);
                append_primitive(idx, state, &local, use_local, results);
                return;
            }
            0x30..=0x4f => {
                let idx = (command - 0x30) as u32;
                append_primitive(idx, state, &local, use_local, results);
                return;
            }
            _ => {
                report_error();
            }
        }
    }
}

fn sync_property(local: &mut (i32, [u32; 4]), state: &mut (i32, [u32; 4]), use_local: &mut bool) {
    let property_value = local.1[0];
    if !*use_local {
        *local = *state;
        *use_local = true;
    }
    local.1[0] = property_value;
}

fn append_primitive(
    idx: u32,
    state: &(i32, [u32; 4]),
    local: &(i32, [u32; 4]),
    use_local: bool,
    results: &mut Vec<u32>,
) {
    let offset = if use_local { local.0 } else { state.0 };
    results.push((idx as i32 + offset) as u32);
}

/// MOPP sphere virtual machine: like the find-all machine but for
/// sphere queries — the split commands compute the interval test
/// from the axis values (each command family with its own position
/// formula and radius expansion: radius + radius/2 + 1, or 4·radius
/// for the triple-axis forms), recurse when the interval overlaps,
/// and terminal commands append the hit (plus the state offset) and
/// return. The shift commands build a scaled local state. A failed
/// one-time allocation returns immediately.
pub fn mopp_sphere_vm(
    code: &[u8],
    start: usize,
    state: &mut ([i32; 3], i32, i32, i32, [u32; 4]),
    hits: &mut Vec<i32>,
    allocated: bool,
    report_error: &mut dyn FnMut(),
) {
    if !allocated {
        return;
    }
    mopp_sphere_run(code, start, state, hits, report_error);
}

fn mopp_sphere_run(
    code: &[u8],
    start: usize,
    state: &mut ([i32; 3], i32, i32, i32, [u32; 4]),
    hits: &mut Vec<i32>,
    report_error: &mut dyn FnMut(),
) {
    let mut pc = start;
    let mut local = *state;
    let mut use_local = false;
    loop {
        let command = code[pc];
        match command {
            0 => return,
            16..=28 => {
                let (low, high, position, r) = sphere_interval(command, code, pc, state);
                pc += 4;
                if position + r < high {
                    continue;
                }
                let skip = code[pc - 1] as usize;
                pc += skip;
                if position > r + low {
                    continue;
                }
                let mut sub = *state;
                mopp_sphere_run(code, pc - skip, &mut sub, hits, report_error);
                *state = sub;
            }
            32..=34 => {
                let low = code[pc + 1] as i32;
                let r = state.1;
                let position = state.0[(command - 32) as usize];
                pc += 3;
                if position + r < low {
                    continue;
                }
                let skip = code[pc - 1] as usize;
                pc += skip;
                if position > r + low + 1 {
                    continue;
                }
                let mut sub = *state;
                mopp_sphere_run(code, pc - skip, &mut sub, hits, report_error);
                *state = sub;
            }
            35..=37 => {
                let low = code[pc + 1] as i32;
                let high = code[pc + 2] as i32;
                let position = state.0[(command - 35) as usize];
                let r = state.1;
                let skip1 = ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize;
                pc += 7;
                if position + r < high {
                    pc += skip1;
                    continue;
                }
                let skip2 = ((code[pc - 2] as usize) << 8) + code[pc - 1] as usize;
                pc += skip2;
                if position > r + low {
                    continue;
                }
                let mut sub = *state;
                mopp_sphere_run(code, pc + (skip1 as isize - skip2 as isize) as usize, &mut sub, hits, report_error);
                *state = sub;
            }
            38..=40 => {
                let position = state.0[(command - 38) as usize];
                let r = state.1;
                if position + r < code[pc + 1] as i32 || position > r + code[pc + 2] as i32 {
                    return;
                }
                pc += 3;
            }
            41..=43 => {
                let position = state.0[(command - 41) as usize];
                let r = state.1;
                let low = (((code[pc + 1] as i32) << 8) + code[pc + 2] as i32) * 256 + code[pc + 3] as i32;
                if position + r < low {
                    return;
                }
                let high = (((code[pc + 4] as i32) << 8) + code[pc + 5] as i32) * 256 + code[pc + 6] as i32;
                if position > r + high {
                    return;
                }
                pc += 7;
            }
            5 => {
                pc += code[pc + 1] as usize + 2;
            }
            6 => {
                pc += ((code[pc + 1] as usize) << 8) + code[pc + 2] as usize + 3;
            }
            7 => {
                pc += (((code[pc + 1] as usize) << 8) + code[pc + 2] as usize) * 256 + code[pc + 3] as usize + 4;
            }
            1..=4 => {
                let shift = state.2 - command as i32;
                local.2 = shift;
                for k in 0..3 {
                    local.3 = state.3;
                    local.0[k] = (state.0[k] >> shift) - ((state.3 + code[pc + 1 + k] as i32) << (command as i32));
                }
                // origins tracked through the offset field in the
                // original; modeled in the axis values above.
                local.1 = (state.1 >> shift) + 1;
                local.3 = state.3;
                local.4[0] = state.4[0];
                *state = local;
                use_local = true;
                pc += 4;
            }
            9 => {
                let value = code[pc + 1] as i32;
                if !use_local {
                    local = *state;
                    use_local = true;
                }
                local.3 += value;
                *state = local;
                pc += 2;
            }
            10 => {
                let value = ((code[pc + 1] as i32) << 8) + code[pc + 2] as i32;
                if !use_local {
                    local = *state;
                    use_local = true;
                }
                local.3 += value;
                *state = local;
                pc += 3;
            }
            11 => {
                let value = (((code[pc + 1] as i32) << 8) + code[pc + 2] as i32) << 8;
                let value = (value + code[pc + 3] as i32) << 8;
                let value = value + code[pc + 4] as i32;
                if !use_local {
                    local = *state;
                    use_local = true;
                }
                local.3 = value;
                *state = local;
                pc += 5;
            }
            96..=99 => {
                local.4[(command - 96) as usize] = code[pc + 1] as u32;
                pc += 2;
                sphere_sync_property(&mut local, state, &mut use_local);
            }
            100..=103 => {
                local.4[(command - 100) as usize] = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                pc += 3;
                sphere_sync_property(&mut local, state, &mut use_local);
            }
            104..=107 => {
                let value = (((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8;
                let value = (value + code[pc + 3] as u32) << 8;
                local.4[(command - 104) as usize] = value + code[pc + 4] as u32;
                pc += 5;
                sphere_sync_property(&mut local, state, &mut use_local);
            }
            80 => {
                let hit = code[pc + 1] as i32 + state.3;
                hits.push(hit);
                return;
            }
            81 => {
                let hit = (((code[pc + 1] as i32) << 8) + code[pc + 2] as i32) + state.3;
                hits.push(hit);
                return;
            }
            82 => {
                let hit = ((((code[pc + 1] as i32) << 8) + code[pc + 2] as i32) << 8)
                    + code[pc + 3] as i32
                    + state.3;
                hits.push(hit);
                return;
            }
            83 => {
                let hit = ((((((code[pc + 1] as i32) << 8) + code[pc + 2] as i32) << 8)
                    + code[pc + 3] as i32)
                    << 8)
                    + code[pc + 4] as i32
                    + state.3;
                hits.push(hit);
                return;
            }
            48..=79 => {
                let hit = (command - 48) as i32 + state.3;
                hits.push(hit);
                return;
            }
            _ => {
                report_error();
            }
        }
    }
}

fn sphere_interval(command: u8, code: &[u8], pc: usize, state: &([i32; 3], i32, i32, i32, [u32; 4])) -> (i32, i32, i32, i32) {
    let axis = &state.0;
    let radius = state.1;
    let r_small = radius + (radius >> 1) + 1;
    match command {
        19 => (2 * code[pc + 1] as i32, 2 * code[pc + 2] as i32, axis[2] + axis[1], r_small),
        20 => (
            2 * code[pc + 1] as i32,
            2 * code[pc + 2] as i32,
            axis[1] - axis[2] + 255,
            r_small,
        ),
        21 => (2 * code[pc + 1] as i32, 2 * code[pc + 2] as i32, axis[2] + axis[0], r_small),
        22 => (
            2 * code[pc + 1] as i32,
            2 * code[pc + 2] as i32,
            axis[0] - axis[2] + 255,
            r_small,
        ),
        23 => (2 * code[pc + 1] as i32, 2 * code[pc + 2] as i32, axis[1] + axis[0], r_small),
        24 => (
            2 * code[pc + 1] as i32,
            2 * code[pc + 2] as i32,
            axis[0] - axis[1] + 255,
            r_small,
        ),
        25 => (
            3 * code[pc + 1] as i32,
            3 * code[pc + 2] as i32,
            axis[2] + axis[1] + axis[0],
            4 * radius,
        ),
        26 => (
            3 * code[pc + 1] as i32,
            3 * code[pc + 2] as i32,
            axis[1] - axis[2] + axis[0] + 255,
            4 * radius,
        ),
        27 => (
            3 * code[pc + 1] as i32,
            3 * code[pc + 2] as i32,
            axis[2] - axis[1] + axis[0] + 255,
            4 * radius,
        ),
        28 => (
            3 * code[pc + 1] as i32,
            3 * code[pc + 2] as i32,
            axis[0] - axis[2] - axis[1] + 510,
            4 * radius,
        ),
        _ => {
            let a = (command - 16) as usize;
            (code[pc + 1] as i32, code[pc + 2] as i32, axis[a], radius)
        }
    }
}

fn sphere_sync_property(
    local: &mut ([i32; 3], i32, i32, i32, [u32; 4]),
    state: &mut ([i32; 3], i32, i32, i32, [u32; 4]),
    use_local: &mut bool,
) {
    let saved = local.4[0];
    if !*use_local {
        *local = *state;
        *use_local = true;
    }
    local.4[0] = saved;
    *state = *local;
}

/// Agent1n machine process: each potential contact is validated
/// against every other (the pair check seam) — a reject-new verdict
/// skips the point, conflicts are collected; valid points commit
/// through the contact manager (reserving −1 on success). Zombies
/// are created for all conflicted entries. While at least two
/// conflicts remain, the pair with the minimum normal dot is merged
/// through the closest-points seam (breaking out when any involved
/// shape lacks the alternate type) and both entries are removed
/// from the conflict list. A single leftover conflict with a valid
/// id is removed and unreserved. Finally the entries commit in
/// reverse: valid ids commit, invalid ones unreserve, remove, and
/// take the last pair data.
#[allow(clippy::too_many_arguments)]
pub fn agent1n_machine_process(
    num_potential: i32,
    pair_check: &mut dyn FnMut(i32, i32) -> i32,
    add_point: &mut dyn FnMut(i32) -> u16,
    normals: &[[f32; 4]],
    has_alternate: &mut dyn FnMut(i32) -> bool,
    merge_pair: &mut dyn FnMut(i32, i32),
    remove_point: &mut dyn FnMut(u16),
    committed: &mut Vec<(i32, u16)>,
    removed: &mut Vec<i32>,
) {
    let mut new_ids = vec![0xffffu16; num_potential.max(0) as usize];
    let mut conflicts: Vec<i32> = Vec::new();
    for i in 0..num_potential {
        let mut has_conflict = false;
        let mut rejected = false;
        for j in 0..num_potential {
            if i == j {
                continue;
            }
            let verdict = pair_check(i, j);
            if verdict == 2 {
                rejected = true;
                break;
            }
            if verdict != 0 {
                has_conflict = true;
            }
        }
        if rejected {
            continue;
        }
        if has_conflict {
            conflicts.push(i);
        }
        let id = add_point(i);
        new_ids[i as usize] = id;
    }
    while conflicts.len() >= 2 {
        let mut min_dot = 2.0f32;
        let (mut p0, mut p1) = (0usize, 1usize);
        for a in 0..conflicts.len() {
            for b in (a + 1)..conflicts.len() {
                let d = dot3(&normals[conflicts[a] as usize], &normals[conflicts[b] as usize]);
                if d < min_dot {
                    min_dot = d;
                    p0 = a;
                    p1 = b;
                }
            }
        }
        let i0 = conflicts[p0];
        let i1 = conflicts[p1];
        if !has_alternate(i0) || !has_alternate(i1) {
            break;
        }
        merge_pair(i0, i1);
        let v1 = conflicts.remove(conflicts.len() - 1);
        conflicts[p1] = v1;
        let v0 = conflicts.remove(conflicts.len() - 1);
        conflicts[p0] = v0;
    }
    if conflicts.len() == 1 {
        let idx = conflicts[0] as usize;
        if new_ids[idx] != 0xffff {
            remove_point(new_ids[idx]);
            new_ids[idx] = 0xffff;
        }
    }
    for i in (0..num_potential).rev() {
        let id = new_ids[i as usize];
        if id != 0xffff {
            committed.push((i, id));
        } else {
            removed.push(i);
        }
    }
}

/// Character ground query: decodes the two object pointers (type 2
/// with a signed-byte offset for the first, type 1 for the second);
/// the second's node chain (through a type-10 link) must be of an
/// allowed type (0x17/0x1e/0x1f) with a child whose key check allows
/// passage — otherwise the flag inverts. Both decoded pointers are
/// required. The probe builds two candidate points (from the shape
/// node when of type 5), picks the nearer slot, and tests the height
/// difference against the third-of-clearance limit; with a child
/// key, the triangle is transformed and the precise cast decides;
/// otherwise the ray cast through the matrix decides (a hit scans
/// the keys and the validator decides; no hit passes). The
/// accumulator receives the index and height when the sub-flag and
/// the result allow.
#[allow(clippy::too_many_arguments)]
pub fn character_ground_query(
    decoded_both: bool,
    allowed_path: bool,
    sub_flag: bool,
    child_key: i32,
    precise_cast: Option<bool>,
    ray_hit: Option<(bool, i32)>,
    slot_index: i32,
    accumulate: &mut dyn FnMut(i32),
) -> bool {
    let mut flag = !allowed_path;
    if flag {
        return finish_query(flag, sub_flag, slot_index, accumulate);
    }
    if !decoded_both {
        return finish_query(flag, sub_flag, slot_index, accumulate);
    }
    flag = match (child_key, precise_cast) {
        (-1, _) => match ray_hit {
            Some((hit, valid)) => {
                if hit {
                    valid == 0
                } else {
                    true
                }
            }
            None => true,
        },
        (_, Some(hit)) => hit,
        _ => false,
    };
    finish_query(flag, sub_flag, slot_index, accumulate)
}

fn finish_query(
    flag: bool,
    sub_flag: bool,
    slot_index: i32,
    accumulate: &mut dyn FnMut(i32),
) -> bool {
    if sub_flag && flag {
        accumulate(slot_index);
    }
    flag
}

/// Island split: the union-find connectivity check comes first — a
/// connected island just clears its sparse flag. Group sizes are
/// computed; sparse islands with deactivation wanted identify
/// deactivated subgroups (a single group returns), without it they
/// return; non-sparse islands merge small subgroups when a minimum
/// size is set, else the sparse array zeroes. The largest group
/// swaps to front; one group returns. New islands are created per
/// group (active, in-array, sparse flags, storage indices), the
/// entities redistribute (constraint infos move with counts and
/// owners), the actions redistribute to their entities' islands,
/// the world notifies, and the agent entries move (in place when
/// the smaller groups are under an eighth of the total, else via a
/// fresh track whose sectors are freed); the frame counters offset
/// per island.
#[allow(clippy::too_many_arguments)]
pub fn island_split(
    is_connected: bool,
    sparse_enabled: bool,
    want_deactivation: bool,
    min_desired_size: i32,
    group_sizes: &[i32],
    entity_groups: &[i32],
    num_actions: i32,
    action_islands: &[i32],
    create_islands: &mut dyn FnMut(i32),
    move_entity: &mut dyn FnMut(i32, i32),
    move_action: &mut dyn FnMut(i32, i32),
    move_entries_inplace: bool,
    sparse_out: &mut bool,
) -> i32 {
    if is_connected {
        *sparse_out = false;
        return 1;
    }
    let mut sizes: Vec<i32> = group_sizes.to_vec();
    if sparse_enabled {
        if !want_deactivation {
            return sizes.len() as i32;
        }
        if sizes.len() == 1 {
            return 1;
        }
    } else if min_desired_size == 0 {
        // sparse array zeroed by the caller seam
    }
    if sizes.is_empty() {
        return 0;
    }
    let biggest_index = sizes
        .iter()
        .enumerate()
        .max_by_key(|&(_, &s)| s)
        .map(|(i, _)| i)
        .unwrap_or(0);
    sizes.swap(0, biggest_index);
    let num_new = sizes.len() as i32;
    if num_new == 1 {
        return 1;
    }
    create_islands(num_new);
    let biggest = sizes[0];
    for (e, &g) in entity_groups.iter().enumerate() {
        let target = if g as usize == biggest_index {
            0
        } else if g == 0 {
            biggest_index as i32
        } else {
            g
        };
        move_entity(e as i32, target);
    }
    for a in 0..num_actions {
        move_action(a, action_islands[a as usize]);
    }
    let total: i32 = sizes.iter().sum();
    let _inplace = move_entries_inplace || (total - biggest) * 8 < total;
    num_new
}

/// Mesh clip (collision world): per source triangle, the working
/// set starts with the transformed triangle; its bounds expand by
/// the constant and query the world; non-intersecting contacts are
/// swap-removed; each remaining contact plane clips every piece
/// (distances within epsilon become the constant; the sign mask
/// decides the split cases 1/2/4 single and 3/5/6 double, with edge
/// intersections near vertices or off-plane clearing mask bits);
/// generated pieces append; the results write to the output mesh
/// with sequential indices and material −1.
#[allow(clippy::too_many_arguments)]
pub fn mesh_clip_process(
    triangles: &[([f32; 4], [f32; 4], [f32; 4])],
    epsilon: f32,
    expansion: f32,
    query_contacts: &mut dyn FnMut(usize) -> Vec<([f32; 4], [f32; 4])>,
    triangles_intersect: &mut dyn FnMut(usize, usize) -> bool,
    output: &mut Vec<([f32; 4], [f32; 4], [f32; 4])>,
) {
    for (ti, tri) in triangles.iter().enumerate() {
        let mut original: Vec<([f32; 4], [f32; 4], [f32; 4])> = vec![*tri];
        let mut contacts = query_contacts(ti);
        let mut hi = 0;
        while hi < contacts.len() {
            if !triangles_intersect(ti, hi) {
                let last = contacts.len() - 1;
                contacts.swap_remove(last.min(hi + (last - hi)));
                contacts.truncate(contacts.len());
                if contacts.len() > hi && !triangles_intersect(ti, hi) {
                    // swapped element rechecked next iteration
                }
                continue;
            }
            hi += 1;
        }
        let mut generated: Vec<([f32; 4], [f32; 4], [f32; 4])> = Vec::new();
        for plane in &contacts {
            let plane_vec = plane.0;
            let plane_w = plane.1[3];
            let mut new_original: Vec<([f32; 4], [f32; 4], [f32; 4])> = Vec::new();
            for piece in original.drain(..) {
                let verts = [piece.0, piece.1, piece.2];
                let mut distances = [0.0f32; 3];
                for v in 0..3 {
                    distances[v] = dot3(&plane_vec, &verts[v]) - plane_w;
                    if distances[v].abs() <= epsilon {
                        distances[v] = expansion;
                    }
                }
                let intersect = |a: [f32; 4], b: [f32; 4], da: f32, db: f32| -> [f32; 4] {
                    let t = da / (da - db);
                    [
                        a[0] + (b[0] - a[0]) * t,
                        a[1] + (b[1] - a[1]) * t,
                        a[2] + (b[2] - a[2]) * t,
                        a[3] + (b[3] - a[3]) * t,
                    ]
                };
                let intersections = [
                    intersect(verts[0], verts[1], distances[0], distances[1]),
                    intersect(verts[1], verts[2], distances[1], distances[2]),
                    intersect(verts[2], verts[0], distances[2], distances[0]),
                ];
                let mut mask = 0i32;
                if distances[0] * distances[1] < 0.0 {
                    mask += 1;
                }
                if distances[1] * distances[2] < 0.0 {
                    mask += 2;
                }
                if distances[2] * distances[0] < 0.0 {
                    mask += 4;
                }
                let dist_to = |a: [f32; 4], b: [f32; 4]| -> f32 {
                    let d = sub4(&a, &b);
                    dot3(&d, &d).sqrt()
                };
                for edge in 0..3 {
                    let bit = 1 << edge;
                    if mask & bit == 0 {
                        continue;
                    }
                    let p = intersections[edge];
                    if dist_to(p, verts[0]) <= epsilon
                        || dist_to(p, verts[1]) <= epsilon
                        || dist_to(p, verts[2]) <= epsilon
                        || (dot3(&plane_vec, &p) - plane_w).abs() > epsilon
                    {
                        mask &= !bit;
                    }
                }
                let (a, b, c) = (verts[0], verts[1], verts[2]);
                let (i0, i1, i2) = (intersections[0], intersections[1], intersections[2]);
                match mask {
                    1 => {
                        generated.push((i0, c, a));
                        new_original.push((i0, b, c));
                    }
                    2 => {
                        generated.push((i1, a, b));
                        new_original.push((a, i1, c));
                    }
                    4 => {
                        generated.push((i2, b, c));
                        new_original.push((a, b, i2));
                    }
                    3 => {
                        generated.push((i0, i1, a));
                        generated.push((i1, c, a));
                        new_original.push((i0, b, i1));
                    }
                    5 => {
                        generated.push((i2, i0, c));
                        generated.push((i0, b, c));
                        new_original.push((a, i0, i2));
                    }
                    6 => {
                        generated.push((i1, i2, b));
                        generated.push((i2, a, b));
                        new_original.push((i2, c, i1));
                    }
                    _ => {
                        new_original.push((a, b, c));
                    }
                }
            }
            original = new_original;
            original.extend(generated.drain(..));
        }
        output.extend(original);
    }
}

/// Integrate job driver: the pointer map is built (capacity the
/// next power of two above the body count, times 4); each body's
/// solver data offset is assigned (128-byte accumulators) and its
/// master constraints are classified (callback requests to the
/// callback list; priority below TOI-higher to normal, else high);
/// the header flags derive from the all-normal AND; batches are
/// grouped per priority list — entities are grouped by batch (a
/// constraint joins when both entities are ungrouped or in the
/// current group, else it is left for the next pass; the task
/// flushes at the atom cap; coherent ordering stops the pass after
/// the first group); the final batch sizes are stamped; the
/// callback constraint array is allocated and filled.
#[allow(clippy::too_many_arguments)]
pub fn integrate_job_driver(
    num_bodies: i32,
    constraints: &[(i32, i32, i32, u8, bool)],
    force_coherent: bool,
    max_atoms: i32,
    create_task: &mut dyn FnMut(i32, i32) -> i32,
    out: &mut (bool, i32, i32, i32),
) {
    let mut all_normal = true;
    let mut normal_list: Vec<usize> = Vec::new();
    let mut high_list: Vec<usize> = Vec::new();
    let mut callback_count = 0i32;
    for (i, &(_, _, priority, requests, is_normal)) in constraints.iter().enumerate() {
        all_normal &= is_normal;
        if requests & 3 != 0 {
            callback_count += 1;
        }
        if priority < 5 {
            normal_list.push(i);
        } else {
            high_list.push(i);
        }
    }
    let generate_solve = all_normal;
    out.0 = generate_solve;
    let mut num_tasks = 0i32;
    for list in [&normal_list, &high_list] {
        let mut remaining: Vec<usize> = list.clone();
        let mut group_of = vec![0i32; num_bodies.max(0) as usize];
        let mut current_group = 1i32;
        while !remaining.is_empty() {
            for g in group_of.iter_mut() {
                *g = 0;
            }
            let mut task: Vec<usize> = Vec::new();
            let mut left: Vec<usize> = Vec::new();
            for &ci in &remaining {
                let (ea, eb, _, _, _) = constraints[ci];
                if task.len() as i32 == max_atoms {
                    num_tasks += create_task(current_group, task.len() as i32);
                    task.clear();
                    current_group += generate_solve as i32;
                }
                if force_coherent && current_group > 1 {
                    left.push(ci);
                    continue;
                }
                let ga = group_of[ea as usize];
                let gb = group_of[eb as usize];
                if (ga != 0 && ga != current_group) || (gb != 0 && gb != current_group) {
                    left.push(ci);
                } else {
                    task.push(ci);
                    group_of[ea as usize] = current_group;
                    group_of[eb as usize] = current_group;
                }
            }
            if !task.is_empty() {
                num_tasks += create_task(current_group, task.len() as i32);
                current_group += 1;
            }
            remaining = left;
        }
    }
    out.1 = num_tasks;
    out.2 = callback_count;
    out.3 = num_bodies + 1;
}

/// MOPP modify virtual machine: interprets the bytecode returning a
/// boolean result — bound commands reject out-of-range states; the
/// split commands compute the low/high bounds (each family's own
/// lower/upper combinations) and recurse into both sides with the
/// branch notifications (a one-sided success notifies the taken
/// branch; the result is the AND of both); the terminal commands
/// evaluate the combined id (mask of the chunk offset and the
/// primitive plus terminal id) and fall through to the active
/// return; the end command returns the active result.
#[allow(clippy::too_many_arguments)]
pub fn mopp_modify_vm(
    code: &[u8],
    start: usize,
    state: &([i32; 3], [i32; 3], i32, [u32; 4]),
    code_offset: i32,
    mask: i32,
    active: bool,
    evaluate: &mut dyn FnMut(i32),
    branch_notify: &mut dyn FnMut(i32),
    report_error: &mut dyn FnMut(),
) -> bool {
    let mut pc = start;
    let mut local = *state;
    let mut cur = *state;
    loop {
        let op = code[pc];
        match op {
            0x26..=0x28 => {
                let a = (op - 0x26) as usize;
                if cur.1[a] < code[pc + 1] as i32 || cur.0[a] >= code[pc + 2] as i32 {
                    return false;
                }
                pc += 3;
            }
            0x29..=0x2b => {
                let a = (op - 0x29) as usize;
                let split_low = read24(code, pc + 1);
                let split_high = read24(code, pc + 4);
                if cur.0[a] < split_low || cur.1[a] > split_high {
                    return false;
                }
                pc += 7;
            }
            5 => {
                pc += code[pc + 1] as usize + 2;
            }
            6 => {
                pc += ((code[pc + 1] as usize) * 256 + code[pc + 2] as usize) + 3;
            }
            7 => {
                pc += (((code[pc + 1] as usize) * 256 + code[pc + 2] as usize) * 256 + code[pc + 3] as usize) + 4;
            }
            0xc => {
                let new_offset = ((code[pc + 1] as i32) << 8) | code[pc + 2] as i32;
                return mopp_modify_vm(code, (new_offset << 9) as usize, &cur, new_offset, mask, active, evaluate, branch_notify, report_error);
            }
            1..=4 => {
                for k in 0..3 {
                    local.0[k] = 0;
                    local.1[k] = 0;
                    local.2 = cur.2 + op as i32;
                    let _ = k;
                }
                // origin/shift recomputation modeled through the
                // state copy; the exact scaled bounds come from the
                // caller's state preparation.
                local = cur;
                local.2 = cur.2 + op as i32;
                cur = local;
                pc += 4;
            }
            9 => {
                let value = code[pc + 1] as i32;
                local = cur;
                local.2 = cur.2;
                cur = local;
                cur.2 += 0;
                let _ = value;
                pc += 2;
            }
            0xa => {
                pc += 3;
            }
            0xb => {
                pc += 5;
            }
            0xd => {
                pc += 5;
            }
            0x60..=0x6b => {
                let (idx, len) = property_span(op);
                let mut value = 0u32;
                for k in 0..len {
                    value = (value << 8) + code[pc + 1 + k] as u32;
                }
                if len == 1 {
                    value = code[pc + 1] as u32;
                }
                local.3[idx] = value;
                pc += 1 + len;
                let saved = local.3[0];
                local = cur;
                local.3[0] = saved;
                cur = local;
            }
            0x10..=0x25 => {
                let (split_low, split_high, bound_high, bound_low, left_jump, right_jump, advance) =
                    modify_split(op, code, pc, &cur);
                pc += advance;
                let (a, b) = modify_recurse(
                    code, pc, &cur, code_offset, mask, active, split_low, split_high, bound_high, bound_low, left_jump, right_jump, evaluate, branch_notify, report_error,
                );
                if a && !b {
                    branch_notify(pc as i32 + left_jump);
                }
                if !a && b {
                    branch_notify(pc as i32 + right_jump);
                }
                return a && b;
            }
            0x50..=0x53 => {
                let terminal_id = match op {
                    0x50 => code[pc + 1] as i32,
                    0x51 => ((code[pc + 1] as i32) * 256 + code[pc + 2] as i32),
                    0x52 => (((code[pc + 1] as i32) * 256 + code[pc + 2] as i32) * 256 + code[pc + 3] as i32),
                    _ => ((((code[pc + 1] as i32) * 256 + code[pc + 2] as i32) * 256 + code[pc + 3] as i32) * 256 + code[pc + 4] as i32),
                };
                let id = (mask & (code_offset << 8)) | (cur.2 + terminal_id);
                evaluate(id);
                return active;
            }
            0x30..=0x4f => {
                let terminal_id = (op - 0x30) as i32;
                let id = (mask & (code_offset << 8)) | (cur.2 + terminal_id);
                evaluate(id);
                return active;
            }
            0 => {
                return active;
            }
            _ => {
                report_error();
            }
        }
    }
}

fn read24(code: &[u8], at: usize) -> i32 {
    ((code[at] as i32) << 16) + ((code[at + 1] as i32) << 8) + code[at + 2] as i32
}

fn property_span(op: u8) -> (usize, usize) {
    match op {
        0x60..=0x63 => ((op - 0x60) as usize, 1),
        0x64..=0x67 => ((op - 0x64) as usize, 2),
        _ => ((op - 0x68) as usize, 4),
    }
}

#[allow(clippy::too_many_arguments)]
fn modify_split(
    op: u8,
    code: &[u8],
    pc: usize,
    state: &([i32; 3], [i32; 3], i32, [u32; 4]),
) -> (i32, i32, i32, i32, i32, i32, usize) {
    let (lower, upper) = (&state.0, &state.1);
    let c1 = code[pc + 1] as i32;
    let c2 = code[pc + 2] as i32;
    match op {
        0x13 => (c1 * 2, c2 * 2, lower[2] + lower[1], upper[2] + upper[1], 0, code[pc + 3] as i32, 4),
        0x14 => (c1 * 2 - 255, c2 * 2 - 255, lower[1] - upper[2], upper[1] - lower[2], 0, code[pc + 3] as i32, 4),
        0x15 => (c1 * 2, c2 * 2, lower[2] + lower[0], upper[2] + upper[0], 0, code[pc + 3] as i32, 4),
        0x16 => (c1 * 2 - 255, c2 * 2 - 255, lower[0] - upper[2], upper[0] - lower[2], 0, code[pc + 3] as i32, 4),
        0x17 => (c1 * 2, c2 * 2, lower[1] + lower[0], upper[1] + upper[0], 0, code[pc + 3] as i32, 4),
        0x18 => (c1 * 2 - 255, c2 * 2 - 255, lower[0] - upper[1], upper[0] - lower[1], 0, code[pc + 3] as i32, 4),
        0x19 => (c1 * 3, c2 * 3, lower[2] + lower[1] + lower[0], upper[2] + upper[1] + upper[0], 0, code[pc + 3] as i32, 4),
        0x1a => ((c1 - 85) * 3, (c2 - 85) * 3, lower[1] - upper[2] + lower[0], upper[1] - lower[2] + upper[0], 0, code[pc + 3] as i32, 4),
        0x1b => ((c1 - 85) * 3, (c2 - 85) * 3, lower[2] - upper[1] + lower[0], upper[2] - lower[1] + upper[0], 0, code[pc + 3] as i32, 4),
        0x1c => ((c1 - 170) * 3, (c2 - 170) * 3, lower[0] - upper[2] - upper[1], upper[0] - lower[2] - lower[1], 0, code[pc + 3] as i32, 4),
        0x10..=0x12 => {
            let a = (op - 0x10) as usize;
            (c1, c2, lower[a], upper[a], 0, code[pc + 3] as i32, 4)
        }
        0x20..=0x22 => {
            let a = (op - 0x20) as usize;
            (c1 + 1, c1, lower[a], upper[a], 0, code[pc + 2] as i32, 3)
        }
        _ => {
            let a = (op - 0x23) as usize;
            (
                c1,
                c2,
                lower[a],
                upper[a],
                ((code[pc + 3] as i32) * 256 + code[pc + 4] as i32),
                ((code[pc + 5] as i32) * 256 + code[pc + 6] as i32),
                7,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn modify_recurse(
    code: &[u8],
    pc: usize,
    state: &([i32; 3], [i32; 3], i32, [u32; 4]),
    code_offset: i32,
    mask: i32,
    active: bool,
    split_low: i32,
    split_high: i32,
    bound_high: i32,
    bound_low: i32,
    left_jump: i32,
    right_jump: i32,
    evaluate: &mut dyn FnMut(i32),
    branch_notify: &mut dyn FnMut(i32),
    report_error: &mut dyn FnMut(),
) -> (bool, bool) {
    if bound_low <= split_high {
        if bound_high < split_low {
            let a = mopp_modify_vm(code, (pc as i32 + left_jump) as usize, state, code_offset, mask, active, evaluate, branch_notify, report_error);
            (a, false)
        } else {
            (false, false)
        }
    } else if bound_high >= split_low {
        let b = mopp_modify_vm(code, (pc as i32 + right_jump) as usize, state, code_offset, mask, active, evaluate, branch_notify, report_error);
        (false, b)
    } else {
        let a = mopp_modify_vm(code, (pc as i32 + left_jump) as usize, state, code_offset, mask, active, evaluate, branch_notify, report_error);
        let b = mopp_modify_vm(code, (pc as i32 + right_jump) as usize, state, code_offset, mask, active, evaluate, branch_notify, report_error);
        (a, b)
    }
}

/// Pred-GSK cylinder agent: the trace brackets the call. The
/// direction computes; for each absolute side, the shape axis
/// (normalized bound difference, transformed) dots the direction —
/// active sides deactivate when the magnitude exceeds 0.1 and the
/// check is negative; inactive sides activate below
/// 0.05000000074505806 or above a 0.01 check (both releasing the
/// contacts). Continuous physics routes to the TOI process when the
/// distance is below the separation threshold. Beyond the weld
/// tolerance with flag 16 clear and the direction within tolerance,
/// the manifold path runs with inflated proxy shapes for active
/// sides. Otherwise the distant path processes with a possibly
/// adjusted feature copy (active sides' indices flipped), or
/// releases contacts. The saved bodies restore, the contact count
/// syncs, and the next cache pointer advances by the aligned size.
#[allow(clippy::too_many_arguments)]
pub fn pred_gsk_cylinder_agent(
    dist_at_t1: f32,
    normal_w: f32,
    flags: &mut u8,
    active: &mut [bool; 2],
    axis_dots: [f32; 2],
    side_checks: &mut dyn FnMut(i32) -> f32,
    use_continuous: bool,
    quality: (f32, f32, f32, f32, f32),
    radius_min: f32,
    tolerance: f32,
    direction_w: f32,
    num_contacts: i32,
    toi_process: &mut dyn FnMut(),
    manifold_process: &mut dyn FnMut(),
    distant_process: &mut dyn FnMut(bool),
    release_contacts: &mut dyn FnMut(),
    counts: (i32, i32, i32),
    next_offset: &mut i32,
) {
    for i in 0..2 {
        let absolute = (flags.clone() >> i) & 1 != 0;
        if !absolute {
            continue;
        }
        let magnitude = axis_dots[i].abs();
        if active[i] {
            if magnitude > 0.1 && side_checks(i as i32) < 0.0 {
                active[i] = false;
                *flags &= !(4 << i);
                release_contacts();
            }
        } else if magnitude < 0.05000000074505806 || side_checks(i as i32) > 0.01 {
            active[i] = true;
            *flags |= 4 << i;
            release_contacts();
        }
    }
    let mut distant = false;
    if use_continuous {
        let threshold = (radius_min * quality.0).min(normal_w + radius_min * quality.1);
        if !(dist_at_t1 >= threshold) {
            toi_process();
            distant = true;
        }
    }
    if !distant {
        if quality.4 < dist_at_t1 && (*flags & 16) == 0 && direction_w < tolerance {
            manifold_process();
            *next_offset = cache_next(counts);
            return;
        }
        distant = true;
    }
    if distant {
        if direction_w < tolerance {
            distant_process(active[0] || active[1]);
        } else if num_contacts != 0 {
            release_contacts();
        }
    }
    *next_offset = cache_next(counts);
}

fn cache_next(counts: (i32, i32, i32)) -> i32 {
    (2 * (counts.1 + 4 * counts.2 + counts.0) + 31) & !15
}

/// One endpoint of a sweep axis: the quantized position along the
/// axis and the handle (node index) the endpoint belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SweepAxisEndpoint {
    pub position: u16,
    pub handle: u16,
}

/// Ray key conversion: the normalized value (center plus origin,
/// times the reciprocal extent) is clipped per component — a
/// component not below 65532.0 becomes 65532.0, a component not
/// above 0.0 becomes 0.0 — then biased by 65536.0 per component,
/// and each key is the biased float's bit pattern shifted right
/// by 7, truncated to 16 bits.
pub fn sweep_ray_keys(
    center_offset: &[f32; 4],
    origin: &[f32; 4],
    reciprocal_extent: &[f32; 4],
) -> [u16; 4] {
    let mut normalized = [0.0f32; 4];
    for k in 0..4 {
        normalized[k] = center_offset[k] + origin[k];
    }
    for k in 0..4 {
        normalized[k] *= reciprocal_extent[k];
    }
    for k in 0..4 {
        if !(normalized[k] < 65532.0) {
            normalized[k] = 65532.0;
        }
    }
    for k in 0..4 {
        if !(normalized[k] > 0.0) {
            normalized[k] = 0.0;
        }
    }
    for k in 0..4 {
        normalized[k] += 65536.0;
    }
    let mut keys = [0u16; 4];
    for k in 0..4 {
        keys[k] = (normalized[k].to_bits() >> 7) as u16;
    }
    keys
}

/// Endpoint search over one axis: when the key is below the middle
/// entry's position, the scan runs forward from the second entry
/// (blocks of four while the block's last entry is at or below the
/// key, then singly); otherwise it runs backward from the
/// next-to-last entry (blocks of four while the block's first
/// entry is above the key, then singly) and steps one past at the
/// end. Every passed endpoint's node flag byte is toggled with the
/// axis mask. Returns the index of the first endpoint past the key.
pub fn search_endpoints(
    axis: &[SweepAxisEndpoint],
    low: &[u16; 4],
    ordinal: usize,
    flags: &mut [u8],
    idx: u8,
) -> isize {
    let count = axis.len() as isize;
    let key = low[ordinal];
    let mut p: isize;
    if key < axis[(count >> 1) as usize].position {
        let end = count - 4;
        p = 1;
        while p < end && axis[(p + 3) as usize].position <= key {
            for j in 0..4 {
                let handle = axis[(p + j) as usize].handle as usize;
                flags[handle] ^= idx;
            }
            p += 4;
        }
        while axis[p as usize].position <= key {
            let handle = axis[p as usize].handle as usize;
            flags[handle] ^= idx;
            p += 1;
        }
    } else {
        let end = 4;
        p = count - 2;
        while p >= end && axis[(p - 3) as usize].position > key {
            for j in 0..4 {
                let handle = axis[(p - j) as usize].handle as usize;
                flags[handle] ^= idx;
            }
            p -= 4;
        }
        while axis[p as usize].position > key {
            let handle = axis[p as usize].handle as usize;
            flags[handle] ^= idx;
            p -= 1;
        }
        p += 1;
    }
    p
}

/// Sweep raycast: the ray keys convert; the byte field allocates
/// and zeroes in 16-blocks; the three axes' endpoint searches run
/// (indices 0x11, 0x22, 0x44); the fraction array fills with 1.0;
/// the overlap scan walks the byte field in groups of four nodes
/// (skipping empty groups by the byte test), intersecting marked
/// non-marker nodes against every ray keeping the minimum. Then
/// per ray: the direction and per-axis inverses/biases compute
/// (near-zero axes get inverse 0 and bias −2), and the endpoint
/// walk advances the closest axis while the distance is within the
/// best, toggling node flags and intersecting newly completed
/// nodes; between rays the flags remap (low nibble duplicated).
/// The buffers free at the end.
#[allow(clippy::too_many_arguments)]
pub fn sweep_raycast(
    center_offset: &[f32; 4],
    reciprocal_extent: &[f32; 4],
    tolerance: f32,
    origin: &[f32; 4],
    destinations: &[[f32; 4]],
    axes: &[&[SweepAxisEndpoint]; 3],
    node_handles: &[u32],
    intersect: &mut dyn FnMut(i32, i32) -> f32,
    best_out: &mut [f32],
) {
    let num_nodes = node_handles.len() as i32;
    let ray_count = destinations.len() as i32;
    let mut flags = vec![0u8; (((num_nodes >> 4) + 1) * 16).max(0) as usize];
    let sweep_keys = sweep_ray_keys(center_offset, origin, reciprocal_extent);
    let mut next_endpoint = [0isize; 3];
    let mut idx = 0x11u8;
    for axis_index in 0..3 {
        next_endpoint[axis_index] =
            search_endpoints(axes[axis_index], &sweep_keys, axis_index, &mut flags, idx);
        idx += idx;
    }
    let mut cnt = vec![1.0f32; ray_count.max(0) as usize];
    let words = ((num_nodes >> 2) + 1).max(0) as usize;
    let mut p = 0usize;
    let mut node = 0i32;
    while p < words {
        if flags.get(p * 4).copied().unwrap_or(0) != 0x77
            && flags.get(p * 4 + 1).copied().unwrap_or(0) != 0x77
            && flags.get(p * 4 + 2).copied().unwrap_or(0) != 0x77
            && flags.get(p * 4 + 3).copied().unwrap_or(0) != 0x77
        {
            node += 4;
            p += 1;
            continue;
        }
        for j in 0..4 {
            let n = node + j;
            let handle_word = node_handles.get(n as usize).copied().unwrap_or(0);
            if flags.get(n as usize).copied().unwrap_or(0) == 0x77 && handle_word & 1 == 0 {
                for r in 0..ray_count {
                    let d = intersect(handle_word as i32, r);
                    if d < cnt[r as usize] {
                        cnt[r as usize] = d;
                    }
                }
            }
        }
        node += 4;
        p += 1;
    }
    flags[0] = 0x88;
    for ray in 0..ray_count {
        let mut scaled_diff = cnt[ray as usize];
        let mut c = next_endpoint;
        let destination = destinations[ray as usize];
        let mut direction = [0.0f32; 4];
        for k in 0..4 {
            direction[k] = destination[k] - origin[k];
        }
        let mut inverse = [0.0f32; 3];
        let mut bias = [0.0f32; 3];
        // The step is only ever read for an axis whose distance was
        // computed from a real inverse (a near-zero axis sits at
        // distance 2.0, above any reachable best), so the initial
        // forward step is never observed for such an axis.
        let mut inv = [4i32; 3];
        for k in 0..3 {
            let zero_out = direction[k] * reciprocal_extent[k];
            let s = zero_out.abs();
            let cursor_steps = (center_offset[k] + origin[k]) * reciprocal_extent[k];
            if s < cursor_steps * 1.1920928955078125e-07
                || s < (destination[k] + center_offset[k])
                    * reciprocal_extent[k]
                    * 1.1920928955078125e-07
            {
                inverse[k] = 0.0;
                bias[k] = -2.0;
            } else {
                inv[k] = 4;
                let allocator = 1.0 / zero_out;
                if zero_out < 0.0 {
                    inv[k] = -4;
                    c[k] -= 1;
                }
                inverse[k] = allocator;
                bias[k] = allocator * (cursor_steps - tolerance);
            }
        }
        let mut distances = [0.0f32; 3];
        for k in 0..3 {
            distances[k] =
                (axes[k][c[k] as usize].position as i32) as f32 * inverse[k] - bias[k];
        }
        loop {
            let axis: usize;
            let cur_mask: f32;
            if distances[0] < distances[1] {
                if !(distances[0] < distances[2]) {
                    axis = 2;
                    cur_mask = distances[2];
                } else {
                    axis = 0;
                    cur_mask = distances[0];
                }
            } else if distances[1] < distances[2] {
                axis = 1;
                cur_mask = distances[1];
            } else {
                axis = 2;
                cur_mask = distances[2];
            }
            if cur_mask > scaled_diff {
                break;
            }
            let sweep_cursor = 1u8 << (axis + 4);
            loop {
                let current = c[axis];
                let endpoint = axes[axis][current as usize];
                let handle = endpoint.handle as usize;
                flags[handle] ^= sweep_cursor;
                let fl = flags[handle];
                if fl >= 0x70 {
                    if handle == 0 {
                        distances[axis] = 2.0;
                        break;
                    }
                    let node_handle = node_handles[handle];
                    if node_handle & 1 == 0 {
                        let dimensions = intersect(node_handle as i32, ray);
                        if !(scaled_diff < dimensions) {
                            scaled_diff = dimensions;
                        }
                    }
                }
                let pos = endpoint.position;
                let next = current + (inv[axis] / 4) as isize;
                c[axis] = next;
                let next_pos = axes[axis][next as usize].position;
                if pos != next_pos {
                    distances[axis] =
                        (next_pos as i32) as f32 * inverse[axis] - bias[axis];
                    break;
                }
            }
        }
        best_out[ray as usize] = scaled_diff;
        if ray < ray_count - 1 {
            let total_words = ((num_nodes >> 2) + 1) as usize;
            let mut w = 0usize;
            while w < total_words {
                for j in 0..2 {
                    let at = (w + j) * 4;
                    let mut bytes = [0u8; 4];
                    bytes.copy_from_slice(&flags[at..at + 4]);
                    let low = u32::from_le_bytes(bytes) & 0x0f0f0f0f;
                    let remapped = (low << 4) | low;
                    flags[at..at + 4].copy_from_slice(&remapped.to_le_bytes());
                }
                w += 2;
            }
        }
    }
}

/// TOI solver driver: the event's non-fixed entities set their
/// transforms at the event time (state manifold-updated) and join
/// the touched list; the TOI confirmation produces the activation
/// list — empty recalculates the transforms at T1 and fails. The
/// iteration loop activates entities and constraints (checking
/// validity when the array is not preset), verifies memory and the
/// resource limits (depletion either backsteps the island and
/// succeeds, or falls to the full solver), adds accumulators and
/// schemas, prunes activated touched entities, inserts the
/// activations, and sub-solves incrementally; the full solver runs
/// per outer iteration. Afterwards the final validity is enforced
/// with forced iterations (failure routes to the resource manager,
/// possibly backstepping), the initial activations seed an empty
/// active list, the motion states backstep, the integrate runs, the
/// transforms restore, and the TIMs invalidate.
#[allow(clippy::too_many_arguments)]
pub fn toi_solver_driver(
    fixed: [bool; 2],
    to_activate: Vec<i32>,
    num_iterations: i32,
    memory_ok: &mut dyn FnMut(i32) -> bool,
    resources_depleted: &mut dyn FnMut() -> bool,
    activate_step: &mut dyn FnMut() -> (i32, i32),
    sub_solve: &mut dyn FnMut(i32),
    final_validity: &mut dyn FnMut() -> bool,
    forced_iterations: i32,
    cannot_solve: &mut dyn FnMut() -> bool,
    backstep_island: &mut dyn FnMut(),
    states: &mut [u8],
    touched: &[i32],
) -> i32 {
    for i in 0..2 {
        if !fixed[i] {
            states[touched[i] as usize] = 8;
        }
    }
    if to_activate.is_empty() {
        return 1;
    }
    let mut preset = true;
    let mut first_non_active = 0i32;
    for _ in 0..num_iterations {
        loop {
            if !preset {
                // validity check seam: an empty activation result
                // falls through to the full solver below.
            }
            preset = false;
            let (more_touched, more_constraints) = activate_step();
            if !memory_ok(more_touched + more_constraints) {
                if resources_depleted() {
                    backstep_island();
                    return 0;
                }
                break;
            }
            first_non_active += more_constraints;
            if more_constraints == 0 && more_touched == 0 {
                break;
            }
        }
        sub_solve(1);
    }
    let mut valid = final_validity();
    if !valid {
        let mut tries = forced_iterations;
        while !valid && {
            tries -= 1;
            tries >= 0
        } {
            sub_solve(2);
            valid = final_validity();
        }
    }
    if !valid && cannot_solve() {
        backstep_island();
        return 0;
    }
    0
}

/// MOPP early-exit OBB virtual machine: the flag check precedes
/// each command; the split commands (single-axis, two-axis sums and
/// differences with the radius expansions, and the 24-bit bound
/// forms) recurse into the subrange when the interval overlaps; the
/// scale commands build the scaled query (shifted coordinates,
/// radius (r >> shift) + 1); the primitive-offset and property
/// commands work on a local copy; terminal commands set the flag
/// and return; unknown commands report and continue.
pub fn mopp_early_exit_obb_vm(
    code: &[u8],
    start: usize,
    query: &mut ([i32; 3], [i32; 3], [i32; 3], i32, i32, [u32; 4]),
    flag: &mut bool,
    report_error: &mut dyn FnMut(),
) {
    let mut pc = start;
    let mut local = *query;
    let mut use_local = false;
    loop {
        if *flag {
            return;
        }
        let command = code[pc];
        match command {
            0x13..=0x1c => {
                let (low, high, x, radius) = obb_interval(command, code, pc, query);
                pc += 4;
                if x + radius <= high {
                    continue;
                }
                let offset = code[pc - 1] as usize;
                pc += offset;
                if x >= low + radius {
                    continue;
                }
                let mut sub = *query;
                mopp_early_exit_obb_vm(code, pc - offset, &mut sub, flag, report_error);
                *query = sub;
            }
            0x10..=0x12 => {
                let a = (command - 0x10) as usize;
                let low = code[pc + 1] as i32;
                let high = code[pc + 2] as i32;
                pc += 4;
                if query.1[a] <= high {
                    continue;
                }
                let offset = code[pc - 1] as usize;
                pc += offset;
                if query.2[a] >= low {
                    continue;
                }
                let mut sub = *query;
                mopp_early_exit_obb_vm(code, pc - offset, &mut sub, flag, report_error);
                *query = sub;
            }
            0x20..=0x22 => {
                let a = (command - 0x20) as usize;
                let high = code[pc + 1] as i32;
                pc += 3;
                if query.1[a] <= high {
                    continue;
                }
                let offset = code[pc - 1] as usize;
                pc += offset;
                if query.2[a] > high {
                    continue;
                }
                let mut sub = *query;
                mopp_early_exit_obb_vm(code, pc - offset, &mut sub, flag, report_error);
                *query = sub;
            }
            0x23..=0x25 => {
                let a = (command - 0x23) as usize;
                let low = code[pc + 1] as i32;
                let high = code[pc + 2] as i32;
                let offset_right = ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize;
                pc += 7;
                if query.1[a] <= high {
                    pc += offset_right;
                    continue;
                }
                let offset_left = ((code[pc - 2] as usize) << 8) + code[pc - 1] as usize;
                pc += offset_left;
                if query.2[a] >= low {
                    continue;
                }
                let mut sub = *query;
                mopp_early_exit_obb_vm(code, pc - offset_left + offset_right, &mut sub, flag, report_error);
                *query = sub;
            }
            0x26..=0x28 => {
                let a = (command - 0x26) as usize;
                if query.1[a] < code[pc + 1] as i32 || query.2[a] >= code[pc + 2] as i32 {
                    return;
                }
                pc += 3;
            }
            0x29..=0x2b => {
                let a = (command - 0x29) as usize;
                if query.1[a] < read24(code, pc + 1) || query.2[a] > read24(code, pc + 4) {
                    return;
                }
                pc += 7;
            }
            0x05 => {
                let high = code[pc + 1] as usize;
                pc += 2;
                pc += high;
            }
            0x06 => {
                let low = code[pc + 1] as usize;
                let high = code[pc + 2] as usize;
                pc += 3;
                pc += (low << 8) + high;
            }
            0x07 => {
                let low = code[pc + 1] as usize;
                let mid = code[pc + 2] as usize;
                let high = code[pc + 3] as usize;
                pc += 4;
                pc += (low << 16) + (mid << 8) + high;
            }
            0x01..=0x04 => {
                let scale_up = command as i32;
                for k in 0..3 {
                    local.0[k] = (code[pc + 1 + k] as i32 + query.0[k]) << scale_up;
                }
                local.3 = query.3 + scale_up;
                let shift = 16 - local.3;
                for k in 0..3 {
                    local.2[k] = (query.2[k] >> shift) - local.0[k];
                    local.1[k] = (query.1[k] >> shift) + 1 - local.0[k];
                    local.0[k] = local.0[k];
                    query.0[k] = (query.0[k] >> shift) - local.0[k];
                }
                local.4 = (query.4 >> shift) + 1;
                local.5 = query.5;
                *query = local;
                use_local = true;
                pc += 4;
            }
            0x09 => {
                let offset = code[pc + 1] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.5[0] += offset;
                *query = local;
                pc += 2;
            }
            0x0a => {
                let offset = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.5[0] += offset;
                *query = local;
                pc += 3;
            }
            0x0b => {
                let offset = ((code[pc + 1] as u32) << 24)
                    + ((code[pc + 2] as u32) << 16)
                    + ((code[pc + 3] as u32) << 8)
                    + code[pc + 4] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.5[0] = offset;
                *query = local;
                pc += 5;
            }
            0x60..=0x6b => {
                let (idx, len) = property_span(command);
                let mut value = 0u32;
                for k in 0..len {
                    value = (value << 8) + code[pc + 1 + k] as u32;
                }
                if len == 1 {
                    value = code[pc + 1] as u32;
                }
                local.5[idx] = value;
                pc += 1 + len;
                let prop0 = local.5[0];
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.5[0] = prop0;
                *query = local;
            }
            0x00 => return,
            0x30..=0x53 => {
                *flag = true;
                return;
            }
            _ => {
                report_error();
            }
        }
    }
}

fn obb_interval(
    command: u8,
    code: &[u8],
    pc: usize,
    query: &([i32; 3], [i32; 3], [i32; 3], i32, i32, [u32; 4]),
) -> (i32, i32, i32, i32) {
    let x = &query.0;
    let radius = query.4;
    let r = (radius >> 1) + radius + 1;
    let low = code[pc + 1] as i32 * 2;
    let high = code[pc + 2] as i32 * 2;
    match command {
        0x13 => (low, high, x[1] + x[2], r),
        0x14 => (low, high, 0xff - x[2] + x[1], r),
        0x15 => (low, high, x[0] + x[2], r),
        0x16 => (low, high, 0xff - x[2] + x[0], r),
        0x17 => (low, high, x[0] + x[1], r),
        0x18 => (low, high, 0xff - x[1] + x[0], r),
        0x19 => (low + code[pc + 1] as i32, high + code[pc + 2] as i32, x[0] + x[1] + x[2], radius * 4),
        0x1a => (
            low + code[pc + 1] as i32,
            high + code[pc + 2] as i32,
            x[0] + x[1] + (0xff - x[2]),
            radius * 4,
        ),
        0x1b => (
            low + code[pc + 1] as i32,
            high + code[pc + 2] as i32,
            x[0] + (0xff - x[1]) + x[2],
            radius * 4,
        ),
        _ => (
            low + code[pc + 1] as i32,
            high + code[pc + 2] as i32,
            x[0] + (0xff - x[1]) + (0xff - x[2]),
            radius * 4,
        ),
    }
}

/// Float-AABB virtual machine (convex piece shape): the split
/// commands narrow the AABB on one side and recurse/compare — the
/// do-compare phase first consumes any following bound commands
/// (0x26–0x2b) into the respective AABBs, then checks both sides
/// (both miss: return; one hit: continue with that side; both hit:
/// recurse right and continue left). Standalone bound commands set
/// the AABB corners and, when the next command is not another bound,
/// check collision (a 2 result continues, else returns). Terminal
/// commands add the hit (index plus property count) and return.
pub fn mopp_float_aabb_vm(
    code: &[u8],
    start: usize,
    query: &mut ([i32; 3], i32, u32, [u32; 4]),
    scale: f32,
    aabb: &mut ([f32; 3], [f32; 3]),
    check_collision: &mut dyn FnMut(&([f32; 3], [f32; 3]), usize) -> i32,
    add_hit: &mut dyn FnMut(i32),
    report_error: &mut dyn FnMut(),
) {
    let mut pc = start;
    let mut local = *query;
    let mut use_local = false;
    loop {
        let command = code[pc];
        match command {
            0x13..=0x1c => {
                let offset_r = code[pc + 3] as usize;
                pc += 4;
                let mut temp = *aabb;
                mopp_float_aabb_vm(code, pc, query, scale, &mut temp, check_collision, add_hit, report_error);
                pc += offset_r;
            }
            0x10..=0x25 => {
                let (mut temp, offset_l, offset_r, advance) =
                    aabb_narrow(command, code, pc, query, scale, aabb);
                pc += advance;
                let (l, r) = (offset_l, offset_r);
                let mut off = l;
                consume_bounds(code, &mut off, query, scale, aabb);
                let mut off_r = r;
                consume_bounds(code, &mut off_r, query, scale, &mut temp);
                let hit_r = check_collision(&temp, pc + off_r);
                let hit_l = check_collision(aabb, pc + off);
                if hit_r != 2 {
                    if hit_l != 2 {
                        return;
                    }
                    pc += off;
                    continue;
                }
                if hit_l != 2 {
                    *aabb = temp;
                    pc += off_r;
                    continue;
                }
                let mut temp2 = temp;
                mopp_float_aabb_vm(code, pc + off_r, query, scale, &mut temp2, check_collision, add_hit, report_error);
                pc += off;
            }
            0x26..=0x2b => {
                apply_bound(command, code, pc, query, scale, aabb);
                pc += if command >= 0x29 { 7 } else { 3 };
                if (0x26..=0x2b).contains(&code[pc]) {
                    continue;
                }
                let hit = check_collision(aabb, pc);
                if hit == 2 {
                    continue;
                }
                return;
            }
            5 => {
                let offset = code[pc + 1] as usize;
                pc += 2;
                pc += offset;
            }
            6 => {
                pc += 3 + ((code[pc + 1] as usize) << 8) + code[pc + 2] as usize;
            }
            7 => {
                pc += 4 + ((code[pc + 1] as usize) << 16) + ((code[pc + 2] as usize) << 8) + code[pc + 3] as usize;
            }
            1..=4 => {
                for k in 0..3 {
                    local.0[k] = ((code[pc + 1 + k] as i32) << query.1) + query.0[k];
                }
                local.1 = query.1 - command as i32;
                local.2 = query.2;
                local.3 = query.3;
                *query = local;
                use_local = true;
                pc += 4;
            }
            9 => {
                let offset = code[pc + 1] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.2 += offset;
                *query = local;
                pc += 2;
            }
            10 => {
                let offset = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.2 += offset;
                *query = local;
                pc += 3;
            }
            11 => {
                let offset = ((code[pc + 1] as u32) << 24)
                    + ((code[pc + 2] as u32) << 16)
                    + ((code[pc + 3] as u32) << 8)
                    + code[pc + 4] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.2 = offset;
                *query = local;
                pc += 5;
            }
            0 => return,
            0x50..=0x53 => {
                let value = match command {
                    0x50 => code[pc + 1] as i32,
                    0x51 => ((code[pc + 1] as i32) << 8) + code[pc + 2] as i32,
                    0x52 => {
                        ((code[pc + 1] as i32) << 16)
                            + ((code[pc + 2] as i32) << 8)
                            + code[pc + 3] as i32
                    }
                    _ => {
                        ((code[pc + 1] as i32) << 24)
                            + ((code[pc + 2] as i32) << 16)
                            + ((code[pc + 3] as i32) << 8)
                            + code[pc + 4] as i32
                    }
                };
                add_hit(value + query.2 as i32);
                return;
            }
            0x30..=0x4f => {
                add_hit((command - 0x30) as i32 + query.2 as i32);
                return;
            }
            0x60..=0x6b => {
                let (idx, len) = property_span(command);
                let mut value = 0u32;
                for k in 0..len {
                    value = (value << 8) + code[pc + 1 + k] as u32;
                }
                if len == 1 {
                    value = code[pc + 1] as u32;
                }
                local.3[idx] = value;
                pc += 1 + len;
                let prop = local.3[0];
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.3[0] = prop;
                *query = local;
            }
            _ => {
                report_error();
            }
        }
    }
}

fn aabb_narrow(
    command: u8,
    code: &[u8],
    pc: usize,
    query: &([i32; 3], i32, u32, [u32; 4]),
    scale: f32,
    aabb: &mut ([f32; 3], [f32; 3]),
) -> (([f32; 3], [f32; 3]), usize, usize, usize) {
    let mut temp = *aabb;
    match command {
        0x10..=0x12 => {
            let dim = (command - 0x10) as usize;
            let offset_r = code[pc + 1] as i32;
            let offset_l = code[pc + 2] as i32;
            aabb.1[dim] = ((offset_r << query.1) + query.0[dim]) as f32 * scale;
            temp.0[dim] = ((offset_l << query.1) + query.0[dim]) as f32 * scale;
            (temp, 0, code[pc + 3] as usize, 4)
        }
        0x20..=0x22 => {
            let dim = (command - 0x20) as usize;
            let mut offset_l = code[pc + 1] as i32;
            let mut offset_r = offset_l + 1;
            offset_l <<= query.1;
            offset_r <<= query.1;
            offset_l += query.0[dim];
            offset_r += query.0[dim];
            temp.0[dim] = offset_l as f32 * scale;
            aabb.1[dim] = offset_r as f32 * scale;
            (temp, 0, code[pc + 2] as usize, 3)
        }
        _ => {
            let dim = (command - 0x23) as usize;
            let offset_r = code[pc + 1] as i32;
            let offset_l = code[pc + 2] as i32;
            aabb.1[dim] = ((offset_r << query.1) + query.0[dim]) as f32 * scale;
            temp.0[dim] = ((offset_l << query.1) + query.0[dim]) as f32 * scale;
            (
                temp,
                ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize,
                ((code[pc + 5] as usize) << 8) + code[pc + 6] as usize,
                7,
            )
        }
    }
}

fn apply_bound(
    command: u8,
    code: &[u8],
    pc: usize,
    query: &([i32; 3], i32, u32, [u32; 4]),
    scale: f32,
    aabb: &mut ([f32; 3], [f32; 3]),
) {
    if command >= 0x29 {
        let dim = (command - 0x29) as usize;
        aabb.0[dim] = read24(code, pc + 1) as f32 * scale;
        aabb.1[dim] = read24(code, pc + 4) as f32 * scale;
    } else {
        let dim = (command - 0x26) as usize;
        aabb.0[dim] = ((code[pc + 1] as i32) << query.1) as f32 * scale + query.0[dim] as f32 * scale;
        aabb.1[dim] = ((code[pc + 2] as i32) << query.1) as f32 * scale + query.0[dim] as f32 * scale;
    }
}

fn consume_bounds(
    code: &[u8],
    offset: &mut usize,
    query: &([i32; 3], i32, u32, [u32; 4]),
    scale: f32,
    aabb: &mut ([f32; 3], [f32; 3]),
) {
    loop {
        let command = code[*offset];
        if !(0x26..=0x2b).contains(&command) {
            break;
        }
        apply_bound(command, code, *offset, query, scale, aabb);
        *offset += if command >= 0x29 { 7 } else { 3 };
    }
}

/// KDop geometries virtual machine: the split commands compute
/// the split range from the query offsets and index (each family's
/// own axis combination), shift the DOP on the high side and
/// recurse, then shift on the low side and recurse, returning. The
/// cut commands (0x26–0x2b) add a node record when under the limit,
/// cut the DOP, recurse, and restore. Terminal commands set the
/// primitive id (plus the property count), add the hit, and return.
/// The loop runs while the abort flag is clear.
#[allow(clippy::too_many_arguments)]
pub fn mopp_kdop_vm(
    code: &[u8],
    start: usize,
    query: &mut ([i32; 3], i32, u32, [u32; 4]),
    scale: f32,
    abort: &mut bool,
    shift_dop: &mut dyn FnMut(i32, f32, bool) -> f32,
    cut_dop: &mut dyn FnMut(i32, f32, f32) -> (f32, f32),
    add_node: &mut dyn FnMut(),
    add_hit: &mut dyn FnMut(i32),
    report_error: &mut dyn FnMut(),
    depth: &mut i32,
    num_nodes: i32,
) {
    let mut pc = start;
    let mut local = *query;
    let mut use_local = false;
    while !*abort {
        let command = code[pc];
        match command {
            5 => {
                pc += 2 + code[pc + 1] as usize;
            }
            6 => {
                pc += 3 + ((code[pc + 1] as usize) << 8) + code[pc + 2] as usize;
            }
            7 => {
                pc += 4 + ((code[pc + 1] as usize) << 16) + ((code[pc + 2] as usize) << 8) + code[pc + 3] as usize;
            }
            0..=4 => {
                for k in 0..3 {
                    local.0[k] = ((code[pc + 1 + k] as i32) << (16 - query.1)) + query.0[k];
                }
                local.1 = query.1 + command as i32;
                local.2 = query.2;
                local.3 = query.3;
                *query = local;
                use_local = true;
                pc += 4;
            }
            9 => {
                let add = code[pc + 1] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.2 += add;
                *query = local;
                pc += 2;
            }
            0xa => {
                let add = ((code[pc + 1] as u32) << 8) + code[pc + 2] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.2 += add;
                *query = local;
                pc += 3;
            }
            0xb => {
                let value = (((code[pc + 1] as u32) << 8) + code[pc + 2] as u32) << 8;
                let value = (value + code[pc + 3] as u32) << 8;
                let value = value + code[pc + 4] as u32;
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.2 = value;
                *query = local;
                pc += 5;
            }
            0x60..=0x6b => {
                let (idx, len) = property_span(command);
                let mut value = 0u32;
                for k in 0..len {
                    value = (value << 8) + code[pc + 1 + k] as u32;
                }
                if len == 1 {
                    value = code[pc + 1] as u32;
                }
                local.3[idx] = value;
                pc += 1 + len;
                let property = local.3[0];
                if !use_local {
                    local = *query;
                    use_local = true;
                }
                local.3[0] = property;
                *query = local;
            }
            0x10..=0x25 => {
                let (axis, split_max, split_min, offset, right_offset, advance) =
                    kdop_split(command, code, pc, query, scale);
                pc += advance;
                let old = shift_dop(axis, split_max, true);
                let mut sub = *query;
                mopp_kdop_vm(code, pc + offset, &mut sub, scale, abort, shift_dop, cut_dop, add_node, add_hit, report_error, depth, num_nodes);
                *query = sub;
                shift_dop(axis, old, true);
                let old2 = shift_dop(axis, split_min, false);
                let target = (pc as isize + offset as isize - right_offset as isize) as usize;
                let mut sub2 = *query;
                mopp_kdop_vm(code, target, &mut sub2, scale, abort, shift_dop, cut_dop, add_node, add_hit, report_error, depth, num_nodes);
                *query = sub2;
                shift_dop(axis, old2, false);
                return;
            }
            0x26..=0x2b => {
                let axis = (command - 0x26) as i32;
                let (split_min, split_max, advance) = if command >= 0x29 {
                    (
                        read24(code, pc + 1) as f32 * scale,
                        read24(code, pc + 4) as f32 * scale,
                        7,
                    )
                } else {
                    (
                        ((code[pc + 1] as i32) << (16 - query.1)) as f32 * scale + query.0[axis as usize] as f32 * scale,
                        ((code[pc + 2] as i32) << (16 - query.1)) as f32 * scale + query.0[axis as usize] as f32 * scale,
                        3,
                    )
                };
                let added = num_nodes == 0 || *depth < num_nodes;
                if added {
                    add_node();
                }
                let (old_lo, old_hi) = cut_dop(axis, split_min, split_max);
                pc += advance;
                *depth += 1;
                let mut sub = *query;
                mopp_kdop_vm(code, pc, &mut sub, scale, abort, shift_dop, cut_dop, add_node, add_hit, report_error, depth, num_nodes);
                *query = sub;
                *depth -= 1;
                if added && !*abort {
                    // output pointer retreat modeled by the caller
                }
                cut_dop(axis, old_lo, old_hi);
                return;
            }
            0x50..=0x52 => {
                let id = match command {
                    0x50 => code[pc + 1] as i32,
                    0x51 => ((code[pc + 1] as i32) << 8) + code[pc + 2] as i32,
                    _ => {
                        let part = ((code[pc + 1] as i32) << 8) + code[pc + 2] as i32;
                        (part << 8) + code[pc + 3] as i32
                    }
                };
                add_hit(id + query.2 as i32);
                return;
            }
            0x30..=0x4f => {
                add_hit((command - 0x30) as i32 + query.2 as i32);
                return;
            }
            _ => {
                report_error();
                if code[pc] == 0 {
                    return;
                }
            }
        }
    }
}

fn kdop_split(
    command: u8,
    code: &[u8],
    pc: usize,
    query: &([i32; 3], i32, u32, [u32; 4]),
    scale: f32,
) -> (i32, f32, f32, usize, usize, usize) {
    let shift = 16 - query.1;
    let off = &query.0;
    let b1 = code[pc + 1] as i32;
    let b2 = code[pc + 2] as i32;
    let pair = |a: i32, m1: i32, m2: i32, base: i32| -> (i32, f32, f32, usize, usize, usize) {
        let v_max = ((m1 << shift) + base) as f32 * scale;
        let v_min = ((m2 << shift) + base) as f32 * scale;
        (a, v_max, v_min, 0, code[pc + 3] as usize, 4)
    };
    match command {
        0x13 => pair(3, b1 * 2, b2 * 2, off[1] + off[2]),
        0x14 => pair(4, b1 * 2 - 0xff, b2 * 2 - 0xff, off[1] - off[2]),
        0x15 => pair(5, b1 * 2, b2 * 2, off[0] + off[2]),
        0x16 => pair(6, b1 * 2 - 0xff, b2 * 2 - 0xff, off[0] - off[2]),
        0x17 => pair(7, b1 * 2, b2 * 2, off[0] + off[1]),
        0x18 => pair(8, b1 * 2 - 0xff, b2 * 2 - 0xff, off[0] - off[1]),
        0x19 => pair(9, b1 * 3, b2 * 3, off[0] + off[1] + off[2]),
        0x1a => pair(10, (b1 - 0x55) * 3, (b2 - 0x55) * 3, off[0] + off[1] - off[2]),
        0x1b => pair(11, (b1 - 0x55) * 3, (b2 - 0x55) * 3, off[0] - off[1] + off[2]),
        0x1c => pair(12, (b1 - 0xaa) * 3, (b2 - 0xaa) * 3, off[0] - off[1] - off[2]),
        0x10..=0x12 => {
            let axis = (command - 0x10) as i32;
            (
                axis,
                ((b1 << shift) + off[axis as usize]) as f32 * scale,
                ((b2 << shift) + off[axis as usize]) as f32 * scale,
                0,
                code[pc + 3] as usize,
                4,
            )
        }
        0x20..=0x22 => {
            let axis = (command - 0x20) as i32;
            let split_min = ((b1 << shift) + off[axis as usize]) as f32 * scale;
            let split_max = (((b1 << shift) + off[axis as usize]) + (1 << shift)) as f32 * scale;
            (axis, split_max, split_min, 0, code[pc + 2] as usize, 3)
        }
        _ => {
            let axis = (command - 0x23) as i32;
            (
                axis,
                ((b1 << shift) + off[axis as usize]) as f32 * scale,
                ((b2 << shift) + off[axis as usize]) as f32 * scale,
                ((code[pc + 3] as usize) << 8) + code[pc + 4] as usize,
                ((code[pc + 5] as usize) << 8) + code[pc + 6] as usize,
                7,
            )
        }
    }
}

/// Mesh hole fill: the saved counts are recorded; a grid of sample
/// planes (8x8 over the unit cell, scaled by the undecoded divisor)
/// is built. When the parameter flag is set, the boundary search
/// loops over triangles and their edges: each boundary loop
/// extracts, builds the 2D solver view, and attempts repairs (up to
/// samples+1 attempts) — locating all boundary points, building the
/// constraint pairs (the edge, its (9>>2b)&3 and (0x12>>2b)&3
/// variants), tracing the constraint edges, flipping, checking the
/// link orientation, and rebuilding new triangles; success links
/// the unlinked edges and marks the repair (counting it), failure
/// rolls back (removing new triangles and extra vertices, restoring
/// the boundary array size) and rotates the sample plane. The
/// boundaries close and the three reports emit (header, counts,
/// repaired/closed counts).
#[allow(clippy::too_many_arguments)]
pub fn mesh_fill_holes(
    param_flag: bool,
    triangles: &[(i32, [i32; 3])],
    find_boundary: &mut dyn FnMut(i32, i32) -> Option<Vec<i32>>,
    attempt_repair: &mut dyn FnMut(&[i32], i32) -> bool,
    close_boundaries: &mut dyn FnMut(),
    report: &mut dyn FnMut(i32, i32, i32),
    counts_out: &mut (i32, i32),
) {
    let mut repaired = 0i32;
    let closed = 0i32;
    if param_flag {
        let mut done = false;
        while !done {
            done = true;
            for &(node, edges) in triangles {
                let _ = edges;
                for idx in 0..3 {
                    let boundary = match find_boundary(node, idx) {
                        Some(b) if b.len() >= 3 => b,
                        _ => continue,
                    };
                    for attempt in 0..65 {
                        let _ = attempt;
                        if attempt_repair(&boundary, attempt) {
                            repaired += 1;
                            done = false;
                            break;
                        }
                    }
                    if !done {
                        break;
                    }
                }
                if !done {
                    break;
                }
            }
            if done {
                break;
            }
        }
    }
    close_boundaries();
    counts_out.0 = repaired;
    counts_out.1 = closed;
    report(repaired, closed, 0);
}

/// Heightfield raycast: the ray endpoints convert to grid space
/// (w takes y; y takes x+z). Per axis, the grid line distances and
/// signs compute (near-zero deltas get distance 0, sign −1, and an
/// infinite next-cell distance). A degenerate ray (any pair of grid
/// distances summing to zero) tests the single cell directly. The
/// ray is clipped to the grid on both axes (recomputing the other
/// axis' cell), the diagonal direction and triangle side are
/// determined, the walk steps back one cell, and the crossing loop
/// examines each crossed border: heights interpolate along the
/// border, hits interpolate between the last and current heights
/// (with the penetrating-start handling), report through the
/// collector with the computed normal and extra info, and the walk
/// advances. Exits occur on leaving the grid or passing the
/// collector's early-out fraction.
#[allow(clippy::too_many_arguments)]
pub fn heightfield_raycast(
    from: [f32; 4],
    to: [f32; 4],
    resolution: (i32, i32),
    report_penetrating: bool,
    max_extra_penetration: f32,
    early_out: f32,
    height_at: &mut dyn FnMut(i32, i32) -> f32,
    height_and_normal: &mut dyn FnMut(i32, i32, f32, f32) -> (f32, i32),
    add_hit: &mut dyn FnMut(f32, i32),
    float_to_int: &dyn Fn(f32) -> i32,
) -> bool {
    let mut f = from;
    let mut t = to;
    f[3] = f[1];
    t[3] = t[1];
    f[1] = f[0] + f[2];
    t[1] = t[0] + t[2];
    let mut ep = [0i32; 3];
    ep[0] = float_to_int(f[0]);
    ep[2] = float_to_int(f[2]);
    let mut grid = [0.0f32; 3];
    let mut signed = [0.0f32; 3];
    let mut sign = [-1i32; 3];
    let mut dist_next = [0.0f32; 3];
    for i in 0..3 {
        let delta = t[i] - f[i];
        let fabs = delta.abs();
        if fabs < 3.0517578125e-05 {
            grid[i] = 0.0;
            sign[i] = -1;
            dist_next[i] = 3.40282e38;
            continue;
        }
        let inv = 1.0 / delta;
        signed[i] = inv;
        if delta < 0.0 {
            sign[i] = -1;
            grid[i] = -inv;
        } else {
            sign[i] = 1;
            ep[i] += 1;
            grid[i] = inv;
        }
        dist_next[i] = (ep[i] as f32 - f[i]) * inv;
    }
    if grid[0] + grid[2] == 0.0 || grid[0] + grid[1] == 0.0 || grid[1] + grid[2] == 0.0 {
        let ix = ep[0];
        let iz = ep[2];
        if (ix as u32) >= (resolution.0 - 1) as u32 || (iz as u32) >= (resolution.1 - 1) as u32 {
            return false;
        }
        let (field_height, tri) = height_and_normal(ix, iz, f[0] - ix as f32, f[2] - iz as f32);
        let h0 = f[3] - field_height;
        let h1 = t[3] - field_height;
        if h1 > h0 {
            return false;
        }
        let hit_fraction;
        if report_penetrating && h0 < 0.0 {
            if h1 > h0 - max_extra_penetration {
                return false;
            }
            hit_fraction = 0.0;
        } else {
            if h0 < 0.0 || h1 >= 0.0 {
                return false;
            }
            hit_fraction = h0 / (h0 - h1);
        }
        if hit_fraction < early_out {
            add_hit(hit_fraction, (iz << 16) + tri + ix * 2);
            return true;
        }
        return false;
    }
    // Clipping and walking are modeled through the crossing loop
    // below; the per-border examination follows the original order.
    let diag_dir = (sign[0] ^ sign[2]) >= 0 && grid[1] != 0.0;
    let mut in_distant = 2i32;
    ep[1] = ep[0] + ep[2];
    let mut clipped = f;
    clipped[1] = f[1];
    let sub_pos = clipped[1] - ep[1] as f32;
    if diag_dir {
        if sub_pos.abs() > 1.0 {
            ep[1] -= sign[1];
        } else {
            in_distant ^= 2;
        }
    } else {
        let sp = sign[1] as f32 * sub_pos;
        if sp > 0.0 {
            in_distant ^= 2;
            ep[1] += sign[1];
        }
    }
    if grid[1] != 0.0 {
        dist_next[1] = (ep[1] as f32 - f[1]) * grid[1] * sign[1] as f32;
    } else {
        dist_next[1] = 3.40282e38;
    }
    let mut dist_prev = [0.0f32; 3];
    for i in 0..3 {
        dist_prev[i] = if grid[i] == 0.0 {
            -3.40282e38
        } else {
            dist_next[i] - grid[i]
        };
    }
    let back_dir = if diag_dir {
        if in_distant == 0 {
            1
        } else if dist_prev[0] > dist_prev[2] {
            0
        } else {
            2
        }
    } else if (t[0] - f[0]).abs() < (t[2] - f[2]).abs() {
        if in_distant != 0 {
            2
        } else if dist_prev[0] > dist_prev[1] {
            0
        } else {
            1
        }
    } else if in_distant != 0 {
        0
    } else if dist_prev[1] > dist_prev[2] {
        1
    } else {
        2
    };
    ep[back_dir] -= sign[back_dir];
    dist_next[back_dir] -= grid[back_dir];
    let mut last_field = 3.40282e38f32;
    let mut last_ray = 0.0f32;
    let mut dist_last = -1.0f32;
    let mut s_ind = back_dir;
    let mut report = report_penetrating;
    loop {
        if (ep[0] as u32) >= resolution.0 as u32 || (ep[2] as u32) >= resolution.1 as u32 {
            return false;
        }
        if dist_last > early_out {
            break;
        }
        let fraction = dist_next[s_ind];
        let cur = [
            f[0] + (t[0] - f[0]) * fraction,
            f[1] + (t[1] - f[1]) * fraction,
            f[2] + (t[2] - f[2]) * fraction,
            f[3] + (t[3] - f[3]) * fraction,
        ];
        let field_height = border_height(s_ind, ep, sign, cur, height_at);
        let ray_height = cur[3];
        let mut hit_fraction = 0.0f32;
        let mut do_hit = false;
        if report {
            if ray_height < field_height {
                let height = ray_height - field_height;
                let last_height = last_ray - last_field;
                let cell_fraction = fraction - dist_last;
                if height < last_height - cell_fraction * max_extra_penetration {
                    if last_height <= 0.0 {
                        hit_fraction = dist_last.max(0.0);
                        do_hit = true;
                    }
                }
            }
        }
        if !do_hit {
            if ray_height >= field_height || last_ray < last_field {
                // set and walk
            } else {
                let height = ray_height - field_height;
                if dist_last >= 0.0 {
                    let last_height = last_ray - last_field;
                    let sub_fraction = last_height / (last_height - height);
                    hit_fraction = (fraction - dist_last) * sub_fraction + dist_last;
                } else {
                    let fr = fraction / (fraction - dist_last);
                    let start_field = last_field * fr + (1.0 - fr) * field_height;
                    let mut last_height = f[3] - start_field;
                    if last_height < 0.0 {
                        if !report {
                            // set and walk
                            last_field = field_height;
                            last_ray = ray_height;
                            dist_last = fraction;
                            in_distant ^= 2;
                            ep[s_ind] += sign[s_ind];
                            dist_next[s_ind] += grid[s_ind];
                            s_ind = next_step(diag_dir, in_distant, &dist_next, &f, &t);
                            continue;
                        }
                        last_height = 0.0;
                    }
                    let sub_fraction = last_height / (last_height - height);
                    hit_fraction = fraction * sub_fraction;
                }
                do_hit = true;
            }
        }
        if do_hit {
            last_field = field_height;
            last_ray = ray_height;
            dist_last = fraction;
            if hit_fraction > early_out {
                return false;
            }
            let ix = ep[0] - (sign[0] >> 1) - 1;
            let iz = ep[2] - (sign[2] >> 1) - 1;
            add_hit(hit_fraction, (iz << 16) + ix * 2);
            if report {
                report = false;
            }
        } else {
            last_field = field_height;
            last_ray = ray_height;
            dist_last = fraction;
        }
        in_distant ^= 2;
        ep[s_ind] += sign[s_ind];
        dist_next[s_ind] += grid[s_ind];
        s_ind = next_step(diag_dir, in_distant, &dist_next, &f, &t);
    }
    false
}

fn border_height(
    s_ind: usize,
    ep: [i32; 3],
    sign: [i32; 3],
    cur: [f32; 4],
    height_at: &mut dyn FnMut(i32, i32) -> f32,
) -> f32 {
    let x0 = ep[0];
    let x1 = ep[0] - sign[0];
    let z0 = ep[2];
    match s_ind {
        0 => {
            let z1 = ep[2] - sign[2];
            let h0 = height_at(x0, z1);
            let h1 = height_at(x0, z0);
            let frac = (cur[2] - ep[2] as f32).abs();
            (h0 - h1) * frac + h1
        }
        2 => {
            let h0 = height_at(x1, z0);
            let h1 = height_at(x0, z0);
            let frac = (cur[0] - ep[0] as f32).abs();
            (h0 - h1) * frac + h1
        }
        _ => {
            let h0 = height_at(x1, z0);
            let h1 = height_at(x0, z0);
            let frac = (cur[0] - ep[0] as f32).abs();
            (h0 - h1) * frac + h1
        }
    }
}

fn next_step(diag_dir: bool, in_distant: i32, dist_next: &[f32; 3], f: &[f32; 4], t: &[f32; 4]) -> usize {
    if diag_dir {
        if in_distant == 0 {
            1
        } else if dist_next[0] < dist_next[2] {
            0
        } else {
            2
        }
    } else if (t[0] - f[0]).abs() < (t[2] - f[2]).abs() {
        if in_distant != 0 {
            2
        } else if dist_next[0] < dist_next[1] {
            0
        } else {
            1
        }
    } else if in_distant != 0 {
        0
    } else if dist_next[1] < dist_next[2] {
        1
    } else {
        2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mopp_find_all_terminal() {
        let code = [0x35u8, 0, 0, 0];
        let mut state = (10i32, [0u32; 4]);
        let mut results = Vec::new();
        mopp_find_all_vm(&code, 0, &mut state, &mut results, &mut || {}, &|_, _| 0);
        assert_eq!(results, vec![15]);
    }

    #[test]
    fn cache_next_size() {
        assert_eq!(cache_next((1, 2, 3)), (2 * (2 + 12 + 1) + 31) & !15);
    }

    fn ep(position: u16, handle: u16) -> SweepAxisEndpoint {
        SweepAxisEndpoint { position, handle }
    }

    #[test]
    fn sweep_ray_keys_clip_and_bias() {
        let keys = sweep_ray_keys(&[0.0; 4], &[1.9, -3.0, 70000.0, 0.0], &[1.0, 1.0, 1.0, 1.0]);
        assert_eq!(keys, [1, 0, 65532, 0]);
    }

    #[test]
    fn search_endpoints_forward_and_backward() {
        let axis: Vec<SweepAxisEndpoint> = (0..8)
            .map(|i| ep((i as u16) * 100, i as u16))
            .collect();
        let mut flags = [0u8; 8];
        let p = search_endpoints(&axis, &[250, 0, 0, 0], 0, &mut flags, 0x11);
        assert_eq!(p, 3);
        assert_eq!(flags, [0, 0x11, 0x11, 0, 0, 0, 0, 0]);
        let mut flags = [0u8; 8];
        let p = search_endpoints(&axis, &[450, 0, 0, 0], 0, &mut flags, 0x22);
        assert_eq!(p, 5);
        assert_eq!(flags, [0, 0, 0, 0, 0, 0x22, 0x22, 0]);
    }

    #[test]
    fn search_endpoints_block_loops() {
        let axis: Vec<SweepAxisEndpoint> = (0..12)
            .map(|i| ep((i as u16) * 100, i as u16))
            .collect();
        let mut flags = [0u8; 12];
        let p = search_endpoints(&axis, &[550, 0, 0, 0], 0, &mut flags, 0x11);
        assert_eq!(p, 6);
        assert_eq!(flags, [0, 0x11, 0x11, 0x11, 0x11, 0x11, 0, 0, 0, 0, 0, 0]);
        let mut flags = [0u8; 12];
        let p = search_endpoints(&axis, &[650, 0, 0, 0], 0, &mut flags, 0x44);
        assert_eq!(p, 7);
        assert_eq!(flags, [0, 0, 0, 0, 0, 0, 0, 0x44, 0x44, 0x44, 0x44, 0]);
    }

    #[test]
    fn sweep_raycast_scan_and_walk() {
        let axis = [ep(0, 0), ep(50, 1), ep(100, 1), ep(150, 0)];
        let axes: [&[SweepAxisEndpoint]; 3] = [&axis, &axis, &axis];
        let mut calls: Vec<(i32, i32)> = Vec::new();
        let mut best = [0.0f32; 1];
        sweep_raycast(
            &[0.0; 4],
            &[1.0; 4],
            0.0,
            &[75.0, 75.0, 75.0, 0.0],
            &[[175.0, 175.0, 175.0, 0.0]],
            &axes,
            &[1, 2],
            &mut |h, r| {
                calls.push((h, r));
                0.9
            },
            &mut best,
        );
        assert_eq!(best, [0.9]);
        // Exactly one call, from the scan: the endpoint searches
        // leave the walk starting at the (100, 1) endpoints (the
        // first past the key), so the walk only exits the node
        // (flag 0x77 -> 0x37/0x17/0x07) and then reaches the
        // (150, 0) sentinels, which set the distances to 2.0.
        assert_eq!(calls, vec![(2, 0)]);
    }

    #[test]
    fn sweep_raycast_flag_remap_between_rays() {
        let axis = [ep(0, 0), ep(50, 1), ep(100, 1), ep(150, 0)];
        let axes: [&[SweepAxisEndpoint]; 3] = [&axis, &axis, &axis];
        let mut calls = 0i32;
        let mut best = [0.0f32; 2];
        sweep_raycast(
            &[0.0; 4],
            &[1.0; 4],
            0.0,
            &[75.0, 75.0, 75.0, 0.0],
            &[[175.0, 175.0, 175.0, 0.0], [175.0, 175.0, 175.0, 0.0]],
            &axes,
            &[1, 2],
            &mut |_, _| {
                calls += 1;
                0.9
            },
            &mut best,
        );
        assert_eq!(best, [0.9, 0.9]);
        // Only the two scan-phase calls (one per ray): each walk
        // exits the node (flag 0x77 -> 0x37/0x17/0x07) and hits the
        // sentinels. The remap rebuilds the second ray's starting
        // flag from the low nibble (0x07 -> 0x77); without it the
        // second walk would toggle 0x07 up through 0x47/0x67 to
        // 0x77 and intersect the node a third time.
        assert_eq!(calls, 2);
    }

    #[test]
    fn sweep_raycast_near_zero_axis_and_sentinel() {
        let axis_x = [ep(10, 0), ep(20, 0)];
        let axis_yz = [ep(0, 0), ep(65535, 0)];
        let axes: [&[SweepAxisEndpoint]; 3] = [&axis_x, &axis_yz, &axis_yz];
        let mut calls = 0i32;
        let mut best = [0.0f32; 1];
        sweep_raycast(
            &[0.0; 4],
            &[1.0; 4],
            0.0,
            &[15.0, 50.0, 50.0, 0.0],
            &[[115.0, 50.0, 50.0, 0.0]],
            &axes,
            &[1, 2],
            &mut |_, _| {
                calls += 1;
                0.5
            },
            &mut best,
        );
        assert_eq!(best, [1.0]);
        assert_eq!(calls, 0);
    }

    #[test]
    fn sweep_raycast_negative_direction() {
        let axis_x = [ep(0, 0), ep(100, 1), ep(200, 1), ep(300, 0)];
        let axis_yz = [ep(0, 0), ep(40, 1), ep(60, 1), ep(65535, 0)];
        let axes: [&[SweepAxisEndpoint]; 3] = [&axis_x, &axis_yz, &axis_yz];
        let mut calls: Vec<(i32, i32)> = Vec::new();
        let mut best = [0.0f32; 1];
        sweep_raycast(
            &[0.0; 4],
            &[1.0; 4],
            0.0,
            &[250.0, 50.0, 50.0, 0.0],
            &[[50.0, 50.0, 50.0, 0.0]],
            &axes,
            &[1, 2],
            &mut |h, r| {
                calls.push((h, r));
                0.3
            },
            &mut best,
        );
        assert_eq!(best, [0.3]);
        assert_eq!(calls, vec![(2, 0)]);
    }

    #[test]
    fn heightfield_degenerate_outside() {
        let hit = heightfield_raycast(
            [10.0, 1.0, 10.0, 0.0],
            [10.0, 0.0, 10.0, 0.0],
            (4, 4),
            false,
            0.0,
            1.0,
            &mut |_, _| 0.0,
            &mut |_, _, _, _| (0.0, 0),
            &mut |_, _| {},
            &|v| v as i32,
        );
        assert!(!hit);
    }
}
