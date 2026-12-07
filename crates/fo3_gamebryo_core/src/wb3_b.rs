//! WB3 core bundle, part B: interface settings serialization, noise table
//! generation, container menu updates, particle emitter reset, script
//! function maps, ragdoll data comparison, arm bone lookup, texture set
//! handling, manager routing, facegen streams, matrix helpers, file and
//! path utilities, and the analog driver output curve.
//!
//! Every function follows the original computation trace. Calls into
//! not-yet-ported code are seam closures; undecoded global constants arrive
//! as parameters.

/// Serialize the interface settings into the buffer: text length (4 bytes),
/// two state bytes and the manager state byte (state minus 0x1c, or 4 when
/// no manager), two floats, then a size word of 4 and the first 4 bytes of
/// the 100-byte text scratch.
pub fn interface_settings_serialize(
    settings_length: &mut dyn FnMut() -> i32,
    byte_a: &mut dyn FnMut() -> u8,
    byte_b: &mut dyn FnMut() -> u8,
    manager_state: Option<i32>,
    float_1: &mut dyn FnMut() -> f32,
    float_2: &mut dyn FnMut() -> f32,
    fill_text: &mut dyn FnMut(&mut [u8; 100]),
    write: &mut dyn FnMut(&[u8]),
) {
    let length = settings_length();
    let a = byte_a();
    let b = byte_b();
    let c: u8 = match manager_state {
        Some(state) => (state - 0x1c) as u8,
        None => 4,
    };
    write(&length.to_le_bytes());
    write(&[a]);
    write(&[b]);
    write(&[c]);
    let f1 = float_1();
    let f2 = float_2();
    write(&f1.to_le_bytes());
    write(&f2.to_le_bytes());
    let mut text = [0u8; 100];
    fill_text(&mut text);
    let size: i32 = 4;
    write(&size.to_le_bytes());
    write(&text[..size as usize]);
}

/// Noise permutation tables. The tables are 258 entries wide in the
/// original layout; the generator fills the first 256 and the copy loop
/// carries all 258 across.
pub struct NoiseTables {
    pub perm: [i32; 258],
    pub values: [f32; 258],
    pub perm_ext: [i32; 258],
    pub values_ext: [f32; 258],
    pub marker: f32,
}

impl Default for NoiseTables {
    fn default() -> Self {
        NoiseTables {
            perm: [0; 258],
            values: [0.0; 258],
            perm_ext: [0; 258],
            values_ext: [0.0; 258],
            marker: 0.0,
        }
    }
}

/// Apply the noise function: on first use (marker still equal to the
/// sentinel constant) build the permutation and value tables, shuffle the
/// permutation with the pre-decrement loop, and copy 258 entries into the
/// extended tables. The blend of the quintic curve and the two gradient
/// terms is delivered through the blend seam in the original order.
#[allow(clippy::too_many_arguments)]
pub fn apply_noise(
    t: &mut NoiseTables,
    input: f32,
    sentinel: f32,
    divisor: f32,
    input_offset: f32,
    one: f32,
    rand: &mut dyn FnMut() -> i32,
    quintic: &mut dyn FnMut(f32) -> f32,
    blend: &mut dyn FnMut(f32, f32, f32),
) {
    if t.marker == sentinel {
        let mut n = 0i32;
        while n < 256 {
            t.perm[n as usize] = n;
            t.values[n as usize] = ((rand() % 512) - 256) as f32 / divisor;
            n += 1;
        }
        loop {
            n -= 1;
            if n == 0 {
                break;
            }
            let saved = t.perm[n as usize];
            let other = rand() % 256;
            t.perm[n as usize] = t.perm[other as usize];
            t.perm[other as usize] = saved;
        }
        for i in 0..258 {
            t.perm_ext[i] = t.perm[i];
            t.values_ext[i] = t.values[i];
        }
        t.marker = 1.0;
    }
    let local = input + input_offset;
    let base = (local as i32) & 255;
    let second = (base + 1) & 255;
    let frac = local - (local as i32) as f32;
    let fraction_minus_one = frac - one;
    let left = quintic(frac);
    let right = frac * t.values[t.perm[base as usize] as usize];
    let weight = fraction_minus_one * t.values[t.perm[second as usize] as usize];
    blend(left, right, weight);
}

/// Container menu update: the sub-object value is set when the other
/// container reports the flag; a count above one formats "name (count)"
/// into the self text slot; the owner name and the self text are pushed to
/// their slots; the self value slot is zeroed last.
#[allow(clippy::too_many_arguments)]
pub fn container_menu_update(
    other_has_flag: bool,
    set_sub_value: &mut dyn FnMut(i32, f32, i32),
    other_count: i32,
    other_name: &str,
    set_self_text: &mut dyn FnMut(i32, &str, i32),
    set_owner_name: &mut dyn FnMut(&str, i32),
    get_self_text: &mut dyn FnMut(i32) -> String,
    set_partner_text: &mut dyn FnMut(i32, &str, i32),
    set_self_value: &mut dyn FnMut(i32, f32, i32),
) {
    if other_has_flag {
        set_sub_value(0xfa3, 1.0, 1);
    }
    if other_count > 1 {
        let buf = format!("{} ({})", other_name, other_count);
        set_self_text(0xfc4, &buf, 1);
    }
    set_owner_name(other_name, 0);
    let text = get_self_text(0xfc4);
    set_partner_text(0xfc4, &text, 1);
    set_self_value(0xfb0, 0.0, 1);
}

/// Magic bolt emitter state.
#[derive(Default)]
pub struct BoltEmitter {
    pub elapsed: f32,
    pub active: bool,
    pub count: i32,
    pub stride: i32,
    pub batch: i32,
    pub total: i32,
    pub current: i32,
    pub emitted: i32,
    pub centered: bool,
    pub range: f32,
    pub positions: Vec<[f32; 3]>,
}

/// Emitter reset: when fewer slots are available than count * stride, the
/// count shrinks by the rounded deficit measured in strides; the batch is
/// the stride capped at 4; positions are re-centered or re-randomized.
pub fn magic_bolt_emitter_reset(
    e: &mut BoltEmitter,
    available: &mut dyn FnMut() -> i32,
    rounded: &mut dyn FnMut(f32) -> f32,
    random_range: &mut dyn FnMut(f32) -> f32,
) {
    let available = available();
    e.elapsed = 0.0;
    e.active = false;
    if available < e.count * e.stride {
        let deficit = (e.count * e.stride - available) as f32 / e.stride as f32;
        let removed = rounded(deficit);
        e.count -= removed as i32;
    }
    e.batch = if e.stride > 4 { 4 } else { e.stride };
    e.total = e.count * e.stride;
    for i in 0..e.count {
        if e.centered {
            e.positions[i as usize] = [0.0; 3];
        } else {
            e.positions[i as usize] = [
                random_range(e.range),
                random_range(e.range),
                random_range(e.range),
            ];
        }
    }
    e.current = 0;
    e.emitted = 0;
}

/// Script function constructor state: nine map slots and the object flags.
pub struct ScriptFunctionMaps {
    pub slots: [usize; 9],
    pub object_flags: u32,
}

/// Script functions constructor: all nine map slots are set to null in
/// order, the flags are masked, the multi-map flag is derived from slots
/// 1..size (all null here, so it clears), and the final flag combination is
/// applied.
pub fn script_functions_ctor(m: &mut ScriptFunctionMaps, array_size: u32) {
    for i in 0..9 {
        m.slots[i] = 0;
    }
    m.object_flags &= 0xf00f;
    let mut multi = false;
    for i in 1..array_size {
        if m.slots[i as usize] != 0 {
            multi = true;
            break;
        }
    }
    if multi {
        m.object_flags |= 1;
    } else {
        m.object_flags &= !1;
    }
    m.object_flags = (m.object_flags & !0xa) | 4;
}

/// Ragdoll stand-in data compared element by element.
#[derive(Clone, PartialEq)]
pub struct RagdollStandIn {
    pub count48: u32,
    pub data44: Vec<i32>,
    pub flag00: bool,
    pub f04: f32,
    pub f08: f32,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
    pub f24: f32,
    pub f28: f32,
    pub f2c: f32,
    pub f30: f32,
    pub i38: i32,
    pub i3c: i32,
    pub f34: f32,
}

/// Ragdoll data "differs" test: returns true at the first mismatch, in the
/// original field order (count, element loop with its pre-check of the
/// running diff flag, flag, the float run, the two integers, then f34).
pub fn ragdoll_data_differs(a: &RagdollStandIn, b: &RagdollStandIn) -> bool {
    let mut diff = false;
    if a.count48 != b.count48 {
        return true;
    }
    let mut i = 0usize;
    while i < a.count48 as usize {
        if diff {
            return true;
        }
        diff = a.data44[i] != b.data44[i];
        i += 1;
    }
    if diff {
        return true;
    }
    if a.flag00 != b.flag00 {
        return true;
    }
    if a.f04 != b.f04 {
        return true;
    }
    if a.f08 != b.f08 {
        return true;
    }
    if a.f0c != b.f0c {
        return true;
    }
    if a.f10 != b.f10 {
        return true;
    }
    if a.f14 != b.f14 {
        return true;
    }
    if a.f18 != b.f18 {
        return true;
    }
    if a.f1c != b.f1c {
        return true;
    }
    if a.f20 != b.f20 {
        return true;
    }
    if a.f24 != b.f24 {
        return true;
    }
    if a.f28 != b.f28 {
        return true;
    }
    if a.f2c != b.f2c {
        return true;
    }
    if a.f30 != b.f30 {
        return true;
    }
    if a.i38 != b.i38 {
        return true;
    }
    if a.i3c != b.i3c {
        return true;
    }
    if a.f34 != b.f34 {
        return true;
    }
    diff
}

/// Bone index triple for one arm.
#[derive(Clone, Copy, Default)]
pub struct ArmIndices {
    pub upper: i32,
    pub fore: i32,
    pub hand: i32,
}

/// Per-arm target state reset by the arm bone lookup.
#[derive(Clone, Copy, Default)]
pub struct ArmTarget {
    pub state: i32,
    pub a: f32,
    pub b: f32,
    pub active: bool,
}

/// Arm setup storage.
#[derive(Clone, Default)]
pub struct ArmSetup {
    pub left: ArmIndices,
    pub right: ArmIndices,
    pub arms: [ArmTarget; 2],
}

/// Arm bone indices: when enabled and a skeleton exists, look up the six
/// arm bones by their literal names and fail the result if either arm's
/// index set is invalid; both arm targets are always reset afterwards.
pub fn arm_bone_indices(
    setup: &mut ArmSetup,
    enabled: bool,
    skeleton: Option<usize>,
    find_index: &mut dyn FnMut(usize, &str, i32) -> i32,
    is_valid: &mut dyn FnMut(&ArmIndices) -> bool,
) -> bool {
    let mut result = enabled;
    if result {
        if let Some(skel) = skeleton {
            setup.left.upper = find_index(skel, "Bip01 L UpperArm", 0);
            setup.left.fore = find_index(skel, "Bip01 L ForeArm", 0);
            setup.left.hand = find_index(skel, "Bip01 L Hand", 0);
            setup.right.upper = find_index(skel, "Bip01 R UpperArm", 0);
            setup.right.fore = find_index(skel, "Bip01 R ForeArm", 0);
            setup.right.hand = find_index(skel, "Bip01 R Hand", 0);
            if !is_valid(&setup.left) {
                result = false;
            }
            if !is_valid(&setup.right) {
                result = false;
            }
        }
    }
    for i in 0..2 {
        setup.arms[i] = ArmTarget {
            state: 0,
            a: 0.0,
            b: 0.0,
            active: false,
        };
    }
    result
}

/// Add a unary action: only when the world exists, is not locked, and the
/// action's entity value compares no greater than the (zero) lock count.
/// The pre-add runs first; when the world flags lack both 0x30 bits, the
/// warning message is emitted and the post-add follows inside that branch.
#[allow(clippy::too_many_arguments)]
pub fn unary_action_add(
    holder_present: bool,
    world_present: bool,
    locked: u32,
    entity: usize,
    world_flags: u32,
    add_action_pre: &mut dyn FnMut(),
    message: &mut dyn FnMut(i32, u32, &str, &str, i32),
    add_action_post: &mut dyn FnMut(),
) {
    if holder_present && world_present {
        if locked == 0 && entity <= locked as usize {
            add_action_pre();
            if world_flags & 0x30 == 0 {
                message(
                    1,
                    0x234f_24fc,
                    "A unary action is being added to the world before its target entities.\n",
                    "c:\\_Fallout3\\Platforms\\Common\\Code\\BSHavok\\bhkUnaryAction.cpp",
                    223,
                );
                add_action_post();
            }
        }
    }
}

/// Wrapper string list build: the base build runs first, then the global
/// string, then the formatted pointer string passed through the string
/// maker, then the scaled float triple formatted as a string. The triple
/// is read from the object pointer's payload when one exists.
#[allow(clippy::too_many_arguments)]
pub fn wrapper_string_add(
    strings: &mut Vec<String>,
    base_add: &mut dyn FnMut(&mut Vec<String>),
    global_string: &str,
    object_ptr: Option<usize>,
    format_value: &mut dyn FnMut(Option<usize>) -> String,
    make_string: &mut dyn FnMut(&str) -> String,
    triple: [f32; 3],
    scale: f32,
    format_triple: &mut dyn FnMut([f32; 3]) -> String,
) {
    base_add(strings);
    strings.push(global_string.to_string());
    let buffer = format_value(object_ptr);
    let result = make_string(&buffer);
    strings.push(result);
    let scaled = [triple[0] * scale, triple[1] * scale, triple[2] * scale];
    let result = format_triple(scaled);
    strings.push(result);
}

/// One scene object for the recursive biped property set.
#[derive(Clone)]
pub struct BipedObject {
    pub is_geometry: bool,
    pub prop2: Option<usize>,
    pub prop3: Option<usize>,
    pub prop3_flags: u32,
    pub children: Vec<i32>,
    pub is_node: bool,
}

/// A property record receiving the value.
#[derive(Clone, Copy, Default)]
pub struct BipedProperty {
    pub value: [f32; 3],
    pub count: u32,
}

/// Recursive biped property set: geometry objects store the value into
/// their first property and bump its count, but only when the second
/// property exists and carries the 0x20000000 flag; nodes recurse into
/// their children in order, skipping absent ones.
pub fn biped_property_set_recursive(
    objects: &[BipedObject],
    properties: &mut [BipedProperty],
    obj: usize,
    value: [f32; 3],
) {
    let o = &objects[obj];
    if o.is_geometry {
        if let (Some(p1), Some(_p2)) = (o.prop2, o.prop3) {
            if o.prop3_flags & 0x2000_0000 == 0 {
                return;
            }
            let prop = &mut properties[p1];
            prop.value = value;
            prop.count += 1;
        }
        return;
    }
    if !o.is_node {
        return;
    }
    let count = o.children.len();
    for i in 0..count {
        let child = o.children[i];
        if child >= 0 {
            biped_property_set_recursive(objects, properties, child as usize, value);
        }
    }
}

/// Texture set slots: six referenced objects plus the fallback target.
pub struct TextureSetSlots {
    pub fallback_target: usize,
    pub slots: [Option<usize>; 6],
}

/// Texture set release: each of the six slots is decremented and freed at
/// zero, then cleared; afterwards the target (the argument, or the stored
/// fallback when zero) receives the six slot registrations. The final
/// activation check reads slot zero after the release loop, exactly as the
/// original does.
#[allow(clippy::too_many_arguments)]
pub fn texture_set_release_slots(
    s: &mut TextureSetSlots,
    target: usize,
    base_present: bool,
    decrement: &mut dyn FnMut(usize) -> i32,
    release: &mut dyn FnMut(usize),
    set_slot: &mut dyn FnMut(usize, usize),
    activate: &mut dyn FnMut(usize),
) {
    let t = if target == 0 { s.fallback_target } else { target };
    for i in 0..6 {
        if let Some(obj) = s.slots[i] {
            if decrement(obj) == 0 {
                release(obj);
            }
            s.slots[i] = None;
        }
    }
    if base_present && t != 0 {
        for j in 0..6 {
            set_slot(t, j);
        }
        if s.slots[0].is_some() {
            activate(t);
        }
    }
}

/// Texture fade factor: the fade-out branch is evaluated first (with its
/// inline clamp), then the fade-in branch (which routes its clamp through
/// the helper). Both branches need their flag bit and a positive global
/// threshold; the four global time thresholds arrive as parameters.
pub fn texture_fade_factor(
    flags: u32,
    time: f32,
    fade_in_threshold: f32,
    fade_out_threshold: f32,
    fade_out_start: f32,
    fade_in_start: f32,
    min_helper: &mut dyn FnMut(f32, f32) -> f32,
) -> f32 {
    let fade_in_active = (flags & 0x80) > 0 && fade_in_threshold > 0.0;
    let fade_out = (flags & 0x20000) > 0 && fade_out_threshold > 0.0;
    let mut result = 1.0f32;
    if fade_out {
        if time < fade_out_start {
            result = 1.0;
        } else if time >= fade_out_threshold {
            result = 0.0;
        } else {
            result = (time - fade_out_start) / (fade_out_threshold - fade_out_start);
            result = 1.0 - if 1.0 < result { 1.0 } else { result };
        }
    } else if fade_in_active {
        if time < fade_in_start {
            result = 1.0;
        } else if time >= fade_in_threshold {
            result = 0.0;
        } else {
            result = (time - fade_in_start) / (fade_in_threshold - fade_in_start);
            result = 1.0 - min_helper(1.0, result);
        }
    }
    result
}

/// Manager item routing: typed items (42, 17, 9, 19) go to the matching
/// list and destination pair, each with its own temporary reference;
/// untyped items are looked up in the pending list and, when found,
/// removed from the other list and erased from pending.
pub fn manager_item_route(
    item: Option<(i32, usize)>,
    list_add: &mut dyn FnMut(usize, usize),
    dest_add: &mut dyn FnMut(usize, usize),
    pending_find: &mut dyn FnMut(usize) -> Option<(usize, usize)>,
    other_remove: &mut dyn FnMut(usize),
    pending_erase: &mut dyn FnMut(usize),
) {
    if let Some((ty, id)) = item {
        if ty > -1 {
            let idx = match ty {
                42 => Some(0usize),
                17 => Some(1),
                9 => Some(2),
                19 => Some(3),
                _ => None,
            };
            if let Some(i) = idx {
                list_add(i, id);
                dest_add(i, id);
            }
        } else if let Some((position, found)) = pending_find(id) {
            other_remove(found);
            pending_erase(position);
        }
    }
}

/// Manager lock/pending state. `processing` is the global processing flag.
#[derive(Default)]
pub struct UnlockManager {
    pub lock_count: u32,
    pub pending_count: u32,
    pub processing: bool,
}

/// Manager unlock: dropping the lock count to zero either processes the
/// pending batch (capped at 3000, then at the per-frame global) or flushes
/// it, and always runs the three updates; with no lock held, a non-process
/// call flushes pending items instead.
#[allow(clippy::too_many_arguments)]
pub fn manager_unlock_process(
    m: &mut UnlockManager,
    process: bool,
    max_per_frame: u32,
    process_pending: &mut dyn FnMut(u32, u32),
    flush_pending: &mut dyn FnMut(),
    update_a: &mut dyn FnMut(),
    update_b: &mut dyn FnMut(),
    update_c: &mut dyn FnMut(),
) {
    if m.lock_count > 0 {
        m.lock_count -= 1;
        if m.lock_count == 0 {
            if process {
                if m.pending_count > 0 && !m.processing {
                    if m.pending_count >= 3000 {
                        m.pending_count = 3000;
                    }
                    let n = if m.pending_count < max_per_frame {
                        m.pending_count
                    } else {
                        max_per_frame
                    };
                    let remaining = m.pending_count - n;
                    process_pending(remaining, n);
                    m.pending_count = remaining;
                    m.processing = true;
                }
            } else {
                flush_pending();
            }
            update_a();
            update_b();
            update_c();
        }
    } else if m.pending_count > 0 && !process {
        flush_pending();
    }
}

/// Per-world info for the world-slot assignment.
#[derive(Clone, Copy, Default)]
pub struct WorldInfo {
    pub hk_present: bool,
    pub ref_count: i32,
}

/// Object world assignment: an unchanged world returns at once. The old
/// world is unregistered under its lock; the reference swap decrements the
/// old world (deleting at zero) and increments the new; the new world is
/// then registered under its lock with zeroed flags.
#[allow(clippy::too_many_arguments)]
pub fn object_world_set(
    slot: &mut Option<usize>,
    worlds: &mut [WorldInfo],
    new_world: Option<usize>,
    key: usize,
    lock: &mut dyn FnMut(usize),
    unlock: &mut dyn FnMut(usize),
    remove_entry: &mut dyn FnMut(usize, usize),
    add_entry: &mut dyn FnMut(usize, usize),
    delete_this: &mut dyn FnMut(usize),
) {
    if *slot == new_world {
        return;
    }
    if let Some(old) = *slot {
        if worlds[old].hk_present {
            lock(old);
            remove_entry(old, key);
            unlock(old);
        }
    }
    if *slot != new_world {
        if let Some(old) = *slot {
            worlds[old].ref_count -= 1;
            if worlds[old].ref_count == 0 {
                delete_this(old);
            }
        }
        *slot = new_world;
        if let Some(n) = *slot {
            worlds[n].ref_count += 1;
        }
    }
    if let Some(n) = *slot {
        if worlds[n].hk_present {
            lock(n);
            add_entry(n, key);
            unlock(n);
        }
    }
}

/// Facegen morph data fetch: inactive modifiers return at once. The
/// stream-set call (through the seam) yields the data pointer and the
/// usage value used as the size; with no data the default block and size
/// 12 are reported. The output flag is always cleared.
pub fn facegen_morph_data(
    modifier_active: bool,
    default_data: usize,
    model_has_morphs: bool,
    get_stream_set: &mut dyn FnMut() -> (usize, u32),
    out: &mut (usize, u32, u8),
) {
    if !modifier_active {
        return;
    }
    let mut data = 0usize;
    let mut size = 0u32;
    if model_has_morphs {
        let (d, s) = get_stream_set();
        data = d;
        size = s;
    }
    if data == 0 {
        out.0 = default_data;
        out.1 = 12;
    } else {
        out.0 = data;
        out.1 = size;
    }
    out.2 = 0;
}

/// One pooled node for the facegen pool drain. Indices use -1 for null.
#[derive(Clone, Copy, Default)]
pub struct PoolNode {
    pub next: i32,
    pub prev: i32,
    pub data: u32,
}

/// Facegen pool head/tail/count.
#[derive(Default)]
pub struct FacegenPool {
    pub head: i32,
    pub tail: i32,
    pub count: u32,
}

/// Drain the facegen pool: each head node is unlinked (fixing the new
/// head's prev link or clearing the tail), its data zeroed, and under the
/// global lock it is pushed onto the global free list while the global
/// counter decrements; when the counter reaches zero the lock value is
/// released through the compare-exchange seam.
pub fn facegen_pool_drain(
    pool: &mut FacegenPool,
    nodes: &mut [PoolNode],
    free_head: &mut i32,
    free_count: &mut u32,
    lock: &mut dyn FnMut(),
    unlock_cas: &mut dyn FnMut(),
) {
    while pool.count != 0 {
        let node = pool.head;
        let next = nodes[node as usize].next;
        pool.head = next;
        if next >= 0 {
            nodes[next as usize].prev = -1;
        } else {
            pool.tail = -1;
        }
        nodes[node as usize].data = 0;
        lock();
        nodes[node as usize].prev = -1;
        nodes[node as usize].next = *free_head;
        *free_count -= 1;
        *free_head = node;
        if *free_count == 0 {
            unlock_cas();
        }
        pool.count -= 1;
    }
}

/// One stream record.
#[derive(Clone, Copy, Default)]
pub struct StreamRecord {
    pub stream: usize,
    pub format: i32,
    pub array_capacity: i32,
    pub usage: i32,
    pub buffer: u32,
    pub value_before_count: u32,
}

/// One stream buffer.
#[derive(Clone, Copy, Default)]
pub struct StreamBufferInfo {
    pub size: u32,
    pub data: usize,
}

/// Outputs of the stream-set getter, written in the original order.
#[derive(Default)]
pub struct StreamGetOut {
    pub stream: usize,
    pub data: usize,
    pub vertex_count: u16,
    pub format: i32,
    pub stride: i32,
    pub usage: i32,
}

/// Stream-set getter: validates the index and record table, publishes the
/// stream and the record fields, then validates the buffer before
/// publishing the data pointer (buffer base plus the record's offset).
/// Early failures leave the already-written outputs in place, as the
/// original does.
#[allow(clippy::too_many_arguments)]
pub fn facegen_stream_get(
    record_count: u32,
    records: Option<&[StreamRecord]>,
    index: u32,
    vertex_count: u16,
    buffer_count: u16,
    buffers: &[Option<StreamBufferInfo>],
    out: &mut StreamGetOut,
) -> bool {
    if index >= record_count {
        return false;
    }
    let records = match records {
        Some(r) => r,
        None => return false,
    };
    let record = records[index as usize];
    out.stream = record.stream;
    if record.stream == 0 {
        return false;
    }
    out.vertex_count = vertex_count;
    out.format = record.format;
    out.stride = record.array_capacity;
    out.usage = record.usage;
    if record.buffer > buffer_count as u32 {
        return false;
    }
    let buffer = match buffers[record.buffer as usize] {
        Some(b) => b,
        None => return false,
    };
    if buffer.size < record.value_before_count {
        return false;
    }
    out.data = buffer.data + record.value_before_count as usize;
    true
}

/// World-to-skin transform: rotation entries in the original's field
/// order (first row of the orientation fills the first column slots).
pub struct WorldToSkin {
    pub r: [f32; 9],
    pub t: [f32; 3],
    pub scale: f32,
}

/// Build the world-to-skin transform: each orientation entry is scaled;
/// the translation is first copied, then overwritten with the translation
/// minus the global offset vector (passed in); the scale is set to one.
pub fn world_to_skin_transform(
    orientation: &[[f32; 3]; 3],
    translation: [f32; 3],
    scale: f32,
    global_offset: [f32; 3],
) -> WorldToSkin {
    let mut out = WorldToSkin {
        r: [0.0; 9],
        t: translation,
        scale: 0.0,
    };
    out.r[0] = orientation[0][0] * scale;
    out.r[1] = orientation[0][1] * scale;
    out.r[2] = orientation[0][2] * scale;
    out.r[3] = orientation[1][0] * scale;
    out.r[4] = orientation[1][1] * scale;
    out.r[5] = orientation[1][2] * scale;
    out.r[6] = orientation[2][0] * scale;
    out.r[7] = orientation[2][1] * scale;
    out.r[8] = orientation[2][2] * scale;
    out.t = [
        translation[0] - global_offset[0],
        translation[1] - global_offset[1],
        translation[2] - global_offset[2],
    ];
    out.scale = 1.0;
    out
}

/// Tridiagonalize a symmetric 3x3 matrix in place: with a significant
/// m02 the rotation is built from the normalized (m01, m02) pair; without
/// it the matrix becomes the identity pattern. Returns the branch taken.
pub fn matrix_tridiagonalize(m: &mut [f32; 9], diag: &mut [f32; 3], subd: &mut [f32; 2]) -> bool {
    let m01 = m[1];
    let m02 = m[2];
    let m11 = m[4];
    let m12 = m[5];
    let m22 = m[8];
    diag[0] = m[0];
    if m02.abs() >= 1e-08f32 {
        subd[0] = (m02 * m02 + m01 * m01).sqrt();
        let inv = 1.0 / subd[0];
        let m01n = m01 * inv;
        let m02n = m02 * inv;
        let tmp = 2.0 * m01n * m12 + m02n * (m22 - m11);
        diag[1] = m11 + m02n * tmp;
        diag[2] = m22 - m02n * tmp;
        subd[1] = m12 - m01n * tmp;
        m[0] = 1.0;
        m[1] = 0.0;
        m[2] = 0.0;
        m[3] = 0.0;
        m[6] = 0.0;
        m[4] = m01n;
        m[5] = m02n;
        m[7] = m02n;
        m[8] = -m01n;
        return true;
    }
    diag[1] = m11;
    diag[2] = m22;
    subd[0] = m01;
    subd[1] = m12;
    m[0] = 1.0;
    m[1] = 0.0;
    m[2] = 0.0;
    m[3] = 0.0;
    m[5] = 0.0;
    m[6] = 0.0;
    m[7] = 0.0;
    m[4] = 1.0;
    m[8] = 1.0;
    false
}

/// Row-major 3x3 product a * b.
pub fn mat3_mul(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

/// Euler matrix variant: the x rotation comes from the first angle and
/// occupies slot 2, the y rotation from the second angle in slot 0, the z
/// rotation from the third angle in slot 1; the result is x * (y * z).
pub fn matrix_from_euler_angles_variant(
    x_angle: f32,
    y_angle: f32,
    z_angle: f32,
    sin_cos: &mut dyn FnMut(f32) -> (f32, f32),
) -> [[f32; 3]; 3] {
    let (sx, cx) = sin_cos(x_angle);
    let x = [
        [1.0, 0.0, 0.0],
        [0.0, cx, sx],
        [0.0, -sx, cx],
    ];
    let (sy, cy) = sin_cos(y_angle);
    let y = [
        [cy, 0.0, -sy],
        [0.0, 1.0, 0.0],
        [sy, 0.0, cy],
    ];
    let (sz, cz) = sin_cos(z_angle);
    let z = [
        [cz, sz, 0.0],
        [-sz, cz, 0.0],
        [0.0, 0.0, 1.0],
    ];
    mat3_mul(&x, &mat3_mul(&y, &z))
}

/// Euler matrix: rotations are built from the second, third and first
/// angles in that order; the result is third * (first * second) in build
/// order (kMat[2] * (kMat[0] * kMat[1])).
pub fn matrix_from_euler_angles(
    angle1: f32,
    angle2: f32,
    angle3: f32,
    sin_cos: &mut dyn FnMut(f32) -> (f32, f32),
) -> [[f32; 3]; 3] {
    let (s2, c2) = sin_cos(angle2);
    let m0 = [
        [1.0, 0.0, 0.0],
        [0.0, c2, s2],
        [0.0, -s2, c2],
    ];
    let (s3, c3) = sin_cos(angle3);
    let m1 = [
        [c3, 0.0, -s3],
        [0.0, 1.0, 0.0],
        [s3, 0.0, c3],
    ];
    let (s1, c1) = sin_cos(angle1);
    let m2 = [
        [c1, s1, 0.0],
        [-s1, c1, 0.0],
        [0.0, 0.0, 1.0],
    ];
    mat3_mul(&m2, &mat3_mul(&m0, &m1))
}

/// Merge another sphere into this one: containment in either direction,
/// otherwise the center moves along the delta by (dist - diff) / (2 dist)
/// when the distance clears the epsilon constant (passed in), and the
/// radius becomes the average of dist and both radii.
pub fn sphere_merge(
    center: &mut [f32; 3],
    radius: &mut f32,
    other_center: [f32; 3],
    other_radius: f32,
    epsilon: f32,
) {
    let delta = [
        center[0] - other_center[0],
        center[1] - other_center[1],
        center[2] - other_center[2],
    ];
    let dist_sq = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
    let radius_diff = other_radius - *radius;
    let radius_diff_sq = radius_diff * radius_diff;
    if radius_diff >= 0.0 {
        if radius_diff_sq >= dist_sq {
            *center = other_center;
            *radius = other_radius;
            return;
        }
        let dist = dist_sq.sqrt();
        if dist > epsilon {
            let t = (dist - radius_diff) / (dist * 2.0);
            *center = [
                other_center[0] + delta[0] * t,
                other_center[1] + delta[1] * t,
                other_center[2] + delta[2] * t,
            ];
        }
        *radius = (dist + other_radius + *radius) * 0.5;
        return;
    }
    if !(radius_diff_sq < dist_sq) {
        return;
    }
    let dist = dist_sq.sqrt();
    if dist > epsilon {
        let t = (dist - radius_diff) / (dist * 2.0);
        *center = [
            other_center[0] + delta[0] * t,
            other_center[1] + delta[1] * t,
            other_center[2] + delta[2] * t,
        ];
    }
    *radius = (dist + other_radius + *radius) * 0.5;
}

/// Create every missing directory along a path: an existing path returns
/// at once; overlong paths fail; the standardized copy is walked from
/// after the drive prefix and leading separators, creating each prefix
/// that does not exist.
pub fn make_directories(
    path: &str,
    exists: &mut dyn FnMut(&str) -> bool,
    create: &mut dyn FnMut(&str) -> bool,
    standardize: &mut dyn FnMut(&mut Vec<u8>),
) -> bool {
    if exists(path) {
        return true;
    }
    if path.len() > 0x104 {
        return false;
    }
    let mut buf: Vec<u8> = path.as_bytes().to_vec();
    standardize(&mut buf);
    let mut n = 0usize;
    if buf.len() > 1 && buf[1] == b':' {
        n = 2;
    }
    while n < buf.len() && (buf[n] == b'\\' || buf[n] == b'/') {
        n += 1;
    }
    let mut i = n;
    while i < buf.len() {
        let c = buf[i];
        if c == b'/' || c == b'\\' {
            let prefix = String::from_utf8_lossy(&buf[..i]).into_owned();
            if !exists(&prefix) && !create(&prefix) {
                return false;
            }
        }
        i += 1;
    }
    let full = String::from_utf8_lossy(&buf).into_owned();
    exists(&full) || create(&full)
}

/// Memory stream state for the stream writer.
pub struct MemStream {
    pub buffer: Vec<u8>,
    pub pos: u32,
    pub length: u32,
    pub capacity: u32,
    pub closed: bool,
}

/// Memory stream write: closed streams take nothing. When the data does
/// not fit, the buffer grows to twice the old end when that covers the
/// request, otherwise to the used size plus the request; the high-water
/// length follows the write position.
pub fn mem_stream_write(s: &mut MemStream, data: &[u8]) -> u32 {
    if s.closed {
        return 0;
    }
    let num = data.len() as u32;
    let free_space = s.capacity - s.pos;
    if num > free_space {
        let old_end = s.capacity;
        let new_size = if num <= old_end + free_space {
            old_end * 2
        } else {
            (old_end - free_space) + num
        };
        let mut new_buffer = vec![0u8; new_size as usize];
        let keep = s.length as usize;
        new_buffer[..keep].copy_from_slice(&s.buffer[..keep]);
        s.buffer = new_buffer;
        s.capacity = new_size;
    }
    let start = s.pos as usize;
    s.buffer[start..start + data.len()].copy_from_slice(data);
    s.pos += num;
    if s.pos > s.length {
        s.length = s.pos;
    }
    num
}

/// Normalize a path in place: forward slashes become backslashes, and a
/// separator directly following another (past index 1) is dropped. The
/// original takes a possibly-null pointer; the slice form covers the
/// non-null case.
pub fn path_normalize(path: &mut Vec<u8>) -> bool {
    let mut changed = false;
    let len = path.len();
    let mut prev_slash = false;
    let mut out = 0usize;
    for i in 0..len {
        let mut c = path[i];
        if c == b'/' {
            changed = true;
            c = 0x5c;
        }
        let is_slash = c == 0x5c;
        if is_slash && prev_slash && i > 1 {
            changed = true;
        } else {
            path[out] = c;
            prev_slash = is_slash;
            out += 1;
        }
    }
    path.truncate(out);
    changed
}

/// File object state built by the file constructor.
#[derive(Default)]
pub struct FileState {
    pub total_size: u32,
    pub mode: u32,
    pub good: bool,
    pub buffer_alloc_size: u32,
    pub buffer_read_size: u32,
    pub pos: u32,
    pub buffer: usize,
    pub file: usize,
}

/// File constructor: the mode selects the read or write mode string (any
/// other mode appends); the file counts as open only when the open call
/// succeeds and returns a handle; the buffer is allocated only then and
/// only for a nonzero buffer size.
#[allow(clippy::too_many_arguments)]
pub fn file_ctor(
    state: &mut FileState,
    name: &str,
    mode: u32,
    buf_size: u32,
    init_base: &mut dyn FnMut(i32),
    open: &mut dyn FnMut(&str, &str) -> (i32, usize),
    alloc_buffer: &mut dyn FnMut(u32) -> usize,
    read_mode_string: &str,
    write_mode_string: &str,
) {
    init_base(0);
    state.total_size = 0;
    state.mode = mode;
    let open_mode = if mode == 0 {
        read_mode_string
    } else if mode == 1 {
        write_mode_string
    } else {
        "ab"
    };
    let (code, file) = open(name, open_mode);
    state.file = file;
    let opened = code == 0 && file != 0;
    state.good = opened;
    state.buffer_alloc_size = buf_size;
    state.buffer_read_size = 0;
    state.pos = 0;
    state.buffer = if opened && buf_size > 0 {
        alloc_buffer(buf_size)
    } else {
        0
    };
}

/// File seek state.
#[derive(Default)]
pub struct FileSeekState {
    pub good: bool,
    pub pos: u32,
    pub buffer_read_size: u32,
    pub mode: u32,
    pub stream_flags: u32,
    pub total_size: u32,
    pub file: usize,
}

/// File seek: a relative seek that stays inside the buffered range only
/// advances the position (adding the offset to the stream flags as the
/// original does); read-only mode adjusts the offset by the unread tail
/// before the flush and the real seek; a successful seek refreshes the
/// total size into both fields.
pub fn file_seek(
    s: &mut FileSeekState,
    offset: u32,
    whence: u32,
    flush: &mut dyn FnMut(),
    seek_file: &mut dyn FnMut(usize, u32, u32) -> i32,
    tell: &mut dyn FnMut(usize) -> u32,
) {
    if !s.good {
        return;
    }
    let mut offset = offset;
    if whence == 1 {
        let new_pos = s.pos.wrapping_add(offset);
        if (new_pos as i32) >= 0 && (new_pos as i32) < s.buffer_read_size as i32 {
            s.stream_flags = s.stream_flags.wrapping_add(offset);
            s.pos = new_pos;
            return;
        }
        if s.mode == 0 {
            offset = offset
                .wrapping_add(s.pos)
                .wrapping_sub(s.buffer_read_size);
        }
    }
    flush();
    s.good = seek_file(s.file, offset, whence) == 0;
    if s.good {
        s.total_size = tell(s.file);
        s.stream_flags = s.total_size;
    }
}

/// Filename tail copy: with a global tail string, the source name is split
/// and recomposed with that tail and interned into the destination (the
/// old string's reference is dropped unless it is the shared empty
/// string); without it, the source string itself is assigned with
/// reference counting on both sides. String identity in the original is
/// pointer identity; the seams abstract the string table operations.
#[allow(clippy::too_many_arguments)]
pub fn filename_tail_copy(
    source: &str,
    dest: &mut String,
    tail_global: Option<&str>,
    empty_string: &str,
    split_name: &mut dyn FnMut(&str, &str) -> String,
    add_string: &mut dyn FnMut(&str) -> String,
    incref: &mut dyn FnMut(&str),
    decref: &mut dyn FnMut(&str),
) {
    if let Some(tail) = tail_global {
        let composed = split_name(source, tail);
        if *dest != composed {
            let old = dest.clone();
            *dest = add_string(&composed);
            if old != empty_string {
                decref(&old);
            }
        }
    } else {
        let new_string = source.to_string();
        if *dest != new_string {
            if new_string != empty_string {
                incref(&new_string);
            }
            if *dest != empty_string {
                decref(dest);
            }
            *dest = new_string;
        }
    }
}

/// Stream write of the two active counts: the buffer is re-fetched
/// between the two writes, and each write's return value is accumulated
/// into the buffer's counter by the seam.
pub fn stream_write_counts(
    vertices_pair: [u16; 2],
    triangles_pair: [u16; 2],
    begin_write: &mut dyn FnMut(),
    get_buffer: &mut dyn FnMut() -> usize,
    write_values: &mut dyn FnMut(usize, &[u16; 2]) -> i32,
    add_written: &mut dyn FnMut(usize, i32),
) {
    begin_write();
    let buffer = get_buffer();
    let written = write_values(buffer, &vertices_pair);
    add_written(buffer, written);
    let buffer = get_buffer();
    let written = write_values(buffer, &triangles_pair);
    add_written(buffer, written);
}

/// Playback file state.
#[derive(Default)]
pub struct PlaybackState {
    pub first: f32,
    pub second: f32,
    pub third: f32,
    pub active: u8,
    pub buffer: usize,
    pub source: Option<(f32, f32)>,
}

/// Playback file open: loads the source when absent, evaluates the three
/// curve values in order, then builds the sample buffer (4, 256, 22);
/// failure reports the path unless quiet and clears the active flag.
#[allow(clippy::too_many_arguments)]
pub fn playback_file_open(
    s: &mut PlaybackState,
    path: &str,
    quiet: bool,
    option: bool,
    sample: bool,
    load_source: &mut dyn FnMut(&str, bool, bool, bool) -> bool,
    get_reader: &mut dyn FnMut() -> usize,
    eval_first: &mut dyn FnMut(f32, f32, bool) -> f32,
    eval_second: &mut dyn FnMut(f32, f32, bool) -> f32,
    eval_third: &mut dyn FnMut(f32, f32, bool) -> f32,
    make_buffer: &mut dyn FnMut(usize, f32, f32, i32, i32, i32) -> usize,
    report_error: &mut dyn FnMut(&str),
) -> bool {
    if s.source.is_none() && !load_source(path, quiet, option, false) {
        return false;
    }
    let reader = get_reader();
    let (sf, ss) = s.source.unwrap();
    let value = eval_first(sf, ss, sample);
    s.first = value;
    s.second = eval_second(value, sf, sample);
    s.third = eval_third(s.first, ss, sample);
    s.buffer = make_buffer(reader, sf, ss, 4, 256, 22);
    if s.buffer == 0 {
        if !quiet {
            report_error(path);
        }
        s.active = 0;
        return false;
    }
    true
}

/// Block endian swap: after the base load, a same-endian stream returns;
/// otherwise all twelve block words are byte-swapped in order.
pub fn block_endian_swap(
    load_base: &mut dyn FnMut(),
    same_endian: u8,
    block: Option<&mut [u32; 12]>,
    swap_word: &mut dyn FnMut(&mut u32),
) {
    load_base();
    if same_endian == 1 {
        return;
    }
    if let Some(block) = block {
        for i in 0..12 {
            swap_word(&mut block[i]);
        }
    }
}

/// Analog driver curve parameters.
#[derive(Clone, Copy, Default)]
pub struct DriverCurve {
    pub slope_down: f32,
    pub slope_up: f32,
    pub dead_zone: f32,
}

/// Analog driver output: zero inside the down slope, a dead-zone-scaled
/// ramp up to the up slope, and a second slope beyond it that reaches one
/// at full deflection; the sign follows the input.
pub fn driver_output_curve(curve: &DriverCurve, position_x: f32) -> f32 {
    let x = position_x;
    let abs_x = x.abs();
    if abs_x < curve.slope_down {
        return 0.0;
    }
    let sign = if x > 0.0 { 1.0 } else { -1.0 };
    if abs_x < curve.slope_up {
        let v = (abs_x - curve.slope_down) * curve.dead_zone;
        return v * sign;
    }
    let change_y = (curve.slope_up - curve.slope_down) * curve.dead_zone;
    let second_slope =
        (1.0 - change_y) / ((1.0 - curve.slope_down) - (curve.slope_up - curve.slope_down));
    let v = change_y + (abs_x - curve.slope_up) * second_slope;
    v * sign
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn driver_curve_regions() {
        let c = DriverCurve {
            slope_down: 0.2,
            slope_up: 0.6,
            dead_zone: 0.5,
        };
        assert_eq!(driver_output_curve(&c, 0.1), 0.0);
        assert!((driver_output_curve(&c, 0.4) - 0.1).abs() < 1e-6);
        assert!((driver_output_curve(&c, -1.0) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn euler_identity_at_zero() {
        let m = matrix_from_euler_angles(0.0, 0.0, 0.0, &mut |a| (a.sin(), a.cos()));
        assert_eq!(m, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    }

    #[test]
    fn path_normalize_collapses() {
        let mut p = b"a//b\\\\c".to_vec();
        let changed = path_normalize(&mut p);
        assert!(changed);
        assert_eq!(p, b"a\\b\\c".to_vec());
    }

    #[test]
    fn mem_stream_grows() {
        let mut s = MemStream {
            buffer: vec![0; 4],
            pos: 4,
            length: 4,
            capacity: 4,
            closed: false,
        };
        let n = mem_stream_write(&mut s, &[1, 2, 3]);
        assert_eq!(n, 3);
        assert_eq!(s.capacity, 8);
        assert_eq!(s.pos, 7);
        assert_eq!(s.length, 7);
        assert_eq!(&s.buffer[4..7], &[1, 2, 3]);
    }
}
