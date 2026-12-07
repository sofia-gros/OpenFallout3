//! Wave-2 blocker callees, part A: the largest blockers, drafted from their
//! canon bodies. Calls into functions that are not themselves drafted here
//! are seams (function pointers / closures); the drafted bodies keep the
//! canon order of evaluation, stores and calls exactly.

/// Shared chunk-stream globals: the pending offset counter, the current
/// buffer pointer, and the byte-swap flag. Several chunk writer bodies read
/// and write these in a fixed order.
#[derive(Debug, Clone, Copy)]
pub struct ChunkStreamState {
    pub next_offset: u32,
    pub buffer: *mut u8,
    pub byte_swap: bool,
}

impl Default for ChunkStreamState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// The 0x18-byte record built by the chunk record builder.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ChunkRecord {
    pub word_00: u32,
    pub word_04: u32,
    pub word_08: u32,
    pub word_0c: u32,
    pub word_10: u32,
    pub short_14: u16,
    pub short_16: u16,
}

impl Default for ChunkRecord {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Owner of the chunk record builder: a virtual table word, a kind byte at
/// offset 4, a flags word at offset 8 and an extra word at offset 0x0c.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ChunkRecordOwner {
    pub virtual_table: *const u8,
    pub kind_byte: u8,
    _pad_05: [u8; 3],
    pub flags_word: u32,
    pub extra_word: u32,
}

impl Default for ChunkRecordOwner {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl ChunkRecordOwner {
    /// Build the chunk record for this owner.
    ///
    /// Trace: take bit 14 of the flags word; only when it is clear, reset
    /// the stream offset to 0x18, allocate a 0x18-byte record and make it
    /// the current buffer, store the flags word into the record, mask it
    /// with 0x30032fe0 and store again when the kind byte is not 1, copy
    /// the table word for the kind byte (entry stride 12, first word),
    /// copy the extra word, zero the second word, store the counter value
    /// into the first short, zero the last word and the second short, and
    /// finally call virtual slot 55 of this owner.
    pub fn build_chunk_record(
        &mut self,
        stream: &mut ChunkStreamState,
        allocate: impl FnMut(u32) -> *mut u8,
        table_word: impl Fn(u8) -> u32,
        counter_value: impl Fn() -> u16,
        call_virtual_slot_55: impl FnMut(&mut ChunkRecordOwner),
    ) {
        let bit = ((self.flags_word >> 14) & 0xff) as u8;
        if bit & 1 == 0 {
            stream.next_offset = 0x18;
            let mut allocate = allocate;
            let data = allocate(0x18) as *mut ChunkRecord;
            stream.buffer = data as *mut u8;
            let record = unsafe { &mut *data };
            let mut value = self.flags_word;
            record.word_08 = value;
            if self.kind_byte != 1 {
                value &= 0x3003_2fe0;
                record.word_08 = value;
            }
            record.word_00 = table_word(self.kind_byte);
            record.word_0c = self.extra_word;
            record.word_04 = 0;
            record.short_14 = counter_value();
            record.word_10 = 0;
            record.short_16 = 0;
            let mut call_virtual_slot_55 = call_virtual_slot_55;
            call_virtual_slot_55(self);
        }
    }
}

/// A 152-byte comparison state block (38 words).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CompareStateBlock {
    pub words: [i32; 38],
}

impl Default for CompareStateBlock {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Prepare two comparison state blocks from this object and another object
/// and run the comparison over them. The result of the comparison is
/// discarded, matching the canon body: both blocks are initialised first
/// (this object into the first block, the other into the second), then the
/// first block is compared against the second.
pub fn prepare_and_compare_states(
    owner: *const u8,
    other: *const u8,
    initialise: impl Fn(&mut CompareStateBlock, *const u8),
    compare: impl Fn(&CompareStateBlock, &CompareStateBlock),
) {
    let mut mine = CompareStateBlock::default();
    let mut theirs = CompareStateBlock::default();
    initialise(&mut mine, owner);
    initialise(&mut theirs, other);
    compare(&mine, &theirs);
}

/// The memory manager's free entry point owner: an active byte at offset 0
/// and the default heap pointer at offset 0x104.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct MemoryManagerState {
    pub active: u8,
    _pad_01: [u8; 0x103],
    pub default_heap: *mut u8,
}

impl Default for MemoryManagerState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Seams used by the manager free body.
pub struct ManagerFreeSeams {
    /// Fallback C runtime free.
    pub crt_free: fn(*mut u8),
    /// Pool table: 256 entries indexed by the top byte of the pointer.
    pub pool_table: [*mut u8; 256],
    /// Whether the pool owns the pointer.
    pub pool_contains: fn(*mut u8, *mut u8) -> bool,
    /// Release the pointer to its pool.
    pub pool_free: fn(*mut u8, *mut u8),
    /// Find the heap that owns the pointer (null when none).
    pub heap_for: fn(*const MemoryManagerState, *mut u8) -> *mut u8,
    /// Heap free with a zero second argument.
    pub heap_free: fn(*mut u8, *mut u8, i32),
}

impl MemoryManagerState {
    /// Free a pointer through the manager.
    ///
    /// Trace: a null pointer returns at once. When the manager is not
    /// active, or has no default heap, the C runtime free is used. Then
    /// the pool selected by the pointer's top byte is tried: if it owns
    /// the pointer it releases it and the body returns. Otherwise the
    /// owning heap is looked up: if found, its free runs with a zero
    /// argument; if not, the C runtime free is used.
    pub fn free_pointer(&mut self, pointer: *mut u8, seams: &ManagerFreeSeams) {
        if pointer.is_null() {
            return;
        }
        if self.active == 0 {
            (seams.crt_free)(pointer);
            return;
        }
        if self.default_heap.is_null() {
            (seams.crt_free)(pointer);
            return;
        }
        let pool = seams.pool_table[(pointer as usize) >> 24];
        if !pool.is_null() && (seams.pool_contains)(pool, pointer) {
            (seams.pool_free)(pool, pointer);
            return;
        }
        let heap = (seams.heap_for)(self, pointer);
        if !heap.is_null() {
            (seams.heap_free)(heap, pointer, 0);
        } else {
            (seams.crt_free)(pointer);
        }
    }
}

/// The clone-heap allocator owner. The heap array holds 61 entries
/// starting at offset 0x0c; the default heap pointer follows it.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CloneHeapState {
    pub enabled: bool,
    _pad_01: [u8; 3],
    pub unk_04: i32,
    pub unk_08: i32,
    pub heap_array: [*mut u8; 61],
    pub default_heap: *mut u8,
    _rest: [u8; 0x14],
    pub unk_118: u8,
    pub size_class_enabled: bool,
}

impl Default for CloneHeapState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

/// Seams used by the clone-heap allocation body.
pub struct CloneHeapSeams {
    /// Fallback C runtime allocation.
    pub crt_alloc: fn(u32) -> *mut u8,
    /// Size-class heap table indexed by aligned size / 4.
    pub size_class_table: [*mut u8; 129],
    /// Allocate one block from a size-class heap (null on failure).
    pub size_class_alloc: fn(*mut u8) -> *mut u8,
    /// Heap allocation: heap, aligned size, extra argument.
    pub heap_alloc: fn(*mut u8, u32, i32) -> *mut u8,
    /// Out-of-memory handler step: returns the next retry value and sets
    /// the give-up flag through its third argument.
    pub oom_step: fn(*mut u8, i32, &mut bool) -> i32,
    /// The current thread's heap index value.
    pub thread_value: i32,
}

impl CloneHeapState {
    /// Allocate through the clone heap.
    ///
    /// Trace: when disabled, or when there is no default heap, the C
    /// runtime allocation is returned directly (with the original size).
    /// The size is aligned: at most 8 becomes 8, otherwise it is rounded
    /// up to a multiple of 4. When size classes are enabled and the
    /// aligned size is at most 0x200, the size-class heap for the size is
    /// tried once. Then the retry loop runs: allocate from the thread
    /// heap (or the default heap when the thread has none); on failure
    /// and when the heap used was not the default, allocate from the
    /// default heap with the failed result (zero) as the extra argument;
    /// then run the out-of-memory step, looping while its flag is clear,
    /// and once the flag is set try the C runtime allocation with the
    /// aligned size, looping again while that also fails.
    pub fn allocate(&mut self, bytes: u32, seams: &CloneHeapSeams) -> *mut u8 {
        if !self.enabled {
            return (seams.crt_alloc)(bytes);
        }
        let default_heap = self.default_heap;
        if default_heap.is_null() {
            return (seams.crt_alloc)(bytes);
        }
        let aligned = if bytes <= 8 { 8 } else { (bytes + 3) & !3u32 };
        let thread_value = seams.thread_value;
        if self.size_class_enabled && aligned <= 0x200 {
            let size_heap = seams.size_class_table[(aligned >> 2) as usize];
            if !size_heap.is_null() {
                let result = (seams.size_class_alloc)(size_heap);
                if !result.is_null() {
                    return result;
                }
            }
        }
        let thread_heap = self.heap_array[thread_value as usize];
        let mut flag = false;
        let mut value: i32 = 0;
        loop {
            let heap = if thread_heap.is_null() { default_heap } else { thread_heap };
            let result = (seams.heap_alloc)(heap, aligned, 0);
            if !result.is_null() {
                return result;
            }
            if heap != default_heap {
                let result2 = (seams.heap_alloc)(default_heap, aligned, result as i32);
                if !result2.is_null() {
                    return result2;
                }
            }
            value = (seams.oom_step)(heap, value, &mut flag);
            if !flag {
                continue;
            }
            let result3 = (seams.crt_alloc)(aligned);
            if !result3.is_null() {
                return result3;
            }
        }
    }
}

/// A small string: buffer pointer, length and capacity as shorts.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct SmallStringState {
    pub buffer: *mut u8,
    pub length: u16,
    pub capacity: u16,
}

impl Default for SmallStringState {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

impl SmallStringState {
    fn set_length(&mut self, n: u32) {
        self.length = if n <= 65535 { n as u16 } else { 65535 };
    }
    fn set_capacity(&mut self, n: u32) {
        self.capacity = if n <= 65535 { n as u16 } else { 65535 };
    }

    /// Assign text to the small string, growing through the manager heap
    /// when the reserve exceeds the current capacity.
    ///
    /// Trace: the text length is zero for a null text. The reserve is the
    /// larger of the length and the requested minimum. When the reserve
    /// fits the capacity: with a nonzero reserve the text (length + 1
    /// bytes including the terminator) is copied in, or the first byte is
    /// zeroed for a null text; with a zero reserve the buffer is freed
    /// through the manager, cleared, and the capacity set to zero. When
    /// the reserve exceeds the capacity: a new buffer of reserve + 1 is
    /// allocated, the text is copied (or the first byte zeroed), the
    /// previous buffer is freed when non-null, and the capacity becomes
    /// the reserve. The length is set last. Returns whether the length is
    /// nonzero.
    pub fn assign_text(
        &mut self,
        text: *const u8,
        min_capacity: u32,
        allocate: impl Fn(u32) -> *mut u8,
        free: impl FnMut(*mut u8),
    ) -> i32 {
        let mut free = free;
        let len = if text.is_null() {
            0u32
        } else {
            let mut n = 0usize;
            unsafe {
                while *text.add(n) != 0 {
                    n += 1;
                }
            }
            n as u32
        };
        let reserve = if len > min_capacity { len } else { min_capacity };
        if reserve <= self.capacity as u32 {
            if reserve != 0 {
                if !text.is_null() {
                    unsafe {
                        std::ptr::copy_nonoverlapping(text, self.buffer, (len + 1) as usize);
                    }
                } else {
                    unsafe {
                        *self.buffer = 0;
                    }
                }
            } else {
                if !self.buffer.is_null() {
                    free(self.buffer);
                }
                self.buffer = std::ptr::null_mut();
                self.set_capacity(0);
            }
        } else {
            let previous = self.buffer;
            self.buffer = allocate(reserve + 1);
            if !text.is_null() {
                unsafe {
                    std::ptr::copy_nonoverlapping(text, self.buffer, (len + 1) as usize);
                }
            } else {
                unsafe {
                    *self.buffer = 0;
                }
            }
            if !previous.is_null() {
                free(previous);
            }
            self.set_capacity(reserve);
        }
        self.set_length(len);
        if len != 0 {
            1
        } else {
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static ORDER: AtomicUsize = AtomicUsize::new(0);
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn chunk_record_bit_set_does_nothing() {
        let mut owner = ChunkRecordOwner::default();
        owner.kind_byte = 2;
        owner.flags_word = 0x4000; // bit 14 set
        owner.extra_word = 9;
        let mut stream = ChunkStreamState::default();
        let mut called = false;
        owner.build_chunk_record(
            &mut stream,
            |_| {
                called = true;
                std::ptr::null_mut()
            },
            |_| 0,
            || 0,
            |_| {},
        );
        assert!(!called);
        assert_eq!(stream.next_offset, 0);
    }

    #[test]
    fn chunk_record_builds_with_mask() {
        let mut owner = ChunkRecordOwner::default();
        owner.kind_byte = 2;
        owner.flags_word = 0xffff_3fff;
        owner.extra_word = 0xabcd;
        let mut stream = ChunkStreamState::default();
        let mut record = ChunkRecord::default();
        let mut slot_called = false;
        owner.build_chunk_record(
            &mut stream,
            |size| {
                assert_eq!(size, 0x18);
                &mut record as *mut ChunkRecord as *mut u8
            },
            |kind| {
                assert_eq!(kind, 2);
                0x777
            },
            || 0x1234,
            |_| {
                slot_called = true;
            },
        );
        assert_eq!(stream.next_offset, 0x18);
        assert_eq!(record.word_08, 0xffff_3fff & 0x3003_2fe0);
        assert_eq!(record.word_00, 0x777);
        assert_eq!(record.word_0c, 0xabcd);
        assert_eq!(record.word_04, 0);
        assert_eq!(record.short_14, 0x1234);
        assert_eq!(record.word_10, 0);
        assert_eq!(record.short_16, 0);
        assert!(slot_called);
    }

    #[test]
    fn chunk_record_kind_one_keeps_flags() {
        let mut owner = ChunkRecordOwner::default();
        owner.kind_byte = 1;
        owner.flags_word = 0x1111;
        let mut stream = ChunkStreamState::default();
        let mut record = ChunkRecord::default();
        owner.build_chunk_record(
            &mut stream,
            |_| &mut record as *mut ChunkRecord as *mut u8,
            |_| 0,
            || 0,
            |_| {},
        );
        assert_eq!(record.word_08, 0x1111);
    }

    #[test]
    fn compare_states_initialises_both_then_compares() {
        ORDER.store(0, Ordering::SeqCst);
        prepare_and_compare_states(
            0x10 as *const u8,
            0x20 as *const u8,
            |block, src| {
                ORDER.fetch_add(1, Ordering::SeqCst);
                block.words[0] = src as i32;
            },
            |a, b| {
                ORDER.fetch_add(10, Ordering::SeqCst);
                assert_eq!(a.words[0], 0x10);
                assert_eq!(b.words[0], 0x20);
            },
        );
        assert_eq!(ORDER.load(Ordering::SeqCst), 12);
    }

    fn crt_free_mark(p: *mut u8) {
        ORDER.fetch_add(1, Ordering::SeqCst);
        let _ = p;
    }

    #[test]
    fn manager_free_paths() {
        let _g = LOCK.lock().unwrap();
        let mut seams = ManagerFreeSeams {
            crt_free: crt_free_mark,
            pool_table: [std::ptr::null_mut(); 256],
            pool_contains: |_, _| false,
            pool_free: |_, _| { ORDER.fetch_add(100, Ordering::SeqCst); },
            heap_for: |_, _| std::ptr::null_mut(),
            heap_free: |_, _, _| { ORDER.fetch_add(1000, Ordering::SeqCst); },
        };
        let mut mgr = MemoryManagerState::default();
        // null pointer: nothing
        ORDER.store(0, Ordering::SeqCst);
        mgr.free_pointer(std::ptr::null_mut(), &seams);
        assert_eq!(ORDER.load(Ordering::SeqCst), 0);
        // inactive: crt free
        mgr.free_pointer(0x30 as *mut u8, &seams);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        // active but no default heap: crt free
        mgr.active = 1;
        ORDER.store(0, Ordering::SeqCst);
        mgr.free_pointer(0x30 as *mut u8, &seams);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
        // pool owns it: pool free
        mgr.default_heap = 0x40 as *mut u8;
        seams.pool_table[0] = 0x50 as *mut u8;
        seams.pool_contains = |_, _| true;
        ORDER.store(0, Ordering::SeqCst);
        mgr.free_pointer(0x30 as *mut u8, &seams);
        assert_eq!(ORDER.load(Ordering::SeqCst), 100);
        // heap owns it: heap free
        seams.pool_contains = |_, _| false;
        seams.heap_for = |_, _| 0x60 as *mut u8;
        ORDER.store(0, Ordering::SeqCst);
        mgr.free_pointer(0x30 as *mut u8, &seams);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1000);
        // nobody owns it: crt free
        seams.heap_for = |_, _| std::ptr::null_mut();
        ORDER.store(0, Ordering::SeqCst);
        mgr.free_pointer(0x30 as *mut u8, &seams);
        assert_eq!(ORDER.load(Ordering::SeqCst), 1);
    }

    fn crt_alloc_7(_n: u32) -> *mut u8 {
        0x70 as *mut u8
    }
    fn heap_alloc_fail(_h: *mut u8, _n: u32, _x: i32) -> *mut u8 {
        std::ptr::null_mut()
    }
    fn oom_give_up(_h: *mut u8, v: i32, flag: &mut bool) -> i32 {
        *flag = true;
        v + 1
    }

    #[test]
    fn clone_heap_disabled_uses_crt_with_original_size() {
        let mut heap = CloneHeapState::default();
        let seams = CloneHeapSeams {
            crt_alloc: |n| {
                assert_eq!(n, 3);
                0x70 as *mut u8
            },
            size_class_table: [std::ptr::null_mut(); 129],
            size_class_alloc: |_| std::ptr::null_mut(),
            heap_alloc: heap_alloc_fail,
            oom_step: oom_give_up,
            thread_value: 0,
        };
        assert_eq!(heap.allocate(3, &seams), 0x70 as *mut u8);
    }

    #[test]
    fn clone_heap_falls_back_through_loop() {
        let mut heap = CloneHeapState::default();
        heap.enabled = true;
        heap.default_heap = 0x80 as *mut u8;
        let seams = CloneHeapSeams {
            crt_alloc: crt_alloc_7,
            size_class_table: [std::ptr::null_mut(); 129],
            size_class_alloc: |_| std::ptr::null_mut(),
            heap_alloc: heap_alloc_fail,
            oom_step: oom_give_up,
            thread_value: 0,
        };
        // thread heap null -> default heap alloc fails -> oom sets flag ->
        // crt alloc with aligned size succeeds
        assert_eq!(heap.allocate(3, &seams), 0x70 as *mut u8);
    }

    #[test]
    fn small_string_assign_within_capacity() {
        let mut s = SmallStringState::default();
        let mut buf = [0u8; 16];
        s.buffer = buf.as_mut_ptr();
        s.capacity = 15;
        let text = b"abc\0";
        let r = s.assign_text(text.as_ptr(), 0, |_| std::ptr::null_mut(), |_| {});
        assert_eq!(r, 1);
        assert_eq!(s.length, 3);
        assert_eq!(&buf[..4], b"abc\0");
    }

    #[test]
    fn small_string_assign_grows_and_frees_previous() {
        let mut s = SmallStringState::default();
        let mut old = [0u8; 4];
        s.buffer = old.as_mut_ptr();
        s.capacity = 3;
        let mut newbuf = [0u8; 32];
        let newptr = newbuf.as_mut_ptr();
        let mut freed: *mut u8 = std::ptr::null_mut();
        let text = b"0123456789\0";
        let r = s.assign_text(
            text.as_ptr(),
            0,
            |n| {
                assert_eq!(n, 11);
                newptr
            },
            |p| {
                freed = p;
            },
        );
        assert_eq!(r, 1);
        assert_eq!(s.length, 10);
        assert_eq!(s.capacity, 10);
        assert_eq!(freed, old.as_mut_ptr());
        assert_eq!(&newbuf[..11], b"0123456789\0");
    }

    #[test]
    fn small_string_assign_empty_frees_buffer() {
        let mut s = SmallStringState::default();
        let mut old = [0u8; 4];
        s.buffer = old.as_mut_ptr();
        s.capacity = 3;
        let mut freed: *mut u8 = std::ptr::null_mut();
        let r = s.assign_text(std::ptr::null(), 0, |_| std::ptr::null_mut(), |p| {
            freed = p;
        });
        assert_eq!(r, 0);
        assert_eq!(s.length, 0);
        assert_eq!(s.capacity, 0);
        assert!(s.buffer.is_null());
        assert_eq!(freed, old.as_mut_ptr());
    }
}
