//! Bodies of blocker callees from category A, drafted from their canon
//! bodies. Each body calls functions that are themselves not yet drafted;
//! those calls are seams (function pointers / closures) so the computation
//! trace of the drafted body itself stays exact.

/// No-argument-effect body: takes one integer argument, does nothing, and
/// returns (the stack is cleaned by the callee for one argument).
pub fn noop_with_int_arg(_value: i32) {}

/// A 4x4 matrix of floats (16 values, row-major storage order as written).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Matrix44State {
    pub data: [f32; 16],
}

impl Default for Matrix44State {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl Matrix44State {
    /// Forward this matrix to the destination object's copy routine: the
    /// destination routine is called once, with this matrix as its argument.
    pub fn copy_to_destination(&self, mut destination_copy: impl FnMut(&Matrix44State)) {
        destination_copy(self);
    }
}

/// One node of the singly linked list that the recursive release walks.
/// Word 0 is the node's own payload word; word 1 is the next pointer.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ListNodeWords {
    pub word0: *mut u8,
    pub next: *mut ListNodeWords,
}

/// Recursively release the linked list hanging off `head_slot`.
///
/// Trace: if the head is non-null, repeat: take the head node, read its
/// next pointer, clear the node's next pointer, then (when the taken node
/// is non-null) recurse into that node and deallocate it, and store the
/// saved next pointer back as the head; the loop continues while the saved
/// next pointer is non-null. After the loop (or immediately, when the head
/// was null) the caller's own word 0 is cleared.
pub fn release_linked_list(owner: *mut *mut u8, deallocate: fn(*mut u8)) {
    unsafe {
        let head_slot = owner.add(1);
        if !(*head_slot).is_null() {
            loop {
                let node = *head_slot;
                let next = *(node as *mut *mut u8).add(1);
                *(node as *mut *mut u8).add(1) = std::ptr::null_mut();
                let current = *head_slot;
                if !current.is_null() {
                    release_linked_list(current as *mut *mut u8, deallocate);
                    deallocate(current);
                }
                *head_slot = next;
                if next.is_null() {
                    break;
                }
            }
        }
        *owner = std::ptr::null_mut();
    }
}

/// One element of the condition list walked by the list-apply body.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ConditionListNode {
    pub item: *mut u8,
    pub next: *mut ConditionListNode,
}

/// Walk the condition list starting at `head`, applying each element's
/// callback to `owner`.
///
/// Trace: starting from the head node, while the node is non-null and
/// (its next pointer is non-null or its item is non-null), call the item's
/// callback with the owner, then advance to the next node.
pub fn apply_condition_list(head: *mut ConditionListNode, owner: *mut u8, apply: fn(*mut u8, *mut u8)) {
    unsafe {
        let mut node = head;
        while !node.is_null() && (!(*node).next.is_null() || !(*node).item.is_null()) {
            apply((*node).item, owner);
            node = (*node).next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static DEALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);
    static APPLY_COUNT: AtomicUsize = AtomicUsize::new(0);
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn counting_dealloc(_p: *mut u8) {
        DEALLOC_COUNT.fetch_add(1, Ordering::SeqCst);
    }
    fn counting_apply(_item: *mut u8, _owner: *mut u8) {
        APPLY_COUNT.fetch_add(1, Ordering::SeqCst);
    }

    #[test]
    fn noop_runs() {
        noop_with_int_arg(3);
    }

    #[test]
    fn matrix_copy_forwards_self_once() {
        let m = Matrix44State::default();
        let mut seen: Option<*const Matrix44State> = None;
        m.copy_to_destination(|src| {
            seen = Some(src as *const Matrix44State);
        });
        assert_eq!(seen, Some(&m as *const Matrix44State));
    }

    #[test]
    fn release_list_clears_and_counts() {
        let _g = LOCK.lock().unwrap();
        DEALLOC_COUNT.store(0, Ordering::SeqCst);
        // chain: owner -> a -> b ; each node is a 2-word block
        let mut b: [*mut u8; 2] = [0x11 as *mut u8, std::ptr::null_mut()];
        let mut a: [*mut u8; 2] = [0x22 as *mut u8, b.as_mut_ptr() as *mut u8];
        let mut owner: [*mut u8; 2] = [0x33 as *mut u8, a.as_mut_ptr() as *mut u8];
        release_linked_list(owner.as_mut_ptr(), counting_dealloc);
        assert_eq!(owner[0], std::ptr::null_mut());
        assert_eq!(owner[1], std::ptr::null_mut());
        // deallocate is called for a and for b (each recursion level also
        // deallocates its own head node once)
        assert_eq!(DEALLOC_COUNT.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn release_empty_list_only_clears_word0() {
        let _g = LOCK.lock().unwrap();
        DEALLOC_COUNT.store(0, Ordering::SeqCst);
        let mut owner: [*mut u8; 2] = [0x44 as *mut u8, std::ptr::null_mut()];
        release_linked_list(owner.as_mut_ptr(), counting_dealloc);
        assert_eq!(owner[0], std::ptr::null_mut());
        assert_eq!(DEALLOC_COUNT.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn apply_walks_until_both_null() {
        let _g = LOCK.lock().unwrap();
        APPLY_COUNT.store(0, Ordering::SeqCst);
        let mut n3 = ConditionListNode { item: std::ptr::null_mut(), next: std::ptr::null_mut() };
        let mut n2 = ConditionListNode { item: 0x55 as *mut u8, next: &mut n3 };
        let mut n1 = ConditionListNode { item: std::ptr::null_mut(), next: &mut n2 };
        apply_condition_list(&mut n1, 0x66 as *mut u8, counting_apply);
        // n1 applies (next non-null), n2 applies (item non-null),
        // n3 stops the walk (both null) without applying.
        assert_eq!(APPLY_COUNT.load(Ordering::SeqCst), 2);
    }
}
