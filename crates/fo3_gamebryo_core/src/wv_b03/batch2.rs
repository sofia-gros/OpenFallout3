//! Second batch: deleting destructors, manager forwards with distinct
//! signatures, buffer ensuring, and record-range copying.

use crate::wv_b03::small_a::copy_pairs;

/// Scalar-deleting destructor shape: the destroy seam runs, then —
/// only when flag bit 0 is set — the free seam runs with the object.
/// The object token is returned.
pub fn scalar_deleting_destroy(
    object: usize,
    flags: u32,
    destroy: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
) -> usize {
    destroy(object);
    if (flags & 1) != 0 {
        free(object);
    }
    object
}

/// Deleting destructor with a member reset and a preceding handle
/// close: table token installed, close seam runs with the handle,
/// then the conditional free.
pub struct DeletingObject {
    pub table: usize,
    pub handle: usize,
}

pub fn deleting_destroy_with_close(
    state: &mut DeletingObject,
    table_token: usize,
    flags: u32,
    self_token: usize,
    close_handle: &mut dyn FnMut(usize),
    free: &mut dyn FnMut(usize),
) -> usize {
    state.table = table_token;
    close_handle(state.handle);
    if (flags & 1) != 0 {
        free(self_token);
    }
    self_token
}

/// Deleting destructor whose member is reset before the conditional
/// free: table token installed, member seam runs, then free on bit 0.
pub fn deleting_destroy_with_member(
    table: &mut usize,
    table_token: usize,
    flags: u32,
    self_token: usize,
    member_reset: &mut dyn FnMut(),
    free: &mut dyn FnMut(usize),
) -> usize {
    *table = table_token;
    member_reset();
    if (flags & 1) != 0 {
        free(self_token);
    }
    self_token
}

/// Manager forwards (obtain is the singleton seam; each forward has
/// its own call signature).
pub fn manager_forward_3i(
    a: i32,
    b: i32,
    c: i32,
    obtain: &mut dyn FnMut() -> usize,
    call: &mut dyn FnMut(usize, i32, i32, i32),
) {
    let manager = obtain();
    call(manager, a, b, c);
}

pub fn manager_forward_2i(
    a: i32,
    b: i32,
    obtain: &mut dyn FnMut() -> usize,
    call: &mut dyn FnMut(usize, i32, i32),
) {
    let manager = obtain();
    call(manager, a, b);
}

pub fn manager_forward_i_f_i(
    a: i32,
    b: f32,
    c: i32,
    obtain: &mut dyn FnMut() -> usize,
    call: &mut dyn FnMut(usize, i32, f32, i32),
) {
    let manager = obtain();
    call(manager, a, b, c);
}

/// Range setter forward: only when the sink token is present.
pub fn set_range_if_sink(
    sink: Option<usize>,
    a: (f32, f32, f32),
    b: (f32, f32, f32),
    set_range: &mut dyn FnMut(usize, (f32, f32, f32), (f32, f32, f32)),
) {
    if let Some(sink) = sink {
        set_range(sink, a, b);
    }
}

/// Name claim: when the use count is non-zero the claim fails;
/// otherwise the name is copied out, the count increments, success.
pub struct NameClaim {
    pub count: i32,
    pub name: String,
}

pub fn claim_name(state: &mut NameClaim, dest: &mut String) -> bool {
    if state.count != 0 {
        return false;
    }
    dest.clear();
    dest.push_str(&state.name);
    state.count += 1;
    true
}

/// Buffer ensuring: an existing buffer short-circuits to true; the
/// cursors reset, and when the configured size is positive a buffer of
/// that size is allocated through the heap seam. The good flag is set
/// and returned.
pub struct FileBuffer {
    pub buffer_size: u32,
    pub buffer_position: u32,
    pub buffer_end: u32,
    pub buffer: Option<usize>,
    pub good: bool,
}

pub fn ensure_buffer(state: &mut FileBuffer, allocate: &mut dyn FnMut(u32) -> usize) -> bool {
    if state.buffer.is_some() {
        return true;
    }
    state.buffer_end = 0;
    state.buffer_position = 0;
    state.buffer = None;
    if state.buffer_size > 0 && state.buffer.is_none() {
        let size = state.buffer_size;
        let memory = allocate(size);
        state.buffer = Some(memory);
    }
    state.good = true;
    state.good
}

/// Record-range copy: copies each (head, name) record and returns the
/// end offset into the destination.
#[derive(Clone, PartialEq, Debug)]
pub struct Record {
    pub head: [i32; 6],
    pub name: String,
}

pub fn copy_records(source: &[Record], dest: &mut [Record]) -> usize {
    let mut count = 0;
    for (i, item) in source.iter().enumerate() {
        dest[i] = item.clone();
        count += 1;
    }
    count
}

/// Vector wrapper forward: the copy runs through the pair-copy helper
/// with the vector's allocator token passed along (unused by the copy
/// itself, as in the original where it only tags the operation).
pub fn vector_copy_pairs(
    source: &[(i32, i32)],
    dest: &mut [(i32, i32)],
    _allocator_token: usize,
) -> usize {
    copy_pairs(source, dest)
}

/// Construction registration: the first instance registers itself in
/// the shared slot; the open/exists callback tokens are registered
/// through the seams; the shared flag is set from the argument.
pub struct RegistrationState {
    pub current: Option<usize>,
    pub flag: bool,
}

pub fn register_instance(
    state: &mut RegistrationState,
    self_token: usize,
    flag: bool,
    open_token: usize,
    exists_token: usize,
    register_open: &mut dyn FnMut(usize),
    register_exists: &mut dyn FnMut(usize),
) {
    if state.current.is_none() {
        state.current = Some(self_token);
    }
    register_open(open_token);
    register_exists(exists_token);
    state.flag = flag;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deleting_destroy_variants() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::new());
        let r = scalar_deleting_destroy(
            9,
            1,
            &mut |o| log.borrow_mut().push(('d', o)),
            &mut |o| log.borrow_mut().push(('f', o)),
        );
        assert_eq!(r, 9);
        assert_eq!(*log.borrow(), vec![('d', 9), ('f', 9)]);
        log.borrow_mut().clear();
        let _ = scalar_deleting_destroy(
            9,
            0,
            &mut |o| log.borrow_mut().push(('d', o)),
            &mut |o| log.borrow_mut().push(('f', o)),
        );
        assert_eq!(*log.borrow(), vec![('d', 9)]);
    }

    #[test]
    fn claim_and_buffer() {
        let mut claim = NameClaim {
            count: 0,
            name: "abc".to_string(),
        };
        let mut dest = String::new();
        assert!(claim_name(&mut claim, &mut dest));
        assert_eq!(dest, "abc");
        assert!(!claim_name(&mut claim, &mut dest));

        let mut fb = FileBuffer {
            buffer_size: 16,
            buffer_position: 5,
            buffer_end: 5,
            buffer: None,
            good: false,
        };
        assert!(ensure_buffer(&mut fb, &mut |size| size as usize + 100));
        assert_eq!(fb.buffer, Some(116));
        assert_eq!((fb.buffer_position, fb.buffer_end), (0, 0));
        assert!(fb.good);
        // Existing buffer: no reallocation, cursors untouched.
        fb.buffer_position = 3;
        assert!(ensure_buffer(&mut fb, &mut |_| panic!("must not allocate")));
        assert_eq!(fb.buffer_position, 3);
    }

    #[test]
    fn records_and_registration() {
        let src = vec![Record {
            head: [1, 2, 3, 4, 5, 6],
            name: "x".to_string(),
        }];
        let mut dst = vec![Record {
            head: [0; 6],
            name: String::new(),
        }];
        assert_eq!(copy_records(&src, &mut dst), 1);
        assert_eq!(dst, src);

        let mut state = RegistrationState {
            current: None,
            flag: false,
        };
        use std::cell::RefCell;
        let regs = RefCell::new(Vec::new());
        register_instance(
            &mut state,
            42,
            true,
            100,
            200,
            &mut |t| regs.borrow_mut().push(t),
            &mut |t| regs.borrow_mut().push(t),
        );
        assert_eq!(state.current, Some(42));
        assert!(state.flag);
        assert_eq!(*regs.borrow(), vec![100, 200]);
        register_instance(&mut state, 43, false, 100, 200, &mut |_| {}, &mut |_| {});
        assert_eq!(state.current, Some(42));
    }
}
