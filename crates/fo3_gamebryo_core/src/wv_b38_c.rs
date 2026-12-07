//! Guarded forwards and job flows drafted from the 0x00de0000 canon
//! block (ledger G351). Unported callees are received as named seams
//! (closures); each function preserves the trace's guard conditions,
//! call order, and field stores exactly.

/// Original address 0x004553b0: run the base construction seam,
/// then, when the first registry global exists, its register seam,
/// then, when the second registry global exists, its register seam,
/// and finally set the 0x4000 bit of the flags word at offset 0x08.
pub fn init_with_registries(
    flags08: &mut i32,
    base: &dyn Fn(),
    registry_a: Option<&dyn Fn()>,
    registry_b: Option<&dyn Fn()>,
) {
    base();
    if let Some(f) = registry_a {
        f();
    }
    if let Some(f) = registry_b {
        f();
    }
    *flags08 |= 0x4000;
}

/// Original address 0x00619570: when the singleton exists and its
/// enabled flag is set, forward the object to the notify seam.
pub fn notify_when_enabled(singleton_present: bool, enabled: bool, notify: &dyn Fn()) {
    if singleton_present && enabled {
        notify();
    }
}

/// Original address 0x007985d0: when a current entry exists and the
/// table entry at its key does not hold that same entry, clear the
/// current entry. Keys and entry identities are opaque tokens.
pub fn validate_current_entry(
    current: &mut Option<usize>,
    table_entries: &[usize],
    key_of: &dyn Fn(usize) -> usize,
) {
    if let Some(cur) = *current {
        if table_entries[key_of(cur)] != cur {
            *current = None;
        }
    }
}

/// Opaque transform token for the 0x00a66d50 trace; the identity
/// store is the only state the trace observes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformToken {
    pub identity: bool,
}

/// Original address 0x00a66d50: set the local transform to identity,
/// run the prepare seam, set the output size to 0, then run the
/// gather seam with the shape, the transform, and the output.
pub fn collect_points(
    prepare: &dyn Fn(),
    output_size: &mut i32,
    gather: &dyn Fn(&TransformToken),
) {
    let mut transform = TransformToken::default();
    transform.identity = true;
    prepare();
    *output_size = 0;
    gather(&transform);
}

/// Original address 0x00a7ccf0: run the register seam first, then OR
/// the entry type into the state flags byte reached through the
/// owner.
pub fn set_owner_state_flags(register: &dyn Fn(), state_flags: &mut u8, entry_type: u8) {
    register();
    *state_flags |= entry_type;
}

/// Original address 0x00de81a0: when the object exists, forward the
/// argument through the call seam.
pub fn forward_when_present(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00de8570: when the target exists and the
/// index is nonzero, run the call seam (which receives the target's
/// field at offset 0x08 inside the seam).
pub fn call_when_indexed(present: bool, index: i32, call: &dyn Fn()) {
    if present {
        if index != 0 {
            call();
        }
    }
}

/// Original address 0x00df6440: when the handler exists, handle the
/// value through the seam.
pub fn handle_when_present(present: bool, handle: &dyn Fn()) {
    if present {
        handle();
    }
}

/// Original address 0x00dfc770: identical trace to 0x00df6440.
pub fn handle_when_present_twin(present: bool, handle: &dyn Fn()) {
    if present {
        handle();
    }
}

/// Original address 0x00dfb290: when the object exists, forward the
/// argument through the seam.
pub fn forward_arg_when_present(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00dfb390: when the helper exists, call the
/// helper at offset 0 first, then the helper at offset 4, with the
/// same value.
pub fn call_both_helpers(present: bool, first: &dyn Fn(), second: &dyn Fn()) {
    if present {
        first();
        second();
    }
}

/// Original address 0x00dfb3d0: when the object exists, forward the
/// argument through the seam.
pub fn forward_when_present_b3d0(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00dfb430: when the object exists, run the
/// init seam with the argument.
pub fn init_when_present(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00dfb490: call the method seam on the object
/// shifted by 4 first, then on the object itself.
pub fn call_shifted_then_self(call: &dyn Fn(bool)) {
    call(true);
    call(false);
}

/// Original address 0x00dfb950: when the callee exists, forward the
/// second argument through the seam.
pub fn forward_second_when_present(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00dfb9d0: when the pointed-to object exists,
/// run its remove-reference seam, then clear the pointer.
pub fn release_and_clear(pointer: &mut Option<usize>, remove_reference: &dyn Fn()) {
    if pointer.is_some() {
        remove_reference();
        *pointer = None;
    }
}

/// Original address 0x00dfba50: when the object exists, forward the
/// argument through the seam.
pub fn forward_when_present_ba50(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00dfbbf0: when the object exists, call the
/// helper seam with the argument.
pub fn call_helper_when_present(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00dfbc30: when the target exists, call the
/// helper seam (on the helper at offset 4) with the argument.
pub fn call_shifted_helper_when_present(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00dfbc70: call the method seam on the object
/// shifted by 4 (no guard, no self call).
pub fn call_shifted_only(call: &dyn Fn()) {
    call();
}

/// Original address 0x00dfbc80: when the helper exists, dispatch
/// the value through the seam.
pub fn dispatch_when_present(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00dfc3b0: run the target's run seam
/// unconditionally.
pub fn run_target(call: &dyn Fn()) {
    call();
}

/// Original address 0x00dfc810: when the object exists, process the
/// data through the seam.
pub fn process_when_present(present: bool, call: &dyn Fn()) {
    if present {
        call();
    }
}

/// Original address 0x00df6f80: mark the begin timer label, run the
/// closest-points seam (which reads the job's fields at 0x18, 0x28,
/// 0x2c inside the seam), mark the end label, then run the process
/// callback seam.
pub fn run_query_job(timer: &dyn Fn(&str), work: &dyn Fn(), callback: &dyn Fn()) {
    timer("TtCollQueryPairGetClosestPoints");
    work();
    timer("Et");
    callback();
}

/// Original address 0x00df7a90: for type tags 0 through 5, decrement
/// the reference count and, when it reaches 0, run the release seam;
/// other tags do nothing. Always returns 1.
pub fn release_typed_ref(type_tag: u8, ref_count: &mut i32, release: &dyn Fn()) -> i32 {
    match type_tag {
        0 | 1 | 2 | 3 | 4 | 5 => {
            *ref_count -= 1;
            if *ref_count == 0 {
                release();
            }
        }
        _ => {}
    }
    1
}

/// Original address 0x00df7ad0: copy the job entry (16-byte block
/// copy seam), then dispatch on the sub-type: 3, 4, 0, 1, 2 run the
/// matching split seam and return its result; anything else
/// returns 0.
pub fn split_job(sub_type: u8, copy: &dyn Fn(), splits: &[&dyn Fn() -> i32; 5]) -> i32 {
    copy();
    match sub_type {
        3 => splits[3](),
        4 => splits[4](),
        0 => splits[0](),
        1 => splits[1](),
        2 => splits[2](),
        _ => 0,
    }
}

/// Job fields touched by the 0x00df7c00 trace.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExecuteJobFields {
    pub has_m20: bool,
    pub field_48: i32,
    pub field_50: i32,
}

/// Original address 0x00df7c00: write the first timer command seam,
/// zero fields 0x48 and 0x50, run the first worker seam when the
/// job's field at 0x20 is set and the second worker seam otherwise,
/// write the second timer command seam, and return the process
/// callback seam's result.
pub fn execute_job(
    timer: &dyn Fn(),
    job: &mut ExecuteJobFields,
    worker_a: &dyn Fn(&mut ExecuteJobFields),
    worker_b: &dyn Fn(&mut ExecuteJobFields),
    callback: &dyn Fn() -> i32,
) -> i32 {
    timer();
    job.field_48 = 0;
    job.field_50 = 0;
    if job.has_m20 {
        worker_a(job);
    } else {
        worker_b(job);
    }
    timer();
    callback()
}

/// Original address 0x00df7d60: write the first timer command seam,
/// run the mix seam producing the out value, store it through the
/// job's out pointer, write the second timer command seam, and
/// return the finish seam's result.
pub fn finish_job_with_pair(
    timer: &dyn Fn(),
    mix: &dyn Fn() -> i32,
    out_slot: &mut i32,
    finish: &dyn Fn() -> i32,
) -> i32 {
    timer();
    let out = mix();
    *out_slot = out;
    timer();
    finish()
}

/// Original address 0x00df9840: when the field at offset 0x18
/// exists, add 1 to it (interlocked add; the old value is unused);
/// when the field at offset 0x10 exists, run the add seam with 1.
pub fn add_references(field18: Option<&mut i32>, field10_present: bool, add: &dyn Fn()) {
    if let Some(v) = field18 {
        *v += 1;
    }
    if field10_present {
        add();
    }
}
