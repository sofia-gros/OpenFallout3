//! Convex-list, sphere and heightfield agent small bodies: guarded
//! slot calls, collector-building forwards and cleanup sequences.

/// Cleanup: release all entries, then run the deleting destructor
/// through the table.
pub fn gskf_cleanup(
    entries: usize,
    field8: usize,
    arg: usize,
    object: usize,
    release_all: &mut dyn FnMut(usize, usize, usize),
    table_dtor: &mut dyn FnMut(usize, i32),
) {
    release_all(entries, field8, arg);
    table_dtor(object, 1);
}

/// The GSK agent factory: a nonzero third value allocates the
/// large block (0x80) and runs the three-argument initializer;
/// otherwise the small block (0x30) and the zero-third initializer.
pub fn gsk_agent_factory(
    a: i32,
    b: i32,
    c: i32,
    allocate: &mut dyn FnMut(u32) -> usize,
    init_large: &mut dyn FnMut(usize, i32, i32, i32) -> usize,
    init_small: &mut dyn FnMut(usize, i32, i32, i32) -> usize,
) -> usize {
    if c != 0 {
        return init_large(allocate(0x80), a, b, c);
    }
    init_small(allocate(0x30), a, b, 0)
}

/// An agent with an inner object at offset 8 and an index word at
/// offset 12: when the index is not the 0xffff sentinel, the inner
/// object's slot-0x14 call runs with the index and the argument;
/// the finish call always runs.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct IndexedInnerAgent {
    pub pad_0x00: [u8; 0x08],
    pub inner: usize,
    pub index: i32,
}

impl IndexedInnerAgent {
    pub fn dispatch_indexed(
        &self,
        arg: i32,
        inner_call: &mut dyn FnMut(usize, i32, i32),
        finish: &mut dyn FnMut(i32),
    ) {
        let idx = self.index;
        if (idx as u16) != 0xffff {
            inner_call(self.inner, idx, arg);
        }
        finish(1);
    }
}

/// The sphere-triangle variant: the flags word is an unsigned
/// short; the inner call is slot 0x14 and the finish call slot 0.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct FlaggedInnerAgent {
    pub inner: usize,
    pub pad_0x04: [u8; 0x04],
    pub flags: u16,
}

impl FlaggedInnerAgent {
    pub fn dispatch_flagged(
        &self,
        param: usize,
        inner_call: &mut dyn FnMut(usize, u16, usize),
        finish: &mut dyn FnMut(i32),
    ) {
        if self.flags != 0xFFFF {
            inner_call(self.inner, self.flags, param);
        }
        finish(1);
    }
}

/// The convex-list agent state: argument words at offsets 8 and
/// 0x80, a worker subobject at 0x30 and the mode byte at 0x84.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConvexListAgentState {
    pub pad_0x00: [u8; 0x08],
    pub word_0x08: i32,
    pub pad_0x0c: [u8; 0x24],
    pub subobject_first_word: i32,
    pub pad_0x34: [u8; 0x4c],
    pub word_0x80: i32,
    pub mode_byte: u8,
    pub pad_0x85: [u8; 0x03],
}

impl ConvexListAgentState {
    fn base(&self) -> usize {
        self as *const Self as usize
    }

    /// When the mode byte is set, forward to the plain worker.
    pub fn guarded_call(&self, a: i32, worker: &mut dyn FnMut(i32)) {
        if self.mode_byte != 0 {
            worker(a);
        }
    }

    /// When the mode byte is set, forward to the add-potential
    /// worker.
    pub fn guarded_add_potential(&self, a: i32, worker: &mut dyn FnMut(i32)) {
        if self.mode_byte != 0 {
            worker(a);
        }
    }

    /// When the mode byte is set, clear the slot by id.
    pub fn guarded_clear_slot(&self, a: i32, worker: &mut dyn FnMut(i32)) {
        if self.mode_byte != 0 {
            worker(a);
        }
    }

    /// Mode byte set: remove the point. Clear: forward the value
    /// as a pointer to the subobject worker at +0x30.
    pub fn remove_or_forward(
        &self,
        a: i32,
        remove_point: &mut dyn FnMut(i32),
        worker: &mut dyn FnMut(usize, usize),
    ) {
        if self.mode_byte != 0 {
            remove_point(a);
        } else {
            worker(self.base() + 0x30, a as usize);
        }
    }

    /// Mode byte clear only: forward the argument's second word
    /// and the argument itself to the worker at +0x30.
    pub fn forward_arg_when_clear(
        &self,
        a: usize,
        arg_second_word: usize,
        worker: &mut dyn FnMut(usize, usize, usize),
    ) {
        if self.mode_byte == 0 {
            worker(self.base() + 0x30, arg_second_word, a);
        }
    }

    /// Runs the stream worker with the stored words, zeroes the
    /// subobject's first word and sets the mode byte.
    pub fn run_and_set_mode(&mut self, a: i32, worker: &mut dyn FnMut(usize, i32, i32, i32)) {
        worker(self.base() + 0x30, self.word_0x80, self.word_0x08, a);
        self.subobject_first_word = 0;
        self.mode_byte = 1;
    }

}

/// Builds a collector from the filter and calls the worker with
/// the first two pointer arguments swapped.
pub fn collector_swap_call(
    first: usize,
    second: usize,
    third: usize,
    filter: i32,
    make_collector: &mut dyn FnMut(i32) -> usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    let collector = make_collector(filter);
    worker(second, first, third, collector);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factory_branches() {
        let mut alloc = |n: u32| n as usize;
        let mut big = |p: usize, a: i32, b: i32, c: i32| p + (a + b + c) as usize;
        let mut small = |p: usize, a: i32, b: i32, c: i32| p + (a + b + c) as usize;
        assert_eq!(gsk_agent_factory(1, 2, 3, &mut alloc, &mut big, &mut small), 0x80 + 6);
        assert_eq!(gsk_agent_factory(1, 2, 0, &mut alloc, &mut big, &mut small), 0x30 + 3);
    }

    #[test]
    fn indexed_dispatch_sentinel() {
        use std::cell::Cell;
        let agent = IndexedInnerAgent { inner: 9, index: -1, ..Default::default() };
        let calls = Cell::new(0);
        let mut inner = |_: usize, _: i32, _: i32| calls.set(calls.get() + 1);
        let mut fin = |_: i32| calls.set(calls.get() + 10);
        agent.dispatch_indexed(5, &mut inner, &mut fin);
        assert_eq!(calls.get(), 10);
    }
}

impl Default for ConvexListAgentState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
