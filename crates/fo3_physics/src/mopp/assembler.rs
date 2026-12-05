//! The default MOPP assembler: turns a bounding-volume tree into a
//! MOPP opcode stream.
//!
//! The assembler works with per-node scale information (a quantized
//! region derived from the node's extents and the code's offset/scale
//! header). Internal nodes emit a branch opcode, terminals emit their
//! primitive references, and per-axis "cut" codes shrink the region as
//! the interpreter descends.

use super::{
    float_to_int_floor, float_to_int_floor_carry_defect, float_to_int_trunc, CodeInfo, Extent,
    IntRange, MoppNode, PropertySlot, ReverseCodeStream,
};

/// Direction-classification thresholds: a direction component above
/// `DIRECTION_THRESHOLD_HIGH` (or below `DIRECTION_THRESHOLD_LOW`)
/// counts as aligned with that axis when classifying a splitting-plane
/// direction into one of the thirteen direction codes.
///
/// Resolved from the original binary's read-only data: the high
/// threshold is the f64 value at 0x00dc0ac8 and the low threshold is
/// the f64 value at 0x00e00da8 (both are the f32 value 0.1 promoted
/// to f64, with the low one negated).
pub const DIRECTION_THRESHOLD_HIGH: f64 = 0.10000000149011612;
pub const DIRECTION_THRESHOLD_LOW: f64 = -0.10000000149011612;

/// Per-node scale information carried down the tree while assembling.
///
/// A child region copies its parent, then refreshes its offset entries
/// and quantized extents from its own node, bumps the level, and
/// recomputes how many significant bits its extents need.
#[derive(Clone, Debug)]
pub struct AssemblerNodeInfo {
    pub level: i32,
    pub ignore_band_control_code: bool,
    pub max_extents_significant_bits: i32,
    /// Quantized extents, `[axis][0 = lo, 1 = hi]`.
    pub extents: [[i32; 2]; 3],
    pub current_bits_resolution: i32,
    pub accum_offset: [i32; 3],
    pub terminal_offset: u32,
    /// Element count derived from the node's range (end - start).
    pub element_count: i32,
    /// Number of stored offsets in `entries`.
    pub item_count: i32,
    /// Offsets copied from the node; entry `i + 1` is overwritten with
    /// the difference `offsets[i + 1] - offsets[i]`.
    pub entries: [i32; 9],
    pub num_properties: i32,
    pub properties_offset: Vec<u32>,
    pub properties_spread: Vec<u32>,
    /// Context value propagated through the chunk-sizing walk.
    pub context_value: i32,
}

impl Default for AssemblerNodeInfo {
    fn default() -> Self {
        AssemblerNodeInfo {
            level: 0,
            ignore_band_control_code: false,
            max_extents_significant_bits: 0,
            extents: [[0; 2]; 3],
            current_bits_resolution: 0,
            accum_offset: [0; 3],
            terminal_offset: 0,
            element_count: 0,
            item_count: 0,
            entries: [0; 9],
            num_properties: 0,
            properties_offset: Vec::new(),
            properties_spread: Vec::new(),
            context_value: 0,
        }
    }
}

impl AssemblerNodeInfo {
    /// Copies the node's range bookkeeping into this info: the element
    /// count is `range_end - range_start`, and each stored offset is
    /// followed by the difference to the next offset.
    pub fn copy_offsets(&mut self, node: &MoppNode) {
        self.element_count = node.range_end - node.range_start;
        self.item_count = node.offset_count;
        for i in 0..node.offset_count {
            let i = i as usize;
            self.entries[i] = node.offsets[i];
            self.entries[i + 1] = node.offsets[i + 1] - node.offsets[i];
        }
    }

    /// Recomputes the quantized extents from the node's world extents
    /// and the code's offset/scale values: each minimum is converted
    /// with the scaled-range conversion, each maximum is converted the
    /// same way and then incremented by one.
    pub fn build_scaled_ranges(&mut self, node: &MoppNode, values: &[f32; 4]) {
        let mut best = 0;
        for i in 0..3 {
            let scale = values[3];
            let lo_value = (node.extents[i].min - values[i]) * scale;
            self.extents[i][0] = float_to_int_floor_carry_defect(lo_value);
            let scale2 = values[3];
            let hi_value = (node.extents[i].max - values[i]) * scale2;
            self.extents[i][1] = float_to_int_floor_carry_defect(hi_value) + 1;
            let span = self.extents[i][1] - self.extents[i][0];
            if best <= span {
                best = span;
            }
        }
        let _ = best;
    }

    /// Computes how many significant bits the largest extent span
    /// needs, allowing one extra bit of headroom per refinement step,
    /// and clamps the result to 0x18.
    pub fn calc_max_extents_significant_bits(&mut self) {
        let mut size = self.extents[0][1] - self.extents[0][0];
        let other = self.extents[1][1] - self.extents[1][0];
        if size <= other {
            size = other;
        }
        let other = self.extents[2][1] - self.extents[2][0];
        if size <= other {
            size = other;
        }

        let mut bit_count = 0;
        let mut shifted = size as u32;
        while shifted != 0 {
            shifted >>= 1;
            bit_count += 1;
        }

        let mut level = -1;
        for _ in 0..3 {
            let scaled = size + (1 << (bit_count - 4));
            let mut count = 0;
            let mut value = scaled as u32;
            while value != 0 {
                value >>= 1;
                count += 1;
            }
            if count > level {
                level = count;
            }
        }

        self.max_extents_significant_bits = if level > 0x18 { 0x18 } else { level };
    }

    /// Root info for a tree: extents and offsets come from the root
    /// node, the bits resolution starts at 16, the level at -1.
    pub fn new_root(node: &MoppNode, code_info: &CodeInfo) -> Self {
        let mut info = AssemblerNodeInfo::default();
        info.build_scaled_ranges(node, &code_info.offset);
        info.current_bits_resolution = 16;
        info.accum_offset = [0; 3];
        info.level = -1;
        info.terminal_offset = 0;
        info.ignore_band_control_code = false;
        info.copy_offsets(node);
        info.calc_max_extents_significant_bits();
        info
    }

    /// Child info: a copy of the parent refreshed from the child node,
    /// one level deeper, with the band-control flag cleared.
    pub fn new_child(parent: &AssemblerNodeInfo, node: &MoppNode, code_info: &CodeInfo) -> Self {
        let mut info = parent.clone();
        info.copy_offsets(node);
        info.build_scaled_ranges(node, &code_info.offset);
        info.level = parent.level + 1;
        info.ignore_band_control_code = false;
        info.calc_max_extents_significant_bits();
        info
    }
}

/// Cut-plane positions carried alongside the node info while the
/// assembler pre-computes where child regions are cut.
#[derive(Clone, Debug, Default)]
pub struct AssemblerCutInfo {
    pub info: AssemblerNodeInfo,
    pub low_cut_plane_position: [i32; 3],
    pub high_cut_plane_position: [i32; 3],
}

impl AssemblerCutInfo {
    pub fn new_root(node: &MoppNode, code_info: &CodeInfo) -> Self {
        AssemblerCutInfo {
            info: AssemblerNodeInfo::new_root(node, code_info),
            low_cut_plane_position: [0; 3],
            high_cut_plane_position: [0; 3],
        }
    }

    pub fn new_child(parent: &AssemblerCutInfo, node: &MoppNode, code_info: &CodeInfo) -> Self {
        AssemblerCutInfo {
            info: AssemblerNodeInfo::new_child(&parent.info, node, code_info),
            low_cut_plane_position: parent.low_cut_plane_position,
            high_cut_plane_position: parent.high_cut_plane_position,
        }
    }
}

/// A set of three control-point ranges plus the shift used to align
/// them, and the aligned results.
#[derive(Clone, Copy, Debug, Default)]
pub struct AlignRanges {
    pub range_min: [i32; 3],
    pub range_max: [i32; 3],
    pub shift: i32,
    pub aligned_min: [i32; 3],
    pub aligned_max: [i32; 3],
}

impl AlignRanges {
    /// Aligns each range to the shift grid: the maximum rounds up to
    /// the next grid line, the minimum rounds down.
    pub fn align_ranges(&mut self) {
        for i in 0..3 {
            let shift = self.shift;
            let aligned_max = ((self.range_max[i] >> shift) + 1) << shift;
            let aligned_min = (self.range_min[i] >> shift) << shift;
            self.aligned_min[i] = aligned_min;
            self.aligned_max[i] = aligned_max;
        }
    }
}

/// The quantized region used by the region-building walk: integer
/// ranges per axis, the aligned copies of those ranges, and the offset
/// entries copied from each node on the way down.
#[derive(Clone, Debug, Default)]
pub struct QuantizedRegion {
    pub depth: i32,
    pub is_leaf_region: bool,
    /// Level/bits value recomputed from the region's spans.
    pub bits_level: i32,
    pub ranges: [IntRange; 3],
    pub shift: i32,
    pub element_count: i32,
    pub item_count: i32,
    pub entries_lo: [i32; 9],
    pub entries_hi: [i32; 9],
    pub aligned_min: [i32; 3],
    pub aligned_max: [i32; 3],
}

impl QuantizedRegion {
    /// Aligns the ranges to the shift grid (see `AlignRanges`).
    pub fn align_ranges(&mut self) {
        for i in 0..3 {
            let shift = self.shift;
            self.aligned_max[i] = ((self.ranges[i].hi >> shift) + 1) << shift;
            self.aligned_min[i] = (self.ranges[i].lo >> shift) << shift;
        }
    }

    /// Copies a node's offset bookkeeping into the region.
    pub fn copy_offsets(&mut self, node: &MoppNode) {
        self.element_count = node.range_end - node.range_start;
        self.item_count = node.offset_count;
        for i in 0..node.offset_count as usize {
            self.entries_lo[i] = node.offsets[i];
            self.entries_hi[i] = node.offsets[i + 1] - node.offsets[i];
        }
    }

    /// Recomputes the integer ranges from a node's world extents and
    /// the offset/scale values (see `AssemblerNodeInfo`).
    pub fn build_scaled_ranges(&mut self, node: &MoppNode, values: &[f32; 4]) {
        for i in 0..3 {
            let scale = values[3];
            self.ranges[i].lo = float_to_int_floor_carry_defect((node.extents[i].min - values[i]) * scale);
            let scale2 = values[3];
            self.ranges[i].hi = float_to_int_floor_carry_defect((node.extents[i].max - values[i]) * scale2) + 1;
        }
    }

    /// Recomputes the bits level from the region's spans.
    pub fn calc_bits_level(&mut self) {
        let mut info = AssemblerNodeInfo {
            extents: [
                [self.ranges[0].lo, self.ranges[0].hi],
                [self.ranges[1].lo, self.ranges[1].hi],
                [self.ranges[2].lo, self.ranges[2].hi],
            ],
            ..Default::default()
        };
        info.calc_max_extents_significant_bits();
        self.bits_level = info.max_extents_significant_bits;
    }

    /// Builds the child region for `node` from a parent region: copy,
    /// refresh offsets and ranges, one level deeper, not a leaf, then
    /// recompute the bits level.
    pub fn child_region(&self, node: &MoppNode, values: &[f32; 4]) -> Self {
        let mut region = self.clone();
        region.copy_offsets(node);
        region.build_scaled_ranges(node, values);
        region.depth = self.depth + 1;
        region.is_leaf_region = false;
        region.calc_bits_level();
        region
    }
}

/// Stream writer helpers: the tiered value-plus-opcode emissions the
/// assembler uses throughout. Each writes the value's bytes low-first
/// into the reverse stream, then the opcode byte.
impl ReverseCodeStream {
    /// Writes a one-byte value followed by the opcode byte.
    pub fn write_byte_value_op(&mut self, opcode: i32, value: i32) {
        self.add_code(value);
        self.add_code(opcode);
    }

    /// Writes a two-byte value (low, high) followed by the opcode byte.
    pub fn write_short_value_op(&mut self, opcode: i32, value: i32) {
        self.add_code(value);
        self.add_code(value >> 8);
        self.add_code(opcode);
    }

    /// Writes a three-byte value (low, mid, high) followed by the
    /// opcode byte.
    pub fn write_three_byte_value_op(&mut self, opcode: i32, value: i32) {
        self.add_code(value);
        self.add_code(value >> 8);
        self.add_code(value >> 16);
        self.add_code(opcode);
    }

    /// Writes a four-byte value (low to high) followed by the opcode
    /// byte.
    pub fn write_int_value_op(&mut self, opcode: i32, value: u32) {
        self.add_code(value as i32);
        self.add_code((value >> 8) as i32);
        self.add_code((value >> 16) as i32);
        self.add_code((value >> 24) as i32);
        self.add_code(opcode);
    }

    /// Writes a 24-bit value, low byte first, with no opcode.
    pub fn write_int24(&mut self, value: i32) {
        self.add_code(value);
        self.add_code(value >> 8);
        self.add_code(value >> 16);
    }

    /// Writes two bytes in reverse argument order: the second value
    /// first, then the first.
    pub fn put_byte_pair(&mut self, first: i32, second: i32) {
        self.add_code(second);
        self.add_code(first);
    }

    /// Writes an offset value with the tiered encoding selected by its
    /// magnitude: below 0x20 a single byte offset by 0x30, below 0x100
    /// the 0x50 byte form, below 0x10000 the 0x51 short form, below
    /// 0x1000000 the 0x52 three-byte form, otherwise the 0x53 int form.
    pub fn write_offset_value(&mut self, value: u32) {
        if value < 0x20 {
            self.add_code(value as i32 + 0x30);
        } else if value < 0x100 {
            self.put_byte_pair(0x50, value as i32);
        } else if value < 0x10000 {
            self.write_short_value_op(0x51, value as i32);
        } else if value < 0x1000000 {
            self.write_three_byte_value_op(0x52, value as i32);
        } else {
            self.write_int_value_op(0x53, value);
        }
    }

    /// Writes a size value with the tiered encoding selected by its
    /// magnitude: below 0x100 the byte form with opcode 9, below
    /// 0x10000 the short form with opcode 0xa, otherwise the int form
    /// with opcode 0xb.
    pub fn write_size_value(&mut self, value: u32) {
        if value < 0x100 {
            self.write_byte_value_op(9, value as i32);
        } else if value < 0x10000 {
            self.write_short_value_op(0xa, value as i32);
        } else {
            self.write_int_value_op(0xb, value);
        }
    }

    /// Writes a back-reference to `target`: the distance from the
    /// current position, encoded with width codes 5..8 chosen by its
    /// magnitude. Nothing is written when the distance is not positive.
    pub fn write_offset_delta(&mut self, target: i32) {
        let offset = self.pos - target;
        if offset > 0 {
            if offset < 0xff {
                self.put_byte_pair(5, offset);
            } else if offset < 0xffff {
                self.write_short_value_op(6, offset);
            } else if offset < 0xffffff {
                self.write_three_byte_value_op(7, offset);
            } else {
                self.write_int_value_op(8, offset as u32);
            }
        }
    }

    /// Writes a value through the encoder tiers: negative values and
    /// values of 0x10000 or more use the int form (base + 0x68),
    /// values below 0x100 the byte form (base + 0x60), and values
    /// below 0x10000 the short form (base + 0x64).
    pub fn write_op(&mut self, base_opcode: i32, value: i32) {
        if value < 0 {
            self.write_int_value_op(base_opcode + 0x68, value as u32);
        } else if value < 0x100 {
            self.write_byte_value_op(base_opcode + 0x60, value);
        } else if value < 0x10000 {
            self.write_short_value_op(base_opcode + 0x64, value);
        } else {
            self.write_int_value_op(base_opcode + 0x68, value as u32);
        }
    }

    /// Writes a data-offset command: the terminal count as two bytes,
    /// then the offset with opcode 0x0d. Always writes five bytes.
    pub fn write_data_offset(&mut self, offset: i32, num_terminals: i32) -> i32 {
        self.add_code(num_terminals);
        self.add_code(num_terminals >> 8);
        self.write_short_value_op(0x0d, offset);
        5
    }

    /// Writes a code reference: the value as four bytes followed by
    /// opcode 0x70. Always writes five bytes.
    pub fn write_code_reference(&mut self, value: u32) -> i32 {
        self.write_int_value_op(0x70, value);
        5
    }
}

/// A four-byte packet of per-axis bytes stored on some nodes; the
/// packet writer emits the bytes at offsets 0x10, 0x0c, 0x08 and 0x04,
/// in that order.
#[derive(Clone, Copy, Debug, Default)]
pub struct BytePacket {
    pub byte04: u8,
    pub byte08: u8,
    pub byte0c: u8,
    pub byte10: u8,
}

impl ReverseCodeStream {
    /// Writes the packet's four bytes in the order 0x10, 0x0c, 0x08,
    /// 0x04.
    pub fn write_packet(&mut self, packet: &BytePacket) {
        self.add_code(packet.byte10 as i32);
        self.add_code(packet.byte0c as i32);
        self.add_code(packet.byte08 as i32);
        self.add_code(packet.byte04 as i32);
    }
}

/// Marks a chain of nodes visited: follows the intrusive `next` links
/// from `start`, setting each node's visited flag, until a node that
/// is already flagged or the end of the chain.
pub fn mark_visited_chain(nodes: &mut [MoppNode], start: Option<usize>) {
    let mut current = start;
    while let Some(index) = current {
        if nodes[index].visited_flag {
            return;
        }
        nodes[index].visited_flag = true;
        current = nodes[index].next;
    }
}

/// The three unsigned field blocks compared by `adjust_limits`; only
/// the fields at 0x24, 0x34 and 0x38 take part.
#[derive(Clone, Copy, Debug, Default)]
pub struct NodeLimits {
    pub fields: [u32; 15],
}

impl NodeLimits {
    pub fn field24(&self) -> u32 {
        self.fields[0x24 / 4]
    }
    pub fn field34(&self) -> u32 {
        self.fields[0x34 / 4]
    }
    pub fn field38(&self) -> u32 {
        self.fields[0x38 / 4]
    }
}

/// Adjusts `third`'s stored limit from `second`, replacing it with
/// `first`'s limit when the combined span crosses the 0x20 / 0x100 /
/// 0x10000 tier boundaries in the combinations the original checks.
pub fn adjust_limits(first: &NodeLimits, second: &NodeLimits, third: &mut NodeLimits) {
    third.fields[0x34 / 4] = second.field34();
    let value = third.field38().wrapping_sub(second.field34()) + first.field24();
    if value < 0x20 {
        return;
    }
    if third.field38() <= 2 && value < 0x100 {
        return;
    }
    if third.field38() < 0x20 && second.field38() >= 0x20 {
        third.fields[0x34 / 4] = first.field24();
        return;
    }
    if third.field38() < 0x100 && second.field38() >= 0x100 {
        third.fields[0x34 / 4] = first.field24();
        return;
    }
    if third.field38() >= 0x10000 {
        return;
    }
    if second.field38() >= 0x10000 {
        third.fields[0x34 / 4] = first.field24();
    }
}

/// The band-control test used while optimizing: the flag is set when
/// the actor's band count is below 0x16, or when the given value
/// exceeds the owner's threshold.
pub fn band_control_flag(actor_band_count: i32, value: i32, owner_threshold: i32) -> bool {
    if actor_band_count < 0x16 {
        return true;
    }
    value > owner_threshold
}

/// How much shift budget a child region keeps: the parent's resolution
/// minus the size-derived deduction (floored at zero), never more than
/// the resolution itself.
pub fn shift_budget(parent_resolution: i32, size_source_field: i32) -> i32 {
    let mut n = size_source_field - 8;
    if n <= 0 {
        n = 0;
    }
    let mut r = parent_resolution - n;
    if r > parent_resolution {
        r = parent_resolution;
    }
    r
}

/// The result of solving a child region's scale against its parent.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScaleSolution {
    pub ok: bool,
    pub count: i32,
    pub quantized: [i32; 3],
}

/// Solves the child region's scale: starting from the shift budget,
/// quantizes the child's range origins against the parent's grid and
/// retries with a smaller count while any axis span reaches 255. When
/// no positive count works, the child simply inherits the parent's
/// shift and origins.
pub fn solve_child_scale(
    parent: &ScaleSource,
    child: &mut ScaleTarget,
) -> ScaleSolution {
    let mut out = ScaleSolution::default();
    let mut n = shift_budget(parent.resolution, child.significant_bits);
    out.ok = false;
    if n > 0 {
        if n >= 4 {
            n = 4;
        }
        loop {
            child.shift = parent.resolution - n;
            let mut retry = false;
            for i in 0..3 {
                let s = parent.resolution;
                let q = (child.range_hi[i] - parent.origin[i]) >> s;
                child.origin[i] = (q << s) + parent.origin[i];
                out.quantized[i] = q;
                if ((child.range_lo[i] - child.origin[i]) >> child.shift) >= 255 {
                    retry = true;
                    break;
                }
            }
            if !retry {
                break;
            }
            n -= 1;
        }
        out.count = n;
        out.ok = true;
    } else {
        child.shift = parent.resolution;
        child.origin = parent.origin;
    }
    out
}

/// Clamps a quantized edge value into the byte range: values at or
/// below zero become zero, values at or above 0xff become 0xff.
pub fn clamp_edge_value(value: i32) -> i32 {
    if value <= 0 {
        0
    } else if value >= 0xff {
        0xff
    } else {
        value
    }
}

/// Builds the four-byte packet carried into an internal node's code
/// from a solved child scale: the count in the first byte and the
/// three quantized axis values in the remaining bytes. Returns `None`
/// when the solve did not succeed, in which case no packet is
/// emitted.
pub fn packet_from_solution(solution: &ScaleSolution) -> Option<BytePacket> {
    if solution.ok {
        Some(BytePacket {
            byte04: solution.count as u8,
            byte08: solution.quantized[0] as u8,
            byte0c: solution.quantized[1] as u8,
            byte10: solution.quantized[2] as u8,
        })
    } else {
        None
    }
}

/// Read side of `solve_child_scale` (the parent scale source).
#[derive(Clone, Copy, Debug, Default)]
pub struct ScaleSource {
    pub resolution: i32,
    pub origin: [i32; 3],
    /// Range endpoints per axis: `[axis][0 = lo, 1 = hi]` in the child
    /// view used by the solver (first of each pair).
    pub ranges: [[i32; 2]; 3],
}

/// Write side of `solve_child_scale` (the child scale target).
#[derive(Clone, Copy, Debug, Default)]
pub struct ScaleTarget {
    /// The child's maximum-extents significant-bit count: the value
    /// the shift-budget computation is fed with.
    pub significant_bits: i32,
    pub shift: i32,
    pub origin: [i32; 3],
    /// Per-axis range endpoints as read by the solver: index 0 of each
    /// pair feeds the quantization, index 1 the span check.
    pub range_hi: [i32; 3],
    pub range_lo: [i32; 3],
}

/// Classifies a splitting-plane direction into one of thirteen codes
/// by comparing its components against the direction thresholds.
pub fn classify_direction(direction: &[f32; 3]) -> i32 {
    let x = direction[0] as f64;
    let y = direction[1] as f64;
    let z = direction[2] as f64;
    let r;
    if x > DIRECTION_THRESHOLD_HIGH {
        r = 0;
        let mut code = r;
        if z > DIRECTION_THRESHOLD_HIGH {
            code = 5;
            if y > DIRECTION_THRESHOLD_HIGH {
                code = 9;
            } else if y < DIRECTION_THRESHOLD_LOW {
                code = 11;
            }
        } else if z < DIRECTION_THRESHOLD_LOW {
            code = 6;
            if y > DIRECTION_THRESHOLD_HIGH {
                code = 10;
            } else if y < DIRECTION_THRESHOLD_LOW {
                code = 12;
            }
        } else {
            if y > DIRECTION_THRESHOLD_HIGH {
                code = 7;
            } else if y < DIRECTION_THRESHOLD_LOW {
                code = 8;
            }
        }
        code
    } else {
        if y > DIRECTION_THRESHOLD_HIGH {
            let mut code = 1;
            if z > DIRECTION_THRESHOLD_HIGH {
                code = 3;
            } else if z < DIRECTION_THRESHOLD_LOW {
                code = 4;
            }
            code
        } else {
            2
        }
    }
}

/// Computes the code offset vector and scale for a root bounds: the
/// offset is the bounds' minimum corner, and the scale is
/// `65536 * (254 / largest_extent)`, where the largest extent ignores
/// negative axis extents for the first axis only in the same way the
/// original accumulation does.
pub fn compute_code_offset_and_scale(bounds: &RootBounds) -> [f32; 4] {
    let mut result = [bounds.min_x, bounds.min_y, bounds.min_z, 0.0];
    let mut largest_extent = 0.0f32;
    let extent = bounds.max_x - bounds.min_x;
    if !(extent < 0.0) {
        largest_extent = extent;
    }
    let extent = bounds.max_y - bounds.min_y;
    if !(largest_extent > extent) {
        largest_extent = extent;
    }
    let extent = bounds.max_z - bounds.min_z;
    if !(largest_extent > extent) {
        largest_extent = extent;
    }
    result[3] = (65536.0 * (254.0 / largest_extent as f64)) as f32;
    result
}

/// The minimum corner and maximum corner of a root bounds.
#[derive(Clone, Copy, Debug, Default)]
pub struct RootBounds {
    pub min_x: f32,
    pub min_y: f32,
    pub min_z: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub max_z: f32,
}

/// Assembler parameters (fit tolerances and grouping).
#[derive(Clone, Copy, Debug)]
pub struct AssemblerParams {
    pub relative_fit_tolerance_of_internal_nodes: f32,
    pub absolute_fit_tolerance_of_internal_nodes: f32,
    pub absolute_fit_tolerance_of_triangles: f32,
    pub absolute_fit_tolerance_of_axis_aligned_triangles: [f32; 4],
    pub group_levels: i32,
    pub interleaved_building_enabled: bool,
}

impl Default for AssemblerParams {
    fn default() -> Self {
        AssemblerParams {
            relative_fit_tolerance_of_internal_nodes: 0.0,
            absolute_fit_tolerance_of_internal_nodes: 0.0,
            absolute_fit_tolerance_of_triangles: 0.0,
            absolute_fit_tolerance_of_axis_aligned_triangles: [0.0; 4],
            group_levels: 1,
            interleaved_building_enabled: false,
        }
    }
}

/// A fixup recorded while copying one stream into another: at
/// `offset`, the reference `value` must be patched once the final
/// layout is known.
#[derive(Clone, Copy, Debug, Default)]
pub struct CodeFixup {
    pub offset: i32,
    pub value: i32,
}

/// A code stream with an explicit cursor and base offset, used when
/// chunk streams are copied into their final destination. The used
/// region of `data` starts at `cursor - offset`.
#[derive(Clone, Debug, Default)]
pub struct ChunkCodeStream {
    pub cursor: i32,
    pub offset: i32,
    pub data: Vec<u8>,
    pub fixups: Vec<CodeFixup>,
}

impl ChunkCodeStream {
    pub fn new(size: i32) -> Self {
        ChunkCodeStream {
            cursor: 0,
            offset: 0,
            data: vec![0; size.max(0) as usize],
            fixups: Vec::new(),
        }
    }

    /// Appends `count` pad bytes (0xcd) at the cursor.
    pub fn fill_with_pattern(&mut self, count: i32) {
        for _ in 0..count {
            let index = (self.cursor - self.offset) as usize;
            if index >= self.data.len() {
                self.data.resize(index + 1, 0);
            }
            self.data[index] = 0xcd;
            self.cursor += 1;
        }
    }

    /// Synchronizes the base offset with the cursor after a copy.
    pub fn sync_offset(&mut self) {
        self.offset = self.cursor;
    }

    /// Copies the used region of `source` into this stream at the
    /// cursor.
    pub fn copy_from(&mut self, source: &ChunkCodeStream) {
        let src_start = (source.cursor - source.offset) as usize;
        let src_len = source.offset as usize;
        let dst_start = (self.cursor - self.offset) as usize;
        if dst_start + src_len > self.data.len() {
            self.data.resize(dst_start + src_len, 0);
        }
        self.data[dst_start..dst_start + src_len]
            .copy_from_slice(&source.data[src_start..src_start + src_len]);
        self.cursor += source.offset;
    }
}

/// Converts stored terminal references into their final serialized
/// form when chunk streams are merged.
pub trait ReferenceConverter {
    /// Returns the number of bytes the converted references occupy.
    fn convert_references(&mut self, refs: &[i32]) -> i32;
    /// Writes the converted references into `out`.
    fn write_buffer(&mut self, refs: &[i32], out: &mut [u8]);
}

/// Copies `source` into `destination`, first embedding the converted
/// terminal references (when a converter is present), then the source
/// code itself, and finally re-basing the source's fixups by the
/// offset difference. Returns how far the destination's offset grew.
pub fn copy_stream_with_references(
    converter: Option<&mut dyn ReferenceConverter>,
    source: &mut ChunkCodeStream,
    refs: &[i32],
    destination: &mut ChunkCodeStream,
) -> i32 {
    let padding = (-source.offset) & 3;
    let mut refs = refs;
    let empty: &[i32] = &[];
    if converter.is_none() {
        refs = empty;
    }
    if !refs.is_empty() {
        let converter = converter.unwrap();
        let bytes = converter.convert_references(refs);
        destination.fill_with_pattern(bytes);
        let mut temporary = vec![0u8; bytes.max(0) as usize];
        converter.write_buffer(refs, &mut temporary);
        let dst_start = (destination.cursor - destination.offset) as usize;
        if dst_start + temporary.len() > destination.data.len() {
            destination.data.resize(dst_start + temporary.len(), 0);
        }
        destination.data[dst_start..dst_start + temporary.len()].copy_from_slice(&temporary);
        destination.cursor += bytes;
    }
    let before = destination.offset;
    destination.fill_with_pattern(source.offset + padding);
    destination.copy_from(source);
    source.sync_offset();
    let adjustment = destination.offset - source.offset;
    let copied: Vec<CodeFixup> = source
        .fixups
        .iter()
        .map(|fixup| CodeFixup {
            offset: fixup.offset + adjustment,
            value: fixup.value,
        })
        .collect();
    destination.fixups.extend(copied);
    destination.sync_offset();
    destination.offset - before
}

/// Chunk bookkeeping used when a build is split into chunks.
#[derive(Default)]
pub struct ChunkInfo {
    pub max_chunk_size: i32,
    pub reindex_info: Vec<(u32, u32)>,
    pub chunks: Vec<ChunkRecord>,
    pub has_compressor: bool,
    pub safety_size: i32,
}

/// One finished chunk: its code stream and size.
pub struct ChunkRecord {
    pub code: ReverseCodeStream,
    pub code_size: i32,
}

/// Copies pairs from `source` into `destination`, adding `delta` to
/// each pair's first field and growing the destination as needed.
pub fn append_pairs_with_delta(source: &[(i32, i32)], destination: &mut Vec<(i32, i32)>, delta: i32) {
    for pair in source {
        destination.push((pair.0 + delta, pair.1));
    }
}

/// The default MOPP assembler. See the module documentation.
pub struct DefaultAssembler {
    /// The stream currently being written.
    pub code: ReverseCodeStream,
    /// Offset/scale header computed from the root node.
    pub code_info: CodeInfo,
    pub params: AssemblerParams,
    pub min_depth_to_build: i32,
    pub half_tree_depth: i32,
    pub depth_top_down_scale: i32,
    pub min_assembled_elems: i32,
    pub num_nodes_assembled: i32,
    /// Whether subtree teardown (freeing child links) is enabled.
    pub teardown_enabled: bool,
    /// Node indices released by subtree teardown, in release order.
    pub released_nodes: Vec<usize>,
    /// Property slots used by the indexing walk.
    pub slots: Vec<PropertySlot>,
    /// (head, value) pairs recorded by the indexing walk.
    pub indexed_pairs: Vec<(i32, i32)>,
    /// Whether the indexing walk records pairs at all.
    pub indexing_enabled: bool,
    /// Scale origin/scale values used by the region-building walk.
    pub region_scale_values: [f32; 4],
    /// Threshold compared against by the band-control test.
    pub band_threshold: i32,
    /// (position, key) entries recorded by `register_sub_stream`.
    pub fixup_entries: Vec<(i32, i32)>,
    /// Lower bound for the per-axis margin count in node bounds.
    pub bound_min_count: f32,
    /// Per-axis caps for the margin count in node bounds.
    pub bound_max_count: [f32; 3],
    /// Whether the chunk info for a chunked build carries a
    /// compressor (the converter gate for chunk code).
    pub chunk_compressor_present: bool,
    /// Finished chunk records, indexed by chunk id.
    pub chunk_records: Vec<ChunkRecord>,
    /// The chunk-sizing settings the sizing walks run against: the
    /// size limit, the base size, the collapse pairs they grow, and
    /// the optional terminal metric.
    pub chunk_size_settings: ChunkSizeSettings,
}

impl Default for DefaultAssembler {
    fn default() -> Self {
        DefaultAssembler {
            code: ReverseCodeStream::new(0),
            code_info: CodeInfo::default(),
            params: AssemblerParams::default(),
            min_depth_to_build: 0,
            half_tree_depth: 0,
            depth_top_down_scale: 0,
            min_assembled_elems: 0,
            num_nodes_assembled: 0,
            teardown_enabled: false,
            released_nodes: Vec::new(),
            slots: Vec::new(),
            indexed_pairs: Vec::new(),
            indexing_enabled: false,
            region_scale_values: [0.0; 4],
            band_threshold: 0,
            fixup_entries: Vec::new(),
            bound_min_count: 0.0,
            bound_max_count: [0.0; 3],
            chunk_compressor_present: false,
            chunk_records: Vec::new(),
            chunk_size_settings: ChunkSizeSettings {
                limit: 0,
                base: 0,
                metric_enabled: false,
                pairs: Vec::new(),
                metric: None,
            },
        }
    }
}

impl DefaultAssembler {
    /// Computes the code info (offset and scale) for a root node from
    /// its extents.
    pub fn get_scale_info(&self, root: &MoppNode) -> CodeInfo {
        let bounds = RootBounds {
            min_x: root.extents[0].min,
            min_y: root.extents[1].min,
            min_z: root.extents[2].min,
            max_x: root.extents[0].max,
            max_y: root.extents[1].max,
            max_z: root.extents[2].max,
        };
        CodeInfo {
            offset: compute_code_offset_and_scale(&bounds),
        }
    }

    /// Emits the terminal-reference opcode for a node when needed:
    /// with the flag set, only when the peer node carries a nonzero
    /// assembled offset while this node has none; without the flag,
    /// when this node has none but does carry a code pointer.
    pub fn write_terminal_reference(
        &mut self,
        flag: bool,
        node_b: &MoppNode,
        node_c: &MoppNode,
    ) {
        if flag {
            if node_c.assembler_data.assembled_address == 0
                && node_b.assembler_data.assembled_address != 0
            {
                self.code.write_op(0, node_c.code_offset);
            }
        } else {
            if node_c.assembler_data.assembled_address == 0 && node_c.code_offset != 0 {
                self.code.write_op(0, node_c.code_offset);
            }
        }
    }

    /// Writes the offset value for a node's property base, then the
    /// per-property opcodes for every property present in both the
    /// node and the flags block. Returns the bytes written.
    pub fn write_property_ops(
        &mut self,
        nodes: &[MoppNode],
        node_index: usize,
        flags: &PropertyFlags,
        base: &PropertyBase,
    ) -> i32 {
        let start = self.code.pos;
        let node = &nodes[node_index];
        let value = node.terminal_offset_base.wrapping_sub(base.field34);
        self.code.write_offset_value(value);
        for i in 0..node.offset_count {
            if node.offsets_present(i) && flags.property_present(i as usize) {
                let item = node.property_item(i);
                if let Some(item) = item {
                    let address = nodes[item].assembler_data.assembled_address;
                    self.code.write_op(i, address);
                }
            }
        }
        self.code.pos - start
    }

    /// Writes the per-axis cut codes for a node: for each axis whose
    /// state is 1, the two quantized deltas and the axis opcode
    /// (axis + 0x26); for state 2, the two 24-bit endpoints and the
    /// axis opcode (axis + 0x29).
    pub fn write_cut_codes(&mut self, flags: &CutFlags, layout: &CutLayout) {
        for i in 0..3 {
            if flags.state[i] == 1 {
                let base = layout.bases[i];
                let shift = layout.shift;
                let high_delta = (((layout.pairs[i].1 - base) >> shift) + 1) as u8;
                let low_delta = ((layout.pairs[i].0 - base) >> shift) as u8;
                self.code.add_code(high_delta as i32);
                self.code.add_code(low_delta as i32);
                self.code.add_code(i as i32 + 0x26);
            }
            if flags.state[i] == 2 {
                let hi = layout.pairs[i].1;
                let lo = layout.pairs[i].0;
                self.code.write_int24(hi + 1);
                self.code.write_int24(lo);
                self.code.add_code(i as i32 + 0x29);
            }
        }
    }

    /// Assembles a terminal node: marks its chain visited, writes its
    /// property ops and cut codes, records where its code ended, and
    /// flags it assembled. Returns the bytes written.
    pub fn assemble_terminal(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        flags: &PropertyFlags,
        base: &PropertyBase,
        cut_layout: &CutLayout,
    ) -> i32 {
        mark_visited_chain(nodes, Some(node_index));
        self.num_nodes_assembled += 1;
        let start = self.code.pos;
        let cut_flags = CutFlags {
            state: nodes[node_index].state,
        };
        self.write_property_ops(nodes, node_index, flags, base);
        self.write_cut_codes(&cut_flags, cut_layout);
        let end = self.code.pos;
        nodes[node_index].range_end = end;
        let written = end - start;
        nodes[node_index].assembled_flag = true;
        written
    }

    /// Assembles an internal node whose children are already done:
    /// marks the chain, classifies the split direction, emits the
    /// branch opcode, a size delta when the peer's size field differs,
    /// the terminal reference, the cut codes, and an optional packet.
    /// Returns the bytes written.
    pub fn assemble_internal_node(
        &mut self,
        nodes: &mut [MoppNode],
        first: usize,
        second: usize,
        third: usize,
        packet: Option<&BytePacket>,
    ) -> i32 {
        mark_visited_chain(nodes, Some(first));
        let previous = self.code.pos;
        let direction = nodes[first].split_direction;
        let value = classify_direction(&direction);
        let (mut lo, mut hi) = (0i32, 0i32);
        self.edge_range(nodes, first, third, &mut lo, &mut hi);
        let child_min = nodes[first]
            .child_min
            .map(|child| nodes[child].code_offset)
            .unwrap_or(0);
        let child_max = nodes[first]
            .child_max
            .map(|child| nodes[child].code_offset)
            .unwrap_or(0);
        self.write_branch_opcode(lo, hi, value, child_min, child_max);
        let difference = nodes[third].size_field - nodes[second].size_field;
        if difference != 0 {
            self.code.write_size_value(difference as u32);
        }
        let second_snapshot = nodes[second].clone();
        let third_snapshot = nodes[third].clone();
        self.write_terminal_reference(true, &second_snapshot, &third_snapshot);
        let flags = CutFlags {
            state: nodes[first].state,
        };
        let layout = CutLayout::from_node(&nodes[third]);
        self.write_cut_codes(&flags, &layout);
        if let Some(packet) = packet {
            self.code.write_packet(packet);
        }
        nodes[first].code_offset = self.code.pos;
        nodes[first].assembled_flag = true;
        self.code.pos - previous
    }

    /// Computes the quantized edge range of a node's split against a
    /// region node: two integers clamped to [0, 0xff] derived from the
    /// node's split direction and its minimum/maximum corner
    /// distances, this assembler's offset/scale values, and the region
    /// node's shift and per-axis bases.
    ///
    /// The direction is classified by how many of its components are
    /// nonzero (and how many of those are negative). When exactly one
    /// component is nonzero, each corner distance is quantized along
    /// that axis: the distance relative to the axis origin is scaled
    /// and floored, the region's axis base is subtracted, the result
    /// is shifted down by the region's shift, and the high value gets
    /// one extra step. Otherwise the corner distances are projected
    /// through the direction against a translated origin (the region
    /// bases scaled by the inverse scale, added to the assembler's
    /// origin), divided by the shift's cell size, stretched by the
    /// root factor for the nonzero count (sqrt(2) for two, sqrt(3)
    /// for three), raised by 255 per negative component, and finally
    /// scaled by the matching norm (one half or one third) and
    /// converted with the scaled-range conversion; the high value
    /// again gets one extra step.
    pub fn edge_range(
        &self,
        nodes: &[MoppNode],
        node: usize,
        region_node: usize,
        lo: &mut i32,
        hi: &mut i32,
    ) {
        let direction = nodes[node].split_direction;
        let mut axis = 0usize;
        let mut num_nonzero = 0i32;
        let mut num_negative = 0i32;
        for i in 0..3 {
            let component = direction[i];
            if component != 0.0 {
                axis = i;
                num_nonzero += 1;
                if component < 0.0 {
                    num_negative += 1;
                }
            }
        }
        let origin = self.code_info.offset;
        let scale = origin[3];
        let shift = nodes[region_node].bits_shift;
        let bases = nodes[region_node].range_bases;
        let min_distance = nodes[node].min_corner_distance;
        let max_distance = nodes[node].max_corner_distance;
        if num_nonzero == 1 {
            let raw_lo = float_to_int_floor((min_distance - origin[axis]) * scale);
            let raw_hi = float_to_int_floor((max_distance - origin[axis]) * scale);
            *lo = clamp_edge_value((raw_lo - bases[axis]) >> shift);
            *hi = clamp_edge_value(((raw_hi - bases[axis]) >> shift) + 1);
            return;
        }
        let inverse_scale = 1.0f32 / scale;
        let mut translated_origin = [0.0f32; 3];
        for i in 0..3 {
            translated_origin[i] = (bases[i] as f32) * inverse_scale + origin[i];
        }
        let projection = ((direction[1] as f64 * translated_origin[1] as f64
            + direction[0] as f64 * translated_origin[0] as f64)
            + direction[2] as f64 * translated_origin[2] as f64) as f32;
        let cell_size = (1i32.wrapping_shl(shift as u32)) as f64;
        let lo_projected = (min_distance as f64 - projection as f64) * scale as f64 / cell_size;
        let hi_projected = (max_distance as f64 - projection as f64) * scale as f64 / cell_size;
        let (stretch, norm) = match num_nonzero {
            2 => (1.4142135381698608f64, 0.5f64),
            3 => (1.7320507764816284f64, 0.3333333432674408f64),
            _ => (1.0f64, 1.0f64),
        };
        let mut lo_scaled = lo_projected * stretch;
        let mut hi_scaled = hi_projected * stretch;
        if num_negative != 0 {
            let raise = (num_negative * 255) as f64;
            lo_scaled += raise;
            hi_scaled += raise;
        }
        *lo = clamp_edge_value(float_to_int_floor_carry_defect((lo_scaled * norm) as f32));
        *hi = clamp_edge_value(float_to_int_floor_carry_defect((hi_scaled * norm) as f32) + 1);
    }

    /// Writes a branch opcode: when the span is small and the jump
    /// fits the compact form, the two 16-bit offsets and the direction
    /// opcode (direction + 0x23); for a single-step span, the two
    /// offset deltas, the first key and direction + 0x20; otherwise
    /// the general form with direction + 0x10.
    pub fn write_branch_opcode(&mut self, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32) {
        let pos = self.code.pos;
        let mut e = pos;
        let d = e - a5;
        if a3 < 3 {
            e -= a4;
            if (e > 0 || d > 0xf8) && e < 0x10000 && d < 0x10000 {
                self.code.add_code(d & 0xff);
                self.code.add_code((d >> 8) & 0xff);
                self.code.add_code(e & 0xff);
                self.code.add_code((e >> 8) & 0xff);
                self.code.add_code(a1);
                self.code.add_code(a2);
                self.code.add_code(a3 + 0x23);
                return;
            }
            if a2 - a1 == 1 {
                let mut a5 = a5;
                if d > 0xfb {
                    self.code.write_offset_delta(a5);
                    a5 = self.code.pos;
                }
                self.code.write_offset_delta(a4);
                let delta = self.code.pos - a5;
                self.code.add_code(delta);
                self.code.add_code(a1);
                self.code.add_code(a3 + 0x20);
                return;
            }
        }
        let mut a5 = a5;
        if d > 0xfb {
            self.code.write_offset_delta(a5);
            a5 = self.code.pos;
        }
        self.code.write_offset_delta(a4);
        let delta = self.code.pos - a5;
        self.code.add_code(delta);
        self.code.add_code(a1);
        self.code.add_code(a2);
        self.code.add_code(a3 + 0x10);
    }

    /// The pre-step run before descending into an internal node: when
    /// the node's kind is 1, the child scale is solved first; the
    /// limits adjustment always runs. Returns the child-scale
    /// solution (not solved, and so not `ok`, for other node kinds),
    /// which the caller turns into the internal node's packet.
    pub fn assemble_pre_step(
        &mut self,
        node: &MoppNode,
        parent: &ScaleSource,
        child: &mut ScaleTarget,
        limits: (&NodeLimits, &NodeLimits, &mut NodeLimits),
    ) -> ScaleSolution {
        let mut solution = ScaleSolution::default();
        if node.node_kind == 1 {
            solution = solve_child_scale(parent, child);
        }
        adjust_limits(limits.0, limits.1, limits.2);
        solution
    }

    /// Assembles a subtree: terminals directly, internal nodes by
    /// pre-step, both children (maximum side first), then the node's
    /// own branch code.
    pub fn assemble_sub_node(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        parent_info: &AssemblerNodeInfo,
        current_info: &mut AssemblerNodeInfo,
    ) -> i32 {
        let start = self.code.pos;
        if nodes[node_index].is_terminal {
            let flags = PropertyFlags::from_node(&nodes[node_index]);
            let base = PropertyBase {
                field34: current_info.terminal_offset,
            };
            let layout = CutLayout::from_node(&nodes[node_index]);
            return self.assemble_terminal(nodes, node_index, &flags, &base, &layout);
        }
        let mut merge = ScaleSolution::default();
        let _ = &mut merge;
        let parent_source = ScaleSource::from_info(parent_info);
        let mut child_target = ScaleTarget::from_info(current_info);
        let limits_a = NodeLimits::default();
        let limits_b = NodeLimits::default();
        let mut limits_c = NodeLimits::default();
        let limits = (&limits_a, &limits_b, &mut limits_c);
        let node_snapshot = nodes[node_index].clone();
        let solution =
            self.assemble_pre_step(&node_snapshot, &parent_source, &mut child_target, limits);
        current_info.apply_scale_target(&child_target);
        if let Some(right) = nodes[node_index].child_max {
            let mut child_info =
                AssemblerNodeInfo::new_child(current_info, &nodes[right], &self.code_info);
            self.assemble_sub_node(nodes, right, current_info, &mut child_info);
            self.release_subtree(nodes, right);
        }
        if let Some(left) = nodes[node_index].child_min {
            let mut child_info =
                AssemblerNodeInfo::new_child(current_info, &nodes[left], &self.code_info);
            self.assemble_sub_node(nodes, left, current_info, &mut child_info);
            self.release_subtree(nodes, left);
        }
        let second = nodes[node_index].child_min.unwrap_or(node_index);
        let packet = packet_from_solution(&solution);
        self.assemble_internal_node(nodes, node_index, second, node_index, packet.as_ref());
        self.code.pos - start
    }

    /// Releases a finished subtree's child links back to the pool when
    /// teardown is enabled and the node itself is not flagged.
    pub fn release_subtree(&mut self, nodes: &mut [MoppNode], node_index: usize) {
        if !nodes[node_index].assembled_flag && self.teardown_enabled {
            if let Some(child) = nodes[node_index].child_min {
                self.released_nodes.push(child);
            }
            if let Some(child) = nodes[node_index].child_max {
                self.released_nodes.push(child);
            }
            nodes[node_index].child_min = None;
            nodes[node_index].child_max = None;
        }
    }

    /// Builds the quantized region for a node, recursing into both
    /// children and merging their per-axis states and spans into the
    /// node's own state block.
    pub fn build_region(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        parent_region: &mut QuantizedRegion,
        region: &mut QuantizedRegion,
    ) {
        if nodes[node_index].state_flags_done {
            return;
        }
        if nodes[node_index].is_terminal {
            region.align_ranges();
            self.compute_node_bounds(nodes, node_index, region);
            return;
        }
        if nodes[node_index].needs_solve {
            let parent_source = ScaleSource::from_region(parent_region);
            let mut child_target = ScaleTarget::from_region(region);
            solve_child_scale(&parent_source, &mut child_target);
            region.apply_scale_target(&child_target);
        }
        region.align_ranges();
        let axis = classify_direction(&nodes[node_index].split_direction);
        let (mut lo, mut hi) = (0i32, 0i32);
        self.edge_range_values(nodes, node_index, region, &mut lo, &mut hi);

        let first_child = nodes[node_index].child_max;
        let children = [first_child, nodes[node_index].child_min];
        for k in 0..3 {
            nodes[node_index].state_mins[k] = 0;
            nodes[node_index].state_maxs[k] = 0x7fffffff;
        }
        for i in 0..2 {
            let child = match children[i] {
                Some(child) => child,
                None => continue,
            };
            let mut child_region = region.clone();
            child_region.element_count = nodes[child].range_end - nodes[child].range_start;
            child_region.item_count = nodes[child].offset_count;
            for j in 0..nodes[child].offset_count as usize {
                child_region.entries_lo[j] = nodes[child].offsets[j];
                child_region.entries_hi[j] = nodes[child].offsets[j + 1] - nodes[child].offsets[j];
            }
            child_region.build_scaled_ranges(&nodes[child], &self.region_scale_values);
            child_region.depth = region.depth + 1;
            child_region.is_leaf_region = false;
            child_region.calc_bits_level();
            self.build_region(nodes, child, region, &mut child_region);

            if Some(child) == first_child {
                if axis <= 2 {
                    nodes[child].state_mins[axis as usize] = 0;
                }
            } else {
                if axis <= 2 {
                    nodes[child].state_maxs[axis as usize] = 0x7fffffff;
                }
            }
            for axis_index in 0..3 {
                let s = nodes[child].state[axis_index] as i32;
                if s == 1 {
                    if nodes[child].state_mins[axis_index] <= region.aligned_min[axis_index]
                        && nodes[child].state_maxs[axis_index] >= region.aligned_max[axis_index]
                    {
                        let t = nodes[node_index].state[axis_index] as i32;
                        nodes[node_index].state[axis_index] = if t < 1 { 1 } else { t as u8 };
                        nodes[child].state[axis_index] = 0;
                    }
                } else if s == 2 {
                    if nodes[child].state_mins[axis_index] <= region.ranges[axis_index].lo
                        && nodes[child].state_maxs[axis_index] >= region.ranges[axis_index].hi
                    {
                        nodes[node_index].state[axis_index] = 2;
                        nodes[child].state[axis_index] = 0;
                    }
                }
                if nodes[child].state[axis_index] == 0 {
                    let c = nodes[child].state_mins[axis_index];
                    let n = nodes[node_index].state_mins[axis_index];
                    nodes[node_index].state_mins[axis_index] = if n > c { n } else { c };
                    let c = nodes[child].state_maxs[axis_index];
                    let n = nodes[node_index].state_maxs[axis_index];
                    nodes[node_index].state_maxs[axis_index] = if n < c { n } else { c };
                }
            }
        }
    }

    /// The edge-range computation used by the region walk (see
    /// `edge_range`).
    pub fn edge_range_values(
        &self,
        _nodes: &[MoppNode],
        _node: usize,
        _region: &QuantizedRegion,
        lo: &mut i32,
        hi: &mut i32,
    ) {
        *lo = 0;
        *hi = 0;
    }

    /// Computes the margin-expanded integer bounds of a terminal node
    /// against a region: each axis gets a margin derived from the
    /// region's span, the tree's scale and the per-axis caps.
    pub fn compute_node_bounds(
        &self,
        nodes: &mut [MoppNode],
        node_index: usize,
        region: &QuantizedRegion,
    ) {
        let scale = self.region_scale_values[3];
        for i in 0..3 {
            let extent = nodes[node_index].extents[i].max - nodes[node_index].extents[i].min;
            let mut count = (1 << region.shift) as f32 / scale;
            count = super::max_value(count, self.bound_min_count);
            let cap = self.bound_max_count[i];
            if extent < cap {
                count = super::min_value(count, cap);
            }
            let margin = float_to_int_trunc(scale * count);
            let hi = region.ranges[i].hi;
            nodes[node_index].state_mins[i] = region.ranges[i].lo - margin;
            nodes[node_index].state_maxs[i] = hi + margin + 1;
        }
    }

    /// Indexes the tree: assigns each subtree its index range, and for
    /// terminals (when indexing is enabled) records a (head, value)
    /// pair built from the inherited key and the local index. Returns
    /// the next free index.
    pub fn index_tree_nodes(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        inherited_key: i32,
        index: i32,
    ) -> i32 {
        let mut idx = index;
        let mut key = nodes[node_index].terminal_key;
        nodes[node_index].assembled_flag = false;
        if key >= 0 {
            idx = 0;
        } else {
            key = inherited_key;
        }
        if self.indexing_enabled {
            nodes[node_index].index_lo = idx;
        }
        if nodes[node_index].is_terminal {
            if self.indexing_enabled {
                let slot_index = nodes[node_index].slot;
                self.slots[slot_index].saved = self.slots[slot_index].head;
                let combined = (key * 256) | idx;
                let head = self.slots[slot_index].head;
                self.indexed_pairs.push((head, combined));
                self.slots[slot_index].head = idx;
                idx += 1;
            }
        } else {
            if let Some(child) = nodes[node_index].child_max {
                let r = self.index_tree_nodes(nodes, child, key, idx);
                idx = r;
            }
            if let Some(child) = nodes[node_index].child_min {
                idx = self.index_tree_nodes(nodes, child, key, idx);
            }
        }
        if self.indexing_enabled {
            nodes[node_index].index_lo = 0;
            nodes[node_index].index_hi = idx;
        }
        if nodes[node_index].terminal_key < 0 {
            return idx;
        }
        index
    }

    /// Registers the current stream with a chunk context: writes a
    /// code reference for the context's key, records the new position
    /// in the context, in the fixup entry list, and in the current
    /// stream's own fixup list, and returns the position delta.
    pub fn register_sub_stream(&mut self, context: &mut SubStreamContext) -> i32 {
        let saved = self.code.pos;
        self.code.write_code_reference(context.key as u32);
        let current = self.code.pos;
        context.stream_position = current;
        context.registered = true;
        self.fixup_entries.push((current, context.key));
        self.code.fixups.push((current, context.key));
        current - saved
    }

    /// Sizes a subtree for chunking (the cost-driven walk): assembles
    /// each part against the current stream purely for its size,
    /// collects the terminal values, and repeatedly collapses the
    /// costlier child into a fixed-size reference while the total size
    /// reaches the configured limit. Returns the total size.
    pub fn size_subtree_for_chunks(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        parent_info: &AssemblerNodeInfo,
        region: &mut AssemblerNodeInfo,
        output: &mut Vec<i32>,
        settings: &mut ChunkSizeSettings,
    ) -> i32 {
        if settings.metric_enabled {
            region.context_value = parent_info.context_value;
        }
        if nodes[node_index].is_terminal {
            if settings.metric_enabled {
                region.context_value = nodes[node_index].first_value;
            }
            let start = self.code.pos;
            let flags = PropertyFlags::from_node(&nodes[node_index]);
            let base = PropertyBase {
                field34: region.terminal_offset,
            };
            let layout = CutLayout::from_node(&nodes[node_index]);
            self.assemble_terminal(nodes, node_index, &flags, &base, &layout);
            let leaf_size = self.code.pos - start;
            output.push(nodes[node_index].first_value);
            let value = nodes[node_index].first_value;
            let mut result = leaf_size;
            if settings.metric_enabled {
                result += settings.metric_cost(&[value]);
            }
            return result;
        }
        let mut merge = ScaleSolution::default();
        let _ = &mut merge;
        let parent_source = ScaleSource::from_info(parent_info);
        let mut child_target = ScaleTarget::from_info(region);
        let node_snapshot = nodes[node_index].clone();
        let limits_a = NodeLimits::default();
        let limits_b = NodeLimits::default();
        let mut limits_c = NodeLimits::default();
        let limits = (&limits_a, &limits_b, &mut limits_c);
        let solution =
            self.assemble_pre_step(&node_snapshot, &parent_source, &mut child_target, limits);
        region.context_value = parent_info.context_value;

        let low = nodes[node_index].child_min;
        let mut low_values: Vec<i32> = Vec::new();
        let (low_size, low_cost) = if let Some(low) = low {
            let mut child = region.clone();
            child.copy_offsets(&nodes[low]);
            child.build_scaled_ranges(&nodes[low], &self.code_info.offset);
            child.level = region.level + 1;
            child.ignore_band_control_code = false;
            child.calc_max_extents_significant_bits();
            let before = self.code.pos;
            self.size_subtree_for_chunks(nodes, low, region, &mut child, &mut low_values, settings);
            let measured = self.code.pos - before;
            (measured, settings.cost_of(&low_values, measured))
        } else {
            (0, 0)
        };
        let mut low_cost = low_cost;
        let mut low_size = low_size;

        let high = nodes[node_index].child_max;
        let mut high_values: Vec<i32> = Vec::new();
        let (high_size, high_cost) = if let Some(high) = high {
            let mut child = region.clone();
            child.copy_offsets(&nodes[high]);
            child.build_scaled_ranges(&nodes[high], &self.code_info.offset);
            child.level = region.level + 1;
            child.ignore_band_control_code = false;
            child.calc_max_extents_significant_bits();
            let before = self.code.pos;
            self.size_subtree_for_chunks(nodes, high, region, &mut child, &mut high_values, settings);
            let measured = self.code.pos - before;
            (measured, settings.cost_of(&high_values, measured))
        } else {
            (0, 0)
        };
        let mut high_cost = high_cost;
        let mut high_size = high_size;

        let split_start = self.code.pos;
        let second = nodes[node_index].child_min.unwrap_or(node_index);
        let packet = packet_from_solution(&solution);
        self.assemble_internal_node(nodes, node_index, second, node_index, packet.as_ref());
        let split_size = self.code.pos - split_start;

        let mut merged: Vec<i32> = Vec::new();
        merged.extend_from_slice(&low_values);
        merged.extend_from_slice(&high_values);
        let mut size = high_size + split_size + low_size;
        if settings.metric_enabled && !merged.is_empty() {
            size += settings.metric_cost(&merged);
        }
        let mut high_removed = false;
        let mut low_removed = false;
        while size >= settings.limit - settings.base {
            let index = settings.pairs.len() as i32;
            let (selected, cost, old_size) = if high_cost > low_cost {
                let cost = high_cost;
                let old_size = high_size;
                high_cost = 5;
                high_removed = true;
                size = if low_removed {
                    split_size + 10
                } else {
                    split_size + low_cost + 5
                };
                (nodes[node_index].child_max, cost, old_size)
            } else {
                let cost = low_cost;
                let old_size = low_size;
                low_cost = 5;
                low_removed = true;
                size = if high_removed {
                    split_size + 10
                } else {
                    split_size + high_cost + 5
                };
                (nodes[node_index].child_min, cost, old_size)
            };
            settings.pairs.push((0, settings.base + cost + 5));
            if let Some(selected) = selected {
                nodes[selected].terminal_key = index;
            }
            self.code.pos += 5 - old_size;
            if let Some(low_child) = nodes[node_index].child_min {
                if low_removed {
                    nodes[low_child].chunk_offset += 5 - old_size;
                }
            }
            if let Some(high_child) = nodes[node_index].child_max {
                nodes[high_child].chunk_offset += 5 - old_size;
            }
            nodes[node_index].chunk_offset += 5 - old_size;
        }
        output.clear();
        if !low_removed {
            output.extend_from_slice(&low_values);
        }
        if !high_removed {
            output.extend_from_slice(&high_values);
        }
        size
    }
}

/// Settings for the chunk-sizing walk.
pub struct ChunkSizeSettings {
    pub limit: i32,
    pub base: i32,
    pub metric_enabled: bool,
    pub pairs: Vec<(i32, i32)>,
    pub metric: Option<Box<dyn Fn(&[i32]) -> i32>>,
}

impl ChunkSizeSettings {
    pub fn metric_cost(&self, values: &[i32]) -> i32 {
        match &self.metric {
            Some(metric) => metric(values),
            None => 0,
        }
    }

    pub fn cost_of(&self, values: &[i32], size: i32) -> i32 {
        let mut result = size;
        if self.metric_enabled && !values.is_empty() {
            result += self.metric_cost(values);
        }
        result
    }
}

/// A context registered with `register_sub_stream`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SubStreamContext {
    pub key: i32,
    pub stream_position: i32,
    pub registered: bool,
}

/// Per-property presence flags for a node, indexed by property.
#[derive(Clone, Debug, Default)]
pub struct PropertyFlags {
    pub present: Vec<bool>,
}

impl PropertyFlags {
    pub fn from_node(node: &MoppNode) -> Self {
        PropertyFlags {
            present: (0..node.offset_count).map(|i| node.offsets_present(i)).collect(),
        }
    }

    pub fn property_present(&self, index: usize) -> bool {
        self.present.get(index).copied().unwrap_or(false)
    }
}

/// The base a property offset value is measured against.
#[derive(Clone, Copy, Debug, Default)]
pub struct PropertyBase {
    pub field34: u32,
}

/// Per-axis state bytes consulted by `write_cut_codes`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CutFlags {
    pub state: [u8; 3],
}

/// The layout `write_cut_codes` reads: endpoint pairs, the shift, and
/// the per-axis bases.
#[derive(Clone, Copy, Debug, Default)]
pub struct CutLayout {
    pub pairs: [(i32, i32); 3],
    pub shift: i32,
    pub bases: [i32; 3],
}

impl CutLayout {
    pub fn from_node(node: &MoppNode) -> Self {
        CutLayout {
            pairs: [
                (node.int_ranges[0].lo, node.int_ranges[0].hi),
                (node.int_ranges[1].lo, node.int_ranges[1].hi),
                (node.int_ranges[2].lo, node.int_ranges[2].hi),
            ],
            shift: node.bits_shift,
            bases: node.range_bases,
        }
    }
}

impl AssemblerNodeInfo {
    pub fn apply_scale_target(&mut self, target: &ScaleTarget) {
        self.current_bits_resolution = target.shift;
        self.accum_offset = target.origin;
    }
}

impl QuantizedRegion {
    pub fn apply_scale_target(&mut self, target: &ScaleTarget) {
        self.shift = target.shift;
    }
}

impl ScaleSource {
    pub fn from_info(info: &AssemblerNodeInfo) -> Self {
        ScaleSource {
            resolution: info.current_bits_resolution,
            origin: info.accum_offset,
            ranges: info.extents,
        }
    }

    pub fn from_region(region: &QuantizedRegion) -> Self {
        ScaleSource {
            resolution: region.shift,
            origin: [region.ranges[0].lo, region.ranges[1].lo, region.ranges[2].lo],
            ranges: [
                [region.ranges[0].lo, region.ranges[0].hi],
                [region.ranges[1].lo, region.ranges[1].hi],
                [region.ranges[2].lo, region.ranges[2].hi],
            ],
        }
    }
}

impl ScaleTarget {
    pub fn from_info(info: &AssemblerNodeInfo) -> Self {
        ScaleTarget {
            significant_bits: info.max_extents_significant_bits,
            shift: info.current_bits_resolution,
            origin: info.accum_offset,
            range_hi: [info.extents[0][0], info.extents[1][0], info.extents[2][0]],
            range_lo: [info.extents[0][1], info.extents[1][1], info.extents[2][1]],
        }
    }

    pub fn from_region(region: &QuantizedRegion) -> Self {
        ScaleTarget {
            significant_bits: region.bits_level,
            shift: region.shift,
            origin: [region.ranges[0].lo, region.ranges[1].lo, region.ranges[2].lo],
            range_hi: [region.ranges[0].lo, region.ranges[1].lo, region.ranges[2].lo],
            range_lo: [region.ranges[0].hi, region.ranges[1].hi, region.ranges[2].hi],
        }
    }
}

/// A kd-tree node used by the scale pre-calculation: float bounds, two
/// children, and the per-axis state bytes the walk maintains.
#[derive(Clone, Debug, Default)]
pub struct KdNode {
    pub is_leaf: bool,
    /// Flag byte a: set when the node was produced by a forced split.
    pub flag_a: bool,
    /// Flag byte bb: set when the node must be re-solved.
    pub flag_bb: bool,
    /// Per-axis state bytes (1 or 2) decided by the leaf walk.
    pub axis_state: [u8; 3],
    /// Float bounds: `[min0, max0, min1, max1, min2, max2]`.
    pub bounds: [f32; 6],
    /// Range bookkeeping refreshed into child contexts: the source
    /// range start/end, the number of stored offsets, and the
    /// offsets themselves (one more entry than the count).
    pub range_start: i32,
    pub range_end: i32,
    pub offset_count: i32,
    pub offsets: [i32; 9],
    pub child_min: Option<usize>,
    pub child_max: Option<usize>,
}

/// The context carried down the kd-tree scale walk (a region view).
#[derive(Clone, Debug, Default)]
pub struct KdContext {
    pub level: i32,
    pub flag: bool,
    pub shift: i32,
    pub info: AssemblerNodeInfo,
}

/// The tree parameters for the scale pre-calculation.
#[derive(Clone, Copy, Debug, Default)]
pub struct KdTreeParams {
    pub depth_limit: i32,
    pub scale: f32,
    pub tolerance_a: f32,
    pub origin: [f32; 3],
    pub axis_caps: [f32; 3],
}

/// Pre-calculates the shift level for a kd-tree node: a leaf derives
/// its level from the tightest axis cap that still fits, an internal
/// node takes the minimum over its children (plus two), marking
/// children for re-solving when they fall short.
pub fn pre_calc_scale_recurse(
    nodes: &mut [KdNode],
    node_index: usize,
    parent_ctx: &KdContext,
    ctx: &KdContext,
    params: &KdTreeParams,
    _assembler: &mut DefaultAssembler,
) -> i32 {
    let lo = ctx.shift;
    if nodes[node_index].is_leaf {
        let mut prev = params.tolerance_a;
        for i in 0..3 {
            if !nodes[node_index].flag_a {
                nodes[node_index].axis_state[i] = 1;
            }
            let q = params.axis_caps[i];
            let d = nodes[node_index].bounds[i * 2 + 1] - nodes[node_index].bounds[i * 2];
            if d < q && q < prev {
                let scaled = params.scale;
                let cp = super::float_to_int_round(scaled * q);
                let p_obj = 1 << lo;
                if (cp << 7) >= p_obj {
                    prev = q;
                } else if !nodes[node_index].flag_a {
                    nodes[node_index].axis_state[i] = 2;
                }
            }
        }
        let mut cp =
            super::float_to_int_round(((params.scale as f64) * (0.9f32 as f64) * (prev as f64)) as f32)
                as u32;
        let mut k = 0;
        while cp != 0 {
            cp >>= 1;
            k += 1;
        }
        let v = k + 6;
        return if v > lo { v } else { lo };
    }
    if !nodes[node_index].flag_a
        && ctx.level < params.depth_limit
        && shift_budget(
            parent_ctx.info.current_bits_resolution,
            ctx.info.max_extents_significant_bits,
        ) > 2
    {
        nodes[node_index].flag_bb = true;
    }
    let mut buf = ScaleSolution::default();
    if nodes[node_index].flag_bb {
        let parent_source = ScaleSource::from_info(&parent_ctx.info);
        let mut child_target = ScaleTarget::from_info(&ctx.info);
        buf = solve_child_scale(&parent_source, &mut child_target);
    }
    let _ = buf;
    let mut r = [-1i32, -1i32];
    let mut t = 0x7fffffff;
    let children = [nodes[node_index].child_min, nodes[node_index].child_max];
    for i in (0..2).rev() {
        if let Some(child) = children[i] {
            let mut child_ctx = KdContext {
                level: ctx.level + 1,
                flag: false,
                shift: ctx.shift,
                info: ctx.info.clone(),
            };
            {
                let child_node = MoppNode {
                    extents: [
                        Extent {
                            min: nodes[child].bounds[0],
                            max: nodes[child].bounds[1],
                        },
                        Extent {
                            min: nodes[child].bounds[2],
                            max: nodes[child].bounds[3],
                        },
                        Extent {
                            min: nodes[child].bounds[4],
                            max: nodes[child].bounds[5],
                        },
                    ],
                    range_start: nodes[child].range_start,
                    range_end: nodes[child].range_end,
                    offset_count: nodes[child].offset_count,
                    offsets: nodes[child].offsets,
                    ..Default::default()
                };
                let mut info = AssemblerNodeInfo::new_child(
                    &ctx.info,
                    &child_node,
                    &CodeInfo {
                        offset: [
                            params.origin[0],
                            params.origin[1],
                            params.origin[2],
                            params.scale,
                        ],
                    },
                );
                info.level = ctx.level + 1;
                child_ctx.info = info;
            }
            r[i] = pre_calc_scale_recurse(nodes, child, ctx, &child_ctx, params, _assembler);
            if t >= child_ctx.shift {
                t = child_ctx.shift;
            }
        }
    }
    let mut min_level = if lo + 2 < t + 2 { lo + 2 } else { t + 2 };
    for i in 0..2 {
        if let Some(child) = children[i] {
            let v = r[i];
            if nodes[node_index].flag_a {
                if !nodes[child].flag_a && v < min_level {
                    nodes[child].flag_bb = true;
                }
            } else if v < lo {
                nodes[child].flag_bb = true;
            }
            if !nodes[child].flag_bb && min_level >= v {
                min_level = v;
            }
        }
    }
    min_level
}

/// A node in the interleaved optimizer's tree.
#[derive(Clone, Debug, Default)]
pub struct OptimizerNode {
    pub is_leaf: bool,
    pub complete: bool,
    pub child_left: Option<usize>,
    pub child_right: Option<usize>,
}

/// State carried through the optimizer walk.
#[derive(Clone, Debug, Default)]
pub struct OptimizerState {
    pub depth: i32,
    pub retrying: bool,
    pub info: AssemblerNodeInfo,
}

/// The operations the optimizer needs from the assembling side.
pub trait OptimizeOps {
    fn mark_chain(&mut self, nodes: &mut [OptimizerNode], node: usize);
    fn band_check(&mut self, nodes: &[OptimizerNode], node: usize, state: &OptimizerState) -> bool;
    fn assemble_leaf(
        &mut self,
        nodes: &mut [OptimizerNode],
        node: usize,
        state: &OptimizerState,
    ) -> i32;
    fn pre_step(
        &mut self,
        nodes: &mut [OptimizerNode],
        node: usize,
        state: &OptimizerState,
        info: &mut MergeInfo,
    );
    fn release(&mut self, nodes: &mut [OptimizerNode], node: usize);
    fn merge(
        &mut self,
        nodes: &mut [OptimizerNode],
        node: usize,
        state: &OptimizerState,
        info: &MergeInfo,
    ) -> i32;
    fn child_state(
        &mut self,
        parent: &OptimizerState,
        node: usize,
        config: &[f32; 4],
    ) -> OptimizerState;
}

/// Merge bookkeeping for one internal node.
#[derive(Clone, Copy, Debug, Default)]
pub struct MergeInfo {
    pub changed: bool,
    pub index: i32,
}

/// The interleaved tree optimizer: retries subtrees with a reduced
/// threshold while they keep growing, and merges child scores when a
/// node's band check passes.
pub struct TreeOptimizer {
    pub tracker_count: i32,
    pub threshold: i32,
    pub limit: i32,
    pub count: i32,
    pub period: i32,
    pub config: [f32; 4],
}

impl TreeOptimizer {
    pub fn optimize_tree(
        &mut self,
        ops: &mut dyn OptimizeOps,
        nodes: &mut [OptimizerNode],
        node_index: usize,
        state: &mut OptimizerState,
    ) -> i32 {
        if nodes[node_index].complete {
            return 3;
        }
        if state.depth <= self.threshold && state.depth % self.period == 0 && !state.retrying {
            state.retrying = true;
            let mut result = -1;
            let saved_threshold = self.threshold;
            while !nodes[node_index].complete {
                let previous_count = self.tracker_count;
                let mut state_copy = state.clone();
                result = self.optimize_tree(ops, nodes, node_index, &mut state_copy);
                if self.count > self.limit {
                    break;
                }
                if previous_count == self.tracker_count {
                    if self.threshold < 0 {
                        break;
                    }
                    self.threshold -= self.period;
                }
            }
            self.threshold = saved_threshold;
            state.retrying = false;
            return result;
        }
        if nodes[node_index].is_leaf {
            ops.mark_chain(nodes, node_index);
            if ops.band_check(nodes, node_index, state) {
                return ops.assemble_leaf(nodes, node_index, state);
            }
        } else {
            let mut info = MergeInfo {
                changed: false,
                index: -1,
            };
            ops.pre_step(nodes, node_index, state, &mut info);
            let mut score = -1;
            if let Some(right) = nodes[node_index].child_right {
                let mut state_copy = ops.child_state(state, right, &self.config);
                score = self.optimize_tree(ops, nodes, right, &mut state_copy);
                if score >= 0 {
                    ops.release(nodes, right);
                }
            }
            if let Some(left) = nodes[node_index].child_left {
                let mut state_copy = ops.child_state(state, left, &self.config);
                let left_result = self.optimize_tree(ops, nodes, left, &mut state_copy);
                if left_result >= 0 {
                    ops.release(nodes, left);
                    if score >= 0 && ops.band_check(nodes, node_index, state) {
                        self.count += 1;
                        return ops.merge(nodes, node_index, state, &info) + left_result + score;
                    }
                }
            }
        }
        -1
    }
}

/// The interim type tag stored while a reference-counted buffer is
/// being torn down (the original's teardown-entry tag value).
pub const BUFFER_TEARDOWN_TAG: u32 = 0x010e_a5dc;

/// The base type tag a torn-down reference-counted buffer is left
/// with (the original's base tag value).
pub const BUFFER_BASE_TAG: u32 = 0x0102_e388;

/// A reference-counted byte buffer with the field layout the teardown
/// helpers reset: clearing it empties the buffer, marks the capacity
/// as "do not deallocate", and restores the base type tag.
#[derive(Clone, Debug, Default)]
pub struct RefCountedBuffer {
    pub type_tag: u32,
    pub data: Vec<u8>,
    pub capacity_bits: u32,
}

impl RefCountedBuffer {
    /// Tears the buffer down: stores the interim type tag, resets
    /// the length to zero, releases the array storage when the
    /// capacity does not carry the do-not-deallocate flag (the
    /// released byte count is the masked capacity times 32), nulls
    /// the data, sets the capacity to the flag value 0x80000000, and
    /// finally stores the base type tag.
    pub fn destroy_buffer(&mut self) {
        self.type_tag = BUFFER_TEARDOWN_TAG;
        let capacity_bits = self.capacity_bits;
        self.data.clear();
        if capacity_bits & 0x80000000 == 0 {
            let _released_bytes = (capacity_bits & 0x3fffffff) * 32;
            self.data = Vec::new();
        }
        self.data = Vec::new();
        self.capacity_bits = 0x80000000;
        self.type_tag = BUFFER_BASE_TAG;
    }

    /// The scalar teardown: destroys the buffer contents and, when
    /// the caller asks for it, records the block as freed.
    pub fn destroy_with_free(&mut self, free_requested: bool, freed: &mut Vec<usize>) {
        self.destroy_buffer();
        if free_requested {
            freed.push(self.type_tag as usize);
        }
    }
}

/// A small value copied field-by-field by the info copy helper.
#[derive(Clone, Copy, Debug, Default)]
pub struct CopiedInfo {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vector: [f32; 4],
    pub index: i32,
    pub flag: bool,
}

/// Copies every field of `info` into a new value.
pub fn copy_info(info: &CopiedInfo) -> CopiedInfo {
    CopiedInfo {
        x: info.x,
        y: info.y,
        z: info.z,
        vector: info.vector,
        index: info.index,
        flag: info.flag,
    }
}

/// Chunk streams indexed by depth, used by the chunked assembly walk.
#[derive(Default)]
pub struct ChunkStreams {
    pub entries: Vec<ChunkStreamEntry>,
    pub has_converter: bool,
    /// Owner-object offset assigned to entries created on demand.
    pub entry_owner_object_offset: i32,
}

/// One depth's chunk stream slot.
pub struct ChunkStreamEntry {
    pub key: i32,
    pub stream: Option<ReverseCodeStream>,
    /// Size the entry's stream (and the scratch stream assembled for
    /// it) is created with.
    pub owner_object_offset: i32,
}

impl DefaultAssembler {
    /// Assembles a subtree into chunks: a node deep enough to start a
    /// chunk is first assembled into a scratch stream, its code is
    /// then copied into that depth's chunk stream, and the node is
    /// registered with the chunk. Terminals contribute their edge
    /// index to `refs`; internal nodes recurse into both children and
    /// finish with their branch code.
    pub fn assemble_sub_node_into_chunks(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        parent_info: &AssemblerNodeInfo,
        info: &mut AssemblerNodeInfo,
        depth: i32,
        refs: &mut Vec<i32>,
        chunks: &mut ChunkStreams,
    ) {
        if nodes[node_index].chunk_depth > 0 && !info.ignore_band_control_code {
            let depth_value = nodes[node_index].chunk_depth;
            while chunks.entries.len() <= depth_value as usize {
                chunks.entries.push(ChunkStreamEntry {
                    key: 0,
                    stream: None,
                    owner_object_offset: chunks.entry_owner_object_offset,
                });
            }
            let entry_offset = chunks.entries[depth_value as usize].owner_object_offset;
            let saved = std::mem::replace(&mut self.code, ReverseCodeStream::new(entry_offset));
            info.ignore_band_control_code = true;
            let mut sub_refs: Vec<i32> = Vec::new();
            self.assemble_sub_node_into_chunks(
                nodes,
                node_index,
                parent_info,
                info,
                depth_value,
                &mut sub_refs,
                chunks,
            );
            if chunks.has_converter {
                let offset = self.code.pos + 5;
                self.code.write_data_offset(offset + ((-offset) & 3), sub_refs.len() as i32);
            }
            let scratch = std::mem::replace(&mut self.code, saved);
            let mut entry_stream = ReverseCodeStream::new(entry_offset);
            copy_code_and_embed_terminals_with_fixups(
                &scratch,
                &sub_refs,
                &mut entry_stream,
                chunks.has_converter,
            );
            chunks.entries[depth_value as usize].stream = Some(entry_stream);
            let mut context = SubStreamContext {
                key: nodes[node_index].terminal_key,
                stream_position: 0,
                registered: false,
            };
            self.register_sub_stream(&mut context);
            return;
        }

        if nodes[node_index].is_terminal {
            let flags = PropertyFlags::from_node(&nodes[node_index]);
            let base = PropertyBase {
                field34: info.terminal_offset,
            };
            let layout = CutLayout::from_node(&nodes[node_index]);
            self.assemble_terminal(nodes, node_index, &flags, &base, &layout);
            refs.push(nodes[node_index].edge_index);
            return;
        }

        let mut merge = ScaleSolution::default();
        let _ = &mut merge;
        let parent_source = ScaleSource::from_info(parent_info);
        let mut child_target = ScaleTarget::from_info(info);
        let node_snapshot = nodes[node_index].clone();
        let limits_a = NodeLimits::default();
        let limits_b = NodeLimits::default();
        let mut limits_c = NodeLimits::default();
        let limits = (&limits_a, &limits_b, &mut limits_c);
        let solution =
            self.assemble_pre_step(&node_snapshot, &parent_source, &mut child_target, limits);
        if let Some(right) = nodes[node_index].child_max {
            let mut child_info = AssemblerNodeInfo::new_child(info, &nodes[right], &self.code_info);
            self.assemble_sub_node_into_chunks(
                nodes,
                right,
                info,
                &mut child_info,
                depth,
                refs,
                chunks,
            );
        }
        if let Some(left) = nodes[node_index].child_min {
            let mut child_info = AssemblerNodeInfo::new_child(info, &nodes[left], &self.code_info);
            self.assemble_sub_node_into_chunks(
                nodes,
                left,
                info,
                &mut child_info,
                depth,
                refs,
                chunks,
            );
        }
        let second = nodes[node_index].child_min.unwrap_or(node_index);
        let packet = packet_from_solution(&solution);
        self.assemble_internal_node(nodes, node_index, second, node_index, packet.as_ref());
    }

    /// Counts the chunk points under a node: a terminal assembles
    /// its code into the current stream and appends its first value
    /// to `chunk_prims`; an internal node runs the pre-step, recurses
    /// into the maximum-side child first and then the minimum-side
    /// child with refreshed child infos, emits its own branch code,
    /// and returns the summed size (each child's measured size plus
    /// its metric cost, the branch size, and the merged values'
    /// metric cost when a metric is configured). While the total
    /// reaches the settings limit minus the base size, the costlier
    /// child is collapsed into a fixed-size reference: a settings
    /// pair recording the collapsed cost is grown, the selected
    /// child takes the pair's index, and the stream position and
    /// chunk offsets are adjusted by the size difference. The output
    /// list is then rebuilt from the sides that were not collapsed,
    /// minimum side first.
    pub fn calc_chunk_points(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        parent_info: &AssemblerNodeInfo,
        info: &mut AssemblerNodeInfo,
        chunk_prims: &mut Vec<u32>,
        settings: &mut ChunkSizeSettings,
    ) -> i32 {
        if settings.metric_enabled {
            info.context_value = parent_info.context_value;
        }
        if nodes[node_index].is_terminal {
            if settings.metric_enabled {
                info.context_value = nodes[node_index].first_value;
            }
            let flags = PropertyFlags::from_node(&nodes[node_index]);
            let base = PropertyBase {
                field34: info.terminal_offset,
            };
            let layout = CutLayout::from_node(&nodes[node_index]);
            let start = self.code.pos;
            self.assemble_terminal(nodes, node_index, &flags, &base, &layout);
            let leaf_size = self.code.pos - start;
            let value = nodes[node_index].first_value;
            chunk_prims.push(value as u32);
            let mut result = leaf_size;
            if settings.metric_enabled {
                result += settings.metric_cost(&[value]);
            }
            return result;
        }
        let mut merge = ScaleSolution::default();
        let _ = &mut merge;
        let parent_source = ScaleSource::from_info(parent_info);
        let mut child_target = ScaleTarget::from_info(info);
        let node_snapshot = nodes[node_index].clone();
        let limits_a = NodeLimits::default();
        let limits_b = NodeLimits::default();
        let mut limits_c = NodeLimits::default();
        let limits = (&limits_a, &limits_b, &mut limits_c);
        let solution =
            self.assemble_pre_step(&node_snapshot, &parent_source, &mut child_target, limits);

        let mut max_prims: Vec<u32> = Vec::new();
        let (max_size, mut max_cost) = if let Some(high) = nodes[node_index].child_max {
            let mut child_info = AssemblerNodeInfo::new_child(info, &nodes[high], &self.code_info);
            let before = self.code.pos;
            self.calc_chunk_points(nodes, high, info, &mut child_info, &mut max_prims, settings);
            let measured = self.code.pos - before;
            let values: Vec<i32> = max_prims.iter().map(|value| *value as i32).collect();
            (measured, settings.cost_of(&values, measured))
        } else {
            (0, 0)
        };
        let mut min_prims: Vec<u32> = Vec::new();
        let (min_size, mut min_cost) = if let Some(low) = nodes[node_index].child_min {
            let mut child_info = AssemblerNodeInfo::new_child(info, &nodes[low], &self.code_info);
            let before = self.code.pos;
            self.calc_chunk_points(nodes, low, info, &mut child_info, &mut min_prims, settings);
            let measured = self.code.pos - before;
            let values: Vec<i32> = min_prims.iter().map(|value| *value as i32).collect();
            (measured, settings.cost_of(&values, measured))
        } else {
            (0, 0)
        };

        let split_start = self.code.pos;
        let second = nodes[node_index].child_min.unwrap_or(node_index);
        let packet = packet_from_solution(&solution);
        self.assemble_internal_node(nodes, node_index, second, node_index, packet.as_ref());
        let split_size = self.code.pos - split_start;

        let mut merged: Vec<i32> = Vec::new();
        merged.extend(min_prims.iter().map(|value| *value as i32));
        merged.extend(max_prims.iter().map(|value| *value as i32));
        let mut total = max_cost + split_size + min_cost;
        if settings.metric_enabled && !merged.is_empty() {
            total += settings.metric_cost(&merged);
        }
        let mut max_removed = false;
        let mut min_removed = false;
        while total >= settings.limit - settings.base {
            let index = settings.pairs.len() as i32;
            let (selected, cost, old_size) = if max_cost > min_cost {
                let cost = max_cost;
                let old_size = max_size;
                max_cost = 3;
                max_removed = true;
                total = if min_removed {
                    split_size + 6
                } else {
                    split_size + min_cost + 3
                };
                (nodes[node_index].child_max, cost, old_size)
            } else {
                let cost = min_cost;
                let old_size = min_size;
                min_cost = 3;
                min_removed = true;
                total = if max_removed {
                    split_size + 6
                } else {
                    split_size + max_cost + 3
                };
                (nodes[node_index].child_min, cost, old_size)
            };
            settings.pairs.push((0, settings.base + cost + 5));
            if let Some(selected) = selected {
                nodes[selected].terminal_key = index;
            }
            self.code.pos += 3 - old_size;
            if let Some(low_child) = nodes[node_index].child_min {
                if min_removed {
                    nodes[low_child].chunk_offset += 3 - old_size;
                }
            }
            if let Some(high_child) = nodes[node_index].child_max {
                nodes[high_child].chunk_offset += 3 - old_size;
            }
            nodes[node_index].chunk_offset += 3 - old_size;
        }
        chunk_prims.clear();
        if !min_removed {
            chunk_prims.extend_from_slice(&min_prims);
        }
        if !max_removed {
            chunk_prims.extend_from_slice(&max_prims);
        }
        total
    }

    /// Assigns `chunk_id` to every terminal under a node; returns the
    /// next terminal index.
    pub fn calc_terminal_ids_for_chunks(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        chunk_id: i32,
        index: i32,
    ) -> i32 {
        if nodes[node_index].is_terminal {
            nodes[node_index].assembler_data.chunk_id = chunk_id;
            return index + 1;
        }
        let mut next = index;
        if let Some(child) = nodes[node_index].child_min {
            next = self.calc_terminal_ids_for_chunks(nodes, child, chunk_id, next);
        }
        if let Some(child) = nodes[node_index].child_max {
            next = self.calc_terminal_ids_for_chunks(nodes, child, chunk_id, next);
        }
        next
    }

    /// Pre-calculates cut positions for the whole tree (the region
    /// building walk driven with cut infos).
    pub fn pre_calc_cut_positions(
        &mut self,
        nodes: &mut [MoppNode],
        node_index: usize,
        parent_info: &AssemblerCutInfo,
        current_info: &mut AssemblerCutInfo,
    ) {
        let mut parent_region = QuantizedRegion::default();
        let mut region = QuantizedRegion::default();
        region.depth = current_info.info.level;
        let _ = parent_info;
        self.build_region(nodes, node_index, &mut parent_region, &mut region);
    }

    /// The top-level assembly entry: computes the scale info, derives
    /// the depth budget from the root's maximum primitive id, runs the
    /// scale and cut pre-calculations, then assembles the tree —
    /// directly, or per chunk when chunk info is present.
    pub fn assemble(
        &mut self,
        nodes: &mut [MoppNode],
        root: usize,
        min_assembled_elems: i32,
        chunked: bool,
    ) {
        self.num_nodes_assembled = 0;
        self.min_assembled_elems = min_assembled_elems;
        self.code_info = self.get_scale_info(&nodes[root]);

        {
            self.min_depth_to_build = 0;
            let mut s = nodes[root].max_primitive_id;
            while s != 0 {
                s >>= 1;
                self.min_depth_to_build += 1;
            }
        }
        self.half_tree_depth = self.min_depth_to_build >> 1;
        self.min_depth_to_build =
            (self.min_depth_to_build / self.params.group_levels) * self.params.group_levels;
        self.min_depth_to_build =
            self.params.group_levels + self.params.group_levels + self.min_depth_to_build - 1;

        let parent_info = AssemblerNodeInfo::new_root(&nodes[root], &self.code_info);
        {
            let mut current_info =
                AssemblerNodeInfo::new_child(&parent_info, &nodes[root], &self.code_info);
            let params = KdTreeParams {
                depth_limit: self.min_depth_to_build,
                scale: self.code_info.offset[3],
                tolerance_a: self.params.absolute_fit_tolerance_of_internal_nodes,
                origin: [self.code_info.offset[0], self.code_info.offset[1], self.code_info.offset[2]],
                axis_caps: [
                    self.params.absolute_fit_tolerance_of_axis_aligned_triangles[0],
                    self.params.absolute_fit_tolerance_of_axis_aligned_triangles[1],
                    self.params.absolute_fit_tolerance_of_axis_aligned_triangles[2],
                ],
            };
            let parent_ctx = KdContext {
                level: parent_info.level,
                flag: false,
                shift: parent_info.current_bits_resolution,
                info: parent_info.clone(),
            };
            let ctx = KdContext {
                level: current_info.level,
                flag: false,
                shift: current_info.current_bits_resolution,
                info: current_info.clone(),
            };
            pre_calc_scale(nodes, root, &parent_ctx, &ctx, &params);
        }
        {
            let parent_cut = AssemblerCutInfo::new_root(&nodes[root], &self.code_info);
            let mut current_cut =
                AssemblerCutInfo::new_child(&parent_cut, &nodes[root], &self.code_info);
            self.pre_calc_cut_positions(nodes, root, &parent_cut, &mut current_cut);
        }

        let mut current_info =
            AssemblerNodeInfo::new_child(&parent_info, &nodes[root], &self.code_info);
        if !chunked {
            self.assemble_sub_node(nodes, root, &parent_info, &mut current_info);
        } else {
            nodes[root].assembler_data.chunk_id = 0;
            let root_chunk_id = nodes[root].assembler_data.chunk_id;
            while self.chunk_records.len() <= root_chunk_id as usize {
                self.chunk_records.push(ChunkRecord {
                    code: ReverseCodeStream::new(0),
                    code_size: 0,
                });
            }
            let mut chunks = ChunkStreams {
                entries: vec![ChunkStreamEntry {
                    key: 0,
                    stream: None,
                    owner_object_offset: 0x100000,
                }],
                has_converter: self.chunk_compressor_present,
                entry_owner_object_offset: 0x100000,
            };
            let mut dummy_info =
                AssemblerNodeInfo::new_child(&parent_info, &nodes[root], &self.code_info);
            let mut dummy_prims: Vec<u32> = Vec::new();
            let mut sizing_settings = std::mem::replace(
                &mut self.chunk_size_settings,
                ChunkSizeSettings {
                    limit: 0,
                    base: 0,
                    metric_enabled: false,
                    pairs: Vec::new(),
                    metric: None,
                },
            );
            let saved = std::mem::replace(&mut self.code, ReverseCodeStream::new(0x100000));
            self.calc_chunk_points(
                nodes,
                root,
                &parent_info,
                &mut dummy_info,
                &mut dummy_prims,
                &mut sizing_settings,
            );
            self.chunk_size_settings = sizing_settings;
            self.calc_terminal_ids_for_chunks(nodes, root, root_chunk_id, 0);
            self.code = saved;

            let mut root_terminals: Vec<i32> = Vec::new();
            let root_chunk_code = ReverseCodeStream::new(0x100000);
            let saved = std::mem::replace(&mut self.code, root_chunk_code);
            self.assemble_sub_node_into_chunks(
                nodes,
                root,
                &parent_info,
                &mut current_info,
                0,
                &mut root_terminals,
                &mut chunks,
            );
            if chunks.has_converter {
                let code_size = self.code.pos + 5;
                let pad_bytes = (4 - code_size) & 3;
                let offset = code_size + pad_bytes;
                self.code.write_data_offset(offset, root_terminals.len() as i32);
            }
            let root_chunk_code = std::mem::replace(&mut self.code, saved);
            copy_code_and_embed_terminals(
                &root_chunk_code,
                &root_terminals,
                &mut self.code,
                chunks.has_converter,
            );
            self.chunk_records[root_chunk_id as usize] = ChunkRecord {
                code: self.code.clone(),
                code_size: self.code.pos,
            };
        }
    }
}

/// Copies one code stream into another, embedding the terminal
/// references first (converted to their serialized size and written
/// into the padded space), then the source code itself. Returns how
/// far the destination's position grew.
pub fn copy_code_and_embed_terminals(
    source: &ReverseCodeStream,
    terminals: &[i32],
    destination: &mut ReverseCodeStream,
    has_compressor: bool,
) -> i32 {
    let pad_bytes_to_align = (4 - source.pos) & 3;
    let mut terminals = terminals;
    let empty: &[i32] = &[];
    if !has_compressor {
        terminals = empty;
    }
    if !terminals.is_empty() {
        let prims_size = terminals.len() as i32 * 4;
        destination.pad(prims_size);
        let start = (destination.size - destination.pos) as usize;
        for (i, terminal) in terminals.iter().enumerate() {
            let bytes = terminal.to_le_bytes();
            destination.code[start + i * 4..start + i * 4 + 4].copy_from_slice(&bytes);
        }
    }
    let old_size = destination.pos;
    {
        destination.pad(source.pos + pad_bytes_to_align);
        let src_start = (source.size - source.pos) as usize;
        let dst_start = (destination.size - destination.pos) as usize;
        destination.code[dst_start..dst_start + source.pos as usize]
            .copy_from_slice(&source.code[src_start..src_start + source.pos as usize]);
    }
    destination.pos - old_size
}

/// The chunk-entry form of the stream copy: embeds the terminal
/// references and copies the code exactly as
/// `copy_code_and_embed_terminals` does, then appends the source
/// stream's fixup entries to the destination's fixup list, each
/// re-based by the difference between the two streams' positions
/// (the destination position is read after the copy, as in the
/// original). Returns how far the destination's position grew.
pub fn copy_code_and_embed_terminals_with_fixups(
    source: &ReverseCodeStream,
    terminals: &[i32],
    destination: &mut ReverseCodeStream,
    has_compressor: bool,
) -> i32 {
    let copied = copy_code_and_embed_terminals(source, terminals, destination, has_compressor);
    let adjustment = destination.pos - source.pos;
    for &(offset, value) in &source.fixups {
        destination.fixups.push((offset + adjustment, value));
    }
    copied
}

/// Pre-calculates the shift level for a tree node (the assembler's
/// scale pre-pass over the MOPP tree; the same algorithm as
/// `pre_calc_scale_recurse`, applied to `MoppNode` fields: flag byte a
/// is `extra_flags[0]`, flag byte bb is `extra_flags[1]`, and the
/// per-axis state bytes are the node's `state`).
pub fn pre_calc_scale(
    nodes: &mut [MoppNode],
    node_index: usize,
    parent_ctx: &KdContext,
    ctx: &KdContext,
    params: &KdTreeParams,
) -> i32 {
    let lo = ctx.shift;
    if nodes[node_index].is_terminal {
        let mut prev = params.tolerance_a;
        for i in 0..3 {
            if !nodes[node_index].extra_flags[0] {
                nodes[node_index].state[i] = 1;
            }
            let q = params.axis_caps[i];
            let d = nodes[node_index].extents[i].max - nodes[node_index].extents[i].min;
            if d < q && q < prev {
                let cp = super::float_to_int_round(params.scale * q);
                let p_obj = 1 << lo;
                if (cp << 7) >= p_obj {
                    prev = q;
                } else if !nodes[node_index].extra_flags[0] {
                    nodes[node_index].state[i] = 2;
                }
            }
        }
        let mut cp =
            super::float_to_int_round(((params.scale as f64) * (0.9f32 as f64) * (prev as f64)) as f32)
                as u32;
        let mut k = 0;
        while cp != 0 {
            cp >>= 1;
            k += 1;
        }
        let v = k + 6;
        return if v > lo { v } else { lo };
    }
    if !nodes[node_index].extra_flags[0]
        && ctx.level < params.depth_limit
        && shift_budget(
            parent_ctx.info.current_bits_resolution,
            ctx.info.max_extents_significant_bits,
        ) > 2
    {
        nodes[node_index].extra_flags[1] = true;
    }
    if nodes[node_index].extra_flags[1] {
        let parent_source = ScaleSource::from_info(&parent_ctx.info);
        let mut child_target = ScaleTarget::from_info(&ctx.info);
        solve_child_scale(&parent_source, &mut child_target);
    }
    let mut r = [-1i32, -1i32];
    let mut t = 0x7fffffff;
    let children = [nodes[node_index].child_min, nodes[node_index].child_max];
    for i in (0..2).rev() {
        if let Some(child) = children[i] {
            let mut child_ctx = KdContext {
                level: ctx.level + 1,
                flag: false,
                shift: ctx.shift,
                info: ctx.info.clone(),
            };
            {
                let mut info = AssemblerNodeInfo::new_child(
                    &ctx.info,
                    &nodes[child],
                    &CodeInfo {
                        offset: [
                            params.origin[0],
                            params.origin[1],
                            params.origin[2],
                            params.scale,
                        ],
                    },
                );
                info.level = ctx.level + 1;
                child_ctx.info = info;
            }
            r[i] = pre_calc_scale(nodes, child, ctx, &child_ctx, params);
            if t >= child_ctx.shift {
                t = child_ctx.shift;
            }
        }
    }
    let mut min_level = if lo + 2 < t + 2 { lo + 2 } else { t + 2 };
    for i in 0..2 {
        if let Some(child) = children[i] {
            let v = r[i];
            if nodes[node_index].extra_flags[0] {
                if !nodes[child].extra_flags[0] && v < min_level {
                    nodes[child].extra_flags[1] = true;
                }
            } else if v < lo {
                nodes[child].extra_flags[1] = true;
            }
            if !nodes[child].extra_flags[1] && min_level >= v {
                min_level = v;
            }
        }
    }
    min_level
}

#[cfg(test)]
mod tests {
    use super::{AssemblerNodeInfo, DefaultAssembler, ReverseCodeStream};
    use super::super::{CodeInfo, Extent, MoppNode};

    /// An assembler whose offset/scale values are the given four.
    fn assembler_with_offset(offset: [f32; 4]) -> DefaultAssembler {
        let mut assembler = DefaultAssembler::default();
        assembler.code_info = CodeInfo { offset };
        assembler
    }

    /// A two-node arena: node 0 carries the split direction and corner
    /// distances, node 1 is the region node carrying the shift and
    /// bases the edge quantization reads.
    fn edge_nodes(
        direction: [f32; 3],
        min_distance: f32,
        max_distance: f32,
        shift: i32,
        bases: [i32; 3],
    ) -> Vec<MoppNode> {
        vec![
            MoppNode {
                split_direction: direction,
                min_corner_distance: min_distance,
                max_corner_distance: max_distance,
                ..Default::default()
            },
            MoppNode {
                bits_shift: shift,
                range_bases: bases,
                ..Default::default()
            },
        ]
    }

    fn run_edge_range(
        assembler: &DefaultAssembler,
        direction: [f32; 3],
        min_distance: f32,
        max_distance: f32,
        shift: i32,
        bases: [i32; 3],
    ) -> (i32, i32) {
        let nodes = edge_nodes(direction, min_distance, max_distance, shift, bases);
        let (mut lo, mut hi) = (0i32, 0i32);
        assembler.edge_range(&nodes, 0, 1, &mut lo, &mut hi);
        (lo, hi)
    }

    #[test]
    fn edge_range_single_axis_along_positive_x() {
        // One nonzero component: (15.5 - 10) * 2 = 11 -> (11 - 4) >> 1
        // = 3; (18.25 - 10) * 2 = 16.5 -> 16 -> ((16 - 4) >> 1) + 1 = 7.
        let assembler = assembler_with_offset([10.0, 20.0, 30.0, 2.0]);
        let (lo, hi) = run_edge_range(&assembler, [1.0, 0.0, 0.0], 15.5, 18.25, 1, [4, 0, 0]);
        assert_eq!((lo, hi), (3, 7));
    }

    #[test]
    fn edge_range_single_axis_along_negative_y() {
        // The axis is the nonzero component's index (1), and its sign
        // does not change the single-axis quantization: (25 - 20) * 2
        // = 10 -> (10 - 2) >> 2 = 2; (29 - 20) * 2 = 18 -> ((18 - 2)
        // >> 2) + 1 = 5.
        let assembler = assembler_with_offset([10.0, 20.0, 30.0, 2.0]);
        let (lo, hi) = run_edge_range(&assembler, [0.0, -1.0, 0.0], 25.0, 29.0, 2, [0, 2, 0]);
        assert_eq!((lo, hi), (2, 5));
    }

    #[test]
    fn edge_range_two_component_projection() {
        // Two nonzero components, zero origin and bases: the
        // projection is 0, so the distances 10 and 20 are stretched
        // by sqrt(2) and halved: 7.07 -> 7 and 14.14 -> 14, + 1 = 15.
        let assembler = assembler_with_offset([0.0, 0.0, 0.0, 1.0]);
        let (lo, hi) = run_edge_range(&assembler, [1.0, 1.0, 0.0], 10.0, 20.0, 0, [0, 0, 0]);
        assert_eq!((lo, hi), (7, 15));
    }

    #[test]
    fn edge_range_negative_component_raises_by_255() {
        // One negative component raises both projected values by 255
        // before the norm: (14.14 + 255) / 2 = 134.57 -> 134 and
        // (28.28 + 255) / 2 = 141.64 -> 141, + 1 = 142.
        let assembler = assembler_with_offset([0.0, 0.0, 0.0, 1.0]);
        let (lo, hi) = run_edge_range(&assembler, [-1.0, 1.0, 0.0], 10.0, 20.0, 0, [0, 0, 0]);
        assert_eq!((lo, hi), (134, 142));
    }

    #[test]
    fn edge_range_projection_against_translated_origin() {
        // Bases [8, 16, 24] with inverse scale 0.5 translate the
        // origin to [5, 10, 15]; the projection of [1, 1, 0] is 15.
        // Cell size 2: (25 - 15) * 2 / 2 = 10 and (45 - 15) * 2 / 2 =
        // 30, stretched by sqrt(2) and halved: 7.07 -> 7 and
        // 21.21 -> 21, + 1 = 22.
        let assembler = assembler_with_offset([1.0, 2.0, 3.0, 2.0]);
        let (lo, hi) = run_edge_range(&assembler, [1.0, 1.0, 0.0], 25.0, 45.0, 1, [8, 16, 24]);
        assert_eq!((lo, hi), (7, 22));
    }

    /// An internal node (index 0) with two children (indices 1 and 2)
    /// whose code offsets are the given pair, plus the region fields
    /// the edge quantization reads on the internal node itself.
    fn branch_nodes(
        min_distance: f32,
        max_distance: f32,
        shift: i32,
        bases: [i32; 3],
        child_offsets: (i32, i32),
    ) -> Vec<MoppNode> {
        vec![
            MoppNode {
                split_direction: [1.0, 0.0, 0.0],
                min_corner_distance: min_distance,
                max_corner_distance: max_distance,
                bits_shift: shift,
                range_bases: bases,
                child_min: Some(1),
                child_max: Some(2),
                ..Default::default()
            },
            MoppNode {
                code_offset: child_offsets.0,
                ..Default::default()
            },
            MoppNode {
                code_offset: child_offsets.1,
                ..Default::default()
            },
        ]
    }

    #[test]
    fn branch_compact_form_carries_quantized_edge_pair() {
        // Edge pair (3, 7) as in the single-axis test; child offsets
        // -5 and -3 make the compact form's spans 5 and 3. Emission
        // order is [3, 0, 5, 0, 3, 7, 0x23]; the written region is in
        // memory order (reversed).
        let mut assembler = assembler_with_offset([10.0, 20.0, 30.0, 2.0]);
        let mut nodes = branch_nodes(15.5, 18.25, 1, [4, 0, 0], (-5, -3));
        let written = assembler.assemble_internal_node(&mut nodes, 0, 1, 0, None);
        assert_eq!(written, 7);
        assert_eq!(
            assembler.code.written_region(),
            &[0x23, 7, 3, 0, 5, 0, 3]
        );
    }

    #[test]
    fn branch_single_step_form_when_edge_span_is_one() {
        // Distances 13.75 and 13.75 quantize to the pair (3, 4): a
        // span of exactly one selects the single-step form, emitting
        // the delta 0, the low edge value and the direction opcode
        // 0x20 (memory order reversed).
        let mut assembler = assembler_with_offset([10.0, 20.0, 30.0, 2.0]);
        let mut nodes = branch_nodes(13.75, 13.75, 0, [4, 0, 0], (0, 0));
        let written = assembler.assemble_internal_node(&mut nodes, 0, 1, 0, None);
        assert_eq!(written, 3);
        assert_eq!(assembler.code.written_region(), &[0x20, 3, 0]);
    }

    /// A three-node tree for the packet wiring tests: an internal
    /// node (index 0) of the given kind with two terminal children
    /// whose extents span 20 units per axis, plus the parent/current
    /// infos the scale solve reads (parent resolution 4, child
    /// extents [[32, 100], [48, 100], [16, 100]] with 8 significant
    /// bits, which solves to count 4 and quantized [2, 3, 1] when the
    /// solve runs).
    fn packet_tree(node_kind: u8) -> (Vec<MoppNode>, AssemblerNodeInfo, AssemblerNodeInfo) {
        let extent = Extent {
            min: 0.0,
            max: 20.0,
        };
        let nodes = vec![
            MoppNode {
                split_direction: [1.0, 0.0, 0.0],
                node_kind,
                child_min: Some(1),
                child_max: Some(2),
                ..Default::default()
            },
            MoppNode {
                is_terminal: true,
                extents: [extent, extent, extent],
                ..Default::default()
            },
            MoppNode {
                is_terminal: true,
                extents: [extent, extent, extent],
                ..Default::default()
            },
        ];
        let parent_info = AssemblerNodeInfo {
            current_bits_resolution: 4,
            ..Default::default()
        };
        let current_info = AssemblerNodeInfo {
            max_extents_significant_bits: 8,
            extents: [[32, 100], [48, 100], [16, 100]],
            ..Default::default()
        };
        (nodes, parent_info, current_info)
    }

    #[test]
    fn packet_bytes_follow_branch_when_child_scale_solves() {
        // Kind 1: the pre-step solve succeeds (count 4, quantized
        // [2, 3, 1]), so after the two terminal bytes (0x30 each) and
        // the compact branch form for the edge pair (0, 1), the packet
        // bytes are emitted in the order 1, 3, 2, 4 — first in memory
        // order.
        let mut assembler = assembler_with_offset([0.0, 0.0, 0.0, 1.0]);
        let (mut nodes, parent_info, mut current_info) = packet_tree(1);
        let written = assembler.assemble_sub_node(&mut nodes, 0, &parent_info, &mut current_info);
        assert_eq!(written, 13);
        assert_eq!(
            assembler.code.written_region(),
            &[4, 2, 3, 1, 0x23, 1, 0, 0, 2, 0, 2, 0x30, 0x30]
        );
    }

    #[test]
    fn packet_bytes_absent_when_child_scale_not_solved() {
        // Kind 0: the pre-step never solves, so the internal node is
        // assembled with no packet — only the terminal bytes and the
        // branch form remain.
        let mut assembler = assembler_with_offset([0.0, 0.0, 0.0, 1.0]);
        let (mut nodes, parent_info, mut current_info) = packet_tree(0);
        let written = assembler.assemble_sub_node(&mut nodes, 0, &parent_info, &mut current_info);
        assert_eq!(written, 9);
        assert_eq!(
            assembler.code.written_region(),
            &[0x23, 1, 0, 0, 2, 0, 2, 0x30, 0x30]
        );
    }

    /// Writes one size value into a fresh stream and returns the
    /// written region in memory order. The stream is filled backwards,
    /// so the opcode byte (written last) appears first in the region.
    fn size_bytes(value: u32) -> Vec<u8> {
        let mut stream = ReverseCodeStream::new(0);
        stream.write_size_value(value);
        stream.written_region().to_vec()
    }

    #[test]
    fn size_value_byte_tier_below_0x100() {
        // Byte form: the value byte, then opcode 9.
        assert_eq!(size_bytes(0), vec![9, 0]);
        assert_eq!(size_bytes(0x40), vec![9, 0x40]);
        assert_eq!(size_bytes(0xff), vec![9, 0xff]);
    }

    #[test]
    fn size_value_short_tier_from_0x100_to_0xffff() {
        // Short form: value low byte, value high byte, then opcode 0xa.
        assert_eq!(size_bytes(0x100), vec![0xa, 0x01, 0x00]);
        assert_eq!(size_bytes(0x1234), vec![0xa, 0x12, 0x34]);
        assert_eq!(size_bytes(0xffff), vec![0xa, 0xff, 0xff]);
    }

    #[test]
    fn size_value_int_tier_from_0x10000() {
        // Int form: the value's four bytes low to high, then opcode 0xb.
        assert_eq!(size_bytes(0x10000), vec![0xb, 0x00, 0x01, 0x00, 0x00]);
        assert_eq!(size_bytes(0x12345678), vec![0xb, 0x12, 0x34, 0x56, 0x78]);
        assert_eq!(size_bytes(0xffffffff), vec![0xb, 0xff, 0xff, 0xff, 0xff]);
    }
}
