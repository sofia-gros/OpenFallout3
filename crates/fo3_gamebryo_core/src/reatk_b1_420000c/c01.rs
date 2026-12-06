//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c01.rs
use crate::reatk_b1_420000c::chain::Chain;

#[cfg(test)]
#[path = "c01_tests.rs"]
mod tests;

/// 0x0042b600: set allocation tag 9 (restoring the old value afterwards),
/// call the per-item setter with `value` on every node in order, return the
/// number of nodes visited.
pub fn notify_all(chain: &Chain, value: i32, tag: &mut i32,
                  visit: &mut dyn FnMut(u32, i32, i32)) -> i32 {
    let saved = *tag;
    *tag = 9;
    let mut count = 0i32;
    for &item in &chain.items {
        visit(item, value, *tag);
        count += 1;
    }
    *tag = saved;
    count
}

/// A queued reference awaiting processing (0x0042e4f0).
pub struct QueuedRef {
    pub state: i32,
    pub memory_context: i32,
    pub ref_id: u32,
    /// Parent cell id, 0 = none.
    pub cell: u32,
    /// Model id from the model entry, if any.
    pub model: Option<u32>,
}

/// 0x0042e4f0: under the saved memory context, unless canceled (state 6):
/// if the ref is neither disabled nor deleted and its cell is loaded, load
/// its model (when it has one) and queue a task; then always remove the
/// reference, and when it has a cell release the ref lock and, if the ref
/// check passes, the script-run count. The context is restored on exit.
#[allow(clippy::too_many_arguments)]
pub fn process_queued(q: &QueuedRef, ctx: &mut i32,
                      event: &mut dyn FnMut(&str),
                      is_disabled: &mut dyn FnMut(u32) -> bool,
                      is_deleted: &mut dyn FnMut(u32) -> bool,
                      cell_loaded: &mut dyn FnMut(u32) -> bool,
                      ref_check: &mut dyn FnMut(u32) -> bool) {
    let saved = *ctx;
    *ctx = q.memory_context;
    if q.state != 6 {
        let disabled = is_disabled(q.ref_id) || is_deleted(q.ref_id);
        if !disabled && cell_loaded(q.cell) {
            if let Some(model) = q.model {
                event(&format!("load_model:{}:{}", q.ref_id, model));
            }
            event(&format!("queue_task:{}:{}", q.ref_id, q.cell));
        }
        event(&format!("remove_ref:{}", q.ref_id));
        if q.cell != 0 {
            event(&format!("release_lock:{}", q.cell));
            if ref_check(q.ref_id) {
                event(&format!("release_script:{}", q.cell));
            }
        }
    }
    *ctx = saved;
}

/// 0x0043c230: return the singleton, creating it under heap context 0x21
/// (restored afterwards) when it does not exist yet.
pub fn get_or_create_singleton(slot: &mut Option<u32>, ctx: &mut i32,
                               create: impl FnOnce(i32) -> u32) -> u32 {
    if slot.is_none() {
        let saved = *ctx;
        *ctx = 0x21;
        *slot = Some(create(*ctx));
        *ctx = saved;
    }
    slot.unwrap()
}

/// One map iteration source for 0x00431ba0: each call yields the next value
/// (or None) and sets flag bit 2 on the iterator when exhausted.
pub trait MapSource {
    fn next(&mut self, flags: &mut u8) -> Option<u32>;
}

fn drain_one(map: &mut dyn MapSource, submit: &mut dyn FnMut(u32)) {
    let mut flags = 0u8;
    loop {
        if let Some(v) = map.next(&mut flags) {
            submit(v);
        }
        if flags & 2 != 0 { break; }
    }
}

/// 0x00431ba0: begin, drain the first map submitting each value with flag 0,
/// switch the source mode to 0, drain the second and third maps the same
/// way, then call slot 0x50 and finish.
#[allow(clippy::too_many_arguments)]
pub fn drain_three_maps(begin: &mut dyn FnMut(),
                        m1: &mut dyn MapSource, m2: &mut dyn MapSource, m3: &mut dyn MapSource,
                        submit: &mut dyn FnMut(u32),
                        source_mode: &mut dyn FnMut(i32),
                        slot50: &mut dyn FnMut(), end: &mut dyn FnMut()) {
    begin();
    drain_one(m1, submit);
    source_mode(0);
    drain_one(m2, submit);
    drain_one(m3, submit);
    slot50();
    end();
}
