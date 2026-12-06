//! Agent entry thunks and small forwards for the bv-tree stream,
//! list and box agents, plus the GJK base-agent helpers.

/// Five-argument entry thunk: forwards everything unchanged.
pub fn agent_entry5(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    e: usize,
    impl_: &mut dyn FnMut(usize, usize, usize, usize, usize),
) {
    impl_(a, b, c, d, e);
}

/// Four-argument entry thunk: forwards everything unchanged.
pub fn agent_entry4(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    impl_: &mut dyn FnMut(usize, usize, usize, usize),
) {
    impl_(a, b, c, d);
}

/// Four int arguments forwarded unchanged.
pub fn agent_entry4_ints(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    impl_: &mut dyn FnMut(i32, i32, i32, i32),
) {
    impl_(a, b, c, d);
}

/// Five int arguments forwarded unchanged.
pub fn agent_entry5_ints(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    impl_: &mut dyn FnMut(i32, i32, i32, i32, i32),
) {
    impl_(a, b, c, d, e);
}

/// An indexed-value entry: an object pointer (possibly zero).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct IndexedEntry {
    pub object: usize,
}

/// Notifies every entry with a non-null object through its ninth
/// virtual slot, in container order.
pub fn notify_indexed_entries(entries: &[IndexedEntry], value: i32, notify: &mut dyn FnMut(usize, i32)) {
    for entry in entries {
        if entry.object != 0 {
            notify(entry.object, value);
        }
    }
}

/// An agent state with a worker subobject at offset 0x30 and two
/// argument words at offsets 8 and 12.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct StreamAgentState {
    pub pad_0x00: [u8; 0x08],
    pub word_0x08: i32,
    pub word_0x0c: i32,
    pub pad_0x10: [u8; 0x20],
    pub subobject_offset: usize,
}

impl StreamAgentState {
    fn base(&self) -> usize {
        self as *const Self as usize
    }

    /// Calls the worker on the subobject at +0x30 with two floats
    /// and a pointer.
    pub fn call_subobject_floats(&self, a: f32, b: f32, c: usize, worker: &mut dyn FnMut(usize, f32, f32, usize)) {
        worker(self.base() + 0x30, a, b, c);
    }

    /// Calls the worker on the subobject at +0x30 with the int
    /// value reinterpreted as a pointer.
    pub fn call_subobject_value(&self, value: i32, worker: &mut dyn FnMut(usize, usize)) {
        worker(self.base() + 0x30, value as usize);
    }

    /// Runs the stream worker with the subobject address and the
    /// two stored words, then finishes with 1.
    pub fn run_and_finish(
        &self,
        value: i32,
        worker: &mut dyn FnMut(usize, i32, i32, i32),
        finish: &mut dyn FnMut(i32),
    ) {
        worker(self.base() + 0x30, self.word_0x0c, self.word_0x08, value);
        finish(1);
    }
}

/// Builds a collector from the data argument, then calls the
/// penetrations worker with the first two arguments swapped.
pub fn collector_swapped_call(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    data: i32,
    make_collector: &mut dyn FnMut(i32) -> usize,
    worker: &mut dyn FnMut(i32, i32, i32, usize),
) {
    let collector = make_collector(data);
    worker(arg2, arg1, arg3, collector);
}

/// Builds the flip collector, stores the payload in it, then
/// processes with the first two arguments swapped.
pub fn flip_collector_process(
    object: usize,
    a1: usize,
    a2: usize,
    a3: usize,
    payload: usize,
    make_collector: &mut dyn FnMut() -> usize,
    store_payload: &mut dyn FnMut(usize, usize),
    process: &mut dyn FnMut(usize, usize, usize, usize, usize),
) {
    let collector = make_collector();
    store_payload(collector, payload);
    process(object, a2, a1, a3, collector);
}

/// Calls the search target with the first two arguments swapped
/// and returns its result.
pub fn swapped_search_call(
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    target: &mut dyn FnMut(i32, i32, i32, i32) -> u32,
) -> i32 {
    let result = target(arg1 as i32, arg0 as i32, arg2 as i32, arg3 as i32);
    result as i32
}

/// A list-agent state with its worker subobject at offset 0x10.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ListAgentState {
    pub pad_0x00: [u8; 0x08],
    pub word_0x08: i32,
    pub word_0x0c: i32,
    pub pad_0x10: [u8; 0x08],
    pub subobject_offset: usize,
}

impl ListAgentState {
    fn base(&self) -> usize {
        self as *const Self as usize
    }

    /// Forwards a pointer argument to the worker at +0x10.
    pub fn forward_pointer(&self, arg: usize, worker: &mut dyn FnMut(usize, usize)) {
        worker(self.base() + 0x10, arg);
    }

    /// Forwards two floats and an int to the worker at +0x10.
    pub fn forward_floats(&self, a: f32, b: f32, v: i32, worker: &mut dyn FnMut(usize, f32, f32, i32)) {
        worker(self.base() + 0x10, a, b, v);
    }

    /// Forwards the argument's second word and the argument itself
    /// to the worker at +0x10.
    pub fn forward_arg(&self, arg_word4: i32, arg: usize, worker: &mut dyn FnMut(usize, i32, usize)) {
        worker(self.base() + 0x10, arg_word4, arg);
    }

    /// Runs the stream worker with the subobject at +0x10 and the
    /// two stored words, then calls the first virtual slot with 1.
    pub fn run_and_finish(
        &self,
        value: i32,
        worker: &mut dyn FnMut(usize, i32, i32, i32),
        finish: &mut dyn FnMut(i32),
    ) {
        worker(self.base() + 0x10, self.word_0x0c, self.word_0x08, value);
        finish(1);
    }
}

/// The GJK base agent's boolean notification: when the object
/// exists, it re-dispatches to itself with true (the derived
/// implementation answers there).
pub fn gsk_base_notify(object: usize, redispatch: &mut dyn FnMut()) {
    if object != 0 {
        redispatch();
    }
}

/// The GJK base state reset: the field at 0x18 takes the shared
/// global float and the sixteen bytes at 0x20 are zeroed.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct GskBaseState {
    pub pad_0x00: [u8; 0x18],
    pub field_0x18: f32,
    pub pad_0x1c: [u8; 0x04],
    pub block_0x20: [u8; 0x10],
}

impl GskBaseState {
    pub fn reset(&mut self, global_value: f32) {
        self.field_0x18 = global_value;
        self.block_0x20 = [0; 0x10];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notify_skips_null_objects() {
        let entries = [IndexedEntry { object: 0 }, IndexedEntry { object: 5 }, IndexedEntry { object: 7 }];
        let mut seen = Vec::new();
        {
            let mut notify = |o: usize, v: i32| seen.push((o, v));
            notify_indexed_entries(&entries, 3, &mut notify);
        }
        assert_eq!(seen, [(5, 3), (7, 3)]);
    }

    #[test]
    fn reset_zeroes_block() {
        let mut s = GskBaseState { block_0x20: [9; 16], ..Default::default() };
        s.reset(1.25);
        assert_eq!(s.field_0x18, 1.25);
        assert_eq!(s.block_0x20, [0; 16]);
    }
}
