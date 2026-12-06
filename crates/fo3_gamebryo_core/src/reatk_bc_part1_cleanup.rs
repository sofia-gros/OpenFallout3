//! Cleanup / destructor-shaped functions: an object teardown that
//! releases three owned blocks and a sub-object, a small-string reset,
//! a counted-data reset, a scalar deleting destructor, and a stream
//! close. All releases go through named seams.

/// Seams for the teardown group.
#[derive(Clone, Copy)]
pub struct FreeHooks {
    /// Release one owned block, identified by its token.
    pub free: fn(usize),
}

// ---- object teardown (ledger S023:18) ----

/// Sub-object state: an owned block plus two scalar fields.
#[derive(Clone, Copy, Default)]
pub struct SubState {
    pub block: usize,
    pub field08: i32,
    pub field0c: i32,
}

/// Sub-object release: when its block is present, notify with
/// (block, field08) first and release the block; the three fields are
/// then zeroed in the order block, field08, field0c in both cases.
pub fn sub_free(
    sub: &mut SubState,
    self_token: usize,
    notify: fn(usize, i32, usize),
    free: fn(usize),
) {
    if sub.block != 0 {
        notify(sub.block, sub.field08, self_token);
        free(sub.block);
    }
    sub.block = 0;
    sub.field08 = 0;
    sub.field0c = 0;
}

/// Owner state for the teardown.
pub struct ObjCleanup {
    pub sub: SubState,
    /// Element count used by the release loop.
    pub count: i32,
    /// Element block tokens; `None` models a null array pointer.
    pub elements: Option<Vec<usize>>,
    pub block48: usize,
    pub block4c: usize,
}

/// Teardown trace: release block4c and zero it; if the element array
/// is present, release elements[0..count] in index order, release the
/// array block itself (token supplied by the caller as
/// `array_block_token`) and clear the array; release block48 and zero
/// it; finally release the sub-object with the caller's self token.
/// Note: in the original body the self argument passed to the
/// sub-object release is read from an uninitialised local; that read
/// is undefined behaviour and is out of scope — the caller supplies
/// the token explicitly here.
pub fn destroy_object(
    obj: &mut ObjCleanup,
    array_block_token: usize,
    self_token: usize,
    hooks: FreeHooks,
    notify: fn(usize, i32, usize),
) {
    (hooks.free)(obj.block4c);
    obj.block4c = 0;
    if let Some(elements) = obj.elements.take() {
        let n = obj.count.max(0) as usize;
        for item in elements.iter().take(n) {
            (hooks.free)(*item);
        }
        (hooks.free)(array_block_token);
    }
    (hooks.free)(obj.block48);
    obj.block48 = 0;
    sub_free(&mut obj.sub, self_token, notify, hooks.free);
}

// ---- small-string reset (ledger S023:41) ----

/// Small-string-like state: a buffer word (pointer or inline storage),
/// a size and a length.
#[derive(Clone, Copy, Default)]
pub struct SmallStringState {
    pub word04: u32,
    pub size: i32,
    pub length: u32,
}

/// Reset trace: if length >= 0x10 the buffer word names a heap block
/// and is released; then length = 0xf, size = 0, and the low byte of
/// the buffer word is set to zero (the remaining bytes are kept).
pub fn reset_small_string(state: &mut SmallStringState, hooks: FreeHooks) {
    if state.length >= 0x10 {
        (hooks.free)(state.word04 as usize);
    }
    state.length = 0xf;
    state.size = 0;
    state.word04 &= !0xff;
}

// ---- counted-data reset (ledger S023:99) ----

/// Counted data state.
#[derive(Clone, Copy, Default)]
pub struct CountedData {
    pub count: i32,
    pub data: usize,
    pub field0c: i32,
    pub field10: i32,
}

/// Reset trace: count is zeroed first; if the data block is present
/// it is released; the data field is zeroed unconditionally; the two
/// trailing fields are then zeroed in order.
pub fn reset_counted_data(state: &mut CountedData, hooks: FreeHooks) {
    state.count = 0;
    if state.data != 0 {
        (hooks.free)(state.data);
    }
    state.data = 0;
    state.field0c = 0;
    state.field10 = 0;
}

// ---- scalar deleting destructor (ledger S023:124) ----

/// Trace: run the plain destructor seam for the object, then — only
/// when bit 0 of `flags` is set — release the object block itself.
/// The object token is returned either way.
pub fn scalar_deleting_destroy(
    object_token: usize,
    flags: u32,
    destroy: fn(usize),
    hooks: FreeHooks,
) -> usize {
    destroy(object_token);
    if flags & 1 != 0 {
        (hooks.free)(object_token);
    }
    object_token
}

// ---- stream close (ledger S023:545) ----

/// Vorbis-like stream state.
#[derive(Clone, Copy, Default)]
pub struct StreamState {
    pub vorbis_token: usize,
    pub source: usize,
    pub is_open: bool,
}

/// Close trace: if the stream is open, clear the decoder state
/// (seam, called with the decoder token); if a source is present,
/// release it with argument 1 and zero the field.
pub fn close_stream(
    state: &mut StreamState,
    clear_decoder: fn(usize),
    release_source: fn(usize, i32),
) {
    if state.is_open {
        clear_decoder(state.vorbis_token);
    }
    if state.source != 0 {
        release_source(state.source, 1);
        state.source = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    fn log(s: String) {
        LOG.lock().unwrap().push(s);
    }
    fn take() -> Vec<String> {
        std::mem::take(&mut *LOG.lock().unwrap())
    }
    fn free(t: usize) {
        log(format!("free:{t}"));
    }
    fn notify(b: usize, f: i32, s: usize) {
        log(format!("notify:{b}:{f}:{s}"));
    }
    const HOOKS: FreeHooks = FreeHooks { free };

    #[test]
    fn teardown_order_and_zeroing() {
        take();
        let mut obj = ObjCleanup {
            sub: SubState { block: 0xB0, field08: 7, field0c: 9 },
            count: 3,
            elements: Some(vec![0xE0, 0xE1, 0xE2, 0xE3]),
            block48: 0x48,
            block4c: 0x4C,
        };
        destroy_object(&mut obj, 0xA44, 0x5E1F, HOOKS, notify);
        assert_eq!(
            take(),
            vec![
                "free:76", "free:224", "free:225", "free:226", "free:2628",
                "free:72", "notify:176:7:24095", "free:176"
            ]
        );
        assert_eq!(obj.block4c, 0);
        assert_eq!(obj.block48, 0);
        assert!(obj.elements.is_none());
        assert_eq!(obj.sub.block, 0);
        assert_eq!(obj.sub.field08, 0);
        assert_eq!(obj.sub.field0c, 0);
    }

    #[test]
    fn teardown_without_array_or_sub_block() {
        take();
        let mut obj = ObjCleanup {
            sub: SubState::default(),
            count: 0,
            elements: None,
            block48: 1,
            block4c: 2,
        };
        destroy_object(&mut obj, 0xA44, 0x5E1F, HOOKS, notify);
        assert_eq!(take(), vec!["free:2", "free:1"]);
    }

    #[test]
    fn small_string_heap_and_inline() {
        take();
        let mut s = SmallStringState { word04: 0xAABB_CCDD, size: 20, length: 0x10 };
        reset_small_string(&mut s, HOOKS);
        assert_eq!(take(), vec!["free:2864434397"]);
        assert_eq!(s.length, 0xf);
        assert_eq!(s.size, 0);
        assert_eq!(s.word04, 0xAABB_CC00);
        let mut s2 = SmallStringState { word04: 0x1122_3344, size: 3, length: 0xf };
        reset_small_string(&mut s2, HOOKS);
        assert!(take().is_empty());
        assert_eq!(s2.word04, 0x1122_3300);
    }

    #[test]
    fn counted_data_reset() {
        take();
        let mut d = CountedData { count: 5, data: 0xDA, field0c: 1, field10: 2 };
        reset_counted_data(&mut d, HOOKS);
        assert_eq!(take(), vec!["free:218"]);
        assert_eq!((d.count, d.data, d.field0c, d.field10), (0, 0, 0, 0));
        let mut d2 = CountedData { count: 1, data: 0, field0c: 0, field10: 0 };
        reset_counted_data(&mut d2, HOOKS);
        assert!(take().is_empty());
    }

    #[test]
    fn scalar_deleting_flags() {
        take();
        fn destroy(t: usize) {
            log(format!("destroy:{t}"));
        }
        assert_eq!(scalar_deleting_destroy(0x77, 1, destroy, HOOKS), 0x77);
        assert_eq!(take(), vec!["destroy:119", "free:119"]);
        assert_eq!(scalar_deleting_destroy(0x77, 0, destroy, HOOKS), 0x77);
        assert_eq!(take(), vec!["destroy:119"]);
        assert_eq!(scalar_deleting_destroy(0x77, 2, destroy, HOOKS), 0x77);
        assert_eq!(take(), vec!["destroy:119"]);
    }

    #[test]
    fn stream_close_paths() {
        take();
        fn clear(t: usize) {
            log(format!("clear:{t}"));
        }
        fn rel(t: usize, n: i32) {
            log(format!("rel:{t}:{n}"));
        }
        let mut st = StreamState { vorbis_token: 0xEF, source: 0x50, is_open: true };
        close_stream(&mut st, clear, rel);
        assert_eq!(take(), vec!["clear:239", "rel:80:1"]);
        assert_eq!(st.source, 0);
        let mut st2 = StreamState { vorbis_token: 0xEF, source: 0, is_open: false };
        close_stream(&mut st2, clear, rel);
        assert!(take().is_empty());
    }
}
