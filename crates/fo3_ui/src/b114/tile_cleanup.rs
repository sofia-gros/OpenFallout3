//! Pool recycling, singleton/font cleanup, state clearing, and
//! scalar-deleting destructors. Heap operations are named seams.

/// Releases an object into the shared pool when it holds fewer than 10
/// entries; otherwise frees the object's buffer through the seam, zeroes
/// buffer/capacity/count, and frees the object itself.
pub struct PoolItem {
    pub has_buffer: bool,
    pub count: u16,
    pub capacity: u16,
}

pub fn recycle_pool_item(
    pool_len: &mut usize,
    item: &mut PoolItem,
    pool_push: &mut dyn FnMut(),
    free: &mut dyn FnMut(&'static str),
) {
    if *pool_len < 10 {
        *pool_len += 1;
        pool_push();
        return;
    }
    if item.has_buffer {
        free("buffer");
    }
    item.has_buffer = false;
    item.capacity = 0;
    item.count = 0;
    free("item");
}

/// Destroys a singleton through its cleanup seam and nulls the holder.
pub fn destroy_singleton<T>(
    holder: &mut Option<T>,
    cleanup: &mut dyn FnMut(&T),
    free: &mut dyn FnMut(&T),
) {
    if let Some(value) = holder.as_ref() {
        cleanup(value);
        free(value);
    }
    *holder = None;
}

/// Clears a state block's data pointer through the free seam, then zeroes
/// the pointer and both counters (second first, then first).
pub fn clear_state_data(
    has_data: bool,
    data: &mut Option<usize>,
    first: &mut u16,
    second: &mut u16,
    free: &mut dyn FnMut(usize),
) {
    if has_data {
        if let Some(p) = *data {
            free(p);
        }
    }
    *data = None;
    *second = 0;
    *first = 0;
}

/// Scalar-deleting destructor, variant A: stores the vtable word
/// 0xea972c, runs the destructor seam, and frees the block through the
/// heap seam when flag bit 0 is set. Returns the block id unchanged.
pub fn scalar_deleting_destructor_a(
    vtable_word: &mut u32,
    flag: u8,
    destroy: &mut dyn FnMut(),
    free: &mut dyn FnMut(),
) {
    *vtable_word = 0xea972c;
    destroy();
    if flag & 1 != 0 {
        free();
    }
}

/// Scalar-deleting destructor, variant B: runs the destructor seam, and
/// frees the 32-byte block through the heap seam when flag bit 0 is set.
/// Returns the block id unchanged.
pub fn scalar_deleting_destructor_b(
    flag: u32,
    destroy: &mut dyn FnMut(),
    free: &mut dyn FnMut(u32),
) {
    destroy();
    if flag & 1 != 0 {
        free(32);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_deleting_destructors() {
        let mut word = 0u32;
        let mut dtors = 0;
        let mut frees = 0;
        scalar_deleting_destructor_a(&mut word, 1, &mut || dtors += 1, &mut || frees += 1);
        assert_eq!(word, 0xea972c);
        assert_eq!((dtors, frees), (1, 1));
        scalar_deleting_destructor_a(&mut word, 0, &mut || dtors += 1, &mut || frees += 1);
        assert_eq!((dtors, frees), (2, 1));
        let mut freed = Vec::new();
        scalar_deleting_destructor_b(1, &mut || {}, &mut |n| freed.push(n));
        scalar_deleting_destructor_b(0, &mut || {}, &mut |n| freed.push(n));
        assert_eq!(freed, vec![32]);
    }

    #[test]
    fn pool_recycle_paths() {
        let mut len = 9usize;
        let mut item = PoolItem { has_buffer: true, count: 3, capacity: 4 };
        let mut freed: Vec<&'static str> = Vec::new();
        recycle_pool_item(&mut len, &mut item, &mut || {}, &mut |what| freed.push(what));
        assert_eq!(len, 10);
        assert!(freed.is_empty());
        recycle_pool_item(&mut len, &mut item, &mut || {}, &mut |what| freed.push(what));
        assert_eq!(freed, vec!["buffer", "item"]);
        assert_eq!((item.count, item.capacity, item.has_buffer), (0, 0, false));
    }
}
