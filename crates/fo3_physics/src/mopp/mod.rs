//! MOPP (Memory Optimized Partial Polytope) code building.
//!
//! This module builds MOPP byte streams from a bounding-volume tree:
//! the splitter partitions primitives into a tree, and the assembler
//! walks that tree emitting the compact opcode stream that collision
//! queries later interpret. Code is always written into a stream from
//! its end backwards, so a finished stream is read in reverse order of
//! emission.

pub mod assembler;
pub mod splitter;

/// One axis-aligned extent: a minimum and a maximum along one axis.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Extent {
    pub min: f32,
    pub max: f32,
}

/// One quantized (integer) range along one axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntRange {
    pub lo: i32,
    pub hi: i32,
}

/// The offset/scale header shared by every built MOPP code: the world
/// offset of the quantized grid origin in `offset[0..3]`, and the
/// quantization scale in `offset[3]`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CodeInfo {
    pub offset: [f32; 4],
}

/// A byte stream that is filled from its end backwards.
///
/// `size` is the capacity of `code`; `pos` counts the bytes written so
/// far. A new byte always lands at index `size - pos - 1`, so the first
/// byte written ends up as the last byte of the used region.
#[derive(Clone, Debug)]
pub struct ReverseCodeStream {
    pub size: i32,
    pub pos: i32,
    pub code: Vec<u8>,
    /// Fixup entries recorded against this stream while it was the
    /// current stream: (stream position, key) pairs, in the order
    /// they were registered.
    pub fixups: Vec<(i32, i32)>,
}

impl ReverseCodeStream {
    /// Creates an empty stream with the given capacity.
    pub fn new(size: i32) -> Self {
        ReverseCodeStream {
            size,
            pos: 0,
            code: vec![0; size.max(0) as usize],
            fixups: Vec::new(),
        }
    }

    /// Doubles the capacity, keeping the already-written bytes anchored
    /// to the end of the buffer.
    pub fn grow(&mut self) {
        let new_size = if self.size <= 0 { 16 } else { self.size * 2 };
        let mut new_code = vec![0u8; new_size as usize];
        let used = self.pos.min(self.size).max(0) as usize;
        let old_start = (self.size.max(0) as usize).saturating_sub(used);
        let new_start = new_size as usize - used;
        new_code[new_start..].copy_from_slice(&self.code[old_start..old_start + used]);
        self.code = new_code;
        self.size = new_size;
    }

    /// Writes one byte at the current position and advances; the
    /// buffer grows whenever the position reaches the capacity.
    pub fn add_code(&mut self, code: i32) {
        if self.pos >= self.size {
            self.grow();
        }
        let index = (self.size - self.pos - 1) as usize;
        self.code[index] = code as u8;
        self.pos += 1;
    }

    /// Writes `count` copies of the 0xcd pad byte.
    pub fn pad(&mut self, count: i32) {
        for _ in 0..count {
            self.add_code(0xcd);
        }
    }

    /// The slice of the buffer that holds the written code, in memory
    /// order (the first byte written is the last byte of this slice).
    pub fn written_region(&self) -> &[u8] {
        let start = (self.size - self.pos).max(0) as usize;
        &self.code[start..]
    }
}

/// Per-node bookkeeping the assembler attaches to a tree node while a
/// code is being built.
#[derive(Clone, Copy, Debug, Default)]
pub struct AssemblerData {
    pub is_assembled: bool,
    pub scale_is_valid: bool,
    /// 0 = no rescale, 1 = rescale.
    pub rescale_command_type: i8,
    /// Per axis: 0 = no cut, 1 = cut with an 8-bit position,
    /// 2 = cut with a 24-bit position.
    pub cut_command_type: [i8; 3],
    pub chunk_id: i32,
    pub min_cut_plane_position: [i32; 3],
    pub max_cut_plane_position: [i32; 3],
    pub assembled_address: i32,
}

/// One node of the bounding-volume tree the MOPP builder works on.
///
/// Nodes live in an arena (`Vec<MoppNode>`); links between nodes are
/// arena indices. Children are kept as a minimum-side and a
/// maximum-side child, matching the split that produced them.
#[derive(Clone, Debug, Default)]
pub struct MoppNode {
    /// Intrusive singly-linked list link used by the marking walks.
    pub next: Option<usize>,
    /// True when this node is a terminal (leaf) holding primitives.
    pub is_terminal: bool,
    /// Set once the marking walk has visited this node.
    pub visited_flag: bool,
    /// Set once this node's code has been assembled.
    pub assembled_flag: bool,
    /// Secondary per-node flag bytes, cleared when a node is allocated.
    pub extra_flags: [bool; 4],
    pub num_primitives: i32,
    /// World-space extents of the node's primitives, one per axis.
    pub extents: [Extent; 3],
    /// Quantized extents of the node, one range per axis.
    pub int_ranges: [IntRange; 3],
    pub min_primitive_id: u32,
    pub max_primitive_id: u32,
    /// Per-property minimum values (parallel to `max_property_values`).
    pub min_property_values: Vec<u32>,
    /// Per-property maximum values (parallel to `min_property_values`).
    pub max_property_values: Vec<u32>,
    pub assembler_data: AssemblerData,
    /// Range bookkeeping copied into child regions: the source range
    /// start/end, the number of stored offsets, and the offsets
    /// themselves (one more entry than the count).
    pub range_start: i32,
    pub range_end: i32,
    pub offset_count: i32,
    pub offsets: [i32; 9],
    /// Base values subtracted when emitting per-axis cut deltas.
    pub range_bases: [i32; 3],
    /// Shift applied to cut deltas for this node.
    pub bits_shift: i32,
    /// Stream position where this node's code ends up.
    pub code_offset: i32,
    /// Size-like field compared between nodes when emitting jump data.
    pub size_field: i32,
    /// Direction of the splitting plane that produced this node.
    pub split_direction: [f32; 3],
    /// Per-axis state bytes: 0 = unset, 1 = byte cut, 2 = full cut.
    pub state: [u8; 3],
    /// Whether this node's scale still needs solving (state flag b2).
    pub needs_solve: bool,
    /// Depth at which this node's subtree becomes its own chunk, or 0.
    pub chunk_depth: i32,
    /// Signed terminal key: negative marks a subtree entry point.
    pub terminal_key: i32,
    /// Index range assigned by the tree indexing walk.
    pub index_lo: i32,
    pub index_hi: i32,
    /// Index of this node's property slot in the assembler's slot arena.
    pub slot: usize,
    /// Scratch offset adjusted while sizing chunks.
    pub chunk_offset: i32,
    /// Minimum-side child (the child on the low side of the split).
    pub child_min: Option<usize>,
    /// Maximum-side child (the child on the high side of the split).
    pub child_max: Option<usize>,
    /// Node kind tag; kind 1 nodes get their child scale solved before
    /// descending.
    pub node_kind: u8,
    /// Set once the region-building walk has merged this node's state.
    pub state_flags_done: bool,
    /// Per-axis state spans merged from the children.
    pub state_mins: [i32; 3],
    pub state_maxs: [i32; 3],
    /// Base value the node's property offsets are measured from.
    pub terminal_offset_base: u32,
    /// The node's first stored value (its leading property/id value).
    pub first_value: i32,
    /// The edge index carried by the node's info record; terminal
    /// nodes contribute it to the reference list of a chunked build.
    pub edge_index: i32,
    /// Indices of the per-property item nodes, parallel to `offsets`.
    pub property_items: Vec<Option<usize>>,
}

impl MoppNode {
    /// Whether property slot `i` is present (an offset entry exists).
    pub fn offsets_present(&self, i: i32) -> bool {
        i >= 0 && (i as usize) < self.property_items.len()
    }

    /// The item node stored for property slot `i`, if any.
    pub fn property_item(&self, i: i32) -> Option<usize> {
        if i < 0 {
            return None;
        }
        self.property_items.get(i as usize).copied().flatten()
    }

}

/// A property slot: a head value plus the value saved by the indexing
/// walk.
#[derive(Clone, Copy, Debug, Default)]
pub struct PropertySlot {
    pub head: i32,
    pub saved: i32,
}

/// Round a float to the nearest integer (ties away from zero is not
/// guaranteed; this follows the platform float-to-int conversion used
/// by the original code paths that round).
pub fn float_to_int_round(value: f32) -> i32 {
    value.round() as i32
}

/// Convert a float to an integer by flooring, as used when quantizing
/// extent minima (the matching maximum uses this value plus one).
pub fn float_to_int_floor(value: f32) -> i32 {
    value.floor() as i32
}

/// The smaller of two values.
pub fn min_value<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

/// The larger of two values.
pub fn max_value<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}
