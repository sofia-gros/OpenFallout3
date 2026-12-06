//! More collision-agent bodies from the residual pool:
//! single-slot member calls (some guarded by a null check),
//! paired dispatches, and argument-reordering search forwards.
//! Member objects and virtual slots are separate work rows,
//! reached through seam closures; the guards, argument order
//! and call order follow the original bodies element for
//! element.

// ----------------------------------------------------------------
// BV agent member dispatches.

/// If the member at offset 0x10 is present, calls its slot-12
/// method with the value.
pub fn bv_agent_notify_if_present(target: Option<&mut dyn FnMut(i32)>, value: i32) {
    if let Some(slot12) = target {
        slot12(value);
    }
}

/// If the second member pointer is present, calls its slot-11
/// method with the argument.
pub fn bv_agent_dispatch_to_vt(target: Option<&mut dyn FnMut(usize)>, arg: usize) {
    if let Some(slot11) = target {
        slot11(arg);
    }
}

/// Calls the first worker's slot-9 method with the value
/// unconditionally; then, if the second worker is present,
/// calls its slot-9 method with the same value.
pub fn bv_agent_fan_out_value(
    first: &mut dyn FnMut(usize),
    second: Option<&mut dyn FnMut(usize)>,
    value: usize,
) {
    first(value);
    if let Some(slot9) = second {
        slot9(value);
    }
}

/// If the flag target is present, calls its slot-13 method
/// with the argument.
pub fn bv_agent_call_slot13(target: Option<&mut dyn FnMut(usize)>, arg: usize) {
    if let Some(slot13) = target {
        slot13(arg);
    }
}

/// Calls the first worker's slot-10 method with the two floats
/// and the pointer unconditionally; then, if the second worker
/// is present, calls its slot-10 method with the same three
/// arguments.
pub fn bv_agent_fan_out_timed(
    first: &mut dyn FnMut(f32, f32, usize),
    second: Option<&mut dyn FnMut(f32, f32, usize)>,
    value1: f32,
    value2: f32,
    arg: usize,
) {
    first(value1, value2, arg);
    if let Some(slot10) = second {
        slot10(value1, value2, arg);
    }
}

/// BV-agent search query: calls the shape-children target with
/// the arguments reordered — the second argument first (as a
/// signed word), then the first, then the third and fourth —
/// and returns the target's result as a signed word.
pub fn bv_agent_search_object_query(
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    target: &mut dyn FnMut(i32, i32, i32, i32) -> u32,
) -> i32 {
    target(arg1 as i32, arg0 as i32, arg2 as i32, arg3 as i32) as i32
}

// ----------------------------------------------------------------
// Multi-ray convex agent.

/// Forwards all four integer arguments unchanged to its worker.
pub fn multi_ray_convex_forward(
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    worker: &mut dyn FnMut(i32, i32, i32, i32),
) {
    worker(a, b, c, d);
}

/// Collector built by the multi-ray entry: a local record
/// holding the filter word it was constructed with.
#[derive(Debug, Clone, Copy, Default)]
pub struct FilterCollector {
    /// The filter word handed to the collector's constructor.
    pub filter: i32,
}

/// Multi-ray collector entry: builds a collector from the
/// filter word, then calls the worker with the second argument
/// first, then the first, then the third, and the collector's
/// address last.
pub fn multi_ray_convex_collector_entry(
    a: usize,
    b: usize,
    c: usize,
    filter: i32,
    worker: &mut dyn FnMut(usize, usize, usize, usize),
) {
    let collector = FilterCollector { filter };
    worker(b, a, c, &collector as *const FilterCollector as usize);
}

// ----------------------------------------------------------------
// Phantom agent owner dispatch.

/// Phantom-owner state proven by the dispatch body: the two
/// selector words and the two argument words the dispatches
/// forward.
#[derive(Debug, Clone, Copy, Default)]
pub struct PhantomDispatchOwner {
    /// First selector word; the first dispatch fires when it
    /// equals 0x1d.
    pub selector_a: i32,
    /// Second selector word; the second dispatch fires when it
    /// equals 0x1d.
    pub selector_b: i32,
    /// First stored argument word.
    pub arg_a: i32,
    /// Second stored argument word.
    pub arg_b: i32,
}

impl PhantomDispatchOwner {
    /// If the first selector equals 0x1d, dispatches on the
    /// first target with (arg_a, arg_b). Then, if the second
    /// selector equals 0x1d, dispatches on the second target
    /// with (arg_b, arg_a) — swapped. Finally calls the first
    /// step with the constant 1. The declared integer parameter
    /// of the original is never read.
    pub fn dispatch_all(
        &self,
        _unused: i32,
        dispatch_first: &mut dyn FnMut(i32, i32),
        dispatch_second: &mut dyn FnMut(i32, i32),
        first_step: &mut dyn FnMut(i32),
    ) {
        if self.selector_a == 0x1d {
            dispatch_first(self.arg_a, self.arg_b);
        }
        if self.selector_b == 0x1d {
            dispatch_second(self.arg_b, self.arg_a);
        }
        first_step(1);
    }
}

// ----------------------------------------------------------------
// Transform agent member calls.

/// Calls the slot-0x2c method of the member at offset 0x0c with
/// the argument.
pub fn transform_agent_call_member_slot2c(member: &mut dyn FnMut(i32), a: i32) {
    member(a);
}

/// Calls the stored target's invoke method with the argument.
pub fn transform_agent_invoke_target(target: &mut dyn FnMut(i32), arg: i32) {
    target(arg);
}

/// Calls the slot-0x1c method of the member at offset 0x0c with
/// the argument; then calls the owner's deleting-destructor
/// step with the constant 1.
pub fn transform_agent_forward_and_release(
    member: &mut dyn FnMut(u32),
    arg: u32,
    release: &mut dyn FnMut(i32),
) {
    member(arg);
    release(1);
}

/// Calls the agent member's remove-point method with the
/// context record (carried by address).
pub fn transform_agent_remove_point(agent: &mut dyn FnMut(usize), context: usize) {
    agent(context);
}

/// Reads slot 34 from the member at offset 0x0c's table and
/// calls it with the member's own address, returning its
/// result.
pub fn transform_agent_call_slot34(member: usize, slot34: &dyn Fn(usize) -> i32) -> i32 {
    slot34(member)
}

/// Transform-agent search query: calls the search target with
/// the arguments reordered — the second argument first (as a
/// signed word), then the first, then the third and fourth —
/// and returns the target's result as a signed word.
pub fn transform_agent_search_object_query(
    arg0: u32,
    arg1: u32,
    arg2: u32,
    arg3: u32,
    target: &mut dyn FnMut(i32, i32, i32, i32) -> u32,
) -> i32 {
    target(arg1 as i32, arg0 as i32, arg2 as i32, arg3 as i32) as i32
}

// ----------------------------------------------------------------
// Agent3 entries.

/// BV-tree agent3 timed entry: the first argument is ignored;
/// the worker receives the target pointer, the two floats and
/// the flags, in that order.
pub fn bv_tree_agent3_timed_entry(
    _unused: usize,
    target: usize,
    first: f32,
    second: f32,
    flags: i32,
    worker: &mut dyn FnMut(usize, f32, f32, i32),
) {
    worker(target, first, second, flags);
}

/// Collection-collection agent3 timed entry: the first
/// argument is ignored; the worker receives the second pointer,
/// the two floats and the last pointer, in that order.
pub fn collection_agent3_timed_entry(
    _unused: usize,
    b: usize,
    value1: f32,
    value2: f32,
    e: usize,
    worker: &mut dyn FnMut(usize, f32, f32, usize),
) {
    worker(b, value1, value2, e);
}

/// List agent3 timed entry: the first argument is ignored; the
/// worker receives the second argument, the two floats and the
/// last argument, in that order.
pub fn list_agent3_timed_entry(
    _unused: i32,
    arg1: i32,
    value2: f32,
    value3: f32,
    arg4: i32,
    worker: &mut dyn FnMut(i32, f32, f32, i32),
) {
    worker(arg1, value2, value3, arg4);
}

// ----------------------------------------------------------------
// Convex-list agent3 member calls.

/// Calls the slot-0x24 method (no arguments) of the member at
/// offset 0x0c.
pub fn convex_list_agent3_call_member_slot24(member: &mut dyn FnMut()) {
    member();
}

/// Calls the slot-4 method of the member at offset 0x0c with
/// the argument.
pub fn convex_list_agent3_call_member_slot4(member: &mut dyn FnMut(i32), a: i32) {
    member(a);
}

/// Calls the stored target's invoke method with the argument
/// (convex-list agent3 owner, first form).
pub fn convex_list_agent3_invoke_target(target: &mut dyn FnMut(i32), arg: i32) {
    target(arg);
}

/// Calls the stored target's invoke method with the argument
/// (convex-list agent3 twin form).
pub fn convex_list_agent3_invoke_target_twin(target: &mut dyn FnMut(i32), arg: i32) {
    target(arg);
}

/// Calls the stored target's invoke method with the argument
/// (convex-list agent3 owner, second form).
pub fn convex_list_agent3_invoke_target_second(target: &mut dyn FnMut(i32), arg: i32) {
    target(arg);
}

/// Calls the slot-0x18 method of the object's member at offset
/// 0x0c with the argument. The fastcall register argument is
/// never read.
pub fn convex_list_agent3_call_member_slot18(
    member: &mut dyn FnMut(i32),
    _unused: i32,
    arg: i32,
) {
    member(arg);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fan_out_order_and_guard() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::new());
        let mut first = |v: usize| log.borrow_mut().push(('a', v));
        let mut second = |v: usize| log.borrow_mut().push(('b', v));
        bv_agent_fan_out_value(&mut first, Some(&mut second), 7);
        assert_eq!(*log.borrow(), [('a', 7), ('b', 7)]);
        let mut log2 = Vec::new();
        let mut first2 = |v: usize| log2.push(v);
        bv_agent_fan_out_value(&mut first2, None, 9);
        assert_eq!(log2, [9]);
    }

    #[test]
    fn phantom_dispatch_selectors() {
        let owner = PhantomDispatchOwner { selector_a: 0x1d, selector_b: 3, arg_a: 1, arg_b: 2 };
        use std::cell::RefCell;
        let log = RefCell::new(Vec::new());
        let mut d1 = |a: i32, b: i32| log.borrow_mut().push(('x', a, b));
        let mut d2 = |a: i32, b: i32| log.borrow_mut().push(('y', a, b));
        let mut fs = |v: i32| log.borrow_mut().push(('f', v, 0));
        owner.dispatch_all(0, &mut d1, &mut d2, &mut fs);
        assert_eq!(*log.borrow(), [('x', 1, 2), ('f', 1, 0)]);
    }

    #[test]
    fn timed_entries_drop_first_argument() {
        let mut seen = (0usize, 0.0f32, 0.0f32, 0i32);
        let mut w = |t: usize, a: f32, b: f32, f: i32| seen = (t, a, b, f);
        bv_tree_agent3_timed_entry(999, 5, 1.5, 2.5, 3, &mut w);
        assert_eq!(seen, (5, 1.5, 2.5, 3));
    }
}
