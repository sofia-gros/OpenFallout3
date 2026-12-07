//! WB3 physics bundle, part I: MOPP terminal removal, motion integration
//! jobs, broadphase borders, world agent/util functions, GJK continuous
//! and simplex helpers, MOPP assembler and virtual machines, TOI
//! resources, motor and spring actions, and character proxy setup.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters. Normalization uses the exact reciprocal, with the
//! original's hardware approximation noted where relevant.

fn add4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn mul4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn dot3(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

fn normalize3(v: &[f32; 4]) -> [f32; 4] {
    let inv = 1.0 / dot3(v, v).sqrt();
    [v[0] * inv, v[1] * inv, v[2] * inv, v[3]]
}

fn flip_sign4(v: &[f32; 4], s: f32) -> [f32; 4] {
    if s.is_sign_negative() {
        [-v[0], -v[1], -v[2], -v[3]]
    } else {
        *v
    }
}

fn equals3(a: &[f32; 4], b: &[f32; 4]) -> bool {
    a[0] == b[0] && a[1] == b[1] && a[2] == b[2]
}

/// MOPP remove-terminals construction: with a non-empty removal list,
/// the AABB starts from the first shape's AABB (identity transform, zero
/// tolerance — folded into the seam) and folds in the rest by component
/// min/max; the temporary object is then constructed with the removal
/// list installed, and the list pointer clears afterwards (the seam's
/// flag records the installed phase).
pub fn mopp_remove_terminals(
    shapes_to_remove: &[u32],
    get_shape: &mut dyn FnMut(u32) -> usize,
    shape_aabb: &mut dyn FnMut(usize) -> ([f32; 4], [f32; 4]),
    construct: &mut dyn FnMut(&([f32; 4], [f32; 4])),
) {
    if !shapes_to_remove.is_empty() {
        let shape = get_shape(shapes_to_remove[0]);
        let mut aabb = shape_aabb(shape);
        for key in &shapes_to_remove[1..] {
            let shape = get_shape(*key);
            let other = shape_aabb(shape);
            for k in 0..4 {
                aabb.0[k] = aabb.0[k].min(other.0[k]);
                aabb.1[k] = aabb.1[k].max(other.1[k]);
            }
        }
        construct(&aabb);
    }
}

/// Integrate motion job: between the timer records, the integration
/// runs over the block elements starting one past the item index (with
/// the fixed 0xd0 element size folded into the seam) and stores its
/// result; the submission follows; the object's finisher receives the
/// result.
pub fn integrate_motion_job(
    idx: u32,
    count: u32,
    timer_begin: &mut dyn FnMut(&str, &str),
    timer: &mut dyn FnMut(&str),
    integrate: &mut dyn FnMut(u32, u32) -> i32,
    submit: &mut dyn FnMut(u32, u32),
    finish: &mut dyn FnMut(i32),
) {
    timer_begin("LtIntegrate", "StIntegrateMotions");
    let result = integrate(idx, count);
    submit(idx, count);
    timer("lt");
    finish(result);
}

/// One broadphase border node.
#[derive(Clone, Copy)]
pub struct BorderNode {
    pub kind: i32,
    pub off: usize,
    pub off10: usize,
    pub addr: usize,
}

/// Broadphase border pair: when both points are type 3 nothing happens.
/// A type-3 first point resolves its base node, whose off10 field
/// locates the object, and calls it with the second point's base address
/// (result discarded). A type-3 second point does the symmetric call
/// with the first point's base address and returns its result. Paths
/// that fall off the end return 0 in the port; the original's value
/// there is undefined.
pub fn broadphase_border_pair(
    nodes: &[BorderNode],
    first: usize,
    second: usize,
    node_at: &mut dyn FnMut(usize) -> usize,
    call: &mut dyn FnMut(usize, usize) -> i32,
) -> i32 {
    let a = &nodes[first];
    if !(a.kind == 3 && nodes[second].kind == 3) {
        if a.kind == 3 {
            let first_base = node_at(a.addr + a.off);
            let y = nodes[first_base].addr + nodes[first_base].off10;
            let second_base = nodes[second].addr + nodes[second].off;
            call(y, second_base);
        }
        let b = &nodes[second];
        if b.kind == 3 {
            let second_base2 = node_at(b.addr + b.off);
            let y = nodes[second_base2].addr + nodes[second_base2].off10;
            let first2 = nodes[first].addr + nodes[first].off;
            return call(y, first2);
        }
    }
    0
}

/// World agent registration: the island is the shared island when both
/// entities share one (marked for check), the other entity's island
/// when one motion type is 7, or the picked island (both islands marked
/// for check). The agent is then registered on the island and the
/// listener fires.
pub fn world_agent_register(
    island_a: usize,
    island_b: usize,
    motion_a: u8,
    motion_b: u8,
    pick_island: &mut dyn FnMut(usize, usize) -> usize,
    mark_check: &mut dyn FnMut(usize),
    register: &mut dyn FnMut(usize),
    listener_call: &mut dyn FnMut(),
) {
    let island;
    if island_a == island_b {
        island = island_a;
        mark_check(island);
    } else if motion_a == 7 {
        island = island_b;
    } else if motion_b == 7 {
        island = island_a;
    } else {
        island = pick_island(island_a, island_b);
        mark_check(island_a);
        mark_check(island_b);
    }
    register(island);
    listener_call();
}

/// World items filter: between the two recursive registration calls,
/// the query runs; each item whose children ALL have both constraint
/// vectors equal to the zero constant (three-component equality) is
/// added to the container — the scan of an item stops at the first
/// child that breaks the condition.
pub fn world_items_filter(
    world_present: bool,
    items: &[usize],
    zero_vec: &[f32; 4],
    children_of: &mut dyn FnMut(usize) -> Vec<([f32; 4], [f32; 4])>,
    pre: &mut dyn FnMut(),
    query: &mut dyn FnMut(),
    add_item: &mut dyn FnMut(usize),
    post: &mut dyn FnMut(),
) {
    if !world_present {
        return;
    }
    pre();
    query();
    for item in items {
        let mut moved = false;
        for (linear, angular) in children_of(*item) {
            if equals3(&linear, zero_vec) && equals3(&angular, zero_vec) {
                continue;
            }
            moved = true;
            break;
        }
        if !moved {
            add_item(*item);
        }
    }
    post();
}

/// Owner clear references: a positive count clamps to 200; with a world
/// present, the references are first handed to the world, then each
/// reference's metadata flag bit 32 is cleared (when both exist) and the
/// reference is released — the release runs even for empty slots, as
/// written; the block is zeroed over count * 4 bytes and the count
/// clears.
#[allow(clippy::too_many_arguments)]
pub fn owner_clear_references(
    count: &mut i32,
    references: &[usize],
    world_present: bool,
    clear_flags: &mut dyn FnMut(&[usize]),
    metadata_of: &mut dyn FnMut(usize) -> usize,
    clear_flag: &mut dyn FnMut(usize),
    release: &mut dyn FnMut(usize),
    zero_block: &mut dyn FnMut(usize),
) {
    if *count > 0 {
        if *count >= 200 {
            *count = 200;
        }
        if world_present {
            let n = *count as usize;
            clear_flags(&references[..n]);
            for i in 0..n {
                let reference = references[i];
                if reference != 0 {
                    let metadata = metadata_of(reference);
                    if metadata != 0 {
                        clear_flag(metadata);
                    }
                }
                release(reference);
            }
            zero_block(n * 4);
            *count = 0;
        }
    }
}

/// Output fields of the continuous GSK setup.
#[derive(Default)]
pub struct GskSetupOut {
    pub stat_a: usize,
    pub stat_b: usize,
    pub radius_sum: f32,
    pub vec: [f32; 4],
    pub ptr50: usize,
    pub count: i32,
    pub count_copy: i32,
    pub buffer: usize,
    pub f18: f32,
    pub f1c: f32,
}

/// Continuous GSK setup: the output takes both stats, the control
/// radius sum, the input vector, the base pointer + 0x50, and the
/// control count twice; a scratch buffer of (count * 16 + 16) & !15
/// bytes is allocated and installed; f18 is statB.fa0 * f7c^2 +
/// statA.fa0 * f6c^2 (in that order) and f1c the double-precision
/// reciprocal of f18 plus the float epsilon constant.
#[allow(clippy::too_many_arguments)]
pub fn continuous_gsk_setup(
    stat_a: usize,
    stat_b: usize,
    ctrl_a_f10: f32,
    ctrl_b_f10: f32,
    vector: &[f32; 4],
    base08: usize,
    count: i32,
    stat_a_fa0: f32,
    stat_b_fa0: f32,
    f7c: f32,
    f6c: f32,
    alloc: &mut dyn FnMut(i32) -> usize,
    set_buffer: &mut dyn FnMut(usize),
) -> GskSetupOut {
    let mut out = GskSetupOut {
        stat_a,
        stat_b,
        radius_sum: ctrl_b_f10 + ctrl_a_f10,
        vec: *vector,
        ptr50: base08 + 0x50,
        count,
        count_copy: count,
        ..Default::default()
    };
    let bytes = (count * 16 + 16) & !15;
    let p = alloc(bytes);
    out.buffer = p;
    set_buffer(p);
    let t1 = stat_b_fa0 * f7c * f7c;
    let t2 = stat_a_fa0 * f6c * f6c;
    let t = t1 + t2;
    out.f18 = t;
    out.f1c = (1.0 / (t as f64 + 1.1920928955078125e-07)) as f32;
    out
}

/// Output fields of the GSK sweep.
#[derive(Default)]
pub struct SweepOut {
    pub first: [f32; 4],
    pub second: [f32; 4],
    pub cc: f32,
    pub v110: [f32; 4],
    pub rot: [f32; 4],
}

/// GSK sweep pair: both interpolation points are built from the second
/// object's base with t = its field times f (targets at the first
/// object's +0x40 fields); the inverse combination, the two combines
/// against the first object's +0x20/+0x30 fields, the negated field, the
/// vector copy from +0x80, the rotation inverse (count 2), the combine
/// against +0x80 of the second pointer, and the final combine run in the
/// original's exact order through the seams.
#[allow(clippy::too_many_arguments)]
pub fn gsk_sweep_pair(
    a0: usize,
    a4: usize,
    a14: f32,
    a20: usize,
    a30: usize,
    a50: usize,
    a60: &[f32; 4],
    a80_from00: [f32; 4],
    b00: usize,
    b08: f32,
    f: f32,
    interp: &mut dyn FnMut(usize, usize, f32) -> [f32; 4],
    invert: &mut dyn FnMut() -> usize,
    combine_a: &mut dyn FnMut(usize, usize),
    combine_b: &mut dyn FnMut(usize, usize),
    rot_inv: &mut dyn FnMut(&[f32; 4], i32) -> [f32; 4],
    combine_c: &mut dyn FnMut(usize, usize),
    combine_d: &mut dyn FnMut(usize),
) -> SweepOut {
    let t = b08 * f;
    let first = interp(a0 + 0x40, b00, t);
    let second = interp(a4 + 0x40, b00, t);
    let mid = invert();
    combine_a(mid, a20);
    combine_b(mid, a30);
    let cc = -a14;
    let v110 = a80_from00;
    let rot = rot_inv(a60, 2);
    combine_c(mid, a4 + 0x80);
    combine_d(a50);
    SweepOut {
        first,
        second,
        cc,
        v110,
        rot,
    }
}

/// GSK shape query: the local transform is built and the shape queried;
/// the result is rotated by the matrix rows (y * row1 + x * row0 + z *
/// row2, in that accumulation order). The offset vector q is the first
/// vector when the first kind is 1, w * result + the second vector when
/// the second kind is 1, and the third vector otherwise; the residual
/// (q - w * result - local translation) goes to the calculate step; the
/// output w finally becomes (distance - radius A) - radius B in double
/// precision.
#[allow(clippy::too_many_arguments)]
pub fn gsk_shape_query(
    kind_a: i32,
    kind_b: i32,
    vec20: &[f32; 4],
    vec_a0: &[f32; 4],
    vec130: &[f32; 4],
    mat_rows: &[[f32; 4]; 3],
    local_translation: &[f32; 4],
    radius_a: f32,
    radius_b: f32,
    local_transform: &mut dyn FnMut(),
    shape_query: &mut dyn FnMut() -> [f32; 4],
    calculate: &mut dyn FnMut(&[f32; 4]),
    result: &mut [f32; 4],
) {
    local_transform();
    let v = shape_query();
    let p = add4(
        &add4(&mul4(&[v[1]; 4], &mat_rows[1]), &mul4(&[v[0]; 4], &mat_rows[0])),
        &mul4(&[v[2]; 4], &mat_rows[2]),
    );
    *result = p;
    let q = if kind_a == 1 {
        *vec20
    } else if kind_b == 1 {
        add4(&mul4(&[v[3]; 4], &v), vec_a0)
    } else {
        *vec130
    };
    let distance = v[3] as f64;
    let r = sub4(&sub4(&q, &mul4(&[v[3]; 4], &v)), local_translation);
    calculate(&r);
    result[3] = ((distance - radius_a as f64) - radius_b as f64) as f32;
}

/// GSK edge plane: the closest points run first; the plane is the edge
/// cross product; when the cross length squared times 0.001 exceeds the
/// summed squared lengths squared, the plane is sign-flipped toward the
/// old normal and normalized, otherwise the old normal is kept. The
/// point output is the first closest point, and the plane's w becomes
/// the distance of the edge starts along the final plane.
#[allow(clippy::too_many_arguments)]
pub fn gsk_edge_plane(
    edge_a: &[[f32; 4]; 2],
    edge_b: &[[f32; 4]; 2],
    old_normal: &[f32; 4],
    point_out: &mut [f32; 4],
    plane_out: &mut [f32; 4],
    closest: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4], &[f32; 4]) -> [f32; 4],
) {
    let d_a = sub4(&edge_a[1], &edge_a[0]);
    let d_b = sub4(&edge_b[1], &edge_b[0]);
    let first = closest(&edge_a[0], &d_a, &edge_b[0], &d_b);
    let mut plane = cross3(&d_a, &d_b);
    let sum = add4(&mul4(&d_a, &d_a), &mul4(&d_b, &d_b));
    let len_sq = sum[0] + sum[1] + sum[2];
    let cross_len_sq = dot3(&plane, &plane);
    if cross_len_sq * 0.001 > len_sq * len_sq {
        plane = flip_sign4(&plane, dot3(&plane, old_normal));
        plane = normalize3(&plane);
    } else {
        plane = *old_normal;
    }
    let d = sub4(&edge_a[0], &edge_b[0]);
    let dist = dot3(&d, &plane);
    *point_out = first;
    *plane_out = plane;
    plane_out[3] = dist;
}

/// GSK simplex reduce: with the direction from point A0 to A1, the two
/// dot signs (of A1 - point and A0 - point against the direction) are
/// compared; differing signs produce the cross of the normalized
/// direction with the A/B cross (order by flag) and return. Equal signs
/// shift the simplex when both are negative, decrement the count, and
/// output the point difference in the flag's direction.
pub fn gsk_simplex_reduce(
    simplex_a: &mut [[f32; 4]; 2],
    simplex_b: &mut [[f32; 4]; 2],
    count: &mut i32,
    flag: i32,
    point: &[f32; 4],
    out: &mut [f32; 4],
) {
    let v_point = *point;
    let v_dir = sub4(&simplex_a[1], &simplex_a[0]);
    let v_a = sub4(&simplex_a[1], &v_point);
    let v_b = sub4(&simplex_a[0], &v_point);
    let d1 = dot3(&v_a, &v_dir);
    let d2 = dot3(&v_b, &v_dir);
    let sg1 = d1.is_sign_negative();
    let sg2 = d2.is_sign_negative();
    if sg1 != sg2 {
        let inv_len = 1.0 / dot3(&v_dir, &v_dir).sqrt();
        let v_norm = mul4(&[inv_len; 4], &v_dir);
        let v_cross = cross3(&v_a, &v_b);
        *out = if flag == 1 {
            cross3(&v_norm, &v_cross)
        } else {
            cross3(&v_cross, &v_norm)
        };
        return;
    }
    if sg1 {
        simplex_a[0] = simplex_a[1];
        simplex_b[0] = simplex_b[1];
    }
    *count -= 1;
    *out = if flag == 1 {
        sub4(&v_point, &simplex_a[0])
    } else {
        sub4(&simplex_a[0], &v_point)
    };
}

/// The MOPP assembler buffer.
#[derive(Default)]
pub struct MoppBuf {
    pub data: Vec<u8>,
    pub position: usize,
    pub capacity: usize,
}

/// MOPP assemble emit: the value selects the encoding — below 0x20 a
/// single byte (value + 0x30) written at the capacity-minus-position
/// slot with a grow check; below 0x100 the 0x50 pair form; below 0x10000
/// the 0x51 form; below 0x1000000 the 0x52 form; otherwise 0x53. Then
/// each item with both its own flag and the second array's flag set
/// writes its op. Returns the position advance.
pub fn mopp_assemble_emit(
    buf: &mut MoppBuf,
    value: u32,
    items: &[(bool, i32, bool)],
    grow: &mut dyn FnMut(&mut MoppBuf),
    emit_op: &mut dyn FnMut(&mut MoppBuf, u8, u32),
    write_op: &mut dyn FnMut(i32, i32),
) -> i32 {
    let start = buf.position as i32;
    let v = value;
    if v < 0x20 {
        let idx = buf.capacity - buf.position - 1;
        if buf.data.len() <= idx {
            buf.data.resize(idx + 1, 0);
        }
        buf.data[idx] = (v + 0x30) as u8;
        buf.position += 1;
        if buf.position >= buf.capacity {
            grow(buf);
        }
    } else if v < 0x100 {
        emit_op(buf, 0x50, v);
    } else if v < 0x10000 {
        emit_op(buf, 0x51, v);
    } else if v < 0x1000000 {
        emit_op(buf, 0x52, v);
    } else {
        emit_op(buf, 0x53, v);
    }
    for (i, (present, val, flag)) in items.iter().enumerate() {
        if *present && *flag {
            write_op(i as i32, *val);
        }
    }
    buf.position as i32 - start
}

/// A MOPP code buffer.
#[derive(Default)]
pub struct CodeBuffer {
    pub data: Vec<u8>,
    pub ray_cursor: usize,
    pub offset: i32,
}

/// MOPP code copy: the padding aligns the source offset to four. With
/// no converter the reference count clears; with references present,
/// they are converted, pattern-filled into the destination, written to
/// a temporary and copied in (the router bump pointer dance folds into
/// the local temporary). The source block then pattern-fills and copies
/// across, both buffers are finished with the transfer between them, and
/// the destination offset advance returns.
#[allow(clippy::too_many_arguments)]
pub fn mopp_code_copy(
    has_converter: bool,
    refs: &mut Vec<i32>,
    source: &mut CodeBuffer,
    dest: &mut CodeBuffer,
    convert: &mut dyn FnMut(&[i32]) -> i32,
    write_converted: &mut dyn FnMut(&[i32], &mut [u8]),
    fill: &mut dyn FnMut(&mut CodeBuffer, i32),
    copy_region: &mut dyn FnMut(&mut CodeBuffer, &CodeBuffer, i32),
    finish: &mut dyn FnMut(&mut CodeBuffer),
    transfer: &mut dyn FnMut(i32),
) -> i32 {
    let padding = (-source.offset) & 3;
    if !has_converter {
        refs.clear();
    }
    if !refs.is_empty() {
        let bytes = convert(refs);
        fill(dest, bytes);
        let mut temporary = vec![0u8; bytes as usize];
        write_converted(refs, &mut temporary);
        let start = dest.ray_cursor - dest.offset as usize;
        if dest.data.len() < start + temporary.len() {
            dest.data.resize(start + temporary.len(), 0);
        }
        dest.data[start..start + temporary.len()].copy_from_slice(&temporary);
    }
    let before = dest.offset;
    fill(dest, source.offset + padding);
    copy_region(dest, source, source.offset);
    finish(source);
    let diff = dest.offset - source.offset;
    transfer(diff);
    finish(dest);
    dest.offset - before
}

/// MOPP virtual machine state fields.
#[derive(Default)]
pub struct VmState {
    pub flag_b8: u8,
    pub selected_item: usize,
    pub flag_b0: bool,
    pub flag_c0: i32,
}

/// MOPP VM add item: an item already in the list does nothing. A new
/// item is added through the stand-in call (with a true flag) when the
/// b8 flag is clear or the item is the selected one, and the b0 flag
/// becomes b0 || selected; the item is appended either way. A set b0
/// raises c0 to 1.
pub fn mopp_vm_add_item(
    list: &mut Vec<usize>,
    state: &mut VmState,
    item: usize,
    add: &mut dyn FnMut(bool, usize),
) {
    let mut idx = -1i32;
    for (i, e) in list.iter().enumerate() {
        if *e == item {
            idx = i as i32;
            break;
        }
    }
    if idx == -1 {
        let flag_b8 = state.flag_b8;
        let selected = flag_b8 != 0 && item == state.selected_item;
        if flag_b8 == 0 || selected {
            add(true, item);
            state.flag_b0 = state.flag_b0 || selected;
        }
        list.push(item);
    }
    if state.flag_b0 {
        state.flag_c0 = 1;
    }
}

/// MOPP solver state produced by the setup.
#[derive(Clone)]
pub struct MoppSolver {
    pub inv_mass: f32,
    pub vec: [f32; 4],
    pub flag: bool,
    pub key: [f32; 4],
    pub ranges: [(f32, f32); 13],
    pub edge_index: i32,
    pub unk_ac: i32,
}

/// MOPP solver setup: the data block index is stored; the inverse mass
/// is the reciprocal of the input vector's w; the vector copies across
/// and the flag clears; t is the inverse mass times the double constant
/// (computed in double, cast to float); the key copies; all thirteen
/// ranges become (-t * range constant, t * range constant); the edge
/// index is -1; the solver then runs on the input's stored integer
/// (the zeroed output record folds into the seam).
#[allow(clippy::too_many_arguments)]
pub fn mopp_solver_setup(
    input_vec: &[f32; 4],
    key: &[f32; 4],
    data_block: i32,
    double_const: f64,
    range_const: f32,
    input_value: i32,
    stored_block: &mut i32,
    solve: &mut dyn FnMut(i32),
) -> MoppSolver {
    *stored_block = data_block;
    let inv_mass = 1.0 / input_vec[3];
    let t = (inv_mass as f64 * double_const) as f32;
    let lo = -t * range_const;
    let hi = t * range_const;
    let solver = MoppSolver {
        inv_mass,
        vec: *input_vec,
        flag: false,
        key: *key,
        ranges: [(lo, hi); 13],
        edge_index: -1,
        unk_ac: 0,
    };
    solve(input_value);
    solver
}

/// Grid cell fields.
#[derive(Default)]
pub struct GridCell {
    pub m30: usize,
    pub m00: i32,
    pub m20: i32,
    pub m10: i32,
    pub m24: i32,
    pub m14: i32,
    pub m28: i32,
    pub m18: i32,
    pub m34: i32,
}

/// Grid scratch record.
#[derive(Default)]
pub struct GridScratch {
    pub f10: i32,
    pub f00: i32,
    pub f14: i32,
    pub f04: i32,
    pub f18: i32,
    pub f08: i32,
    pub f20: i32,
    pub f24: i32,
    pub f28: i32,
    pub f2c: i32,
    pub f30: i32,
    pub f34: i32,
}

/// Grid cell setup: the source and tag are stored; each axis bound pair
/// converts through (bound - origin) * scale with the float-to-int
/// conversion, the low ends minus 1 and the high ends plus 1; the
/// scratch record takes the cell's upper-half fields (supplied), the
/// incremented low fields, the high field of the third axis shifted
/// right 16 plus 1, and zeros; the mode field is 0 when the program's
/// first byte differs from 0x0d and -1 when it matches; the executor
/// runs on the scratch and program.
#[allow(clippy::too_many_arguments)]
pub fn grid_cell_setup(
    source: usize,
    a3: i32,
    s: f32,
    origins: &[f32; 3],
    bounds: &[f32; 6],
    halves: &[i32; 5],
    first_byte: u8,
    float_to_int: &mut dyn FnMut(f32) -> i32,
    execute: &mut dyn FnMut(&GridScratch),
    cell: &mut GridCell,
) {
    cell.m30 = source;
    cell.m00 = a3;
    cell.m20 = float_to_int((bounds[0] - origins[0]) * s) - 1;
    cell.m10 = float_to_int((bounds[3] - origins[0]) * s) + 1;
    cell.m24 = float_to_int((bounds[1] - origins[1]) * s) - 1;
    cell.m14 = float_to_int((bounds[4] - origins[1]) * s) + 1;
    cell.m28 = float_to_int((bounds[2] - origins[2]) * s) - 1;
    cell.m18 = float_to_int((bounds[5] - origins[2]) * s) + 1;
    let loc = GridScratch {
        f10: halves[0],
        f00: halves[1] + 1,
        f14: halves[2],
        f04: halves[3] + 1,
        f18: halves[4],
        f08: (cell.m18 >> 16) + 1,
        f20: 0,
        f24: 0,
        f28: 0,
        f2c: 0,
        f30: 0,
        f34: 0,
    };
    cell.m34 = ((first_byte != 0xd) as i32) - 1;
    execute(&loc);
}

/// Sphere machine state.
pub struct SphereState {
    pub axis: [i32; 3],
    pub radius: i32,
}

/// Sphere machine setup: the axis entries are (position - offset) *
/// scale converted to int, minus 1; the radius is radius * scale
/// converted, plus 2; the run state takes the axis entries shifted right
/// 16 and the radius shifted right 16 plus 1, with zeroed origin, offset
/// and shift 16 (folded into the seam call).
pub fn sphere_machine_setup(
    pos: &[f32; 3],
    radius: f32,
    offset: &[f32; 3],
    scale: f32,
    float_to_int: &mut dyn FnMut(f32) -> i32,
    run: &mut dyn FnMut([i32; 3], i32),
) -> SphereState {
    let mut axis = [0i32; 3];
    for k in 0..3 {
        axis[k] = float_to_int((pos[k] - offset[k]) * scale) - 1;
    }
    let radius = float_to_int(radius * scale) + 2;
    let state_axis = [axis[0] >> 16, axis[1] >> 16, axis[2] >> 16];
    let state_radius = (radius >> 16) + 1;
    run(state_axis, state_radius);
    SphereState { axis, radius }
}

/// TOI resource block.
#[derive(Default)]
pub struct ToiResources {
    pub buffer_size: i32,
    pub buffer: usize,
    pub third: i32,
    pub fourth: i32,
    pub second: i32,
    pub fifth: i32,
    pub steps: i32,
    pub first: i32,
}

/// TOI resources allocation: when the event check passes, the resource
/// count and the buffer size both take the maximum, the character buffer
/// is allocated at that size, and the constants land in order — 1000,
/// 1000, 1000, 3, solver steps 4, first value 3 — with success returned;
/// otherwise failure and an untouched block.
pub fn toi_resources_allocate(
    event_ok: bool,
    max_resources: i32,
    num_resources: &mut i32,
    alloc: &mut dyn FnMut(i32) -> usize,
) -> (bool, ToiResources) {
    if event_ok {
        *num_resources = max_resources;
        let buffer = alloc(max_resources);
        (
            true,
            ToiResources {
                buffer_size: max_resources,
                buffer,
                third: 1000,
                fourth: 1000,
                second: 1000,
                fifth: 3,
                steps: 4,
                first: 3,
            },
        )
    } else {
        (false, ToiResources::default())
    }
}

/// Motor action create: exactly one entity and no phantoms are
/// required (anything else returns null); the action is allocated and
/// constructed from the entity with the axis endpoints, spin rate and
/// gain (folded into the seam), and the slot-enabled flag and user data
/// are copied onto it.
pub fn motor_action_create(
    entity_count: i32,
    phantom_count: i32,
    entity0: usize,
    slot_enabled: bool,
    user_data: usize,
    alloc: &mut dyn FnMut() -> usize,
    construct: &mut dyn FnMut(usize, usize, bool, usize) -> usize,
) -> usize {
    if entity_count != 1 {
        return 0;
    }
    if phantom_count != 0 {
        return 0;
    }
    let memory = alloc();
    construct(memory, entity0, slot_enabled, user_data)
}

/// Motor action apply: a disabled action returns. The current angular
/// velocity's dot with the axis gives the rate; the delta to the target
/// rate times the gain scales the axis; the inertia transform and the
/// rotation transform apply in order; the body steps with the result.
pub fn motor_action_apply(
    enabled: bool,
    axis: &[f32; 4],
    rate_setting: f32,
    gain: f32,
    time_step: f32,
    current_angular: &mut dyn FnMut() -> [f32; 4],
    inertia_transform: &mut dyn FnMut(&[f32; 4]) -> [f32; 4],
    rotate: &mut dyn FnMut(&[f32; 4]) -> [f32; 4],
    step: &mut dyn FnMut(f32, &[f32; 4]),
) {
    if !enabled {
        return;
    }
    let current = current_angular();
    let rate = dot3(&current, axis);
    let delta = rate_setting - rate;
    let angular = mul4(&[delta * gain; 4], axis);
    let angular = inertia_transform(&angular);
    let angular = rotate(&angular);
    step(time_step, &angular);
}

/// Spring action apply: the direction between the world anchor points
/// gives the length; below the global minimum (passed in) the action
/// returns. The normalized direction, a disabled spring under rest
/// length, or a non-elastic spring over rest length, also return. The
/// force combines the extension times strength with the damping times
/// the relative velocity along the direction; body B receives the
/// negated force first, then body A the positive force, both through
/// the shared last-force vector (the setter seam returns it).
#[allow(clippy::too_many_arguments)]
pub fn spring_action_apply(
    rest_length: f32,
    strength: f32,
    damping: f32,
    spring_enabled: bool,
    elastic: bool,
    min_length: f32,
    point_a: &[f32; 4],
    point_b: &[f32; 4],
    dt: f32,
    velocity_at: &mut dyn FnMut(usize) -> [f32; 4],
    set_force: &mut dyn FnMut(&[f32; 4], f32) -> [f32; 4],
    apply: &mut dyn FnMut(usize, f32, &[f32; 4]),
) {
    let mut direction = sub4(point_b, point_a);
    let length = dot3(&direction, &direction).sqrt();
    if min_length > length {
        return;
    }
    direction = mul4(&[1.0 / length; 4], &direction);
    if !spring_enabled && length < rest_length {
        return;
    }
    if !elastic && length > rest_length {
        return;
    }
    let velocity_a = velocity_at(0);
    let velocity_b = velocity_at(1);
    let velocity = sub4(&velocity_b, &velocity_a);
    let force = (length - rest_length) * strength + damping * dot3(&velocity, &direction);
    let f = set_force(&direction, -force);
    apply(1, dt, &f);
    let f2 = set_force(&direction, force);
    apply(0, dt, &f2);
}

/// Character proxy info block.
#[derive(Clone)]
pub struct CharacterInfo {
    pub contact_position: [f32; 4],
    pub velocity: [f32; 4],
    pub phantom: usize,
    pub dynamic_friction: f32,
    pub static_friction: f32,
    pub keep_contact_tolerance: f32,
    pub start: [f32; 4],
    pub extra_up: f32,
    pub extra_down: f32,
    pub keep_distance: f32,
    pub contact_angle_sensitivity: f32,
    pub user_planes: u32,
    pub max_speed: f32,
    pub strength: f32,
    pub mass: f32,
    pub maximum_slope: f32,
    pub penetration_recovery_speed: f32,
    pub max_cast_iterations: i32,
    pub refresh_manifold: bool,
}

/// Character proxy info: a field-by-field copy in the original's order;
/// the maximum slope is the arccosine of the stored slope angle cosine.
#[allow(clippy::too_many_arguments)]
pub fn character_proxy_info(
    position: [f32; 4],
    velocity: [f32; 4],
    phantom: usize,
    dynamic_friction: f32,
    static_friction: f32,
    keep_contact_tolerance: f32,
    start: [f32; 4],
    extra_up: f32,
    extra_down: f32,
    keep_distance: f32,
    contact_angle_sensitivity: f32,
    user_planes: u32,
    max_speed: f32,
    strength: f32,
    mass: f32,
    slope_angle_cosine: f32,
    penetration_recovery_speed: f32,
    max_cast_iterations: i32,
    refresh_manifold: bool,
) -> CharacterInfo {
    CharacterInfo {
        contact_position: position,
        velocity,
        phantom,
        dynamic_friction,
        static_friction,
        keep_contact_tolerance,
        start,
        extra_up,
        extra_down,
        keep_distance,
        contact_angle_sensitivity,
        user_planes,
        max_speed,
        strength,
        mass,
        maximum_slope: slope_angle_cosine.acos(),
        penetration_recovery_speed,
        max_cast_iterations,
        refresh_manifold,
    }
}

/// Character fields produced by construction.
#[derive(Default)]
pub struct CharacterFields {
    pub f06: u16,
    pub f08: usize,
    pub f0c: usize,
    pub vtbl: usize,
    pub f30: u32,
    pub f74: u32,
    pub f78: u32,
    pub f7c: u32,
    pub f88: u32,
    pub f80: u32,
    pub f84: u32,
    pub f94: u32,
    pub f8c: u32,
    pub f90: u32,
    pub fa0: u32,
    pub f98: u32,
    pub f9c: u32,
}

/// Character construction: the volatile stores land in the original's
/// exact order — the flag 1, the first name/data pair, the vtable, then
/// the SECOND name/data pair overwriting the first, the zeroed fields,
/// the 0x80000000 capacity-style fields at 0x7c, 0x88, 0x94 and 0xa0 in
/// their written positions, and the last two zeroed fields; the inner
/// initializer then runs on the argument.
#[allow(clippy::too_many_arguments)]
pub fn character_construct(
    first_name: usize,
    first_data: usize,
    vtbl: usize,
    second_name: usize,
    second_data: usize,
    arg: usize,
    init: &mut dyn FnMut(usize),
) -> CharacterFields {
    let mut f = CharacterFields::default();
    f.f06 = 1;
    f.f08 = first_name;
    f.f0c = first_data;
    f.vtbl = vtbl;
    f.f08 = second_name;
    f.f0c = second_data;
    f.f30 = 0;
    f.f74 = 0;
    f.f78 = 0;
    f.f7c = 0x8000_0000;
    f.f88 = 0x8000_0000;
    f.f80 = 0;
    f.f84 = 0;
    f.f94 = 0x8000_0000;
    f.f8c = 0;
    f.f90 = 0;
    f.fa0 = 0x8000_0000;
    f.f98 = 0;
    f.f9c = 0;
    init(arg);
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_shared_island() {
        let mut marks = Vec::new();
        let mut registered = 0usize;
        world_agent_register(
            7,
            7,
            1,
            2,
            &mut |a, _| a,
            &mut |i| marks.push(i),
            &mut |i| registered = i,
            &mut || {},
        );
        assert_eq!(marks, vec![7]);
        assert_eq!(registered, 7);
    }

    #[test]
    fn simplex_reduce_opposite_signs() {
        let mut a = [[0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]];
        let mut b = a;
        let mut count = 2;
        let mut out = [0.0; 4];
        gsk_simplex_reduce(&mut a, &mut b, &mut count, 1, &[0.5, 1.0, 0.0, 0.0], &mut out);
        assert_eq!(count, 2);
        assert!((out[1] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn toi_alloc_constants() {
        let mut n = 0;
        let (ok, r) = toi_resources_allocate(true, 5, &mut n, &mut |_| 0x100);
        assert!(ok);
        assert_eq!(n, 5);
        assert_eq!((r.third, r.steps, r.first), (1000, 4, 3));
    }

    #[test]
    fn grid_mode_byte() {
        let mut cell = GridCell::default();
        grid_cell_setup(
            0,
            0,
            1.0,
            &[0.0; 3],
            &[0.0; 6],
            &[0; 5],
            0xd,
            &mut |v| v as i32,
            &mut |_| {},
            &mut cell,
        );
        assert_eq!(cell.m34, -1);
    }
}
