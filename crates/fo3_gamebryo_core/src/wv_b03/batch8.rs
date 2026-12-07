//! Eighth batch: file-location wrapper, density-table build, cached
//! generator construction, flag applies, and fill-with-rollback.

/// Empty destructor body: the function itself does nothing (member
/// destruction is implicit in the original).
pub fn empty_destructor() {}

/// File-location wrapper: an archive type of -1 becomes 0xffff; a
/// drive-letter name adds flags 5, a ".\"-prefixed name adds flag 4
/// and loses the prefix, and a leading backslash is stripped before
/// the locate seam runs. On NOTFOUND (0) the output path is emptied;
/// otherwise it receives the working path.
pub fn locate_file(
    file_name: &str,
    file_path: Option<&mut String>,
    flags: u32,
    archive_type: u32,
    locate: &mut dyn FnMut(&str, u32, u32) -> i32,
) -> i32 {
    let mut archive_type = archive_type;
    if archive_type == 0xffff_ffff {
        archive_type = 0xffff;
    }
    let mut result = 0;
    let mut flags = flags;
    let mut name = file_name;
    let bytes = file_name.as_bytes();
    if bytes.get(1) == Some(&b':') {
        flags |= 5;
    } else if bytes.first() == Some(&b'.') && bytes.get(1) == Some(&b'\\') {
        flags |= 4;
        name = &file_name[2..];
    }
    let path: String = if name.starts_with('\\') {
        name[1..].to_string()
    } else {
        name.to_string()
    };
    result = locate(&path, flags, archive_type);
    if result == 0 {
        if let Some(out) = file_path {
            out.clear();
        }
    } else if let Some(out) = file_path {
        out.clear();
        out.push_str(&path);
    }
    result
}

/// Flag apply: bit 10 (0x400) of the flags word follows the enabled
/// argument, then the apply seam runs with the current value.
pub struct FlagApply {
    pub flags: u32,
    pub value: f32,
}

pub fn set_flag_and_apply(state: &mut FlagApply, enabled: bool, apply: &mut dyn FnMut(f32)) {
    state.flags = if enabled {
        state.flags | 0x400
    } else {
        state.flags & !0x400
    };
    apply(state.value);
}

/// Density-table build: two 60-float tables are allocated; starting
/// at 0 with step 0.01 (symmetric) or 0.02, each coordinate is stored,
/// its density evaluated through the seam and stored, and the walk
/// advances by step/density — stopping at the first non-positive
/// density. Running off the table panics "area too large"; finishing
/// below 50 entries panics "area too small". The scale field becomes
/// count*2 (symmetric) or count.
pub struct DensityTable {
    pub not_ready: bool,
    pub scale: f32,
    pub coords: Vec<f32>,
    pub values: Vec<f32>,
}

pub fn build_density_table(
    table: &mut DensityTable,
    symmetric: bool,
    density: &mut dyn FnMut(f32) -> f32,
) {
    table.not_ready = false;
    table.coords = vec![0.0; 60];
    table.values = vec![0.0; 60];
    let mut a = 0.0f32;
    let x = if symmetric { 0.01f32 } else { 0.02f32 };
    let mut count = 0usize;
    let mut completed = false;
    while count < 60 {
        table.coords[count] = a;
        let f = density(a);
        table.values[count] = f;
        if f <= 0.0 {
            completed = true;
            break;
        }
        a = x / f + a;
        count += 1;
    }
    if !completed {
        panic!("Newran: area too large");
    }
    if count < 50 {
        panic!("Newran: area too small");
    }
    table.scale = if symmetric {
        count as f32 * 2.0
    } else {
        count as f32
    };
}

/// Cached generator construction: the first construction builds the
/// table (through the build seam, which is the density-table build
/// with symmetric=true) and publishes its fields into the globals;
/// later constructions adopt the published fields and clear their
/// not-ready flag. The global count increments in both cases.
pub struct GeneratorState {
    pub not_ready: bool,
    pub scale: f32,
    pub coords: Vec<f32>,
    pub values: Vec<f32>,
}

pub struct GeneratorCache {
    pub count: i32,
    pub scale: f32,
    pub coords: Vec<f32>,
    pub values: Vec<f32>,
}

pub fn construct_cached_generator(
    state: &mut GeneratorState,
    cache: &mut GeneratorCache,
    build: &mut dyn FnMut(&mut GeneratorState),
) {
    if cache.count != 0 {
        state.not_ready = false;
        state.scale = cache.scale;
        state.coords = cache.coords.clone();
        state.values = cache.values.clone();
    } else {
        build(state);
        cache.scale = state.scale;
        cache.coords = state.coords.clone();
        cache.values = state.values.clone();
    }
    cache.count += 1;
}

/// Time-output fetch: the output pair is zeroed; the archive lookup
/// seam may redirect the source to the found record's field; the
/// time-read seam then fills the output from the source.
pub fn fetch_time_output(
    source: usize,
    third: i32,
    output: &mut (u32, u32),
    lookup: &mut dyn FnMut(usize, i32) -> Option<usize>,
    read_time: &mut dyn FnMut(usize, &mut (u32, u32)),
) {
    *output = (0, 0);
    let mut source = source;
    if let Some(field) = lookup(source, third) {
        source = field;
    }
    read_time(source, output);
}

/// Lazy one-shot initialisation: a non-zero guard word returns 1 at
/// once; otherwise three fields zero, the argument is stored in the
/// guard, the init seam runs, and the ready byte is returned.
pub struct LazyInit {
    pub field_at_14: i32,
    pub field_at_18: i32,
    pub field_at_20: i32,
    pub guard_at_24: i32,
    pub ready_at_2c: u8,
}

pub fn lazy_initialise(state: &mut LazyInit, value: i32, init: &mut dyn FnMut()) -> u8 {
    if state.guard_at_24 != 0 {
        return 1;
    }
    state.field_at_18 = 0;
    state.field_at_14 = 0;
    state.field_at_20 = 0;
    state.guard_at_24 = value;
    init();
    state.ready_at_2c
}

/// Object assignment: the sub-object init seam runs, the scalar
/// fields copy in order, then the sub-object copy seam runs.
#[derive(Clone, PartialEq)]
pub struct AssignObject {
    pub word_at_00: i32,
    pub float_at_04: f32,
    pub float_at_08: f32,
    pub word_at_0c: i32,
    pub word_at_10: i32,
    pub byte_at_14: u8,
    pub sub: usize,
}

pub fn assign_object(
    dest: &mut AssignObject,
    src: &AssignObject,
    sub_init: &mut dyn FnMut(),
    sub_copy: &mut dyn FnMut(usize),
) {
    sub_init();
    dest.word_at_00 = src.word_at_00;
    dest.float_at_04 = src.float_at_04;
    dest.float_at_08 = src.float_at_08;
    dest.word_at_0c = src.word_at_0c;
    dest.word_at_10 = src.word_at_10;
    dest.byte_at_14 = src.byte_at_14;
    sub_copy(src.sub);
}

/// Seek adapter: a null object yields -1; otherwise the target's
/// seek slot runs with the offset truncated to int and the mode, and
/// the result is 0 regardless of the slot's own return.
pub fn seek_adapter(
    object: Option<usize>,
    offset: i64,
    mode: i32,
    seek_slot: &mut dyn FnMut(usize, i32, i32) -> i32,
) -> i32 {
    match object {
        None => -1,
        Some(object) => {
            seek_slot(object, offset as i32, mode);
            0
        }
    }
}

/// Small-string reset: the slot takes the shared token; when the
/// capacity is at least 0x10 the allocation is freed through the
/// seam; capacity becomes 0xf, the length word and flag byte zero;
/// finally the member reset seam tail-runs.
pub struct SmallString {
    pub slot: usize,
    pub allocation: usize,
    pub flag: u8,
    pub length: u32,
    pub capacity: u32,
}

pub fn reset_small_string(
    state: &mut SmallString,
    slot_token: usize,
    heap_free: &mut dyn FnMut(usize),
    member_reset: &mut dyn FnMut(),
) {
    state.slot = slot_token;
    if state.capacity >= 0x10 {
        heap_free(state.allocation);
    }
    state.capacity = 0xf;
    state.length = 0;
    state.flag = 0;
    member_reset();
}

/// Node creation: the create seam produces the node token, it is
/// written to the out slot, and the result reports non-null.
pub fn create_node(out: &mut Option<usize>, create: &mut dyn FnMut() -> Option<usize>) -> bool {
    let node = create();
    *out = node;
    node.is_some()
}

/// Counter-gated finish: when the two counters differ, the counter
/// wait seam runs; then active clears and ready sets, in that order.
pub struct FinishState {
    pub first: i32,
    pub second: i32,
    pub ready: bool,
    pub active: bool,
}

pub fn finish_when_counters_differ(state: &mut FinishState, wait: &mut dyn FnMut()) {
    if state.second != state.first {
        wait();
    }
    state.active = false;
    state.ready = true;
}

/// Worker synchronisation round: processing sets; the signal
/// semaphore is released through the seam and its count incremented;
/// the wait semaphore is waited on through the seam and its count
/// decremented; processing clears.
pub struct WorkerSync {
    pub processing: bool,
    pub signal_count: i32,
    pub wait_count: i32,
}

pub fn worker_sync_round(
    state: &mut WorkerSync,
    release_signal: &mut dyn FnMut(),
    wait_on: &mut dyn FnMut(),
) {
    state.processing = true;
    release_signal();
    state.signal_count = state.signal_count.wrapping_add(1);
    wait_on();
    state.wait_count = state.wait_count.wrapping_sub(1);
    state.processing = false;
}

/// Deleting destructor that also clears a word: table token
/// installs, the word at 0x44 zeroes, then the conditional free.
pub fn deleting_destroy_clear_word(
    table: &mut usize,
    word_at_44: &mut u32,
    table_token: usize,
    flags: u32,
    self_token: usize,
    heap_free: &mut dyn FnMut(usize),
) -> usize {
    *table = table_token;
    *word_at_44 = 0;
    if (flags & 1) != 0 {
        heap_free(self_token);
    }
    self_token
}

/// Uninitialised fill with rollback: elements are constructed in
/// order through the seam; on the first failure, every element
/// constructed so far is destroyed in order and the failure
/// propagates (the original rethrows).
pub fn uninit_fill(
    count: usize,
    construct: &mut dyn FnMut(usize) -> Result<(), ()>,
    destroy: &mut dyn FnMut(usize),
) -> Result<(), ()> {
    let mut done = 0usize;
    for i in 0..count {
        match construct(i) {
            Ok(()) => {
                done += 1;
            }
            Err(()) => {
                for j in 0..done {
                    destroy(j);
                }
                return Err(());
            }
        }
    }
    let _ = done;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locate_wrapper() {
        let mut out = Some(String::from("junk"));
        let r = locate_file("C:\\a\\b.txt", out.as_mut(), 0, 0xffff_ffff, &mut |path, flags, at| {
            assert_eq!(path, "C:\\a\\b.txt");
            assert_eq!(flags, 5);
            assert_eq!(at, 0xffff);
            2
        });
        assert_eq!(r, 2);
        assert_eq!(out.unwrap(), "C:\\a\\b.txt");
        let mut out2 = Some(String::from("junk"));
        let r2 = locate_file(".\\b.txt", out2.as_mut(), 0, 3, &mut |path, flags, _| {
            assert_eq!(path, "b.txt");
            assert_eq!(flags, 4);
            0
        });
        assert_eq!(r2, 0);
        assert_eq!(out2.unwrap(), "");
    }

    #[test]
    fn density_table_bounds() {
        let mut table = DensityTable {
            not_ready: true,
            scale: 0.0,
            coords: vec![],
            values: vec![],
        };
        // Density 1.0 for the first 55 steps then 0: count stops at 55.
        let mut calls = 0;
        build_density_table(&mut table, false, &mut |_| {
            calls += 1;
            if calls > 55 {
                0.0
            } else {
                1.0
            }
        });
        assert_eq!(table.scale, 55.0);
        assert!(!table.not_ready);
    }

    #[test]
    #[should_panic(expected = "Newran: area too small")]
    fn density_table_too_small() {
        let mut table = DensityTable {
            not_ready: true,
            scale: 0.0,
            coords: vec![],
            values: vec![],
        };
        build_density_table(&mut table, true, &mut |_| 0.0);
    }

    #[test]
    fn fill_rollback() {
        let mut destroyed = Vec::new();
        let r = uninit_fill(
            5,
            &mut |i| if i == 3 { Err(()) } else { Ok(()) },
            &mut |j| destroyed.push(j),
        );
        assert_eq!(r, Err(()));
        assert_eq!(destroyed, vec![0, 1, 2]);
        assert_eq!(uninit_fill(3, &mut |_| Ok(()), &mut |_| {}), Ok(()));
    }

    #[test]
    fn lazy_and_sync() {
        let mut s = LazyInit {
            field_at_14: 9,
            field_at_18: 9,
            field_at_20: 9,
            guard_at_24: 0,
            ready_at_2c: 77,
        };
        let mut inits = 0;
        assert_eq!(lazy_initialise(&mut s, 5, &mut || inits += 1), 77);
        assert_eq!(s.guard_at_24, 5);
        assert_eq!(inits, 1);
        assert_eq!(lazy_initialise(&mut s, 6, &mut || inits += 1), 1);
        assert_eq!(inits, 1);

        let mut w = WorkerSync {
            processing: false,
            signal_count: 0,
            wait_count: 1,
        };
        use std::cell::RefCell;
        let order = RefCell::new(Vec::new());
        worker_sync_round(
            &mut w,
            &mut || order.borrow_mut().push('r'),
            &mut || order.borrow_mut().push('w'),
        );
        assert_eq!(*order.borrow(), vec!['r', 'w']);
        assert_eq!((w.signal_count, w.wait_count), (1, 0));
        assert!(!w.processing);
    }
}
