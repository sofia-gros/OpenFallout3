//! Single member-pointer forwards and guarded dispatches for the
//! bv, transform and convex-list agents.

/// Guarded member call: only when the member pointer is non-null.
pub fn guarded_member_call(member: usize, value: i32, call: &mut dyn FnMut(usize, i32)) {
    if member != 0 {
        call(member, value);
    }
}

/// Guarded member call with a pointer argument.
pub fn guarded_member_call_ptr(member: usize, arg: usize, call: &mut dyn FnMut(usize, usize)) {
    if member != 0 {
        call(member, arg);
    }
}

/// Broadcast to the primary member, then to the secondary member
/// when it exists (same call shape for both).
pub fn broadcast_pair(
    primary: usize,
    secondary: usize,
    value: usize,
    call: &mut dyn FnMut(usize, usize),
) {
    call(primary, value);
    if secondary != 0 {
        call(secondary, value);
    }
}

/// Broadcast with two floats and a pointer.
pub fn broadcast_pair_floats(
    primary: usize,
    secondary: usize,
    a: f32,
    b: f32,
    arg: usize,
    call: &mut dyn FnMut(usize, f32, f32, usize),
) {
    call(primary, a, b, arg);
    if secondary != 0 {
        call(secondary, a, b, arg);
    }
}

/// Direct member invoke with an int argument.
pub fn member_invoke(member: usize, arg: i32, call: &mut dyn FnMut(usize, i32)) {
    call(member, arg);
}

/// Member invoke, then the deleting-destructor call with 1.
pub fn member_invoke_then_destroy(
    member: usize,
    arg: u32,
    call: &mut dyn FnMut(usize, u32),
    destroy: &mut dyn FnMut(i32),
) {
    call(member, arg);
    destroy(1);
}

/// Reads the member's slot-0x34 method and calls it on the member,
/// returning its result.
pub fn member_slot34_call(member: usize, read_method: &mut dyn FnMut(usize) -> usize, call: &mut dyn FnMut(usize, usize) -> i32) -> i32 {
    let method = read_method(member);
    call(method, member)
}

/// The phantom agent's dual-selector dispatch: each selector equal
/// to 0x1D dispatches its object with the argument pair (the
/// second with the pair swapped); the finish call always runs.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PhantomDispatchState {
    pub first: usize,
    pub second: usize,
    pub selector_a: i32,
    pub selector_b: i32,
    pub arg_a: usize,
    pub arg_b: usize,
}

impl PhantomDispatchState {
    pub fn dispatch(&self, dispatch: &mut dyn FnMut(usize, usize, usize), finish: &mut dyn FnMut(i32)) {
        if self.selector_a == 0x1D {
            dispatch(self.first, self.arg_a, self.arg_b);
        }
        if self.selector_b == 0x1D {
            dispatch(self.second, self.arg_b, self.arg_a);
        }
        finish(1);
    }
}

/// Drops the first argument and forwards the rest to the stream
/// worker.
pub fn drop_first_forward(
    _unused: usize,
    target: usize,
    first: f32,
    second: f32,
    flags: usize,
    worker: &mut dyn FnMut(usize, f32, f32, usize),
) {
    worker(target, first, second, flags);
}

/// Member call with no arguments.
pub fn member_call_no_args(member: usize, call: &mut dyn FnMut(usize)) {
    call(member);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phantom_selectors() {
        use std::cell::RefCell;
        let s = PhantomDispatchState { first: 1, second: 2, selector_a: 0x1D, selector_b: 0, arg_a: 10, arg_b: 20 };
        let log = RefCell::new(Vec::new());
        let mut d = |o: usize, x: usize, y: usize| log.borrow_mut().push((o, x, y));
        let mut f = |v: i32| log.borrow_mut().push((0, v as usize, 0));
        s.dispatch(&mut d, &mut f);
        assert_eq!(*log.borrow(), [(1, 10, 20), (0, 1, 0)]);
    }

    #[test]
    fn broadcast_skips_null_secondary() {
        let mut count = 0;
        {
            let mut call = |_: usize, _: usize| count += 1;
            broadcast_pair(5, 0, 7, &mut call);
        }
        assert_eq!(count, 1);
    }
}
