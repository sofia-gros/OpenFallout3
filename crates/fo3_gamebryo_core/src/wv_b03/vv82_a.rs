//! VV-82 batch A: small self-contained bodies — key comparison, default
//! constructions, owned-field release, tree-iterator steps, small-string
//! reset, pair-vector push/insert, and assorted one-call forwards.

/// Shared zero triple datum: three zero integers, produced on demand.
/// Its storage is zero-filled, so every field reads 0.
pub fn zero_event_triple() -> [i32; 3] {
    [0, 0, 0]
}

/// Three-way comparison of two 64-bit sort keys: -1, 0 or 1.
pub fn compare_sort_keys(value: u64, rhs: u64) -> i32 {
    if value < rhs {
        -1
    } else if value > rhs {
        1
    } else {
        0
    }
}

/// Branch tuning defaults, in construction order. The six sub-object
/// pointers are allocated after all scalar stores, in the order
/// slot58, slot54, slot64, slot6c, slot68, slot60.
#[derive(Clone, PartialEq, Debug)]
pub struct BranchDefaults {
    pub count_a: i32,
    pub count_b: i32,
    pub factor_a: f32,
    pub factor_b: f32,
    pub factor_c: f32,
    pub factor_d: f32,
    pub factor_e: f32,
    pub flag_a: u8,
    pub flag_b: u8,
    pub flag_c: u8,
    pub gain_a: f32,
    pub gain_b: f32,
    pub seed: i32,
    pub gain_c: f32,
    pub range_a: f32,
    pub range_b: f32,
    pub gain_d: f32,
    pub mix_a: f32,
    pub mix_b: f32,
    pub mix_c: f32,
    pub mix_d: f32,
    pub gain_e: f32,
    pub tail: i32,
    pub sub54: usize,
    pub sub58: usize,
    pub sub5c: i32,
    pub sub60: usize,
    pub sub64: usize,
    pub sub68: usize,
    pub sub6c: usize,
    pub sub70: i32,
}

pub fn new_branch_defaults(alloc: &mut dyn FnMut() -> usize) -> BranchDefaults {
    let mut out = BranchDefaults {
        count_a: 6,
        count_b: 3,
        factor_a: 0.3,
        factor_b: 1.0,
        factor_c: 0.3,
        factor_d: 1.0,
        factor_e: 1.0,
        flag_a: 1,
        flag_b: 0,
        flag_c: 0,
        gain_a: 0.0,
        gain_b: 1.0,
        seed: 0,
        gain_c: 1.0,
        range_a: 30.0,
        range_b: 10.0,
        gain_d: 1.0,
        mix_a: 0.5,
        mix_b: 0.25,
        mix_c: 0.3,
        mix_d: 0.1,
        gain_e: 1.0,
        tail: 0,
        sub54: 0,
        sub58: 0,
        sub5c: 0,
        sub60: 0,
        sub64: 0,
        sub68: 0,
        sub6c: 0,
        sub70: 0,
    };
    out.sub58 = alloc();
    out.sub54 = alloc();
    out.sub64 = alloc();
    out.sub6c = alloc();
    out.sub68 = alloc();
    out.sub60 = alloc();
    out
}

/// The sub-object constructed alongside the branch defaults: a block
/// of twenty-four words whose construction stores 0.0, 1.0, 0.0 into
/// the first three float fields (the second word therefore holds the
/// bit pattern of 1.0f) and zeroes the vector elements that follow;
/// modelled as integer words.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct PlainSubObject {
    pub fields: [i32; 24],
}

pub fn new_plain_sub_object() -> PlainSubObject {
    let mut out = PlainSubObject::default();
    out.fields[1] = 1.0f32.to_bits() as i32;
    out
}

/// Leaf-object construction: three zeroed vectors and cleared scalars,
/// in traced order (flag10, index14=-1, flag18, vec1 z/y/x, vec2 z/y/x,
/// vec3 z/y/x, flag40, float44, int48).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct LeafObjectState {
    pub flag10: u8,
    pub index14: i32,
    pub flag18: u8,
    pub vec1: [f32; 3],
    pub vec2: [f32; 3],
    pub vec3: [f32; 3],
    pub flag40: u8,
    pub float44: f32,
    pub int48: i32,
}

pub fn new_leaf_object_state() -> LeafObjectState {
    let mut out = LeafObjectState::default();
    out.flag10 = 0;
    out.index14 = -1;
    out.flag18 = 0;
    out.vec1 = [0.0, 0.0, 0.0];
    out.vec2 = [0.0, 0.0, 0.0];
    out.vec3 = [0.0, 0.0, 0.0];
    out.flag40 = 0;
    out.float44 = 0.0;
    out.int48 = 0;
    out
}

/// Owned-field release: frees the single pointer and zeroes it; when
/// the array pointer is present, frees each of count elements, frees
/// the array and zeroes it; frees the third pointer and zeroes it;
/// finally the owner itself is handed to the container free seam.
pub struct OwnedFields {
    pub single: usize,
    pub array: usize,
    pub elements: Vec<usize>,
    pub third: usize,
}

pub fn release_owned_fields(
    fields: &mut OwnedFields,
    free: &mut dyn FnMut(usize),
    free_self: &mut dyn FnMut(),
) {
    free(fields.single);
    fields.single = 0;
    if fields.array != 0 {
        for i in 0..fields.elements.len() {
            let element = fields.elements[i];
            free(element);
        }
        free(fields.array);
        fields.array = 0;
    }
    free(fields.third);
    fields.third = 0;
    free_self();
}

/// Checked pair equality: a zero first word or a mismatch with the
/// other pair's first word is an invalid state (asserts); otherwise
/// the result is whether the second words are equal.
pub fn pair_equals_checked(pair: [i32; 2], other: [i32; 2]) -> bool {
    if pair[0] == 0 || pair[0] != other[0] {
        panic!("invalid iterator state");
    }
    pair[1] == other[1]
}

/// Tree node table for the iterator steps: left/right/parent links by
/// index plus the nil (sentinel) flag per node.
pub struct TreeNodes {
    pub left: Vec<usize>,
    pub right: Vec<usize>,
    pub parent: Vec<usize>,
    pub is_nil: Vec<bool>,
    pub has_container: bool,
}

impl TreeNodes {
    fn min_node(&self, mut node: usize) -> usize {
        while !self.is_nil[self.left[node]] {
            node = self.left[node];
        }
        node
    }
    fn max_node(&self, mut node: usize) -> usize {
        while !self.is_nil[self.right[node]] {
            node = self.right[node];
        }
        node
    }
}

/// Iterator predecessor step: from the sentinel go to its right child
/// (asserting if that is still the sentinel); from a node with a left
/// subtree go to that subtree's maximum; otherwise climb parents
/// while arriving from the left, asserting if the sentinel is reached.
pub fn tree_predecessor(nodes: &TreeNodes, ptr: &mut usize) {
    if !nodes.has_container {
        panic!("invalid iterator state");
    }
    if nodes.is_nil[*ptr] {
        *ptr = nodes.right[*ptr];
        if nodes.is_nil[*ptr] {
            panic!("invalid iterator state");
        }
    } else if !nodes.is_nil[nodes.left[*ptr]] {
        *ptr = nodes.max_node(nodes.left[*ptr]);
    } else {
        let mut pnode;
        loop {
            pnode = nodes.parent[*ptr];
            if nodes.is_nil[pnode] || *ptr != nodes.left[pnode] {
                break;
            }
            *ptr = pnode;
        }
        if nodes.is_nil[*ptr] {
            panic!("invalid iterator state");
        }
        *ptr = pnode;
    }
}

/// Iterator successor step: the sentinel asserts; from a node with a
/// right subtree go to that subtree's minimum; otherwise climb
/// parents while arriving from the right, ending at the parent.
pub fn tree_successor(nodes: &TreeNodes, ptr: &mut usize) {
    if !nodes.has_container {
        panic!("invalid iterator state");
    }
    let node = *ptr;
    if nodes.is_nil[node] {
        panic!("invalid iterator state");
    } else if !nodes.is_nil[nodes.right[*ptr]] {
        *ptr = nodes.min_node(nodes.right[*ptr]);
    } else {
        let mut pnode;
        loop {
            pnode = nodes.parent[*ptr];
            if nodes.is_nil[pnode] || *ptr != nodes.right[pnode] {
                break;
            }
            *ptr = pnode;
        }
        *ptr = pnode;
    }
}

/// Small-string reset: a heap buffer (capacity at least 16) is freed,
/// capacity becomes 15, length 0 and the first byte 0.
pub struct SmallStringBuffer {
    pub heap: usize,
    pub length: u32,
    pub capacity: u32,
    pub first_byte: u8,
}

pub fn reset_small_string_buffer(s: &mut SmallStringBuffer, free: &mut dyn FnMut(usize)) {
    if s.capacity >= 0x10 {
        free(s.heap);
    }
    s.capacity = 0xf;
    s.length = 0;
    s.first_byte = 0;
}

/// Outer object construction: three leading integers stored, the
/// inner small string reset (capacity 15, length 0, first byte 0) and
/// assigned from the source through the seam with bounds (0, -1), the
/// inner length field copied from the source, then the byte flag
/// stored and the trailing byte zeroed.
pub struct OuterWithInner {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub inner: SmallStringBuffer,
    pub inner_len_field: i32,
    pub flag_byte: u8,
    pub tail_byte: u8,
}

pub fn construct_outer_with_inner(
    a: i32,
    b: i32,
    c: i32,
    source_len_field: i32,
    flag: u8,
    inner_assign: &mut dyn FnMut(i32, i32),
) -> OuterWithInner {
    let mut inner = SmallStringBuffer {
        heap: 0,
        length: 0,
        capacity: 0xf,
        first_byte: 0,
    };
    inner_assign(0, -1);
    inner.length = 0;
    OuterWithInner {
        a,
        b,
        c,
        inner,
        inner_len_field: source_len_field,
        flag_byte: flag,
        tail_byte: 0,
    }
}

/// Single-owned-pointer clear: the count is zeroed first; a present
/// data pointer is freed and zeroed; the two trailing fields zero.
pub struct SingleOwned {
    pub count: u32,
    pub data: usize,
    pub field0c: u32,
    pub field10: u32,
}

pub fn clear_single_owned(o: &mut SingleOwned, free: &mut dyn FnMut(usize)) {
    o.count = 0;
    if o.data != 0 {
        free(o.data);
        o.data = 0;
    }
    o.field0c = 0;
    o.field10 = 0;
}

/// Scalar-deleting destroy pattern: the destroy seam runs, and the
/// storage free seam runs only when flags bit 0 is set; the object
/// token is returned either way.
pub fn scalar_deleting_destroy(
    token: usize,
    flags: u32,
    destroy: &mut dyn FnMut(),
    free: &mut dyn FnMut(usize),
) -> usize {
    destroy();
    if flags & 1 != 0 {
        free(token);
    }
    token
}

/// Vector-of-pairs insert: the offset is 0 for an empty vector, else
/// the distance from begin to the insertion point; the insert seam
/// runs and the result is begin plus the saved offset.
pub fn pair_vector_insert(
    size: usize,
    where_offset: usize,
    insert: &mut dyn FnMut(),
) -> usize {
    let off = if size == 0 { 0 } else { where_offset };
    insert();
    off
}

/// Pair-vector push back: with spare capacity the pair is written at
/// the end through the stationary-source copy seam (two words) and the
/// end advances by one pair; otherwise the grow-insert seam runs after
/// a begin/end order check that asserts when begin is past the end.
pub struct PairVector {
    pub begin: usize,
    pub end: usize,
    pub capacity_end: usize,
}

pub fn pair_vector_push(
    v: &mut PairVector,
    value: i32,
    copy_pair: &mut dyn FnMut(usize, i32),
    grow_insert: &mut dyn FnMut(i32),
) {
    if (v.end - v.begin) / 2 < (v.capacity_end - v.begin) / 2 {
        let current = v.end;
        copy_pair(current, value);
        v.end = current + 2;
        return;
    }
    let last = v.end;
    if v.begin > last {
        panic!("invalid iterator state");
    }
    grow_insert(value);
    let _ = last;
}

/// Checked bit-vector word advance: walks (word, bit) from the start
/// position to the end position, setting or clearing each visited bit
/// according to the flag byte, asserting on any out-of-range offset;
/// the advance after the last bit uses offset+1 and asserts when it
/// would pass the total size.
#[allow(clippy::too_many_arguments)]
pub fn bit_vector_assign_range(
    words: &mut [u32],
    total_bits: u32,
    base_word: usize,
    mut word: usize,
    mut bit: u32,
    end_word: usize,
    end_bit: u32,
    set_bits: bool,
) {
    while word != end_word || bit != end_bit {
        // offset of (word, bit) relative to the base word
        let index = word - base_word;
        let offset = (index as u32) * 32 + bit;
        if offset >= total_bits {
            panic!("invalid iterator state");
        }
        if set_bits {
            words[word] |= 1u32 << bit;
        } else {
            words[word] &= !(1u32 << bit);
        }
        let next_offset = (index as u32) * 32 + bit + 1;
        if next_offset <= total_bits {
            if bit < 0x1f {
                bit += 1;
            } else {
                bit = 0;
                word += 1;
            }
        } else {
            // Canon calls its invalid-state routine when the advance
            // would pass the total size; without it this loop would
            // reprocess the same bit forever.
            panic!("invalid iterator state");
        }
    }
}

/// Bit-vector iterator offset advance: a zero offset returns at once;
/// a missing container or pointer asserts; negative offsets assert
/// when they would move before the start, positive when past the
/// size; the word pointer and bit offset are then adjusted with the
/// division/modulo-by-32 split (negative offsets borrow one extra
/// word).
pub struct BitIterator {
    pub container: usize,
    pub word: i64,
    pub bit_offset: u32,
    pub actual_offset: u32,
    pub container_size: u32,
}

pub fn bit_iterator_advance(it: &mut BitIterator, off: i32) {
    if off == 0 {
        return;
    }
    if !(it.container != 0 && it.word != 0) {
        panic!("invalid iterator state");
    }
    if off < 0 {
        if !(it.actual_offset >= (-off) as u32) {
            panic!("invalid iterator state");
        }
    } else if !(it.actual_offset + off as u32 <= it.container_size) {
        panic!("invalid iterator state");
    }
    if off < 0 && (it.bit_offset as i32) < -off {
        let new_off = (it.bit_offset as i32 + off) as u32;
        it.word -= 1 + (((-1i32) - new_off as i32) as u32 / 32) as i64;
        it.bit_offset = new_off % 32;
    } else {
        let new_off = (it.bit_offset as i32 + off) as u32;
        it.word += (new_off / 32) as i64;
        it.bit_offset = new_off % 32;
    }
    it.actual_offset = (it.actual_offset as i32 + off) as u32;
}

/// Process-input accumulator: when the ready flag is clear the slot
/// seam is invoked with (0, 0) first; the total grows by the hash
/// seam's result for the input.
pub fn accumulate_input(
    ready: bool,
    total: &mut u32,
    input: &[u8],
    slot: &mut dyn FnMut(i32, i32),
    hash: &mut dyn FnMut(&[u8]) -> u32,
) {
    if !ready {
        slot(0, 0);
    }
    *total += hash(input);
}

/// Process-data accumulator: the total grows by the callee seam's
/// result for the data block; the callee result is returned through
/// the total only.
pub fn accumulate_data(total: &mut u32, data: &[u8], process: &mut dyn FnMut(&[u8]) -> u32) {
    *total += process(data);
}

/// Lazy field fetch: when the field is zero the slot seam runs, then
/// the (possibly updated) field is returned.
pub fn lazy_field(field: &mut i32, slot: &mut dyn FnMut(&mut i32)) -> i32 {
    if *field == 0 {
        slot(field);
    }
    *field
}

/// Reader callback adapter: a non-positive size returns 0 without
/// reading; otherwise the read seam fills the buffer, the optional
/// post-process seam runs over the data with its extra arguments, and
/// the read count is returned.
pub fn reader_callback_adapter(
    size: u32,
    has_extra: bool,
    read: &mut dyn FnMut(u32) -> i32,
    post: &mut dyn FnMut(u32),
) -> i32 {
    if size == 0 {
        return 0;
    }
    let result = read(size);
    if has_extra {
        post(size);
    }
    result
}

/// Existence probe: true when the access seam on the member path with
/// mode 0 does not return -1.
pub fn member_exists(access: &mut dyn FnMut(i32) -> i32) -> bool {
    access(0) != -1
}

/// Worker stop: the stopping flag is set, the signal seam fires, and
/// the wait seam is called with (0, 0).
pub fn worker_stop(
    stopping: &mut bool,
    signal: &mut dyn FnMut(),
    wait: &mut dyn FnMut(i32, i32),
) {
    *stopping = true;
    signal();
    wait(0, 0);
}

/// State selector: a null state yields 0; a primary of -1 yields the
/// fallback; otherwise the primary.
pub struct SelectorState {
    pub primary: i32,
    pub fallback: i32,
}

pub fn select_state_value(state: Option<&SelectorState>) -> i32 {
    match state {
        None => 0,
        Some(s) => {
            if s.primary == -1 {
                s.fallback
            } else {
                s.primary
            }
        }
    }
}

/// Linked-list append: a node is taken from the pool seam, its element
/// stored, next cleared and previous set to the tail; a present old
/// tail links forward to it, otherwise it becomes the head; the pool
/// count increments and it becomes the tail.
pub struct ListNode {
    pub element: usize,
    pub next: Option<usize>,
    pub previous: Option<usize>,
}

pub fn list_append(
    head: &mut Option<usize>,
    tail: &mut Option<usize>,
    element: usize,
    alloc_node: &mut dyn FnMut() -> usize,
    nodes: &mut Vec<ListNode>,
    pool_count: &mut u32,
) {
    let id = alloc_node();
    while nodes.len() <= id {
        nodes.push(ListNode {
            element: 0,
            next: None,
            previous: None,
        });
    }
    nodes[id].element = element;
    nodes[id].next = None;
    nodes[id].previous = *tail;
    let old_tail = *tail;
    if let Some(old) = old_tail {
        nodes[old].next = Some(id);
    } else {
        *head = Some(id);
    }
    *pool_count += 1;
    *tail = Some(id);
}

/// Checked backward byte copy: the count is last-first; the head is
/// dest-count; a positive count copies through the seam; the head is
/// returned.
pub fn copy_backward_bytes(
    first: &[u8],
    dest: &mut [u8],
    copy: &mut dyn FnMut(&[u8], &mut [u8]),
) -> usize {
    let count = first.len();
    let head = dest.len() - count;
    if count > 0 {
        copy(first, &mut dest[head..head + count]);
    }
    head
}

/// Unchecked fill of n elements with rollback: elements are
/// constructed in order; on a failure the constructed prefix is
/// destroyed in order and the failure propagates (modelled by the
/// caller re-entering with the failing index).
pub fn uninit_fill_checked<T: Clone>(
    dest: &mut Vec<T>,
    n: usize,
    value: &T,
    construct: &mut dyn FnMut(&T) -> Result<T, ()>,
) -> Result<(), ()> {
    let start_len = dest.len();
    for _ in 0..n {
        match construct(value) {
            Ok(item) => dest.push(item),
            Err(()) => {
                dest.truncate(start_len);
                return Err(());
            }
        }
    }
    Ok(())
}

/// Delegating checked copies: each forwards its range to the callee
/// seam and returns the callee's result unchanged.
pub fn checked_copy_delegate<T>(result_of_callee: T) -> T {
    result_of_callee
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_triple_and_key_compare() {
        assert_eq!(zero_event_triple(), [0, 0, 0]);
        assert_eq!(compare_sort_keys(5, 9), -1);
        assert_eq!(compare_sort_keys(9, 5), 1);
        assert_eq!(compare_sort_keys(7, 7), 0);
    }

    #[test]
    fn branch_defaults_order() {
        let mut counter = 100usize;
        let out = new_branch_defaults(&mut || {
            counter += 1;
            counter
        });
        assert_eq!(out.count_a, 6);
        assert_eq!(out.factor_a, 0.3f32);
        assert_eq!(out.range_a, 30.0f32);
        // allocation order: 58 first, then 54, 64, 6c, 68, 60
        assert_eq!(
            (out.sub58, out.sub54, out.sub64, out.sub6c, out.sub68, out.sub60),
            (101, 102, 103, 104, 105, 106)
        );
        let plain = new_plain_sub_object();
        assert_eq!(plain.fields[1], 1.0f32.to_bits() as i32);
        assert!(plain.fields.iter().enumerate().all(|(i, &f)| i == 1 || f == 0));
    }

    #[test]
    fn leaf_state_and_release() {
        let s = new_leaf_object_state();
        assert_eq!(s.index14, -1);
        assert_eq!(s.vec2, [0.0; 3]);
        let mut freed = Vec::new();
        let mut f = OwnedFields {
            single: 10,
            array: 20,
            elements: vec![21, 22],
            third: 30,
        };
        let mut self_freed = false;
        release_owned_fields(
            &mut f,
            &mut |p| freed.push(p),
            &mut || self_freed = true,
        );
        assert_eq!(freed, vec![10, 21, 22, 20, 30]);
        assert!(self_freed && f.array == 0);
    }

    #[test]
    #[should_panic]
    fn pair_equals_mismatch_panics() {
        let _ = pair_equals_checked([1, 2], [3, 2]);
    }

    #[test]
    fn tree_steps() {
        // sentinel 0; root 1; left 2; right 3
        let nodes = TreeNodes {
            left: vec![1, 2, 0, 0],
            right: vec![3, 3, 0, 0],
            parent: vec![0, 0, 1, 1],
            is_nil: vec![true, false, false, false],
            has_container: true,
        };
        let mut p = 1usize;
        tree_successor(&nodes, &mut p);
        assert_eq!(p, 3);
        let mut q = 1usize;
        tree_predecessor(&nodes, &mut q);
        assert_eq!(q, 2);
    }

    #[test]
    fn small_string_and_outer() {
        let mut freed = Vec::new();
        let mut s = SmallStringBuffer {
            heap: 77,
            length: 5,
            capacity: 32,
            first_byte: b'x',
        };
        reset_small_string_buffer(&mut s, &mut |p| freed.push(p));
        assert_eq!(freed, vec![77]);
        assert_eq!((s.capacity, s.length, s.first_byte), (15, 0, 0));
        let mut args = Vec::new();
        let o = construct_outer_with_inner(1, 2, 3, 44, 9, &mut |a, b| args.push((a, b)));
        assert_eq!(args, vec![(0, -1)]);
        assert_eq!(o.inner_len_field, 44);
        assert_eq!(o.flag_byte, 9);
    }

    #[test]
    fn pair_push_and_insert() {
        let mut v = PairVector {
            begin: 0,
            end: 0,
            capacity_end: 4,
        };
        let mut copied = Vec::new();
        pair_vector_push(
            &mut v,
            55,
            &mut |at, val| copied.push((at, val)),
            &mut |_| panic!("no grow expected"),
        );
        assert_eq!(copied, vec![(0, 55)]);
        assert_eq!(v.end, 2);
        assert_eq!(pair_vector_insert(0, 99, &mut || {}), 0);
        assert_eq!(pair_vector_insert(3, 2, &mut || {}), 2);
    }

    #[test]
    fn bit_assign_and_iterator() {
        let mut words = [0u32; 2];
        bit_vector_assign_range(&mut words, 64, 0, 0, 0, 0, 3, true);
        assert_eq!(words[0], 0b111);
        let mut it = BitIterator {
            container: 1,
            word: 10,
            bit_offset: 30,
            actual_offset: 30,
            container_size: 100,
        };
        bit_iterator_advance(&mut it, 5);
        assert_eq!((it.word, it.bit_offset), (11, 3));
    }

    #[test]
    #[should_panic(expected = "invalid iterator state")]
    fn bit_assign_advance_past_total_panics() {
        // The end position lies past the total size: the advance
        // check (next_offset > total) must panic, terminating the
        // loop, instead of leaving the position unchanged so the
        // same bit would be reprocessed forever.
        let mut words = [0u32; 2];
        bit_vector_assign_range(&mut words, 32, 0, 0, 31, 1, 1, true);
    }

    #[test]
    fn accumulators_and_adapters() {
        let mut total = 0u32;
        let mut slot_calls = Vec::new();
        accumulate_input(
            false,
            &mut total,
            b"ab",
            &mut |a, b| slot_calls.push((a, b)),
            &mut |d| d.len() as u32,
        );
        assert_eq!(slot_calls, vec![(0, 0)]);
        assert_eq!(total, 2);
        accumulate_data(&mut total, b"xyz", &mut |d| d.len() as u32);
        assert_eq!(total, 5);
        let mut field = 0i32;
        assert_eq!(
            lazy_field(&mut field, &mut |f| *f = 42),
            42
        );
        assert_eq!(reader_callback_adapter(0, true, &mut |_| panic!(), &mut |_| panic!()), 0);
        assert!(member_exists(&mut |_| 0));
        assert!(!member_exists(&mut |_| -1));
        let mut stopping = false;
        worker_stop(&mut stopping, &mut || {}, &mut |_, _| {});
        assert!(stopping);
        assert_eq!(select_state_value(None), 0);
        assert_eq!(
            select_state_value(Some(&SelectorState {
                primary: -1,
                fallback: 7
            })),
            7
        );
    }

    #[test]
    fn list_append_and_copies() {
        let mut head = None;
        let mut tail = None;
        let mut nodes = Vec::new();
        let mut count = 0u32;
        let mut next_id = 0usize;
        list_append(
            &mut head,
            &mut tail,
            500,
            &mut || {
                let id = next_id;
                next_id += 1;
                id
            },
            &mut nodes,
            &mut count,
        );
        list_append(
            &mut head,
            &mut tail,
            600,
            &mut || {
                let id = next_id;
                next_id += 1;
                id
            },
            &mut nodes,
            &mut count,
        );
        assert_eq!(count, 2);
        assert_eq!(nodes[0].next, Some(1));
        assert_eq!(nodes[1].previous, Some(0));
        let mut dest = [0u8; 6];
        let head_idx = copy_backward_bytes(b"abc", &mut dest, &mut |src, dst| dst.copy_from_slice(src));
        assert_eq!(head_idx, 3);
        assert_eq!(&dest[3..], b"abc");
        let mut v: Vec<i32> = Vec::new();
        assert!(uninit_fill_checked(&mut v, 3, &9, &mut |x| Ok(*x)).is_ok());
        assert_eq!(v, vec![9, 9, 9]);
        assert_eq!(checked_copy_delegate(123usize), 123);
    }
}
