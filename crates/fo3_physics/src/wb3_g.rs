//! WB3 physics bundle, part G: mesh welding utilities, jacobian atom
//! builders, contact info collection, end-of-step notification, batch
//! merging, contact managers, parametric curves, ragdoll limits, powered
//! chain data, and the generic constraint atoms.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters. Normalization uses the exact reciprocal, with the
//! original's hardware approximation plus Newton refinement noted where it
//! appears elsewhere in this wave.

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

fn sub3(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3]]
}

fn cross3(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

fn neg3(a: &[f32; 4]) -> [f32; 4] {
    [-a[0], -a[1], -a[2], a[3]]
}

fn normalize3(v: &[f32; 4]) -> [f32; 4] {
    let inv = 1.0 / dot3(v, v).sqrt();
    [v[0] * inv, v[1] * inv, v[2] * inv, v[3]]
}

fn interpolate4(a: &[f32; 4], b: &[f32; 4], f: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * f,
        a[1] + (b[1] - a[1]) * f,
        a[2] + (b[2] - a[2]) * f,
        a[3] + (b[3] - a[3]) * f,
    ]
}

fn read_i32(bytes: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

fn read_f32(bytes: &[u8], off: usize) -> f32 {
    f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap())
}

fn write_f32(bytes: &mut [u8], off: usize, v: f32) {
    bytes[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// Weld vector merge: the three source vectors are rotated into the
/// output by the start index; each candidate is tested against the
/// first two outputs only — a zero distance (in the shuffle-sum order
/// z + (y + x)) records the candidate's index into that slot of the
/// result array and skips the append; otherwise the candidate is
/// appended and the count grows.
pub fn weld_merge_vectors(
    a_vectors: &[[f32; 4]; 3],
    b: &[[f32; 4]; 3],
    start_index: i32,
    out: &mut Vec<[f32; 4]>,
    result: &mut [i32; 2],
) -> i32 {
    out.clear();
    out.push(a_vectors[(start_index % 3) as usize]);
    out.push(a_vectors[((start_index + 1) % 3) as usize]);
    out.push(a_vectors[((start_index + 2) % 3) as usize]);
    let mut count = 3;
    for i in 0..3 {
        let current = b[i];
        let mut matched = false;
        for j in 0..2 {
            let d = sub4(&out[j], &current);
            let p = mul4(&d, &d);
            let distance = p[2] + (p[1] + p[0]);
            if distance == 0.0 {
                result[j] = i as i32;
                matched = true;
                break;
            }
        }
        if !matched {
            count += 1;
            out.push(current);
        }
    }
    count
}

/// Triangle welding planes: plane 0 is the triangle normal, plane 1 its
/// negation, and planes 2-4 are the normalized edge-by-normal crosses;
/// every plane's w is (-radius) minus its dot with the corresponding
/// vertex (v0 for planes 0-2, v1 for plane 3, v2 for plane 4).
pub fn generate_triangle_planes(
    vertices: &[[f32; 4]; 3],
    radius: f32,
    tri_normal: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4]) -> [f32; 4],
    planes: &mut [[f32; 4]; 5],
) {
    let normal = tri_normal(&vertices[0], &vertices[1], &vertices[2]);
    let d = -radius;
    let e0 = sub4(&vertices[1], &vertices[0]);
    let e1 = sub4(&vertices[2], &vertices[1]);
    let e2 = sub4(&vertices[0], &vertices[2]);
    planes[0] = normal;
    planes[0][3] = d - dot3(&planes[0], &vertices[0]);
    planes[1] = neg3(&normal);
    planes[1][3] = d - dot3(&planes[1], &vertices[0]);
    planes[2] = normalize3(&cross3(&e0, &normal));
    planes[2][3] = d - dot3(&planes[2], &vertices[0]);
    planes[3] = normalize3(&cross3(&e1, &normal));
    planes[3][3] = d - dot3(&planes[3], &vertices[1]);
    planes[4] = normalize3(&cross3(&e2, &normal));
    planes[4][3] = d - dot3(&planes[4], &vertices[2]);
}

/// Copy from source: the first fifteen words are staged through the
/// temporary, the sixteenth word is held aside and stored into the
/// temporary only after the third vector member has been read from it,
/// and the trailing field follows. Returned as the assembled sixteen
/// words plus the trailing field; the staging order is value-identical.
pub fn copy_from_source(words: &[u32; 16], tail: u32) -> ([u32; 16], u32) {
    let mut tmp = [0u32; 16];
    tmp[..15].copy_from_slice(&words[..15]);
    let last_word = words[15];
    tmp[15] = last_word;
    (tmp, tail)
}

/// One animation track key.
#[derive(Clone, Copy, Default)]
pub struct TrackKey {
    pub b: f32,
    pub t: f32,
    pub a: f32,
}

/// Track minimum span: an empty track returns the caller's stored value.
/// The keys are sorted (the original sorts in place; the port sorts a
/// copy), grouped into runs whose start key does not z-differ from the
/// run start; each run becomes a span with t = 0 and a = the clamped sum
/// of (a - t) over the run. The result is the smallest span b among
/// spans with a - t >= the threshold, or 0 when none qualify; the
/// running minimum starts at pi.
pub fn track_min_span(
    keys: &[TrackKey],
    empty_value: f32,
    threshold: f32,
    sort_keys: &mut dyn FnMut(&mut Vec<TrackKey>),
    z_differing: &mut dyn FnMut(&TrackKey, &TrackKey) -> bool,
) -> f32 {
    if keys.is_empty() {
        return empty_value;
    }
    let mut sorted: Vec<TrackKey> = keys.to_vec();
    sort_keys(&mut sorted);
    let count = sorted.len() as i32;
    let mut spans: Vec<TrackKey> = Vec::new();
    let mut start = 0i32;
    for i in 1..=count {
        if i < count && !z_differing(&sorted[start as usize], &sorted[i as usize]) {
            continue;
        }
        let n = i - start;
        let mut sum = 0.0f32;
        for k in 0..n {
            let key = &sorted[(start + k) as usize];
            sum += key.a - key.t;
        }
        spans.push(TrackKey {
            b: sorted[start as usize].b,
            t: 0.0,
            a: sum.clamp(0.0, 1.0),
        });
        start = i;
    }
    let mut min_len = std::f32::consts::PI;
    let mut found = false;
    for p in &spans {
        if !(p.a - p.t < threshold) {
            let len = p.b;
            if !(min_len < len) {
                min_len = len;
            }
            found = true;
        }
    }
    if found {
        min_len
    } else {
        0.0
    }
}

/// One jacobian output record.
#[derive(Clone, Copy, Default)]
pub struct JacobianRec {
    pub f00: f32,
    pub b04: u8,
    pub type00: u8,
}

/// Jacobian atom builder, contact form: when the flag is set and the
/// strength is positive, the call record (argument vector, table vector
/// selected by the flag index, strength, other body's field) is built
/// and dispatched. Otherwise a record is emitted at the cursor: its
/// float accumulates the global increment in double precision, the flag
/// byte is 1 and the type byte is 3.
#[allow(clippy::too_many_arguments)]
pub fn build_jacobian_atom(
    records: &mut [JacobianRec],
    cursor: &mut usize,
    table: &[[f32; 4]],
    flag2: u8,
    f4: f32,
    flag3: usize,
    other_d: f32,
    arg_vec: &[f32; 4],
    increment: f64,
    call: &mut dyn FnMut(&[f32; 4], &[f32; 4], f32, f32),
) {
    if flag2 != 0 {
        if f4 > 0.0 {
            call(arg_vec, &table[flag3], f4, other_d);
            return;
        }
    }
    let i = *cursor;
    let v = records[i].f00 as f64;
    records[i].b04 = 1;
    records[i].f00 = (v + increment) as f32;
    records[i].type00 = 3;
    *cursor = i + 1;
}

/// Settings for the contact jacobian builder.
#[derive(Clone, Copy)]
pub struct JacobianContactS {
    pub flag: bool,
    pub off_a: usize,
    pub off_b: usize,
    pub value: f32,
    pub handler: usize,
    pub table_index: usize,
}

/// Jacobian atom builder, handler form: with the flag set and a handler
/// present, the stored float at the second offset is primed to the
/// setting when the byte at the first offset is clear; the jacobian is
/// computed, the info record (pair from the block head, c = setting -
/// stored, d = stored - (body - table[3]) . table[index]) goes to the
/// handler and its output is emitted; afterwards the stored float and
/// byte are forced to the setting and 1 whenever they differ or the byte
/// was clear. Without flag or handler, the plain record is emitted at
/// the command cursor.
#[allow(clippy::too_many_arguments)]
pub fn build_jacobian_contact(
    block: &mut [u8],
    s: &JacobianContactS,
    table_vec: &[f32; 4],
    body_vec: &[f32; 4],
    table3: &[f32; 4],
    cmds: &mut [JacobianRec],
    cmd_cursor: &mut usize,
    increment: f64,
    compute_jacobian: &mut dyn FnMut(&[f32; 4], &[f32; 4]),
    handler_call: &mut dyn FnMut(usize, [f32; 2], f32, f32) -> [f32; 4],
    emit: &mut dyn FnMut(&[f32; 4]),
) {
    if s.flag && s.handler != 0 {
        let mut b = read_f32(block, s.off_b);
        if block[s.off_a] == 0 {
            b = s.value;
            write_f32(block, s.off_b, b);
        }
        compute_jacobian(table_vec, body_vec);
        let d = sub3(body_vec, table3);
        let info_c = s.value - b;
        let info_d = b - dot3(&d, table_vec);
        let pair = [read_f32(block, 0), read_f32(block, 4)];
        let out = handler_call(s.handler, pair, info_c, info_d);
        emit(&out);
        if b != s.value || block[s.off_a] == 0 {
            write_f32(block, s.off_b, s.value);
            block[s.off_a] = 1;
        }
        return;
    }
    let i = *cmd_cursor;
    let v = cmds[i].f00 as f64;
    cmds[i].b04 = 1;
    cmds[i].f00 = (v + increment) as f32;
    cmds[i].type00 = 3;
    *cmd_cursor = i + 1;
}

/// One node of the contact info chain.
#[derive(Clone, Copy)]
pub struct ContactNode {
    pub kind: i32,
    pub next: usize,
    pub value: u16,
    pub payload: usize,
}

/// Contact info collection: the counter drops by 0x10 and the source
/// buffer is copied; the chain from self is walked while kinds are at
/// least 0x17 and the terminal node's payload is initialized; the walk
/// restarts from self's next node — kind 0x16 takes the flagged handler
/// (the flag union's int value reads 1 in its low byte), anything else
/// the value handler with self's stored value.
#[allow(clippy::too_many_arguments)]
pub fn contact_info_collect(
    nodes: &[ContactNode],
    self_idx: usize,
    counter: &mut i32,
    source: &[u8],
    init_walk: &mut dyn FnMut(usize),
    handler_a: &mut dyn FnMut(usize, &[u8], i32, &mut i32),
    handler_b: &mut dyn FnMut(usize, u16, &[u8], &mut i32),
) {
    *counter -= 0x10;
    let buffer: Vec<u8> = source.to_vec();
    let mut node = nodes[self_idx].next;
    while nodes[node].kind >= 0x17 {
        node = nodes[node].next;
    }
    init_walk(nodes[node].payload);
    node = nodes[self_idx].next;
    let value = nodes[self_idx].value;
    if nodes[node].kind == 0x16 {
        handler_a(node, &buffer, 1, counter);
    } else {
        handler_b(node, value, &buffer, counter);
    }
}

/// End-of-step notification: points are visited from the last to the
/// first; a point notifies when its properties flag bit 0 is set or the
/// resource flag holds. The notify record (folded into the seam) carries
/// the point index, whether it is the last point, and whether it is the
/// first.
pub fn end_of_step_notify(
    count: i32,
    point_flags: &[u32],
    resource_flag: bool,
    notify: &mut dyn FnMut(i32, bool, bool),
) {
    for i in (0..count).rev() {
        let flags = point_flags[i as usize];
        if (flags & 1) != 0 || resource_flag {
            notify(i, i == count - 1, i == 0);
        }
    }
}

/// Batch merge: only when the destination is non-empty — each incoming
/// item found in the destination removes that destination entry, and the
/// rest are staged; the staged list (whose resized length works out to
/// exactly the staged count) swaps storage with the incoming batch,
/// which therefore ends holding the non-matching items in order.
pub fn batch_merge<T: Copy>(
    destination: &mut Vec<T>,
    incoming: &mut Vec<T>,
    find: &dyn Fn(&[T], &T) -> i32,
) {
    let initial_count = destination.len() as i32;
    let source_count = incoming.len() as i32;
    if initial_count != 0 {
        let mut temporary: Vec<T> = Vec::new();
        for i in 0..source_count {
            let item = incoming[i as usize];
            let match_index = find(destination, &item);
            if match_index == -1 {
                temporary.push(item);
            } else {
                destination.remove(match_index as usize);
            }
        }
        std::mem::swap(incoming, &mut temporary);
        temporary.clear();
    }
}

/// Out-state flags for the collision report.
#[derive(Default)]
pub struct ReportOut {
    pub c: bool,
    pub e: bool,
    pub d: bool,
    pub f: bool,
}

/// Collision owner report: the out state starts (false, false, false,
/// true); the collision point is constructed and processed; each body
/// whose flag word is nonzero is notified; when the point status is 1
/// the apply step runs and the status returns, otherwise the body's
/// field receives the point value and the status returns.
#[allow(clippy::too_many_arguments)]
pub fn collision_owner_report(
    out_state: &mut ReportOut,
    body_a_flag: bool,
    body_b_flag: bool,
    point_status: i32,
    point_value: i32,
    process: &mut dyn FnMut(),
    notify_a: &mut dyn FnMut(),
    notify_b: &mut dyn FnMut(),
    apply: &mut dyn FnMut(),
    body_out: &mut i32,
) -> i32 {
    out_state.c = false;
    out_state.e = false;
    out_state.d = false;
    out_state.f = true;
    process();
    if body_a_flag {
        notify_a();
    }
    if body_b_flag {
        notify_b();
    }
    if 1 == point_status {
        apply();
        return point_status;
    }
    *body_out = point_value;
    point_status
}

/// Contact point removed: the removal event fires on the world, each
/// entity with listeners is notified in A-then-B order, and when the
/// data removal fails the constraint joins the critical locked island.
pub fn contact_point_removed(
    cp_id: u16,
    entity_a_listeners: i32,
    entity_b_listeners: i32,
    data_remove: &mut dyn FnMut(u16) -> bool,
    fire_event: &mut dyn FnMut(),
    notify_a: &mut dyn FnMut(),
    notify_b: &mut dyn FnMut(),
    add_critical: &mut dyn FnMut(),
) {
    fire_event();
    if entity_a_listeners != 0 {
        notify_a();
    }
    if entity_b_listeners != 0 {
        notify_b();
    }
    if !data_remove(cp_id) {
        add_critical();
    }
}

/// Contact properties setup: the slip angle is the square root of the
/// two bodies' product (B times A), the elasticity byte the scaled
/// square root of their product converted to int, and the flags clear.
/// When either chain count is nonzero, the first/second bodies are
/// chosen by whether A's root owner is body A; the counts clamp to the
/// maximum (A first, B to the remainder) and the shape key chains fill
/// the contact data in order. Returns whether the owner is body A.
#[allow(clippy::too_many_arguments)]
pub fn contact_props_setup(
    slip_a: f32,
    slip_b: f32,
    elas_a: f32,
    elas_b: f32,
    scale: f32,
    num_a: i32,
    num_b: i32,
    max_num: i32,
    root_owner_is_a: bool,
    chain_a: &[i32],
    chain_b: &[i32],
    float_to_int: &mut dyn FnMut(f32) -> i32,
    slip_angle: &mut f32,
    elasticity_out: &mut u8,
    flags: &mut u16,
    contact_data: &mut [i32],
) -> bool {
    *slip_angle = (slip_b * slip_a).sqrt();
    let elasticity = (elas_b * elas_a).sqrt();
    *elasticity_out = float_to_int(elasticity * scale) as u8;
    *flags = 0;
    let mut na = num_a;
    let mut nb = num_b;
    let mut owner_is_a = root_owner_is_a;
    if na + nb != 0 {
        let first_is_a = root_owner_is_a;
        if !root_owner_is_a {
            owner_is_a = false;
        }
        if na >= max_num {
            na = max_num;
        }
        let rem = max_num - na;
        if nb >= rem {
            nb = rem;
        }
        let (first_chain, second_chain) = if first_is_a {
            (chain_a, chain_b)
        } else {
            (chain_b, chain_a)
        };
        for i in 0..na {
            if (i as usize) >= first_chain.len() {
                break;
            }
            contact_data[i as usize] = first_chain[i as usize];
        }
        for i in 0..nb {
            if (i as usize) >= second_chain.len() {
                break;
            }
            contact_data[(na + i) as usize] = second_chain[i as usize];
        }
    }
    owner_is_a
}

/// Linear curve tangent: the segment indices clamp at both ends; the
/// tangent is the normalized segment direction; when the distance to the
/// segment start is within the smoothing range and a previous segment
/// exists, the tangent blends halfway-weighted toward the previous
/// direction and renormalizes; the same applies at the end with the next
/// segment. Blending is a + (b - a) * f with f = (smooth - dist) * 0.5 /
/// smooth.
pub fn linear_curve_tangent(
    points: &[[f32; 4]],
    t: f32,
    smoothing: f32,
    index_of: &mut dyn FnMut(f32) -> i32,
    tangent_out: &mut [f32; 4],
) {
    let smooth = smoothing;
    let inv_smooth = 1.0 / smooth;
    let mut ia = index_of(t);
    let mut ib = ia + 1;
    if ib >= points.len() as i32 {
        ib = points.len() as i32 - 1;
        ia = ib - 1;
    } else if ia < 0 {
        ia = 0;
        ib = 1;
    }
    let mut tangent = normalize3(&sub4(&points[ib as usize], &points[ia as usize]));
    let mut dist = t - ia as f32;
    if dist < smooth && ia > 0 {
        ia -= 1;
        ib -= 1;
        let prev = normalize3(&sub4(&points[ib as usize], &points[ia as usize]));
        let f = (smooth - dist) * 0.5 * inv_smooth;
        tangent = normalize3(&interpolate4(&tangent, &prev, f));
    }
    dist = ib as f32 - t;
    if dist < smooth && ib < points.len() as i32 - 1 {
        let next = normalize3(&sub4(
            &points[(ib + 1) as usize],
            &points[(ia + 1) as usize],
        ));
        let f = (smooth - dist) * 0.5 * inv_smooth;
        tangent = normalize3(&interpolate4(&tangent, &next, f));
    }
    *tangent_out = tangent;
}

/// Copy points into the output array: the usual capacity protocol
/// (mask 0x3fffffff, deallocate when not local, capacity becomes the
/// granted byte size divided by 16), then the vectors copy across.
pub fn copy_points(
    dest_count: &mut i32,
    dest_cap_state: &mut i32,
    dest: &mut Vec<[f32; 4]>,
    source: &[[f32; 4]],
    deallocate: &mut dyn FnMut(usize),
    allocate: &mut dyn FnMut(i32) -> Vec<[f32; 4]>,
) {
    let cap = *dest_cap_state & 0x3fff_ffff;
    if cap < source.len() as i32 {
        if *dest_cap_state & i32::MIN == 0 {
            deallocate(cap as usize * 16);
        }
        let req_bytes = source.len() as i32 * 16;
        *dest = allocate(req_bytes);
        *dest_cap_state = req_bytes / 16;
    }
    *dest_count = source.len() as i32;
    dest[..source.len()].copy_from_slice(source);
}

/// Point-to-path setup: the new solver is referenced, the old released
/// and replaced; the frame copies from the fifth argument; the combined
/// transform and the transformed vector lead to the solver's time, point
/// and tangent; the basis is (point, tangent, tangent-by-point cross,
/// vector); the second combination and the inverse combination produce
/// the stored result. All object operations are seams in call order.
#[allow(clippy::too_many_arguments)]
pub fn point_to_path_setup(
    a1: usize,
    a2: usize,
    a3: usize,
    a4: usize,
    a5: &[[f32; 4]; 4],
    old_solver: usize,
    release: &mut dyn FnMut(usize),
    add_ref: &mut dyn FnMut(usize),
    copy_mat: &mut dyn FnMut(&[[f32; 4]; 4]),
    combine: &mut dyn FnMut(usize, &[[f32; 4]; 4]) -> [[f32; 4]; 4],
    combine_mat: &mut dyn FnMut(&[[f32; 4]; 4], &[[f32; 4]; 4]) -> [[f32; 4]; 4],
    transform_vec: &mut dyn FnMut(&[[f32; 4]; 4], usize) -> [f32; 4],
    time_at: &mut dyn FnMut(f32, &[f32; 4]) -> f32,
    point_at: &mut dyn FnMut(f32) -> [f32; 4],
    tangent_at: &mut dyn FnMut(f32) -> [f32; 4],
    invert_combine: &mut dyn FnMut(usize, &[[f32; 4]; 4]) -> [[f32; 4]; 4],
    store: &mut dyn FnMut(&[[f32; 4]; 4]),
) {
    if a4 != 0 {
        add_ref(a4);
    }
    if old_solver != 0 {
        release(old_solver);
    }
    copy_mat(a5);
    let xform = combine(a2, a5);
    let v1 = transform_vec(&xform, a3);
    let f_time = time_at(0.0, &v1);
    let hi = point_at(f_time);
    let lo = tangent_at(f_time);
    let mut basis = [[0.0; 4]; 4];
    basis[1] = lo;
    basis[0] = hi;
    basis[2] = cross3(&lo, &hi);
    basis[3] = v1;
    let tmp = combine_mat(a5, &basis);
    let xform2 = combine(a2, &tmp);
    let res = invert_combine(a1, &xform2);
    store(&res);
}

/// Ragdoll limit fields.
#[derive(Clone, Copy, Default)]
pub struct RagdollLimits {
    pub cone_min: f32,
    pub cone_max: f32,
    pub plane_min: f32,
    pub plane_max: f32,
    pub twist_min: f32,
    pub twist_max: f32,
}

/// Ragdoll data validity: the short-circuit chain — both rotations
/// orthonormal at 0.001, cone minimum exactly -100, cone maximum in
/// [0, pi) (compared in double precision, as written), and each limit
/// pair ordered.
pub fn ragdoll_data_valid(
    l: &RagdollLimits,
    is_orthonormal: &mut dyn FnMut(usize, f32) -> bool,
) -> bool {
    let mut valid = true;
    valid = valid && is_orthonormal(0, 0.001);
    valid = valid && is_orthonormal(1, 0.001);
    valid = valid && l.cone_min == -100.0;
    valid = valid && l.cone_max >= 0.0;
    valid = valid && (l.cone_max as f64) < 3.1415927410125732;
    valid = valid && l.plane_min <= l.plane_max;
    valid = valid && l.twist_min <= l.twist_max;
    valid
}

/// One powered chain constraint info.
#[derive(Clone)]
pub struct ConstraintInfo {
    pub frame_a: [f32; 4],
    pub frame_b: [f32; 4],
    pub frame_c: [f32; 4],
    pub motor_a: usize,
    pub motor_b: usize,
    pub motor_c: usize,
    pub enabled: bool,
    pub frame_d: [f32; 4],
}

/// Powered chain add info: the array grows when full; the new entry
/// takes the three frames, the three motors (each referenced as stored),
/// enabled = false, and the global frame (passed in).
#[allow(clippy::too_many_arguments)]
pub fn powered_chain_add_info(
    infos: &mut Vec<ConstraintInfo>,
    capacity_state: i32,
    frame_a: &[f32; 4],
    frame_b: &[f32; 4],
    frame_c: &[f32; 4],
    motor_a: usize,
    motor_b: usize,
    motor_c: usize,
    frame_d_init: &[f32; 4],
    resize: &mut dyn FnMut(),
    add_ref: &mut dyn FnMut(usize),
) {
    if infos.len() as i32 == (capacity_state & 0x3fff_ffff) {
        resize();
    }
    let info = ConstraintInfo {
        frame_a: *frame_a,
        frame_b: *frame_b,
        frame_c: *frame_c,
        motor_a,
        motor_b,
        motor_c,
        enabled: false,
        frame_d: *frame_d_init,
    };
    add_ref(motor_a);
    add_ref(motor_b);
    add_ref(motor_c);
    infos.push(info);
}

/// Quaternion-style wide multiply: the shuffle products difference,
/// plus a.w * b, minus b.w * a, doubled; when the summed product's first
/// lane sign bit is set, the result is XOR'd with the global sign mask
/// (passed in). Shuffle index sets are [1,2,0,3], [2,0,1,3], [2,3,0,1]
/// and [1,0,3,2] as written.
pub fn quat_multiply_wide(b: &[f32; 4], a: &[f32; 4], sign_mask: &[f32; 4]) -> [f32; 4] {
    let sh = |v: &[f32; 4], idx: [usize; 4]| [v[idx[0]], v[idx[1]], v[idx[2]], v[idx[3]]];
    let c0 = mul4(&sh(b, [1, 2, 0, 3]), &sh(a, [2, 0, 1, 3]));
    let c1 = mul4(&sh(b, [2, 0, 1, 3]), &sh(a, [1, 2, 0, 3]));
    let mut r = sub4(&c0, &c1);
    r = add4(&r, &mul4(&[a[3]; 4], b));
    r = sub4(&r, &mul4(&[b[3]; 4], a));
    r = add4(&r, &r);
    let p = mul4(a, b);
    let q = add4(&sh(&p, [2, 3, 0, 1]), &p);
    let w = add4(&sh(&q, [1, 0, 3, 2]), &q);
    if w[0].is_sign_negative() {
        for k in 0..4 {
            r[k] = f32::from_bits(r[k].to_bits() ^ sign_mask[k].to_bits());
        }
    }
    r
}

/// Ragdoll limits validity, byte form: the same chain as the data
/// validity check but stored step by step into the output byte, with the
/// tolerance and both cone constants read from globals (passed in). The
/// orthonormality probes write their result through the output byte's
/// own storage in the original; the second probe runs only when the
/// first passed, per the short-circuit form.
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_limits_valid(
    l: &RagdollLimits,
    tolerance: f32,
    cone_min_const: f32,
    cone_max_const: f64,
    is_orthonormal: &mut dyn FnMut(usize, f32) -> bool,
    out: &mut u8,
) {
    *out = 1;
    let p0 = is_orthonormal(0, tolerance);
    *out = p0 as u8;
    *out = ((*out != 0) && is_orthonormal(1, tolerance)) as u8;
    *out = ((*out != 0) && l.cone_min == cone_min_const) as u8;
    *out = ((*out != 0) && l.cone_max >= 0.0) as u8;
    *out = ((*out != 0) && (l.cone_max as f64) < cone_max_const) as u8;
    *out = ((*out != 0) && l.plane_min <= l.plane_max) as u8;
    *out = ((*out != 0) && l.twist_min <= l.twist_max) as u8;
}

/// Geometry writer arc segment: commands 0x13, a1, a2 are appended; the
/// vertex (sin a3, sin a4, 0, 0) is appended (growing when the array is
/// at capacity); the buffer counters advance by 1, 0x30 and 1; the
/// vertex count from before the append returns.
#[allow(clippy::too_many_arguments)]
pub fn geom_write_arc(
    cmds: &mut Vec<i32>,
    verts: &mut Vec<[f32; 4]>,
    vertex_count_bytes: &mut i32,
    ui_vertex_count: &mut u32,
    num_prims: &mut i32,
    a1: u8,
    a2: u8,
    a3: f32,
    a4: f32,
    capacity_state: i32,
    grow: &mut dyn FnMut(),
) -> i32 {
    cmds.push(0x13);
    cmds.push(a1 as i32);
    cmds.push(a2 as i32);
    let vx = a3.sin();
    let vy = a4.sin();
    let vertex_capacity = capacity_state & 0x3fff_ffff;
    let old_count = verts.len() as i32;
    if old_count == vertex_capacity {
        grow();
    }
    verts.push([vx, vy, 0.0, 0.0]);
    *ui_vertex_count += 1;
    *vertex_count_bytes += 0x30;
    *num_prims += 1;
    old_count
}

/// Generic constraint atom, first form: the schema cursor advances four
/// bytes per index read (two indices); the jacobian builder runs over
/// the state vectors at index + 5 and index + 8 for both bodies with
/// scale 0.5; f0 and f1 come from the data floats at the old cursor and
/// its +1 (the cursor advances by 4 between the reads); the apply step
/// runs and the jacobian count increments.
#[allow(clippy::too_many_arguments)]
pub fn generic_constraint_atom_a(
    schema: &[u8],
    schema_pos: &mut usize,
    data: &[f32],
    data_pos: &mut usize,
    state_vecs: &[[f32; 4]],
    num_jacobians: &mut i32,
    build: &mut dyn FnMut(&[f32; 4], &[f32; 4], &[f32; 4], &[f32; 4]) -> ([f32; 4], [f32; 4]),
    apply: &mut dyn FnMut(f32, &[f32; 4], &[f32; 4], f32, f32),
) {
    *schema_pos += 4;
    let index_a = read_i32(schema, *schema_pos);
    *schema_pos += 4;
    let index_b = read_i32(schema, *schema_pos);
    let (jac, out) = build(
        &state_vecs[(index_a + 5) as usize],
        &state_vecs[(index_a + 8) as usize],
        &state_vecs[(index_b + 5) as usize],
        &state_vecs[(index_b + 8) as usize],
    );
    let f0 = data[*data_pos];
    *data_pos += 4;
    let f1 = data[*data_pos - 3];
    apply(0.5, &jac, &out, f0, f1);
    *num_jacobians += 1;
}

/// Generic constraint atom, motor form: the command cursor advances and
/// reads the axis index; the data vector at the cursor (advancing by
/// one) supplies the motor index in its x lane; the axis is the shape
/// vector at axis index + 2 and the delta the difference of vectors 0
/// and 1; with a motor present, the input is prepared (last impulse from
/// the step info at the solver result index, right-hand side 0, delta
/// position -dot), the motor runs and its output is stored; the solver
/// result index increments either way.
#[allow(clippy::too_many_arguments)]
pub fn generic_constraint_atom_b(
    commands: &[i32],
    cmd_pos: &mut usize,
    data: &[[f32; 4]],
    data_pos: &mut usize,
    motors: &[usize],
    shape_vecs: &[[f32; 4]],
    solver_result_index: &mut usize,
    last_impulses: &[f32],
    prepare: &mut dyn FnMut(&[f32; 4], &[f32; 4]),
    run_motor: &mut dyn FnMut(usize, f32, f32, f32) -> [i32; 6],
    store_output: &mut dyn FnMut(&[i32; 6]),
) {
    *cmd_pos += 1;
    let axis_idx = commands[*cmd_pos];
    let current = data[*data_pos];
    *data_pos += 1;
    let motor_idx = current[0] as i32;
    let motor = motors[motor_idx as usize];
    let axis_index = (axis_idx + 2) as usize;
    let axis = shape_vecs[axis_index];
    let delta = sub3(&shape_vecs[0], &shape_vecs[1]);
    let dot = delta[0] * axis[0] + delta[1] * axis[1] + delta[2] * axis[2];
    if motor != 0 {
        prepare(&axis, &shape_vecs[1]);
        let last = last_impulses[*solver_result_index];
        let output = run_motor(motor, last, 0.0, -dot);
        store_output(&output);
    }
    *solver_result_index += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weld_appends_new() {
        let a = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        let b = [[1.0, 0.0, 0.0, 0.0], [5.0, 5.0, 5.0, 0.0], [0.0, 1.0, 0.0, 0.0]];
        let mut out = Vec::new();
        let mut result = [-1i32; 2];
        let count = weld_merge_vectors(&a, &b, 0, &mut out, &mut result);
        assert_eq!(count, 4);
        assert_eq!(result, [0, 2]);
        assert_eq!(out.len(), 4);
    }

    #[test]
    fn batch_merge_swaps() {
        let mut dest = vec![1i32, 2, 3];
        let mut inc = vec![2i32, 9];
        batch_merge(&mut dest, &mut inc, &|d, x| {
            d.iter().position(|y| y == x).map(|p| p as i32).unwrap_or(-1)
        });
        assert_eq!(dest, vec![1, 3]);
        assert_eq!(inc, vec![9]);
    }

    #[test]
    fn ragdoll_valid_chain() {
        let l = RagdollLimits {
            cone_min: -100.0,
            cone_max: 1.0,
            plane_min: -1.0,
            plane_max: 1.0,
            twist_min: -1.0,
            twist_max: 1.0,
        };
        assert!(ragdoll_data_valid(&l, &mut |_, _| true));
        assert!(!ragdoll_data_valid(&l, &mut |i, _| i != 1));
    }
}
