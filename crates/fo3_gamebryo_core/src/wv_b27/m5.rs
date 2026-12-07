//! Noise generator, a holder destructor, a field reset, the locked
//! list add, a three-phase process, two factories, and the recursive
//! material check of the 00aa0000 block.

/// Tables of the 00ab5730 noise generator.
pub struct NoiseTables {
    pub initialized: bool,
    pub perm: [i32; 514],
    pub grad: [f32; 514],
}

impl Default for NoiseTables {
    fn default() -> Self {
        NoiseTables { initialized: false, perm: [0; 514], grad: [0.0; 514] }
    }
}

/// 00ab5730: gradient noise. On first use the tables are built: the
/// permutation is the identity shuffled by the rand seam, gradients
/// are `(rand % 512 - 256) * scale`, and both tables are duplicated
/// at offset 256. The value blends the two gradient contributions
/// with the quintic curve, all in the original's float/double mix.
pub fn noise_1d(
    tables: &mut NoiseTables,
    x: f32,
    rand: &mut dyn FnMut() -> i32,
    grad_scale: f64,
    x_offset: f64,
) -> f32 {
    if !tables.initialized {
        let mut i = 0usize;
        while i < 256 {
            tables.perm[i] = i as i32;
            tables.grad[i] = ((rand() % 512 - 256) as f64 * grad_scale) as f32;
            i += 1;
        }
        while i > 1 {
            i -= 1;
            let saved = tables.perm[i];
            let j = (rand() % 256) as usize;
            tables.perm[i] = tables.perm[j];
            tables.perm[j] = saved;
        }
        for i in 0..258 {
            tables.perm[256 + i] = tables.perm[i];
            tables.grad[256 + i] = tables.grad[i];
        }
        tables.initialized = true;
    }
    let xx = (x as f64 + x_offset) as f32;
    let ip = xx as i32;
    let f = xx - ip as f32;
    let idx = (ip & 255) as usize;
    let p0 = tables.perm[idx];
    let p1 = tables.perm[(idx + 1) & 255];
    let g_a = tables.grad[p0 as usize];
    let g_b = tables.grad[p1 as usize];
    let a = g_a * f;
    let fm1 = f - 1.0f32;
    let b = g_b * fm1;
    let f2 = f as f64 * f as f64;
    let f3 = f2 * f as f64;
    let f4 = f as f64 * f3;
    let f5 = f4 * f as f64;
    let e = ((6.0 * f5 - 15.0 * f4) + 10.0 * f3) as f32;
    a + (b - a) * e
}

/// Handles held by the 00aa6590 holder.
#[derive(Default)]
pub struct Holder {
    pub thread: u32,
    pub handle10: u32,
    pub handle1c: u32,
    pub vtable: u32,
}

/// 00aa6590: holder deleting destructor: the vtable is reset, the
/// thread is suspended through the seam, the three handles close in
/// the order thread, handle1C, handle10, and flag bit 0 frees the
/// holder itself.
pub fn holder_destroy(holder: &mut Holder, flag: i32, events: &mut Vec<(&'static str, u32)>) {
    holder.vtable = 0xE89A64;
    events.push(("suspend_thread", holder.thread));
    events.push(("close_handle", holder.thread));
    events.push(("close_handle", holder.handle1c));
    events.push(("close_handle", holder.handle10));
    if (flag as u8) & 1 != 0 {
        events.push(("free_self", 0));
    }
}

/// Fields reset by 00ab8ed0.
#[derive(Default)]
pub struct ResetFields {
    pub unk00: u32,
    pub unk0c: u32,
    pub unk18: f32,
    pub unk20: f32,
    pub unk24: [u32; 3],
    pub unk30: [u32; 3],
}

/// 00ab8ed0: runs the base seam, then writes the class word, the
/// 3000 constant, two copies of the zero-point words, and two zero
/// floats.
pub fn field_reset(fields: &mut ResetFields, zero_words: [u32; 3], events: &mut Vec<&'static str>) {
    events.push("base_call");
    fields.unk00 = 0xE8B984;
    fields.unk0c = 3000;
    fields.unk24 = zero_words;
    fields.unk30 = zero_words;
    fields.unk20 = 0.0;
    fields.unk18 = 0.0;
}

/// A refcounted pointer list for the 00aaace0 add.
#[derive(Default)]
pub struct RefListState {
    pub capacity: u16,
    pub used: u16,
    pub grow: u16,
    pub slots: Vec<Option<usize>>,
}

/// 00aaace0: adds an object to the global list under the lock: the
/// temporary pointer increments the object's refs, the store seam
/// increments again and releases the displaced slot value, the
/// temporary's destruction decrements once more, and the lock
/// releases last.
pub fn locked_list_add(
    list: &mut RefListState,
    object: usize,
    events: &mut Vec<&'static str>,
) {
    events.push("lock_acquire");
    events.push("inc_ref_temp");
    let idx = list.used as usize;
    if list.used >= list.capacity {
        events.push("resize");
        list.capacity = list.grow + list.used;
    }
    if idx >= list.slots.len() {
        list.slots.resize(idx + 1, None);
    }
    events.push("inc_ref_store");
    if list.slots[idx].is_some() {
        events.push("dec_ref_old");
    }
    list.slots[idx] = Some(object);
    list.used += 1;
    events.push("dec_ref_temp");
    events.push("lock_release");
}

/// State of the 00aa6940 three-phase process.
#[derive(Default)]
pub struct PhaseState {
    pub counters: [u32; 3],
    pub field_d8: u32,
    pub field_28c: u32,
    pub count: u32,
}

/// 00aa6940: with no helper the fallback seam decides. Otherwise the
/// guard seam must pass, two threshold checks run (the second phase
/// flag comes from the first threshold), and three item loops run
/// with per-item dispatch, the middle and last loops skipping items
/// the helper lookup resolves. A state field of 2 aborts with false
/// at any loop head.
#[allow(clippy::too_many_arguments)]
pub fn three_phase(
    state: &mut PhaseState,
    has_helper: bool,
    fallback: &dyn Fn() -> bool,
    guard: &dyn Fn() -> bool,
    threshold_a: &dyn Fn() -> u32,
    threshold_b: &dyn Fn() -> u32,
    phase_b: &dyn Fn() -> bool,
    items: &[usize],
    item_field2: &dyn Fn(usize) -> i32,
    item_is_kind: &dyn Fn(usize) -> bool,
    helper_lookup: &dyn Fn(i32) -> i32,
    v20_check: &dyn Fn() -> bool,
    events: &mut Vec<(&'static str, usize)>,
) -> bool {
    if !has_helper {
        return fallback();
    }
    if !guard() {
        return false;
    }
    state.counters = [0; 3];
    events.push(("prepare", 0));
    let b = state.field_d8 >= threshold_a();
    if b && !phase_b() {
        return false;
    }
    if state.field_d8 >= threshold_b() {
        events.push(("phase_b_apply", 0));
    }
    let n = state.count;
    while state.counters[0] < n {
        if state.field_28c == 2 {
            return false;
        }
        let item = items[state.counters[0] as usize];
        if b {
            events.push(("item_v19", item));
        } else if !v20_check() {
            return false;
        }
        state.counters[0] += 1;
    }
    events.push(("phase_join", 0));
    for phase in 1..3 {
        while state.counters[phase] < n {
            if state.field_28c == 2 {
                return false;
            }
            let item = items[state.counters[phase] as usize];
            if item != 0 && item_is_kind(item) {
                let r = item_field2(item);
                if r != 0 && helper_lookup(r) != 0 {
                    state.counters[phase] += 1;
                    continue;
                }
            }
            events.push((if phase == 1 { "item_v20" } else { "item_v27" }, item));
            state.counters[phase] += 1;
        }
    }
    events.push(("finish_a", 0));
    events.push(("finish_b", 0));
    true
}

/// 00aab0e0: factory: allocates and constructs the object through
/// the seams and returns it.
pub fn factory_plain(events: &mut Vec<&'static str>) -> usize {
    events.push("alloc_object");
    events.push("construct_object");
    1
}

/// 00aa7020: factory: allocates and constructs the object, zeroing
/// its two extra fields.
pub fn factory_zeroed(events: &mut Vec<&'static str>) -> (usize, u32, u32) {
    events.push("alloc_object");
    events.push("construct_object");
    (1, 0, 0)
}

/// Seams of the 00aae800 recursive material check. Objects are
/// tokens; 0 is null.
pub struct MaterialSeams<'a> {
    pub slot30: &'a dyn Fn(usize) -> bool,
    pub exact_a: &'a dyn Fn(usize) -> bool,
    pub has_parent_world: &'a dyn Fn(usize) -> bool,
    pub modifiers: &'a dyn Fn(usize) -> Vec<usize>,
    pub exact_b: &'a dyn Fn(usize) -> bool,
    pub field3c: &'a dyn Fn(usize) -> usize,
    pub root: &'a dyn Fn(usize) -> usize,
    pub lookup: &'a dyn Fn(usize) -> bool,
    pub slot0c: &'a dyn Fn(usize) -> usize,
    pub child_count: &'a dyn Fn(usize) -> usize,
    pub child_at: &'a dyn Fn(usize, usize) -> usize,
}

/// 00aae800: recursive material check (see the module docs of the
/// scratch crate for the full trace). Log lines go through the
/// events seam with their message keys.
pub fn material_check(
    object: usize,
    material: usize,
    seams: &MaterialSeams,
    events: &mut Vec<&'static str>,
) -> bool {
    if object == 0 {
        return false;
    }
    if (seams.slot30)(object) {
        if (seams.exact_a)(object) {
            if !(seams.has_parent_world)(object) {
                events.push("log_no_world");
                return false;
            }
            for modifier in (seams.modifiers)(object) {
                if (seams.exact_b)(modifier) {
                    let target = (seams.field3c)(modifier);
                    if material != 0 && (seams.root)(modifier) != material {
                        events.push("log_root_mismatch");
                        return false;
                    }
                    return (seams.lookup)(target);
                }
            }
        }
        events.push("log_not_found");
        return false;
    }
    let node = (seams.slot0c)(object);
    if node != 0 {
        let count = (seams.child_count)(node);
        for index in 0..count {
            let child = (seams.child_at)(node, index);
            if child != 0 && !material_check(child, material, seams, events) {
                return false;
            }
        }
    }
    true
}
