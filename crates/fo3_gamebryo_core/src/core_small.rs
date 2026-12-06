//! Small non-physics bodies from the residual pool: allocation
//! getters, an external-API thunk, a map lookup, a speed-tree
//! value write and a global-address getter. Callees that are
//! separate work rows are reached through seam closures; the
//! call order, constants and returned values follow the
//! original bodies element for element.

// ----------------------------------------------------------------
// bhk collision object allocation.

/// Collision object whose own storage after its fade-node base
/// subobject is a 0x14-byte block, as proven by the allocation
/// body.
#[derive(Debug, Clone, Copy, Default)]
pub struct BhCollisionObject {
    /// The object's own 0x14-byte block after the base
    /// subobject.
    pub extra: [u8; 0x14],
}

/// Heap-allocates one collision object and returns it. The
/// original runs the base-class constructor (which installs the
/// class word) as part of the allocation.
pub fn allocate_bh_collision_object() -> Box<BhCollisionObject> {
    Box::new(BhCollisionObject { extra: [0; 0x14] })
}

// ----------------------------------------------------------------
// Interface manager: controller-state thunk.

/// Pure pass-through to the controller-state API: both
/// arguments are forwarded verbatim and the API's result is
/// returned verbatim. The external API is reached through the
/// seam.
pub fn controller_state_thunk(
    user_index: u32,
    state: usize,
    api: &mut dyn FnMut(u32, usize) -> u32,
) -> u32 {
    api(user_index, state)
}

// ----------------------------------------------------------------
// Distant tree block.

/// Distant tree block proven by the field body: signed words
/// from offset 0 through offset 0x80 in steps of 4 (33 words).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DistantTreeBlock {
    /// The block's 33 signed words.
    pub words: [i32; 33],
}

impl DistantTreeBlock {
    /// Returns the word at offset 0x80. Both arguments are
    /// declared but never read.
    pub fn word_at_0x80(&self, _arg0: i32, _arg1: i32) -> i32 {
        self.words[0x20]
    }
}

// ----------------------------------------------------------------
// Global function unit: map lookup.

/// The value the map lookup returns: the first component of the
/// stored pair, wrapped in the return object the outer body
/// constructs from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MapLookupReturn(pub i32);

/// Looks `key` up through the seam (the map's own lookup body
/// is a separate work row) and wraps the found pair's first
/// component. When there is no map, the result wraps 0.
pub fn map_lookup_return(
    key: i32,
    lookup: Option<&mut dyn FnMut(i32) -> i32>,
) -> MapLookupReturn {
    match lookup {
        Some(find) => MapLookupReturn(find(key)),
        None => MapLookupReturn(0),
    }
}

// ----------------------------------------------------------------
// Global function unit: reference object allocation.

/// Reference-counted object allocated by the getter body; no
/// field layout is proven by that body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GlobalRefObject;

/// Heap-allocates one fresh reference object and returns it.
pub fn allocate_global_ref_object() -> Box<GlobalRefObject> {
    Box::new(GlobalRefObject)
}

// ----------------------------------------------------------------
// SpeedTree node.

/// Middle link of a speed-tree node: the value word at offset 8
/// is the one the write body reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpeedTreeMiddle {
    _pad_0x00: [u8; 8],
    /// Value word at offset 8.
    pub value: u32,
}

/// Speed-tree node proven by the write body: the middle link
/// pointer at offset 8.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpeedTreeNode {
    _pad_0x00: [u8; 8],
    /// The middle link, or None for a null link.
    pub middle: Option<&'static SpeedTreeMiddle>,
}

/// Writes the middle link's value into `output`; writes 0 when
/// the node itself is absent or its middle link is absent,
/// exactly as the original's two null checks order it.
pub fn speed_tree_write_middle_value(node: Option<&SpeedTreeNode>, output: &mut u32) {
    *output = match node {
        Some(node) => match node.middle {
            Some(middle) => middle.value,
            None => 0,
        },
        None => 0,
    };
}

// ----------------------------------------------------------------
// SpeedTree fade node allocation.

/// Fade node allocated by the getter body; its constructor runs
/// the base constructor and installs the class word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BsFadeNode;

/// Heap-allocates one fresh fade node and returns it.
pub fn allocate_bs_fade_node() -> Box<BsFadeNode> {
    Box::new(BsFadeNode)
}

// ----------------------------------------------------------------
// Rotation modifier global.

/// The unique rotation-modifier global the getter returns the
/// address of.
static ROTATION_MODIFIER_GLOBAL: u32 = 0;

/// Returns the address of the unique rotation-modifier global
/// object.
pub fn rotation_modifier_global_address() -> usize {
    &ROTATION_MODIFIER_GLOBAL as *const u32 as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocations_are_fresh() {
        let a = allocate_bh_collision_object();
        let b = allocate_global_ref_object();
        let c = allocate_bs_fade_node();
        assert_eq!(a.extra, [0; 0x14]);
        assert_eq!(*b, GlobalRefObject);
        assert_eq!(*c, BsFadeNode);
    }

    #[test]
    fn thunk_forwards_verbatim() {
        let mut api = |user: u32, state: usize| user + state as u32;
        assert_eq!(controller_state_thunk(3, 10, &mut api), 13);
    }

    #[test]
    fn distant_tree_word() {
        let mut block = DistantTreeBlock::default();
        block.words[0x20] = 42;
        assert_eq!(block.word_at_0x80(1, 2), 42);
    }

    #[test]
    fn map_lookup_paths() {
        assert_eq!(map_lookup_return(7, None), MapLookupReturn(0));
        let mut find = |key: i32| key * 2;
        assert_eq!(map_lookup_return(7, Some(&mut find)), MapLookupReturn(14));
    }

    #[test]
    fn speed_tree_write() {
        static MIDDLE: SpeedTreeMiddle = SpeedTreeMiddle { _pad_0x00: [0; 8], value: 99 };
        let mut out = 0u32;
        speed_tree_write_middle_value(None, &mut out);
        assert_eq!(out, 0);
        let node = SpeedTreeNode { _pad_0x00: [0; 8], middle: None };
        speed_tree_write_middle_value(Some(&node), &mut out);
        assert_eq!(out, 0);
        let node = SpeedTreeNode { _pad_0x00: [0; 8], middle: Some(&MIDDLE) };
        speed_tree_write_middle_value(Some(&node), &mut out);
        assert_eq!(out, 99);
    }

    #[test]
    fn global_address_is_stable() {
        assert_eq!(rotation_modifier_global_address(), rotation_modifier_global_address());
        assert_ne!(rotation_modifier_global_address(), 0);
    }
}

impl Default for DistantTreeBlock {
    fn default() -> Self {
        Self { words: [0; 33] }
    }
}
