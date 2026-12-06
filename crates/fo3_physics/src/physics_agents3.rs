//! Convex-list agent, multi-sphere agent and heightfield
//! agent bodies from the residual pool. The convex-list agent
//! family branches on the flag byte at offset 0x84 of the
//! agent; the collector entries build a local collector record
//! and pass its address to the worker. Workers and member
//! methods are separate work rows, reached through seam
//! closures; guards, argument order and store order follow the
//! original bodies element for element.

// ----------------------------------------------------------------
// Convex-list agent.

/// Convex-list agent state proven by this family of bodies:
/// the word at offset 8, the dispatch word at offset 0x30, the
/// word at offset 0x80 and the flag byte at offset 0x84.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConvexListAgentState {
    _pad_0x00: [u8; 8],
    /// Word at offset 8.
    pub word_0x08: i32,
    _pad_0x0c: [u8; 0x24],
    /// Word at offset 0x30, cleared by the dispatch body.
    pub word_0x30: i32,
    _pad_0x34: [u8; 0x4c],
    /// Word at offset 0x80.
    pub word_0x80: i32,
    /// Flag byte at offset 0x84.
    pub flag_0x84: u8,
}

impl ConvexListAgentState {
    /// When the flag byte at 0x84 is set, calls the worker with
    /// the argument; otherwise does nothing.
    pub fn gated_call(&self, a: i32, worker: &mut dyn FnMut(i32)) {
        if self.flag_0x84 != 0 {
            worker(a);
        }
    }

    /// When the flag byte at 0x84 is set, calls the
    /// add-potential step with the argument; otherwise does
    /// nothing.
    pub fn gated_add_potential(&self, a: i32, add_potential: &mut dyn FnMut(i32)) {
        if self.flag_0x84 != 0 {
            add_potential(a);
        }
    }

    /// When the flag byte at 0x84 is set, calls the
    /// clear-slot step with the argument; otherwise does
    /// nothing.
    pub fn gated_clear_slot(&self, a: i32, clear_slot: &mut dyn FnMut(i32)) {
        if self.flag_0x84 != 0 {
            clear_slot(a);
        }
    }

    /// When the flag byte at 0x84 is set, removes the point
    /// through the member step; otherwise calls the worker on
    /// the sub-object at offset 0x30 with the argument passed
    /// as a pointer word.
    pub fn remove_or_forward(
        &self,
        object_address: usize,
        a: i32,
        remove_point: &mut dyn FnMut(i32),
        worker: &mut dyn FnMut(usize, usize),
    ) {
        if self.flag_0x84 != 0 {
            remove_point(a);
        } else {
            worker(object_address + 0x30, a as usize);
        }
    }

    /// When the flag byte at 0x84 is clear, calls the worker on
    /// the sub-object at offset 0x30 with the pointer word read
    /// from `a + 4` (through the read seam) and the argument
    /// itself as a pointer word; when the flag is set, does
    /// nothing.
    pub fn register_if_clear(
        &self,
        object_address: usize,
        a: i32,
        read_pointer: &dyn Fn(usize) -> usize,
        worker: &mut dyn FnMut(usize, usize, usize),
    ) {
        if self.flag_0x84 == 0 {
            worker(
                object_address + 0x30,
                read_pointer((a as usize) + 4),
                a as usize,
            );
        }
    }

    /// Dispatch body: calls the worker with the address of the
    /// sub-object at offset 0x30, the word at 0x80, the word at
    /// 8 and the argument, in that order; then stores 0 into
    /// the word at 0x30 and stores 1 into the flag byte at
    /// 0x84, in that order.
    pub fn dispatch_and_mark(
        &mut self,
        object_address: usize,
        a: i32,
        worker: &mut dyn FnMut(usize, i32, i32, i32),
    ) {
        worker(object_address + 0x30, self.word_0x80, self.word_0x08, a);
        self.word_0x30 = 0;
        self.flag_0x84 = 1;
    }
}

/// Convex-list agent four-integer entry: forwards all four
/// integer arguments unchanged to its worker.
pub fn convex_list_agent_int_entry(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    worker: &mut dyn FnMut(i32, i32, i32, i32),
) {
    worker(a, b, c, d);
}

/// Convex-list agent four-pointer entry: forwards all four
/// pointer arguments unchanged to its worker.
pub fn convex_list_agent_ptr_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    worker(a, b, c, d);
}

/// Collector built by the convex-list collector entry: a local
/// record holding the filter word it was constructed with.
#[derive(Debug, Clone, Copy, Default)]
pub struct ConvexListCollector {
    /// The filter word handed to the collector's constructor.
    pub filter: i32,
}

/// Convex-list collector entry: builds a collector from the
/// filter word, then calls the worker with the arguments
/// swapped back into (a, b, c) order — the entry's own
/// parameters arrive as (b, a, c) — and the collector by value.
pub fn convex_list_collector_entry(
    b: usize,
    a: usize,
    c: usize,
    filter: i32,
    worker: &mut dyn FnMut(usize, usize, usize, ConvexListCollector),
) {
    let collector = ConvexListCollector { filter };
    worker(a, b, c, collector);
}

// ----------------------------------------------------------------
// Multi-sphere agent.

/// Collector built by the multi-sphere entry: a local record
/// holding the filter word it was constructed with.
#[derive(Debug, Clone, Copy, Default)]
pub struct MultiSphereCollector {
    /// The filter word handed to the collector's constructor.
    pub filter: i32,
}

/// Multi-sphere collector entry: builds a collector from the
/// filter word, then calls the worker with the second argument
/// first, then the first, then the third, and the collector's
/// address last.
pub fn multi_sphere_collector_entry(
    first: usize,
    second: usize,
    third: usize,
    filter: i32,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    let collector = MultiSphereCollector { filter };
    worker(second, first, third, &collector as *const MultiSphereCollector as usize);
}

// ----------------------------------------------------------------
// Heightfield agent.

/// Heightfield agent process entry: forwards all four pointer
/// arguments unchanged to the process worker.
pub fn heightfield_agent_process_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    worker(a, b, c, d);
}

/// Heightfield agent linear-cast entry: forwards all five
/// pointer arguments unchanged to the linear-cast worker.
pub fn heightfield_agent_linear_cast_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    e: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize, usize),
) {
    worker(a, b, c, d, e);
}

/// Heightfield agent get-penetrations entry: forwards all four
/// pointer arguments unchanged to the penetrations worker.
pub fn heightfield_agent_penetrations_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    worker(a, b, c, d);
}

/// Collector built by the heightfield collector entry: a local
/// record holding the data word it was constructed with.
#[derive(Debug, Clone, Copy, Default)]
pub struct HeightfieldCollector {
    /// The data word handed to the collector's constructor.
    pub data: i32,
}

/// Heightfield collector entry: builds a collector from the
/// data word, then calls the penetrations worker with the
/// second argument first, then the first, then the third, and
/// the collector's address last.
pub fn heightfield_collector_entry(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    data: i32,
    worker: &mut dyn FnMut(i32, i32, i32, usize),
) {
    let collector = HeightfieldCollector { data };
    worker(arg2, arg1, arg3, &collector as *const HeightfieldCollector as usize);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gated_calls_respect_flag() {
        use std::cell::Cell;
        let mut state = ConvexListAgentState::default();
        let calls = Cell::new(0);
        let mut w = |_: i32| calls.set(calls.get() + 1);
        state.gated_call(5, &mut w);
        assert_eq!(calls.get(), 0);
        state.flag_0x84 = 1;
        state.gated_call(5, &mut w);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn dispatch_and_mark_stores_in_order() {
        let mut state = ConvexListAgentState { word_0x08: 8, word_0x80: 80, word_0x30: 30, ..Default::default() };
        let mut seen = (0usize, 0i32, 0i32, 0i32);
        {
            let mut w = |addr: usize, x: i32, y: i32, v: i32| seen = (addr, x, y, v);
            state.dispatch_and_mark(0x2000, 4, &mut w);
        }
        assert_eq!(seen, (0x2030, 80, 8, 4));
        assert_eq!(state.word_0x30, 0);
        assert_eq!(state.flag_0x84, 1);
    }

    #[test]
    fn collector_entry_swaps_first_two() {
        let mut seen = (0usize, 0usize, 0usize, 0i32);
        let mut w = |a: usize, b: usize, c: usize, col: ConvexListCollector| {
            seen = (a, b, c, col.filter)
        };
        convex_list_collector_entry(1, 2, 3, 9, &mut w);
        assert_eq!(seen, (2, 1, 3, 9));
    }
}

impl Default for ConvexListAgentState {
    fn default() -> Self {
        // Every field is a plain number or byte block, so the
        // all-zero value is a valid default.
        unsafe { std::mem::zeroed() }
    }
}
