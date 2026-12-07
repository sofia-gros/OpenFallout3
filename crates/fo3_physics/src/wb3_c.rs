//! WB3 physics bundle, part C: speedtree capsule creation, animation
//! annotation queries, wavelet compression helpers, ragdoll instance and
//! pose handling, matrix bridges, float conversion bit tricks, inverse
//! vector transform, emitter registration, bound values, class member
//! resolution, mopp stream loading, and AABB tree housekeeping.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters.

fn add4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn sub4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn mul4(a: &[f32; 4], b: &[f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

/// Capsule description parameters assembled by the treemodel helper.
#[derive(Clone, Copy, Default)]
pub struct CapsuleParams {
    pub endpoint0: [f32; 4],
    pub endpoint1: [f32; 4],
    pub flags: u32,
    pub radius: f32,
}

/// Collision block handed to the node constructor.
#[derive(Clone, Copy, Default)]
pub struct CollisionBlock {
    pub value_b0: f32,
    pub value_bc: f32,
    pub motion: i32,
    pub filter00: u32,
    pub filter20: u32,
    pub shape04: usize,
    pub shape24: usize,
}

/// Build a capsule node: the length is clamped to at least twice the
/// radius plus one (the arithmetic promotes through double exactly as the
/// original), the radius and the first endpoint's z are scaled by the
/// global unit factor (passed in as a double), the description is created
/// with material 9, and the fixed collision block produces the node.
pub fn treemodel_capsule_node(
    a: f32,
    b: f32,
    unit_factor: f64,
    create_desc: &mut dyn FnMut(&CapsuleParams) -> Option<(usize, usize)>,
    set_material: &mut dyn FnMut(usize, i32),
    create_node: &mut dyn FnMut(&CollisionBlock) -> usize,
) -> usize {
    let mut params = CapsuleParams::default();
    params.endpoint0[3] = 0.0;
    params.endpoint1[3] = 0.0;
    params.flags = 0;
    let mut a = a;
    if a <= b * 2.0 {
        a = ((b * 2.0) as f64 + 1.0) as f32;
    }
    params.radius = (b as f64 * unit_factor) as f32;
    params.endpoint0[0] = 0.0;
    params.endpoint0[1] = 0.0;
    let delta = a - b;
    params.endpoint0[2] = (delta as f64 * unit_factor) as f32;
    params.endpoint1[0] = 0.0;
    params.endpoint1[1] = 0.0;
    params.endpoint1[2] = params.radius;
    match create_desc(&params) {
        Some((desc, shape)) => {
            set_material(desc, 9);
            let block = CollisionBlock {
                value_b0: 0.0,
                value_bc: 0.6,
                motion: 7,
                filter00: 0x40009,
                filter20: 0x40009,
                shape04: shape,
                shape24: shape,
            };
            create_node(&block)
        }
        None => 0,
    }
}

/// Treenode receiver call: the node updates first; when a receiver with an
/// object exists, the node's transform is copied, the global lock is taken
/// (its depth raised), the transform is delivered, and the lock is
/// released through the compare-exchange when the depth returns to zero.
#[allow(clippy::too_many_arguments)]
pub fn treenode_receiver_call(
    node: Option<usize>,
    receiver: Option<usize>,
    receiver_object: Option<usize>,
    node_transform: [f32; 16],
    update_node: &mut dyn FnMut(usize),
    lock: &mut dyn FnMut(),
    depth_after_decrement: &mut dyn FnMut() -> i32,
    unlock_cas: &mut dyn FnMut(),
    deliver: &mut dyn FnMut(usize, &[f32; 16]),
) {
    if let Some(n) = node {
        update_node(n);
        if let (Some(r), Some(_obj)) = (receiver, receiver_object) {
            let transform = node_transform;
            lock();
            deliver(r, &transform);
            if depth_after_decrement() == 0 {
                unlock_cas();
            }
        }
    }
}

/// Count annotations whose time falls in [from, from + delta) or before
/// the wrapped end (the negative sentinel when there is no wrap).
pub fn count_annotations_in_range(
    duration: f32,
    tracks: &[&[f32]],
    from: f32,
    delta: f32,
) -> i32 {
    let to = from + delta;
    let wrapped = if to > duration {
        to - duration
    } else {
        -3.40282e38f32
    };
    let mut count = 0i32;
    for track in tracks {
        for time in *track {
            if (*time >= from && *time < to) || *time < wrapped {
                count += 1;
            }
        }
    }
    count
}

/// One collected annotation: track index and the annotation time.
#[derive(Clone, Copy, Default)]
pub struct AnnotationOut {
    pub track_index: u16,
    pub annotation: f32,
}

/// Collect annotations in range into the output array, stopping as soon
/// as the maximum count is reached.
pub fn get_annotations_in_range(
    duration: f32,
    tracks: &[&[f32]],
    start: f32,
    elapsed: f32,
    out: &mut [AnnotationOut],
    max: u32,
) -> u32 {
    if max == 0 {
        return 0;
    }
    let max_dist = start + elapsed;
    let wrapped_end = if max_dist > duration {
        max_dist - duration
    } else {
        -3.40282e38f32
    };
    let mut num = 0u32;
    for (i, track) in tracks.iter().enumerate() {
        for time in *track {
            if (*time >= start && *time < max_dist) || *time < wrapped_end {
                out[num as usize] = AnnotationOut {
                    track_index: i as u16,
                    annotation: *time,
                };
                num += 1;
                if num == max {
                    return num;
                }
            }
        }
    }
    num
}

/// Wavelet maximum block size: for each index, the aligned base offset
/// plus the block's logical size plus 0x70, plus the next block's logical
/// size when a next block exists; the maximum wins.
pub fn wavelet_max_block_size(
    num_indices: u32,
    num_dynamic_dofs: u32,
    get_info: &mut dyn FnMut(u32) -> u32,
) -> i32 {
    let mut max = 0i32;
    let mut i = 0u32;
    let mut last = num_indices;
    if i < last {
        let base_offset = (num_dynamic_dofs + 15) & !15;
        last -= 1;
        loop {
            let logical = get_info(i);
            let mut size = (base_offset + logical + 0x70) as i32;
            if i < last {
                let next = get_info(i + 1);
                size += next as i32;
            }
            if size > max {
                max = size;
            }
            i += 1;
            if i >= num_indices {
                break;
            }
        }
    }
    max
}

/// Wavelet block header data for the all-tracks decode.
pub struct WaveletBlock {
    pub q_header: u32,
    pub block_size: i32,
    pub count: u32,
    pub offsets: Vec<f32>,
    pub scales: Vec<f32>,
    pub bit_widths: Option<Vec<u8>>,
    pub quantized: Vec<u8>,
}

/// Per-track wavelet decode state.
#[derive(Clone, Copy, Default)]
pub struct WaveState {
    pub preserved: u8,
    pub bits: u8,
    pub off: f32,
    pub scale: f32,
    pub quant: i32,
}

/// Decode all wavelet tracks: the scratch reservation size is computed
/// from the initial descriptor; each track refreshes its offset, scale and
/// bit width, computes the quantization level (clamped one below the level
/// count), decodes its block into the scratch and then into the output,
/// and post-processes the track's samples. The original bump-allocates the
/// scratch from a thread router and restores it at the end; the port takes
/// the scratch buffer directly.
#[allow(clippy::too_many_arguments)]
pub fn wavelet_decode_all_tracks(
    blk: &WaveletBlock,
    out: &mut [f32],
    block_byte_size: &mut dyn FnMut(i32, u8, u8) -> i32,
    decode_block: &mut dyn FnMut(&[u8], &mut WaveState, &mut [u8]) -> usize,
    decode_quantized: &mut dyn FnMut(&[u8], &WaveState, &mut [f32]),
    post_process: &mut dyn FnMut(&mut [f32]),
    scratch: &mut [u8],
) {
    let mut ws = WaveState {
        preserved: (blk.q_header & 0xff) as u8,
        bits: (blk.q_header >> 8) as u8,
        off: 0.0,
        scale: 0.0,
        quant: 0,
    };
    let _total_bytes = block_byte_size(blk.block_size, ws.preserved, ws.bits);
    let mut data_off = 0usize;
    let mut out_off = 0usize;
    for i in 0..blk.count as usize {
        ws.off = blk.offsets[i];
        ws.scale = blk.scales[i];
        if let Some(bw) = &blk.bit_widths {
            ws.bits = bw[i];
        } else {
            ws.bits = (blk.q_header >> 8) as u8;
        }
        let track_bytes = block_byte_size(blk.block_size, ws.preserved, ws.bits);
        let bits = ws.bits;
        let lv = 1i32 << bits;
        ws.quant = ((-ws.off * lv as f32) / ws.scale) as u32 as i32;
        if ws.quant == lv {
            ws.quant -= 1;
        }
        let consumed = decode_block(
            &blk.quantized[data_off..],
            &mut ws,
            &mut scratch[..track_bytes as usize],
        );
        data_off += consumed;
        let n = blk.block_size as usize;
        decode_quantized(scratch, &ws, &mut out[out_off..out_off + n]);
        post_process(&mut out[out_off..out_off + n]);
        out_off += n;
    }
}

/// Wavelet dispatch argument block.
#[derive(Clone, Copy, Default)]
pub struct WaveletDispatchArgs {
    pub f00: u32,
    pub f04: u32,
    pub b08: bool,
    pub b09: bool,
    pub f0c: u32,
    pub f10: u32,
    pub f14: u32,
    pub f18: u32,
}

/// Wavelet animation state read by the dispatch.
#[derive(Clone, Copy, Default)]
pub struct WaveletAnimState {
    pub base: u32,
    pub divisor: u32,
    pub b31: bool,
    pub b30: bool,
    pub ui38: u32,
    pub ui3c: u32,
    pub ui40: u32,
    pub ui54: u32,
    pub ui5c: u32,
}

/// Wavelet decode dispatch: between the timer brackets, the argument
/// block is assembled from the animation state (the table word is read at
/// base + ui54 + (index / divisor) * 4 through the read seam) and the
/// decode runs on the target.
#[allow(clippy::too_many_arguments)]
pub fn wavelet_dispatch_args(
    state: &WaveletAnimState,
    index: u32,
    target: u32,
    value: u32,
    read_u32: &mut dyn FnMut(u32) -> u32,
    timer_begin: &mut dyn FnMut(),
    timer_end: &mut dyn FnMut(),
    decode: &mut dyn FnMut(u32, &WaveletDispatchArgs),
) {
    timer_begin();
    let base = state.base;
    let q = index / state.divisor;
    let args = WaveletDispatchArgs {
        f00: value,
        f04: state.divisor,
        b08: state.b31,
        b09: state.b30,
        f0c: state.ui38.wrapping_add(base),
        f10: state.ui3c.wrapping_add(base),
        f14: state.ui40.wrapping_add(base),
        f18: read_u32(base.wrapping_add(state.ui54).wrapping_add(q * 4))
            .wrapping_add(state.ui5c)
            .wrapping_add(base),
    };
    decode(target, &args);
    timer_end();
}

/// Wavelet chunk cache fetch: a locked chunk aborts; a missing chunk is
/// allocated (failure aborts), marked for read and write, decoded outside
/// the lock, then unmarked; an existing chunk is only marked for read.
/// Timer brackets wrap the whole operation and the early exits.
#[allow(clippy::too_many_arguments)]
pub fn wavelet_cache_get_block(
    block_key: &mut dyn FnMut(i32) -> u32,
    dof_count: i32,
    block: i32,
    num_poses: i32,
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    is_locked: &mut dyn FnMut(u32, i32) -> bool,
    retrieve: &mut dyn FnMut(u32, i32) -> usize,
    allocate: &mut dyn FnMut(u32, i32) -> usize,
    mark_for_read: &mut dyn FnMut(u32, i32),
    mark_for_write: &mut dyn FnMut(u32, i32),
    unmark_for_write: &mut dyn FnMut(u32, i32),
    decode_into: &mut dyn FnMut(i32, usize, i32),
    timer: &mut dyn FnMut(&str),
) -> usize {
    timer("TtcacheW");
    let key = block_key(block);
    let size = dof_count * num_poses * 4;
    lock();
    if is_locked(key, size) {
        unlock();
        timer("Et");
        return 0;
    }
    let mut data = retrieve(key, size);
    if data == 0 {
        data = allocate(key, size);
        if data == 0 {
            unlock();
            timer("Et");
            return 0;
        }
        mark_for_read(key, size);
        mark_for_write(key, size);
        unlock();
        decode_into(block, data, num_poses);
        lock();
        unmark_for_write(key, size);
        unlock();
    } else {
        mark_for_read(key, size);
        unlock();
    }
    timer("Et");
    data
}

/// Ragdoll instance construction state.
#[derive(Default)]
pub struct RagdollInstanceState {
    pub ref_count: i16,
    pub vtbl: usize,
    pub bone_map_count: i32,
    pub bone_map_capacity_state: i32,
    pub bone_map: Vec<i32>,
}

/// Ragdoll instance construction: reference count one, the vtable is
/// installed, the owner initialization runs, the bone map grows to the
/// larger of twice its capacity or the bone count when short, and the map
/// is filled with the identity mapping.
pub fn ragdoll_instance_construct(
    state: &mut RagdollInstanceState,
    vtbl: usize,
    bone_count: i32,
    init_owner: &mut dyn FnMut(),
    resize: &mut dyn FnMut(i32),
) {
    state.ref_count = 1;
    state.vtbl = vtbl;
    init_owner();
    let n = bone_count;
    let cap = state.bone_map_capacity_state & 0x3fff_ffff;
    if cap < n {
        let cap2 = 2 * cap;
        resize(if n < cap2 { cap2 } else { n });
    }
    state.bone_map_count = n;
    state.bone_map.clear();
    for i in 0..bone_count {
        state.bone_map.push(i);
    }
}

/// One pose record: six copied fields plus the preset time and argument.
#[derive(Clone, Copy, Default)]
pub struct PoseRecord {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub e: u32,
    pub f: u32,
    pub arg2: i32,
    pub time: f32,
}

/// Pose array state.
#[derive(Default)]
pub struct PoseArray {
    pub data: Vec<PoseRecord>,
    pub count: i32,
    pub capacity_state: i32,
}

/// Append a ragdoll pose: the pose data is built with the preset argument
/// and time, converted with the sub vector, the array grows when full, and
/// the record is copied field by field (the e field is staged first, in
/// the original order). Returns the index of the appended record.
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_pose_append(
    arr: &mut PoseArray,
    pose: &[u8],
    time: f32,
    arg2: i32,
    sub: [f32; 4],
    build_pose: &mut dyn FnMut(&[u8], &mut PoseRecord),
    convert: &mut dyn FnMut([f32; 4], &mut PoseRecord),
    grow: &mut dyn FnMut(),
) -> i32 {
    let mut pose_data = PoseRecord {
        time,
        arg2,
        ..Default::default()
    };
    build_pose(pose, &mut pose_data);
    convert(sub, &mut pose_data);
    if arr.count == (arr.capacity_state & 0x3fff_ffff) {
        grow();
    }
    let dest_index = arr.count as usize;
    arr.count += 1;
    let source = pose_data;
    let dest = &mut arr.data[dest_index];
    dest.a = source.a;
    let e = source.e;
    dest.b = source.b;
    dest.c = source.c;
    dest.e = e;
    dest.d = source.d;
    dest.f = source.f;
    arr.count - 1
}

/// One body entry for the ragdoll reset loop.
#[derive(Clone, Copy, Default)]
pub struct RagdollBodyItem {
    pub shape_vec: [f32; 4],
    pub owner: usize,
    pub inner_kind: i32,
}

/// Ragdoll body reset loop: bodies passing the check have their velocity
/// zeroed and their target set from the shape vector at owner + 0xe0;
/// bodies whose inner kind is 8 produce the formatted warning message.
/// Always returns zero.
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_body_reset_loop(
    items: &[usize],
    bodies: &[RagdollBodyItem],
    velocity: &mut [[f32; 4]],
    check: &mut dyn FnMut(usize, bool) -> bool,
    get_velocity: &mut dyn FnMut(usize) -> usize,
    get_target: &mut dyn FnMut(usize) -> usize,
    set_target: &mut dyn FnMut(usize, usize, &[f32; 4]),
    build_message: &mut dyn FnMut() -> String,
    message: &mut dyn FnMut(i32, u32, &str, &str, i32),
    message_file: &str,
) -> i32 {
    let count = items.len() as i32;
    for i in 0..count {
        let b = items[i as usize];
        if check(b, true) {
            let v = bodies[b].shape_vec;
            let vel = get_velocity(b);
            velocity[vel] = [0.0; 4];
            let target = get_target(b);
            set_target(target, bodies[b].owner + 0xe0, &v);
        }
        if bodies[b].inner_kind == 8 {
            let buf = build_message();
            message(1, 0xabba_876d, &buf, message_file, 0x134);
        }
    }
    0
}

/// Matrix ops bridge: the float argument is a disguised pointer to a
/// packed record; when present, the bridge receives the record's two
/// vector fields (offsets 0x20 and 0x10) and its scalar (offset 0x04);
/// the final virtual call runs either way.
pub fn matrix_ops_bridge(
    packed: Option<&[f32; 12]>,
    bridge_call: &mut dyn FnMut([f32; 4], [f32; 4], f32),
    final_call: &mut dyn FnMut(Option<&[f32; 12]>) -> bool,
) -> bool {
    if let Some(p) = packed {
        let a = [p[8], p[9], p[10], p[11]];
        let b = [p[4], p[5], p[6], p[7]];
        bridge_call(b, a, p[1]);
    }
    final_call(packed)
}

/// 6x6 matrix multiply-accumulate in 2x2 blocks of 12-float rows: each
/// block product is computed into a temporary, a second product lands
/// directly in the destination block, and the temporary is added in.
pub fn matrix6_multiply_add(
    dest: &mut [f32],
    source: &[f32],
    right: &[f32],
    multiply: &mut dyn FnMut(&mut [f32], &[f32], &[f32]),
) {
    let mut output = 6usize;
    let mut source_off = 0usize;
    for _ in 0..2 {
        let mut right_off = 0usize;
        for _ in 0..2 {
            let mut temporary = [0.0f32; 12];
            multiply(&mut temporary, &source[source_off..], &right[right_off..]);
            let first = output - 6;
            multiply(
                &mut dest[first..first + 12],
                &source[source_off + 12..],
                &right[right_off + 24..],
            );
            for k in 0..12 {
                dest[first + k] += temporary[k];
            }
            right_off += 12;
            output += 12;
        }
        source_off += 24;
    }
}

/// Float to int conversion: the exponent/mantissa bit trick is
/// reproduced exactly as written in the original (for positive inputs in
/// the normal range it truncates toward zero), with wrapping arithmetic
/// and hardware-style masked shift counts.
pub fn float_to_int_conversion(value: f32) -> i32 {
    let bits = value.to_bits();
    let mut i = bits as i32;
    let mut frac_mask: i32 = 0x7f80_0000u32 as i32;
    let mut exp = ((bits & 0x7f80_0000) >> 23) as i32;
    exp = exp.wrapping_sub(127);
    let mut lshift = exp.wrapping_sub(23);
    let mut rshift = 23i32.wrapping_sub(exp);
    let mut sign = (lshift.wrapping_sub(1)).wrapping_shr(31);
    lshift &= !sign;
    rshift &= sign;
    let mut nexp = i & 0x7fff_ffff;
    nexp = (nexp.wrapping_sub(1)).wrapping_shr(31);
    i &= !nexp;
    frac_mask = frac_mask.wrapping_shr(((23 & sign).wrapping_sub(rshift)) as u32);
    frac_mask |= !sign;
    sign = i.wrapping_shr(31);
    i &= 0x7f_ffff;
    i |= 0x80_0000;
    i &= frac_mask;
    let y = i;
    i = i.wrapping_shl(1).wrapping_sub(1);
    i |= sign;
    i = i.wrapping_sub(y);
    i = i.wrapping_add(1);
    i &= !exp.wrapping_shr(31);
    i = i.wrapping_shr(rshift as u32);
    i = i.wrapping_shl(lshift as u32);
    i
}

/// Float round-to-int variant: the same family of bit trick with the
/// explicit rounding-bit computation and the extra exponent-sign terms.
pub fn float_round_to_int_variant(value: f32) -> i32 {
    let bits = value.to_bits();
    let mut i = bits as i32;
    let mut frac_mask: i32 = 0x7f80_0000u32 as i32;
    let mut exp = (bits & 0x7f80_0000) >> 23;
    exp = exp.wrapping_sub(0x7f);
    let mut lshift = (exp as i32).wrapping_sub(0x17);
    let mut rshift = 0x17i32.wrapping_sub(exp as i32);
    let mut sign = (lshift.wrapping_sub(1)).wrapping_shr(0x1f);
    lshift &= !sign;
    rshift &= sign;
    let mut nexp = i & 0x7fff_ffff;
    nexp = (nexp.wrapping_sub(1)).wrapping_shr(0x1f);
    i &= !nexp;
    frac_mask = frac_mask.wrapping_shr(((0x17 & sign).wrapping_sub(rshift)) as u32);
    frac_mask |= !sign;
    sign = ((bits & 0x8000_0000) as i32).wrapping_shr(0x1f);
    let i_exp_sign = (exp as i32).wrapping_shr(0x1f);
    let i_not_exp_sign = !i_exp_sign;
    let i_half_bit = 0x80_0000i32.wrapping_shr(exp);
    let i_round_bit = !((!frac_mask & i).wrapping_sub(1)) & i_half_bit;
    let i_mantissa = (i_round_bit & sign).wrapping_add(i_not_exp_sign & i);
    let y = ((i_mantissa & 0x7f_ffff)
        | (((i_exp_sign & sign) | i_not_exp_sign) & 0x80_0000))
        & frac_mask;
    let mut res = y.wrapping_shl(1).wrapping_sub(1);
    res |= sign;
    res = res.wrapping_sub(y);
    res = res.wrapping_add(1);
    res = res.wrapping_shr(rshift as u32);
    res = res.wrapping_shl(lshift as u32);
    res
}

/// Inverse vector transform: subtracts the translation column, then
/// applies the transposed rotation built by the exact shuffle network
/// (a0 from the movelh path, a1 through the movehl/shuffle path, a2 from
/// the unpackhi path), combined as y*a1 + x*a0 + z*a2.
pub fn vector_transform_inverse(matrix: &[[f32; 4]; 4], vector: &[f32; 4]) -> [f32; 4] {
    let delta = sub4(vector, &matrix[3]);
    let a0 = [matrix[0][0], matrix[1][0], matrix[2][0], matrix[2][1]];
    let a1 = [matrix[0][1], matrix[1][1], matrix[2][1], matrix[2][3]];
    let a2 = [matrix[0][2], matrix[1][2], matrix[2][2], matrix[2][3]];
    let x = [delta[0]; 4];
    let y = [delta[1]; 4];
    let z = [delta[2]; 4];
    add4(&add4(&mul4(&y, &a1), &mul4(&x, &a0)), &mul4(&a2, &z))
}

/// Add an emitter to a particle system: the index is resolved through the
/// slot table to a system, which receives the emitter; any failure along
/// the way reports the formatted default error.
#[allow(clippy::too_many_arguments)]
pub fn emitter_add(
    index: u32,
    limit: u32,
    table: &[i32],
    systems: &[Option<usize>],
    emitter: usize,
    emitter_name: &str,
    add_to_system: &mut dyn FnMut(usize, usize),
    error: &mut dyn FnMut(&str),
) {
    if index < limit {
        let slot = table[index as usize];
        if slot != -1 {
            if let Some(sys) = systems[slot as usize] {
                add_to_system(sys, emitter);
                return;
            }
        }
    }
    error(&format!(
        "DEFAULT: Trying to add an emitter ({}) to a master particle system (idx: {}) that hasn't been loaded.",
        emitter_name, index
    ));
}

/// Referenced object bound values and their derived ratios.
#[derive(Clone, Copy, Default)]
pub struct BoundValues {
    pub bound_radius: f32,
    pub half_radius: f32,
    pub origin_z: f32,
    pub height_over_radius: f32,
    pub height_over_half_radius: f32,
    pub radius_over_height: f32,
    pub half_radius_over_height: f32,
    pub radius_over_height_vec: [f32; 4],
    pub height_over_radius_vec: [f32; 4],
}

/// Set the bound values from a radius and glyph extent: the half radius
/// uses the global factor (passed in); all four ratio combinations are
/// stored, and the two vector forms carry the rounded scalar ratios.
pub fn referenced_object_bound_values(
    b: &mut BoundValues,
    radius: f32,
    glyph_extent: f32,
    half_factor: f32,
    round: &mut dyn FnMut(f32) -> f32,
) {
    b.bound_radius = radius;
    let half = half_factor * radius;
    b.half_radius = half;
    b.origin_z = glyph_extent;
    b.height_over_radius = glyph_extent / radius;
    b.height_over_half_radius = glyph_extent / half;
    b.radius_over_height = radius / glyph_extent;
    b.half_radius_over_height = half / glyph_extent;
    let radius_value = round(b.radius_over_height);
    b.radius_over_height_vec = [radius_value; 4];
    let height_value = round(b.height_over_radius);
    b.height_over_radius_vec = [height_value; 4];
}

/// Output record for the class member resolution.
#[derive(Clone, Copy, Default)]
pub struct MemberOutput {
    pub ty: u8,
    pub data: usize,
    pub descriptor: usize,
    pub enum_value: i32,
}

/// Class member resolution: a nonzero result from the base resolver is
/// returned untouched; type 0x14 publishes the member descriptor with the
/// data; type 0x18 publishes the enum descriptor and the value read by
/// size; anything else falls back to the output's set-data result.
#[allow(clippy::too_many_arguments)]
pub fn class_member_resolve(
    resolve: &mut dyn FnMut() -> (i32, usize),
    member_type: &mut dyn FnMut(usize) -> u8,
    get_descriptor_a: &mut dyn FnMut(usize) -> usize,
    get_descriptor_b: &mut dyn FnMut(usize) -> usize,
    read_enum: &mut dyn FnMut(usize, usize) -> i32,
    set_data: &mut dyn FnMut(usize, u8) -> i32,
    data: usize,
    output: &mut MemberOutput,
) -> i32 {
    let (value, member) = resolve();
    if value != 0 {
        return value;
    }
    let ty = member_type(member);
    if ty == 0x14 {
        let d = get_descriptor_a(member);
        output.ty = 0x14;
        output.data = data;
        output.descriptor = d;
        return value;
    }
    if ty == 0x18 {
        let descriptor = get_descriptor_b(member);
        let enum_value = read_enum(member, data);
        output.enum_value = enum_value;
        output.descriptor = descriptor;
        output.ty = 0x18;
        return value;
    }
    set_data(data, ty)
}

/// Mopp stream load: streams older than version 6 read the code with the
/// size reduced by four and emit the formatted warning (an empty author
/// falls back to the global default string, passed in); newer streams run
/// the new-format load and byte-swap the header word when the stream is
/// not little-endian. Returns the (possibly reduced) size.
#[allow(clippy::too_many_arguments)]
pub fn mopp_stream_load(
    size: u32,
    format_version: u32,
    read: &mut dyn FnMut(u32) -> u32,
    file_name: &str,
    author: &str,
    empty_author_fallback: &str,
    warning_prefix: &str,
    warning_mid: &str,
    warning_suffix: &str,
    warning_file: &str,
    warning: &mut dyn FnMut(i32, u32, &str, &str, i32),
    load_new_format: &mut dyn FnMut(),
    little_endian: u8,
    header_word: &mut u32,
) -> u32 {
    let mut size = size;
    if format_version < 6 {
        size -= 4;
        let _stream_flags_delta = read(size);
        let author = if author.is_empty() {
            empty_author_fallback
        } else {
            author
        };
        let msg = format!(
            "{}{}{}{}{}",
            warning_prefix, file_name, warning_mid, author, warning_suffix
        );
        warning(1, 0x234f_2250, &msg, warning_file, 200);
    } else {
        load_new_format();
        if little_endian != 1 {
            *header_word = header_word.swap_bytes();
        }
    }
    size
}

/// Decode a quantized block: the preserved prefix is copied as raw
/// floats; the decoder table is initialized on first use (and a failed
/// initialization returns without decoding); the remainder goes through
/// the block decoder seam.
pub fn decode_quantized_block(
    input: &[u8],
    preserved: u32,
    decoder_ready: bool,
    init_decoder: &mut dyn FnMut() -> bool,
    decode_rest: &mut dyn FnMut(&[u8], &mut [f32]),
    out: &mut [f32],
) {
    let mut off = 0usize;
    for i in 0..preserved as usize {
        let b = [
            input[off],
            input[off + 1],
            input[off + 2],
            input[off + 3],
        ];
        out[i] = f32::from_le_bytes(b);
        off += 4;
    }
    let ready = if !decoder_ready {
        init_decoder()
    } else {
        true
    };
    if !ready {
        return;
    }
    decode_rest(&input[off..], &mut out[preserved as usize..]);
}

/// Normalized vector: length via the horizontal add, reciprocal square
/// root with one Newton refinement (the original's initial value is the
/// hardware approximation), zero-length vectors produce zero, and a
/// negative w lane flips all signs through the global sign mask (passed
/// in).
pub fn normalized_vector(v: [f32; 4], sign_mask: [f32; 4]) -> [f32; 4] {
    let sq = mul4(&v, &v);
    let len_sq = sq[2] + (sq[1] + sq[0]);
    let inv_len = 1.0 / len_sq.sqrt();
    let zero = len_sq == 0.0;
    let t = (len_sq * inv_len) * inv_len;
    let refined = (0.5 * inv_len) * (3.0 - t);
    let s = if zero { 0.0 } else { refined };
    let mut result = mul4(&[s; 4], &v);
    if v[3] < 0.0 {
        for k in 0..4 {
            result[k] = f32::from_bits(result[k].to_bits() ^ sign_mask[k].to_bits());
        }
    }
    result
}

/// Item owner state for the clear operation.
#[derive(Default)]
pub struct ItemOwner {
    pub items: Vec<Option<usize>>,
    pub size: i32,
}

/// Clear an item owner: the first vtable is installed, every item is
/// released and its slot cleared, the item array is freed unless its size
/// state is the local marker (free size = masked count * 4), the size
/// state becomes the local marker, and the second vtable is installed.
pub fn owner_clear_items(
    o: &mut ItemOwner,
    items_base: usize,
    set_vtable_first: &mut dyn FnMut(),
    set_vtable_last: &mut dyn FnMut(),
    remove_reference: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize, usize),
) {
    set_vtable_first();
    let n = o.items.len() as i32;
    for i in 0..n {
        let idx = i as usize;
        if let Some(item) = o.items[idx] {
            remove_reference(item);
        }
        o.items[idx] = None;
    }
    let old_size = o.size;
    o.items.clear();
    if old_size & i32::MIN == 0 {
        free(items_base, (old_size & 0x3fff_ffff) as usize * 4);
    }
    o.size = i32::MIN;
    set_vtable_last();
}

/// AABB tree record storage: five words per record (0x14 bytes).
#[derive(Default)]
pub struct AabbTreeRecords {
    pub item_count: u16,
    pub cap_flags: u32,
    pub data: Vec<[u32; 5]>,
}

/// Allocate AABB records: growth doubles the capacity (or jumps straight
/// to the requested size), new records have their word at offset 0x10
/// zeroed, the free list refills, and the output record is produced only
/// for an index other than 0x7fff.
pub fn aabb_allocate_records(
    t: &mut AabbTreeRecords,
    new_size: u16,
    out_index: u16,
    realloc: &mut dyn FnMut(u32) -> u32,
    refill_free: &mut dyn FnMut(u16, i32),
) -> Option<usize> {
    let old_count = t.item_count as i32;
    let n = new_size as i32;
    let cap = (t.cap_flags & 0x3fff_ffff) as i32;
    if cap < n {
        let mut nc = (cap + cap) as u32;
        if n >= nc as i32 {
            nc = new_size as u32;
        }
        let granted = realloc(nc);
        t.data.resize(granted as usize, [0; 5]);
        t.cap_flags = (t.cap_flags & 0x8000_0000) | (granted & 0x3fff_ffff);
    }
    let mut k = n - t.item_count as i32;
    let mut rec = t.item_count as usize;
    while k > 0 {
        t.data[rec][4] = 0;
        rec += 1;
        k -= 1;
    }
    t.item_count = new_size;
    refill_free(new_size, old_count);
    if out_index != 0x7fff {
        Some(out_index as usize)
    } else {
        None
    }
}

/// AABB tree double-buffer state.
#[derive(Default)]
pub struct AabbBuffers {
    pub count1: i32,
    pub capacity1: i32,
    pub data1: usize,
    pub count0: i32,
    pub capacity0: i32,
    pub data0: usize,
}

/// Clear both AABB buffers: each count zeroes, a non-local buffer is
/// released at masked capacity * 4 (first) or * 48 (second), and each
/// capacity becomes the local marker.
pub fn aabb_clear_buffers(b: &mut AabbBuffers, release: &mut dyn FnMut(usize, usize)) {
    let capacity = b.capacity1;
    b.count1 = 0;
    if capacity & i32::MIN == 0 {
        release(b.data1, (capacity & 0x3fff_ffff) as usize * 4);
    }
    b.data1 = 0;
    b.capacity1 = i32::MIN;
    let capacity = b.capacity0;
    b.count0 = 0;
    if capacity & i32::MIN == 0 {
        release(b.data0, (capacity & 0x3fff_ffff) as usize * 48);
    }
    b.data0 = 0;
    b.capacity0 = i32::MIN;
}

/// AABB tree array state.
#[derive(Default)]
pub struct AabbArrays {
    pub count1: i32,
    pub cap1: u32,
    pub data1: usize,
    pub count2: i32,
    pub cap2: u32,
    pub data2: usize,
}

/// Clear both AABB arrays: counts zero, non-local arrays are freed at
/// masked capacity * 2 and * 20 respectively, capacities become the local
/// marker.
pub fn aabb_clear_arrays(b: &mut AabbArrays, free_array: &mut dyn FnMut(usize, usize)) {
    let cap = b.cap1;
    b.count1 = 0;
    if cap & 0x8000_0000 == 0 {
        free_array(b.data1, (cap & 0x3fff_ffff) as usize * 2);
    }
    b.data1 = 0;
    b.cap1 = 0x8000_0000;
    let cap = b.cap2;
    b.count2 = 0;
    if cap & 0x8000_0000 == 0 {
        free_array(b.data2, (cap & 0x3fff_ffff) as usize * 20);
    }
    b.data2 = 0;
    b.cap2 = 0x8000_0000;
}

/// One AABB tree node.
#[derive(Clone, Copy, Default)]
pub struct AabbTreeNode {
    pub flags28: u32,
    pub key2c: i32,
    pub bounds: ([f32; 4], [f32; 4]),
}

/// Build the AABB tree: the node pool is sized 2n - 1, the root's flag
/// word gains all low bits, the AABBs are copied to a scratch array, a
/// single element becomes a leaf directly (its key stored, its second key
/// word set to all ones, output index written), larger inputs go through
/// the recursive build; merge and traversal finish the build.
#[allow(clippy::too_many_arguments)]
pub fn aabb_build_tree(
    n: i32,
    aabbs: &[([f32; 4], [f32; 4])],
    keys: &[i32],
    set_node_count: &mut dyn FnMut(i32),
    set_size_and_grow: &mut dyn FnMut(i32),
    pool_alloc: &mut dyn FnMut(i32) -> (usize, i32),
    set_leaf: &mut dyn FnMut(usize, i32),
    nodes: &mut [AabbTreeNode],
    out: &mut [i32],
    build_recursive: &mut dyn FnMut(&[([f32; 4], [f32; 4])], &[i32], i32, usize, &mut [i32]),
    merge_node: &mut dyn FnMut(usize, i32, i32),
    traverse: &mut dyn FnMut(usize, i32),
) {
    set_node_count(n);
    if n != 0 {
        set_size_and_grow(n);
        let (root, idx14) = pool_alloc(2 * n - 1);
        nodes[root].flags28 |= 0x7fff_ffff;
        let tmp: Vec<([f32; 4], [f32; 4])> = aabbs[..n as usize].to_vec();
        if n == 1 {
            set_leaf(root, keys[0]);
            nodes[root].key2c = 0x7fff_ffff;
            nodes[root].bounds = tmp[0];
            out[0] = idx14;
        } else {
            build_recursive(&tmp, keys, n, root, out);
        }
        merge_node(root, idx14, 0x7fff_ffff);
        traverse(root, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_to_int_rounds() {
        // Expectations derived by independently transcribing the original
        // bit algorithms: the base conversion truncates toward zero; the
        // variant's rounding term engages through the sign path.
        assert_eq!(float_to_int_conversion(2.4), 2);
        assert_eq!(float_to_int_conversion(2.6), 2);
        assert_eq!(float_to_int_conversion(3.9), 3);
        assert_eq!(float_to_int_conversion(-1.2), -1);
        assert_eq!(float_round_to_int_variant(2.4), 2);
        assert_eq!(float_round_to_int_variant(3.7), 3);
        assert_eq!(float_round_to_int_variant(-2.6), -3);
    }

    #[test]
    fn annotations_wrap() {
        let t1: &[f32] = &[0.5, 1.5, 9.5];
        let tracks: &[&[f32]] = &[t1];
        assert_eq!(count_annotations_in_range(10.0, tracks, 9.0, 2.0), 2);
        let mut out = [AnnotationOut::default(); 4];
        let n = get_annotations_in_range(10.0, tracks, 9.0, 2.0, &mut out, 4);
        assert_eq!(n, 2);
        assert_eq!(out[0].annotation, 0.5);
        assert_eq!(out[1].annotation, 9.5);
    }

    #[test]
    fn normalized_vector_unit() {
        let r = normalized_vector([0.0, 3.0, 0.0, 1.0], [-0.0; 4]);
        assert!((r[1] - 1.0).abs() < 1e-6);
        let z = normalized_vector([0.0; 4], [-0.0; 4]);
        assert_eq!(z, [0.0; 4]);
    }

    #[test]
    fn inverse_transform_identity() {
        let m = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [1.0, 2.0, 3.0, 0.0],
        ];
        let r = vector_transform_inverse(&m, &[4.0, 5.0, 6.0, 0.0]);
        assert_eq!(r, [3.0, 3.0, 3.0, 0.0]);
    }
}
