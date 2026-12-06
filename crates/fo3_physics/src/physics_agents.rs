//! Collision-agent entry thunks and small agent bodies from
//! the residual pool. These are the registered agent entry
//! points: most forward their arguments unchanged (a few swap
//! two arguments or offset the object pointer) to a worker that
//! is a separate work row, reached here through a seam closure.
//! The forwarding shape — argument order, offsets, extra calls
//! and their order — follows the original bodies element for
//! element.

// ----------------------------------------------------------------
// BV-tree agent entries.

/// BV-tree agent process entry: forwards all four pointer
/// arguments unchanged to the process worker.
pub fn bv_tree_agent_process_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    worker(a, b, c, d);
}

/// BV-tree agent get-penetrations entry: forwards all four
/// pointer arguments unchanged to the penetrations worker.
pub fn bv_tree_agent_penetrations_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    worker(a, b, c, d);
}

/// BV-tree agent linear-cast entry: forwards all five pointer
/// arguments unchanged to the linear-cast worker.
pub fn bv_tree_agent_linear_cast_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    e: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize, usize),
) {
    worker(a, b, c, d, e);
}

/// Indexed-value table sweep: walks the entries in order and,
/// for each entry that holds an object, calls the object's
/// slot-9 method with the argument. Entries are modeled as
/// optional slot-9 seams in table order.
pub fn indexed_value_table_notify(entries: &mut [Option<&mut dyn FnMut(i32)>], a: i32) {
    for entry in entries.iter_mut() {
        if let Some(object) = entry {
            object(a);
        }
    }
}

// ----------------------------------------------------------------
// BV-tree stream agent entries.

/// Stream-agent operation adapter: forwards all five pointer
/// arguments unchanged to the linear-cast worker.
pub fn bv_tree_stream_adapter_forward(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    e: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize, usize),
) {
    worker(a, b, c, d, e);
}

/// Stream-agent process entry: forwards all four pointer
/// arguments unchanged to the process worker.
pub fn bv_tree_stream_process_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    worker(a, b, c, d);
}

/// Stream-agent get-penetrations entry: forwards all four
/// pointer arguments unchanged to the penetrations worker.
pub fn bv_tree_stream_penetrations_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    worker(a, b, c, d);
}

/// Stream-agent timed forward: calls the worker on the
/// sub-object at offset 0x30 with the two floats and the
/// pointer, in that order.
pub fn bv_tree_stream_timed_forward(
    object_address: usize,
    a: f32,
    b: f32,
    c: usize,
    worker: &mut dyn FnMut(usize, f32, f32, usize),
) {
    worker(object_address + 0x30, a, b, c);
}

/// Stream-agent value forward: calls the worker on the
/// sub-object at offset 0x30 with the integer value passed as a
/// pointer word.
pub fn bv_tree_stream_value_forward(
    object_address: usize,
    value: i32,
    worker: &mut dyn FnMut(usize, usize),
) {
    worker(object_address + 0x30, value as usize);
}

/// Stream-agent state proven by the dispatch body: the words
/// at offsets 0x08 and 0x0c and the sub-object at offset 0x30.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct BvTreeStreamDispatch {
    _pad_0x00: [u8; 8],
    /// Word at offset 0x08.
    pub word_0x08: i32,
    /// Word at offset 0x0c.
    pub word_0x0c: i32,
}

impl BvTreeStreamDispatch {
    /// Calls the dispatch worker with the address of the
    /// sub-object at offset 0x30, the word at 0x0c, the word at
    /// 0x08 and the value, in that order; then calls the finish
    /// step with the constant 1.
    pub fn dispatch(
        &self,
        object_address: usize,
        value: i32,
        worker: &mut dyn FnMut(usize, i32, i32, i32),
        finish: &mut dyn FnMut(i32),
    ) {
        worker(object_address + 0x30, self.word_0x0c, self.word_0x08, value);
        finish(1);
    }
}

/// Collector built by the stream-agent entry: a local record
/// holding the data word it was constructed with.
#[derive(Debug, Clone, Copy, Default)]
pub struct StreamEntryCollector {
    /// The data word handed to the collector's constructor.
    pub data: i32,
}

/// Stream-agent collector entry: builds a collector from the
/// data word, then calls the penetrations worker with the
/// second argument first, then the first, then the third, and
/// finally the collector's address.
pub fn bv_tree_stream_collector_entry(
    arg1: i32,
    arg2: i32,
    arg3: i32,
    data: i32,
    worker: &mut dyn FnMut(i32, i32, i32, usize),
) {
    let collector = StreamEntryCollector { data };
    worker(arg2, arg1, arg3, &collector as *const StreamEntryCollector as usize);
}

/// Flip-body collector built by the symmetric stream entry: a
/// local record whose payload field receives the fourth
/// argument.
#[derive(Debug, Clone, Copy, Default)]
pub struct FlipBodyCollector {
    /// Payload pointer stored by the entry body.
    pub payload: usize,
}

/// Symmetric stream-agent entry: builds a flip-body collector,
/// stores the payload argument in it, then processes the
/// collision entries with the second argument first, then the
/// first, then the third, and the collector's address last.
/// The processing step is a separate work row, reached through
/// the seam.
pub fn bv_tree_stream_symmetric_entry(
    a1: usize,
    a2: usize,
    a3: usize,
    payload: usize,
    process: &mut dyn FnMut(usize, usize, usize, usize),
) {
    let mut collector = FlipBodyCollector { payload: 0 };
    collector.payload = payload;
    process(a2, a1, a3, &collector as *const FlipBodyCollector as usize);
}

/// Search object query: calls the search target with the
/// arguments reordered — the second argument first (as a signed
/// word), then the first, then the third and fourth — and
/// returns the target's result as a signed word.
pub fn stream_search_object_query(
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    target: &mut dyn FnMut(i32, i32, i32, i32) -> u32,
) -> i32 {
    target(arg1 as i32, arg0 as i32, arg2 as i32, arg3 as i32) as i32
}

// ----------------------------------------------------------------
// List agent entries.

/// List-agent value forward: calls the worker on the
/// sub-object at offset 0x10 with the pointer argument.
pub fn list_agent_value_forward(
    object_address: usize,
    arg: usize,
    worker: &mut dyn FnMut(usize, usize),
) {
    worker(object_address + 0x10, arg);
}

/// List-agent process entry: forwards all four pointer
/// arguments unchanged to the process worker.
pub fn list_agent_process_entry(
    a: usize,
    b: usize,
    c: usize,
    d: usize,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    worker(a, b, c, d);
}

/// List-agent four-integer entry: forwards all four integer
/// arguments unchanged to its worker.
pub fn list_agent_int_entry(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    worker: &mut dyn FnMut(i32, i32, i32, i32),
) {
    worker(a, b, c, d);
}

/// List-agent five-integer entry: forwards all five integer
/// arguments unchanged to its worker.
pub fn list_agent_int_entry_five(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    worker: &mut dyn FnMut(i32, i32, i32, i32, i32),
) {
    worker(a, b, c, d, e);
}

/// Argument record for the list-agent paired forward: the word
/// at offset 4 is read by the body.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ListAgentPairArg {
    _pad_0x00: [u8; 4],
    /// Word at offset 4.
    pub word_0x04: i32,
}

/// List-agent paired forward: calls the worker on the
/// sub-object at offset 0x10 with the argument record's word at
/// offset 4 and the record's own address, in that order.
pub fn list_agent_pair_forward(
    object_address: usize,
    arg: &ListAgentPairArg,
    worker: &mut dyn FnMut(usize, i32, usize),
) {
    worker(object_address + 0x10, arg.word_0x04, arg as *const ListAgentPairArg as usize);
}

/// List-agent state proven by the dispatch body: the words at
/// offsets 0x08 and 0x0c and the sub-object at offset 0x10.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct ListAgentDispatch {
    _pad_0x00: [u8; 8],
    /// Word at offset 0x08.
    pub word_0x08: i32,
    /// Word at offset 0x0c.
    pub word_0x0c: i32,
}

impl ListAgentDispatch {
    /// Calls the dispatch worker with the address of the
    /// sub-object at offset 0x10, the word at 0x0c, the word at
    /// 0x08 and the value, in that order; then calls the
    /// object's slot-0 method with the constant 1.
    pub fn dispatch(
        &self,
        object_address: usize,
        value: i32,
        worker: &mut dyn FnMut(usize, i32, i32, i32),
        slot0: &mut dyn FnMut(i32),
    ) {
        worker(object_address + 0x10, self.word_0x0c, self.word_0x08, value);
        slot0(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_keep_order() {
        let mut seen = Vec::new();
        let mut w = |a: usize, b: usize, c: usize, d: usize| seen.push((a, b, c, d));
        bv_tree_agent_process_entry(1, 2, 3, 4, &mut w);
        assert_eq!(seen, [(1, 2, 3, 4)]);
    }

    #[test]
    fn collector_entry_reorders() {
        let mut seen = (0i32, 0i32, 0i32, 0usize);
        {
            let mut w = |a: i32, b: i32, c: i32, d: usize| seen = (a, b, c, d);
            bv_tree_stream_collector_entry(10, 20, 30, 40, &mut w);
        }
        assert_eq!((seen.0, seen.1, seen.2), (20, 10, 30));
        assert_ne!(seen.3, 0);
    }

    #[test]
    fn search_reorders() {
        let mut w = |a: i32, b: i32, c: i32, d: i32| (a + b + c + d) as u32;
        assert_eq!(stream_search_object_query(1, 2, 3, 4, &mut w), 10);
    }

    #[test]
    fn dispatch_calls_finish_after_worker() {
        use std::cell::RefCell;
        let state = BvTreeStreamDispatch { word_0x08: 8, word_0x0c: 12, ..Default::default() };
        let order = RefCell::new(Vec::new());
        let mut w = |addr: usize, x: i32, y: i32, v: i32| order.borrow_mut().push((addr, x, y, v));
        let mut f = |v: i32| order.borrow_mut().push((0, v, 0, 0));
        state.dispatch(0x1000, 5, &mut w, &mut f);
        assert_eq!(*order.borrow(), [(0x1030, 12, 8, 5), (0, 1, 0, 0)]);
    }

    #[test]
    fn notify_skips_empty_entries() {
        use std::cell::Cell;
        let calls = Cell::new(0);
        let mut a = |_: i32| calls.set(calls.get() + 1);
        let mut b = |_: i32| calls.set(calls.get() + 10);
        let mut entries: Vec<Option<&mut dyn FnMut(i32)>> = vec![Some(&mut a), None, Some(&mut b)];
        indexed_value_table_notify(&mut entries, 3);
        assert_eq!(calls.get(), 11);
    }
}
