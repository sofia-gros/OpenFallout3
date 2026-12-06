//! Iterator-shaped functions: a checked pair equality, a tree
//! iterator increment, a bit-vector iterator advance, and a
//! single-element vector insert. The checked-iterator failure entry
//! is a named seam (`invalid`).

// ---- checked pair equality (ledger S023:29) ----

/// Two-word object.
#[derive(Clone, Copy, Default)]
pub struct PairObject {
    pub first: i32,
    pub second: i32,
}

/// Trace: if the first word is zero, or differs from `other[0]`, the
/// invalid-parameter seam is called (once, short-circuit: a zero
/// first word does not evaluate the comparison). The result is then
/// `second == other[1]`, computed either way.
pub fn pair_equals_checked(obj: &PairObject, other: &[i32; 2], invalid: fn()) -> bool {
    if obj.first == 0 || obj.first != other[0] {
        invalid();
    }
    obj.second == other[1]
}

// ---- tree iterator increment (ledger S023:37) ----

/// One tree node; indices are positions in the arena, the nil
/// sentinel is a node whose `is_nil` flag is set.
#[derive(Clone, Copy, Default)]
pub struct TreeNode {
    pub left: usize,
    pub parent: usize,
    pub right: usize,
    pub is_nil: bool,
}

fn tree_min(nodes: &[TreeNode], mut node: usize) -> usize {
    while !nodes[nodes[node].left].is_nil {
        node = nodes[node].left;
    }
    node
}

/// Tree iterator state.
#[derive(Clone, Copy, Default)]
pub struct TreeIter {
    pub has_container: bool,
    pub ptr: usize,
}

/// Increment trace: without a container the invalid seam is called.
/// A nil current node also calls it. Otherwise, when the right child
/// is not nil, the pointer moves to the minimum of the right subtree;
/// else it walks up while the parent is not nil and the current node
/// is the parent's right child, and finally adopts that parent
/// (which may be the nil sentinel).
pub fn tree_iter_increment(it: &mut TreeIter, nodes: &[TreeNode], invalid: fn()) {
    if !it.has_container {
        invalid();
    }
    let node = it.ptr;
    if nodes[node].is_nil {
        invalid();
    } else if !nodes[nodes[it.ptr].right].is_nil {
        it.ptr = tree_min(nodes, nodes[it.ptr].right);
    } else {
        let mut pnode;
        loop {
            pnode = nodes[it.ptr].parent;
            if nodes[pnode].is_nil || it.ptr != nodes[pnode].right {
                break;
            }
            it.ptr = pnode;
        }
        it.ptr = pnode;
    }
}

// ---- bit-vector iterator advance (ledger S023:100) ----

/// Bit-vector iterator: a word index relative to the container's
/// first word plus a bit offset below 32.
#[derive(Clone, Copy, Default)]
pub struct BitIter {
    pub has_container: bool,
    pub has_ptr: bool,
    pub container_size: u32,
    pub word_index: i64,
    pub bit_off: u32,
}

impl BitIter {
    fn actual_offset(&self) -> u32 {
        self.bit_off
            .wrapping_add((32i64 * self.word_index) as u32)
    }

    /// Advance trace: a zero offset returns at once. A missing
    /// container or pointer calls the invalid seam. For a negative
    /// offset the actual offset must be at least its magnitude; for
    /// a positive one, actual + offset must not exceed the container
    /// size; violations call the invalid seam and evaluation
    /// continues. Then: in the negative branch when the bit offset
    /// would borrow, the offset is added (wrapping), the word index
    /// drops by `1 + (u32::MAX - new_offset) / 32`, and the offset is
    /// reduced mod 32; in every other case the offset is added
    /// (wrapping), the word index rises by `new_offset / 32`, and
    /// the offset is reduced mod 32.
    pub fn advance(&mut self, off: i32, invalid: fn()) {
        if off == 0 {
            return;
        }
        if !(self.has_container && self.has_ptr) {
            invalid();
        }
        if off < 0 {
            if !(self.actual_offset() >= (-off) as u32) {
                invalid();
            }
        } else if !(self.actual_offset().wrapping_add(off as u32) <= self.container_size) {
            invalid();
        }
        if off < 0 && self.bit_off < 0u32.wrapping_sub(off as u32) {
            self.bit_off = self.bit_off.wrapping_add(off as u32);
            self.word_index -= 1 + ((u32::MAX - self.bit_off) / 32) as i64;
            self.bit_off %= 32;
        } else {
            self.bit_off = self.bit_off.wrapping_add(off as u32);
            self.word_index += (self.bit_off / 32) as i64;
            self.bit_off %= 32;
        }
    }
}

// ---- single-element vector insert (ledger S023:107) ----

/// Two-word element.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Elem8 {
    pub a: i32,
    pub b: i32,
}

/// Insert trace: the offset is zero when the vector is empty, else
/// `where_index - begin` (begin is index 0 in this model). The
/// insert seam is then called with (where_index, 1, value), and the
/// returned iterator is `begin + off`, i.e. the offset itself.
pub fn vec_insert_one(
    len: usize,
    where_index: usize,
    value: Elem8,
    insert: fn(usize, u32, Elem8),
) -> usize {
    let off = if len == 0 { 0 } else { where_index };
    insert(where_index, 1, value);
    off
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
    fn take() -> Vec<String> {
        std::mem::take(&mut *LOG.lock().unwrap())
    }
    fn invalid() {
        LOG.lock().unwrap().push("invalid".into());
    }

    #[test]
    fn pair_equality() {
        take();
        let o = PairObject { first: 3, second: 9 };
        assert!(pair_equals_checked(&o, &[3, 9], invalid));
        assert!(take().is_empty());
        assert!(!pair_equals_checked(&o, &[3, 8], invalid));
        assert!(take().is_empty());
        assert!(pair_equals_checked(&o, &[4, 9], invalid));
        assert_eq!(take(), vec!["invalid"]);
        let z = PairObject { first: 0, second: 9 };
        assert!(pair_equals_checked(&z, &[0, 9], invalid));
        assert_eq!(take(), vec!["invalid"]);
    }

    fn arena() -> Vec<TreeNode> {
        // 0=nil sentinel (left/parent/right point to root-ish values unused)
        // tree: 1 root, left 2, right 3; 3 left 4
        vec![
            TreeNode { left: 0, parent: 0, right: 0, is_nil: true },
            TreeNode { left: 2, parent: 0, right: 3, is_nil: false },
            TreeNode { left: 0, parent: 1, right: 0, is_nil: false },
            TreeNode { left: 4, parent: 1, right: 0, is_nil: false },
            TreeNode { left: 0, parent: 3, right: 0, is_nil: false },
        ]
    }

    #[test]
    fn tree_increment_right_then_min() {
        take();
        let nodes = arena();
        let mut it = TreeIter { has_container: true, ptr: 1 };
        tree_iter_increment(&mut it, &nodes, invalid);
        assert_eq!(it.ptr, 4);
        assert!(take().is_empty());
    }

    #[test]
    fn tree_increment_walk_up() {
        take();
        let nodes = arena();
        // from 2 (left leaf): parent 1, 2 is left of 1 -> ptr = 1
        let mut it = TreeIter { has_container: true, ptr: 2 };
        tree_iter_increment(&mut it, &nodes, invalid);
        assert_eq!(it.ptr, 1);
        // from 4: parent 3, 4 is left -> ptr = 3
        let mut it2 = TreeIter { has_container: true, ptr: 4 };
        tree_iter_increment(&mut it2, &nodes, invalid);
        assert_eq!(it2.ptr, 3);
        // from 3: parent 1, 3 is right of 1 -> ptr=1, then parent of 1
        // is nil -> loop stops, ptr = nil sentinel 0
        let mut it3 = TreeIter { has_container: true, ptr: 3 };
        tree_iter_increment(&mut it3, &nodes, invalid);
        assert_eq!(it3.ptr, 0);
    }

    #[test]
    fn tree_increment_invalid_cases() {
        take();
        let nodes = arena();
        let mut it = TreeIter { has_container: false, ptr: 1 };
        tree_iter_increment(&mut it, &nodes, invalid);
        assert_eq!(take(), vec!["invalid"]);
        let mut it2 = TreeIter { has_container: true, ptr: 0 };
        tree_iter_increment(&mut it2, &nodes, invalid);
        assert_eq!(take(), vec!["invalid"]);
    }

    #[test]
    fn bit_iter_zero_and_positive() {
        take();
        let mut b = BitIter { has_container: true, has_ptr: true, container_size: 100, word_index: 0, bit_off: 10 };
        b.advance(0, invalid);
        assert_eq!((b.word_index, b.bit_off), (0, 10));
        b.advance(30, invalid);
        assert_eq!((b.word_index, b.bit_off), (1, 8));
        assert!(take().is_empty());
    }

    #[test]
    fn bit_iter_negative_borrow() {
        take();
        // word=1, off=10 -> actual 42; advance -15: bit_off 10 < 15,
        // bit_off wraps to 4294967291, word -= 1 + (max-that)/32 = 1+0,
        // bit_off %= 32 -> 27; net position 42-15=27 = word0*32+27.
        let mut b = BitIter { has_container: true, has_ptr: true, container_size: 100, word_index: 1, bit_off: 10 };
        b.advance(-15, invalid);
        assert_eq!((b.word_index, b.bit_off), (0, 27));
        assert!(take().is_empty());
    }

    #[test]
    fn bit_iter_negative_no_borrow_and_range_check() {
        take();
        let mut b = BitIter { has_container: true, has_ptr: true, container_size: 100, word_index: 1, bit_off: 20 };
        b.advance(-15, invalid);
        assert_eq!((b.word_index, b.bit_off), (1, 5));
        // actual now 37; -40 exceeds -> invalid, but evaluation continues
        b.advance(-40, invalid);
        assert_eq!(take(), vec!["invalid"]);
        // positive overflow of size -> invalid
        let mut c = BitIter { has_container: true, has_ptr: true, container_size: 50, word_index: 1, bit_off: 10 };
        c.advance(20, invalid);
        assert_eq!(take(), vec!["invalid"]);
    }

    #[test]
    fn vec_insert_offsets() {
        take();
        fn insert(w: usize, n: u32, v: Elem8) {
            LOG.lock().unwrap().push(format!("ins:{w}:{n}:{}", v.a));
        }
        assert_eq!(vec_insert_one(0, 0, Elem8 { a: 5, b: 6 }, insert), 0);
        assert_eq!(vec_insert_one(4, 3, Elem8 { a: 7, b: 8 }, insert), 3);
        assert_eq!(take(), vec!["ins:0:1:5", "ins:3:1:7"]);
    }
}
