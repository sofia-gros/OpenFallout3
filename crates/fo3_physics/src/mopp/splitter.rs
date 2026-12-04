//! The default MOPP splitter: partitions primitives into a
//! bounding-volume tree that the assembler then turns into code.
//!
//! The splitter repeatedly picks candidate splitting planes, orders
//! the axes by how much each would shrink the bounds, evaluates the
//! planes against a cost model, and recurses on the two halves.

use super::{Extent, IntRange};

/// Midpoint factor used by the response curves: `(upper + lower)`
/// is scaled by this to get the center of a range.
///
/// Resolved from the original binary's read-only data: the f64
/// value at 0x00db7de8 is exactly 0.5.
pub const RESPONSE_MIDPOINT_FACTOR: f64 = 0.5;
/// Polynomial coefficient of the squared term in the response curves.
///
/// Resolved from the original binary's read-only data: the f64
/// value at 0x00e88640 (the f32 value 2.9 promoted to f64).
pub const RESPONSE_COEFF_SQUARE: f64 = 2.9000000953674316;
/// Polynomial coefficient of the fourth-power term in the response
/// curves.
///
/// Resolved from the original binary's read-only data: the f64
/// value at 0x00dc8050 is exactly 3.0.
pub const RESPONSE_COEFF_FOURTH: f64 = 3.0;
/// Polynomial coefficient of the eighth-power term in the response
/// curves.
///
/// Resolved from the original binary's read-only data: the f64
/// value at 0x00e05668 is exactly 1500.0.
pub const RESPONSE_COEFF_EIGHTH: f64 = 1500.0;
/// Fallback factor used when a response denominator is not positive.
///
/// Resolved from the original binary's read-only data: the f32
/// value at 0x00e88648 has bits 0x7dccccbf (3.402820170493728e+37),
/// which is not the largest finite f32.
pub const RESPONSE_FALLBACK_FACTOR: f32 = f32::from_bits(0x7dcc_ccbf);
/// Difference adjustment subtracted before scaling in the
/// count-based score.
///
/// Resolved from the original binary's read-only data: the f64
/// value at 0x00dbe5e0 is exactly 0.75 and the f64 value at
/// 0x00dd27a0 is exactly 6.0.
pub const SCORE_DIFFERENCE_OFFSET: f64 = 0.75;
pub const SCORE_DIFFERENCE_SCALE: f64 = 6.0;

/// One sortable element: the record the quicksort and the partition
/// walks order by `key`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SortElement {
    pub field00: i32,
    pub field04: i32,
    pub key: f32,
    pub field0c: i32,
    pub field10: i32,
}

/// Sorts `elements[low..=high]` in place by key with a Hoare-style
/// quicksort around the middle element: it recurses on the left part
/// and loops on the right part.
pub fn quick_sort_elements(elements: &mut [SortElement], mut low: i32, mut high: i32) {
    'restart: loop {
        let mut i = low;
        let mut j = high;
        let pivot = elements[((low + high) >> 1) as usize];
        loop {
            while elements[i as usize].key < pivot.key {
                i += 1;
            }
            while pivot.key < elements[j as usize].key {
                j -= 1;
            }
            if i <= j {
                if j != i {
                    elements.swap(i as usize, j as usize);
                }
                j -= 1;
                i += 1;
            }
            if i > j {
                break;
            }
        }
        if low < j {
            quick_sort_elements(elements, low, j);
        }
        if i < high {
            low = i;
            continue 'restart;
        }
        break;
    }
}

/// Sorts all elements when there is more than one.
pub fn sort_elements(elements: &mut [SortElement]) {
    if elements.len() > 1 {
        let high = elements.len() as i32 - 1;
        quick_sort_elements(elements, 0, high);
    }
}

/// A pooled tree node with integer key ranges per axis, as allocated
/// by the range-matching node pool.
#[derive(Clone, Debug, Default)]
pub struct PoolNode {
    pub next: Option<usize>,
    pub slot_enabled: bool,
    pub keys: [IntRange; 3],
    pub field24: i32,
    pub field28: i32,
    pub field2c: i32,
    pub field30: i32,
    pub field34: i32,
    pub flags: [bool; 6],
    pub field40: i32,
    pub field44: i32,
    pub field48: i32,
    pub field4c: i32,
    pub field50: i32,
    pub field54: i32,
    pub field58: i32,
    pub field5c: i32,
    /// Owner id stored in the node's link field by the pool.
    pub owner: i32,
    /// The source range minimum this node was allocated from.
    pub range_minimum: i32,
    /// Per-result bounds accumulated by the range match.
    pub match_bounds: [u32; 4],
}

/// The per-axis data the pool's handler registers ranges against.
#[derive(Clone, Copy, Debug, Default)]
pub struct AxisData {
    pub fields: [i32; 8],
}

/// Registers a range on one axis and reports the quantized key range.
pub trait AxisRangeHandler {
    fn add_range(
        &mut self,
        axis: &mut AxisData,
        axis_index: i32,
        min: i32,
        max: i32,
        key_min: &mut i32,
        key_max: &mut i32,
    );

    /// Produces the output values for one element, returning how many
    /// were written into `out`.
    fn add_range_values(&mut self, elem: &RangeElement, out: &mut [u32]) -> i32;
}

/// A free-list pool of `PoolNode`s plus the axis handler and axis data
/// used when allocating.
pub struct NodePool {
    pub free_list: Option<usize>,
    pub num_free: i32,
    pub handler: Box<dyn AxisRangeHandler>,
    pub axes: [AxisData; 3],
}

impl NodePool {
    /// Pops a node from the free list, resets its flags and sentinel
    /// fields, links it to the owner, records the range minimum,
    /// accumulates the element range into the node (the same
    /// accumulation `match_range_to_node` performs), and registers
    /// the range on all three axes.
    pub fn allocate_node(
        &mut self,
        nodes: &mut [PoolNode],
        owner: i32,
        range: &IntRange,
        elements: &ElementRange,
    ) -> usize {
        let node_index = self.free_list.expect("node pool exhausted");
        let next = nodes[node_index].next;
        self.free_list = next;
        self.num_free -= 1;
        {
            let node = &mut nodes[node_index];
            node.flags = [false; 6];
            node.field40 = -1;
            node.field5c = -1;
            node.slot_enabled = true;
            node.owner = owner;
            node.range_minimum = range.lo;
        }
        self.match_range_to_node(nodes, elements, node_index);
        for i in 0..3 {
            let (mut key_min, mut key_max) = (0, 0);
            let mut axis = self.axes[i];
            self.handler
                .add_range(&mut axis, i as i32, range.lo, range.hi, &mut key_min, &mut key_max);
            self.axes[i] = axis;
            nodes[node_index].keys[i] = IntRange {
                lo: key_min,
                hi: key_max,
            };
        }
        node_index
    }

    /// Matches a range of elements to a node: for every element in the
    /// range, the handler produces output values, and the node
    /// accumulates the element minimum/maximum, the largest result
    /// count, and the per-result bounds.
    pub fn match_range_to_node(
        &mut self,
        nodes: &mut [PoolNode],
        range: &ElementRange,
        node_index: usize,
    ) {
        let mut minimum = range.data[0].value;
        let mut maximum = range.data[0].value;
        let mut max_results = 0;
        let mut bounds = [0u32; 4];
        bounds[0] = !0u32;
        bounds[1] = 0;
        for elem in range.data.iter() {
            let value = elem.value;
            if value > maximum {
                maximum = value;
            }
            if value < minimum {
                minimum = value;
            }
            let mut output = [0u32; 16];
            let count = self.handler.add_range_values(elem, &mut output);
            if count > max_results {
                max_results = count;
            }
            for i in 0..count as usize {
                let result = output[i];
                if result < bounds[i] {
                    bounds[i] = result;
                }
                if result > bounds[i + 1] {
                    bounds[i + 1] = result;
                }
            }
        }
        let node = &mut nodes[node_index];
        node.field24 = range.data.len() as i32;
        node.field28 = minimum as i32;
        node.field2c = maximum as i32;
        node.field30 = max_results;
        node.match_bounds = bounds;
    }
}

/// One element of a range being matched to a node.
#[derive(Clone, Copy, Debug, Default)]
pub struct RangeElement {
    pub value: u32,
    pub fields: [i32; 4],
}

/// A range of elements with a count.
pub struct ElementRange<'a> {
    pub data: &'a [RangeElement],
}

/// A node in the second pool family: carries distances and counts in
/// addition to the shared flag block.
#[derive(Clone, Debug, Default)]
pub struct DistanceNode {
    pub next: Option<usize>,
    pub slot_enabled: bool,
    pub fields: [i32; 12],
    pub flags: [bool; 6],
    pub index40: i32,
    pub field44: i32,
    pub field48: i32,
    pub field4c: i32,
    pub field50: i32,
    pub field54: i32,
    pub field58: i32,
    pub index5c: i32,
    pub field60: i32,
    pub max_distance: f32,
    pub field68: i32,
    pub min_distance: f32,
    pub count70: i32,
    pub count74: i32,
}

/// A free-list pool of `DistanceNode`s.
#[derive(Default)]
pub struct DistanceNodePool {
    pub free_list: Option<usize>,
    pub num_free: i32,
}

impl DistanceNodePool {
    /// Pops a node and resets it: flags cleared, indices set to -1,
    /// slot disabled, minimum distance 1000000.0, maximum distance
    /// 10000000000.0, counts zeroed.
    pub fn pop_node(&mut self, nodes: &mut [DistanceNode]) -> usize {
        let node_index = self.free_list.expect("node pool exhausted");
        self.free_list = nodes[node_index].next;
        self.num_free -= 1;
        let node = &mut nodes[node_index];
        node.flags = [false; 6];
        node.index40 = -1;
        node.index5c = -1;
        node.slot_enabled = false;
        node.min_distance = 1000000.0;
        node.count70 = 0;
        node.max_distance = 10000000000.0;
        node.count74 = 0;
        node_index
    }
}

/// A visitor that links nodes into one of two singly-linked lists,
/// chosen by each node's terminal flag, counting both lists.
#[derive(Default)]
pub struct NodeListVisitor {
    pub internal_head: Option<usize>,
    pub internal_count: i32,
    pub terminal_head: Option<usize>,
    pub terminal_count: i32,
}

/// A node as seen by the list visitor: a link and a terminal flag.
#[derive(Clone, Debug, Default)]
pub struct ListNode {
    pub next: Option<usize>,
    pub is_terminal: bool,
}

impl NodeListVisitor {
    /// Links `node` at the head of the terminal list when its flag is
    /// set, otherwise at the head of the internal list, incrementing
    /// the matching count.
    pub fn visit_node(&mut self, nodes: &mut [ListNode], node: Option<usize>) {
        if let Some(node_index) = node {
            if nodes[node_index].is_terminal {
                nodes[node_index].next = self.terminal_head;
                self.terminal_count += 1;
                self.terminal_head = Some(node_index);
            } else {
                nodes[node_index].next = self.internal_head;
                self.internal_count += 1;
                self.internal_head = Some(node_index);
            }
        }
    }
}

/// A two-field size record whose total is the sum of the fields at
/// 0x14 and 0x1c.
#[derive(Clone, Copy, Debug, Default)]
pub struct SizeRecord {
    pub field14: i32,
    pub field1c: i32,
}

impl SizeRecord {
    pub fn total(&self) -> i32 {
        self.field1c + self.field14
    }
}

/// The header of a reference-counted builder object: constructing it
/// sets the reference count to 1 and clears the counters; the scalar
/// teardown restores the base type tag and optionally frees.
#[derive(Clone, Debug, Default)]
pub struct BuilderObjectHeader {
    pub type_tag: u32,
    pub mem_size_and_flags: u16,
    pub reference_count: u16,
    pub field08: i32,
    pub field0c: i32,
    pub field10: i32,
    pub field14: i32,
    pub field18: i32,
    pub field1c: i32,
}

impl BuilderObjectHeader {
    pub fn new(type_tag: u32) -> Self {
        BuilderObjectHeader {
            type_tag,
            mem_size_and_flags: 0,
            reference_count: 1,
            field08: 0,
            field0c: 0,
            field10: 0,
            field14: 0,
            field18: 0,
            field1c: 0,
        }
    }

    /// Restores the base type tag (the first step of teardown).
    pub fn set_base_tag(&mut self, base_tag: u32) {
        self.type_tag = base_tag;
    }

    /// Full scalar teardown: restores the base tag and, when the
    /// delete flag (bit 0) is set, records the block as freed.
    pub fn destroy(&mut self, base_tag: u32, flags: i32, freed: &mut Vec<u32>) {
        self.set_base_tag(base_tag);
        if flags & 1 != 0 {
            freed.push(self.mem_size_and_flags as u32);
        }
    }
}

/// Orders the three axes by a node's extent lengths: the longest axis
/// first (its length discounted by a factor of 0.66 when the node's
/// direction matches that axis's direction), then the other two by
/// the same weight formula the original uses. A missing node yields
/// the identity order and zero weights.
pub fn order_axes_by_extent(
    node: Option<&ExtentNode>,
    axis_direction_ids: [usize; 3],
    axes: &mut [i32; 3],
    weights: &mut [f32; 3],
) {
    if let Some(node) = node {
        let mut best = 0.0f32;
        let mut length = [0.0f32; 3];
        let mut index = 0;
        length[0] = node.extents[0].max - node.extents[0].min;
        if node.direction_id == axis_direction_ids[0] {
            length[0] *= 0.6600000262260437;
        }
        if length[0] > best {
            best = length[0];
            index = 0;
        }
        length[1] = node.extents[1].max - node.extents[1].min;
        if node.direction_id == axis_direction_ids[1] {
            length[1] *= 0.6600000262260437;
        }
        if length[1] > best {
            best = length[1];
            index = 1;
        }
        length[2] = node.extents[2].max - node.extents[2].min;
        if node.direction_id == axis_direction_ids[2] {
            length[2] *= 0.6600000262260437;
        }
        if length[2] > best {
            best = length[2];
            index = 2;
        }
        let j = (index + 1) % 3;
        let k = (index + 2) % 3;
        axes[0] = index;
        weights[0] = 0.0;
        if length[j as usize] < length[k as usize] {
            axes[1] = k;
            let mut v = best - length[k as usize];
            v /= best;
            v = v * v * v * 16.0;
            weights[1] = v * 0.05000000074505806;
            axes[2] = j;
            let mut v = best - length[j as usize];
            v /= best;
            v = v * v * v * 16.0;
            weights[2] = v * 0.05000000074505806;
        } else {
            axes[1] = j;
            let mut v = best - length[j as usize];
            v /= best;
            v = v * v * v * 16.0;
            weights[1] = v * 0.05000000074505806;
            axes[2] = k;
            let mut v = best - length[k as usize];
            v /= best;
            v = v * v * v * 16.0;
            weights[2] = v * 0.05000000074505806;
        }
    } else {
        axes[0] = 0;
        axes[1] = 1;
        axes[2] = 2;
        weights[0] = 0.0;
        weights[1] = 0.0;
        weights[2] = 0.0;
    }
}

/// A node as seen by the axis-ordering computation: three extents and
/// the direction the node was split by.
#[derive(Clone, Copy, Debug, Default)]
pub struct ExtentNode {
    pub extents: [Extent; 3],
    pub direction_id: usize,
}

/// The range input of the response curves.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResponseRange {
    pub begin: i32,
    pub end: i32,
    pub lower: f32,
    pub upper: f32,
    pub default_factor: f32,
    pub value: f32,
}

/// The response curve parameters: a magnitude and a maximum.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResponseCurve {
    pub magnitude: f32,
    pub maximum: f32,
}

impl ResponseCurve {
    /// Computes the response for a range: the displacement of the
    /// value from the range center, scaled by a factor derived from
    /// the range width (or the default factor for a degenerate
    /// range), clamped below at zero, and shaped by the
    /// square/fourth/eighth polynomial times the magnitude.
    pub fn compute_response(&self, range: &ResponseRange) -> f32 {
        let displacement =
            range.value - ((range.upper + range.lower) as f64 * RESPONSE_MIDPOINT_FACTOR) as f32;
        let factor;
        if range.begin < range.end {
            let difference = range.upper - range.lower;
            let limit = self.maximum;
            let denominator =
                difference as f64 + (if limit < difference { limit } else { difference }) as f64;
            if denominator > 0.0 {
                factor = (1.0 / denominator) as f32;
            } else {
                factor = RESPONSE_FALLBACK_FACTOR;
            }
        } else {
            factor = range.default_factor;
        }
        let amount = factor * displacement;
        if amount < 0.0 {
            return 0.0;
        }
        let squared = amount * amount;
        let fourth = squared * squared;
        let eighth = fourth * fourth;
        let mut response = (squared as f64 * RESPONSE_COEFF_SQUARE
            + fourth as f64 * RESPONSE_COEFF_FOURTH
            + eighth as f64 * RESPONSE_COEFF_EIGHTH) as f32;
        response *= self.magnitude;
        response
    }
}

/// The parameter block of the second response curve form.
#[derive(Clone, Copy, Debug, Default)]
pub struct CurveParams {
    pub first: i32,
    pub last: i32,
    pub lower: f32,
    pub upper: f32,
    pub default_scale: f32,
    pub displacement: f32,
}

/// The second response curve: returns 0 when the scaled phase is
/// positive, otherwise the even polynomial in the scaled phase times
/// the coefficient.
#[derive(Clone, Copy, Debug, Default)]
pub struct PhaseCurve {
    pub coefficient: f32,
    pub threshold: f32,
}

impl PhaseCurve {
    pub fn response(&self, params: &CurveParams) -> f32 {
        let phase =
            params.displacement - ((params.upper + params.lower) as f64 * RESPONSE_MIDPOINT_FACTOR) as f32;
        let scale;
        if params.first < params.last {
            let width = params.upper - params.lower;
            let bound = self.threshold;
            let selected = if bound < width { bound } else { width };
            if width + selected > 0.0 {
                scale = 1.0 / (width + selected);
            } else {
                scale = RESPONSE_FALLBACK_FACTOR;
            }
        } else {
            scale = params.default_scale;
        }
        let x = scale * phase;
        if x > 0.0 {
            return 0.0;
        }
        let x2 = x * x;
        let x4 = x2 * x2;
        let x8 = x4 * x4;
        let poly = (x2 as f64 * RESPONSE_COEFF_SQUARE
            + x4 as f64 * RESPONSE_COEFF_FOURTH)
            + x8 as f64 * RESPONSE_COEFF_EIGHTH;
        (poly as f32) * self.coefficient
    }
}

/// The count-based score: scales the absolute parameter difference
/// by a factor, optionally adjusts it, raises it to the fourth power
/// and scales by the owner's weight.
#[derive(Clone, Copy, Debug, Default)]
pub struct DifferenceScorer {
    pub weight: f32,
}

/// The parameters of the count-based score.
#[derive(Clone, Copy, Debug, Default)]
pub struct DifferenceParams {
    pub first: i32,
    pub second: i32,
    pub scale: f32,
    pub value_a: i32,
    pub value_b: i32,
}

impl DifferenceScorer {
    pub fn score(&self, params: &DifferenceParams) -> f32 {
        let difference = params.value_a - params.value_b;
        let absolute = (difference as f64).abs();
        let mut value = (absolute as f32) * params.scale;
        if params.first < params.second {
            value = ((value as f64) - SCORE_DIFFERENCE_OFFSET) as f32;
            value = ((value as f64) * SCORE_DIFFERENCE_SCALE) as f32;
            if value < 0.0 {
                return 0.0;
            }
        } else {
            value = value * value;
        }
        value = value * value * value * value;
        value * self.weight
    }
}

/// One item being split (a primitive reference): its id, a
/// secondary id, its extent along the split axis, and its original
/// id, in the item layout the splitter's walks share.
#[derive(Clone, Copy, Debug, Default)]
pub struct SplitItem {
    pub id: i32,
    pub secondary_id: i32,
    pub extent: super::Extent,
    pub original_id: i32,
}

/// A list of items with a count and a read cursor.
#[derive(Clone, Debug, Default)]
pub struct SplitList {
    pub items: Vec<SplitItem>,
    pub cursor: i32,
}

impl SplitList {
    pub fn count(&self) -> i32 {
        self.items.len() as i32
    }
}

/// A candidate splitting plane: a position plus the axis endpoint
/// index it classifies against.
#[derive(Clone, Copy, Debug, Default)]
pub struct SplitPlane {
    pub fields: [i32; 4],
    pub position: f32,
    pub axis_endpoints: i32,
    pub field18: i32,
    pub field1c: i32,
}

/// A node of the split tree.
#[derive(Clone, Debug, Default)]
pub struct SplitNode {
    pub parent: Option<usize>,
    pub field04: i32,
    pub field08: i32,
    pub range: [super::Extent; 3],
    pub fields24: [i32; 10],
    /// The plane chosen for this node (arena index into the builder's
    /// plane array).
    pub split_plane: Option<usize>,
    pub field64: i32,
    pub field68: i32,
    pub split_offset: f32,
    pub child_min: Option<usize>,
    pub child_max: Option<usize>,
    pub item_count: i32,
}

/// Splitter settings.
#[derive(Clone, Copy, Debug, Default)]
pub struct SplitSettings {
    pub fields: [i32; 5],
    pub progress: bool,
}

/// Progress reporting for the split build.
pub trait SplitMonitor {
    fn step(&mut self, root: Option<usize>, flags: i32);
}

/// Classifies items against a plane, or skips a plane while still
/// reporting the item range along its axis.
pub trait SplitClassifier {
    fn classify(
        &mut self,
        plane: &SplitPlane,
        axis: i32,
        items: &[SplitItem],
        min_out: &mut f32,
        max_out: &mut f32,
    );
    fn skip(
        &mut self,
        plane: &SplitPlane,
        axis: i32,
        items: &[SplitItem],
        min_out: &mut f32,
        max_out: &mut f32,
    );

    /// Produces the output values for one item during the range
    /// accumulation, returning how many were written into `out`.
    /// The original's classifier supplies this through its vtable;
    /// the default produces no values.
    fn add_range_values(&mut self, item: &SplitItem, out: &mut [u32]) -> i32 {
        let _ = item;
        let _ = out;
        0
    }
}

/// Plane sink used by the list partition: the planes the partition
/// step emits for straddling elements are not retained by the list
/// builder, so they are discarded here.
struct DiscardingPlaneSink;

impl PlaneSink for DiscardingPlaneSink {
    fn emit_plane(
        &mut self,
        _entry: &QuadElement,
        _vector: &[f32; 4],
        _f: f32,
        _context: i32,
        _other: &QuadElement,
    ) {
    }
}

/// Axis partition handler used by the list partition's rebalance:
/// reports no partition outputs and leaves the elements in place;
/// the rebalance's own sort and exchange steps run as usual.
struct InertAxisPartitionHandler;

impl QuadPartitionHandler for InertAxisPartitionHandler {
    fn partition(
        &mut self,
        _axis: i32,
        _elements: &mut [QuadElement],
        _count: i32,
        out1: &mut i32,
        out2: &mut i32,
    ) {
        *out1 = 0;
        *out2 = 0;
    }
}

/// The default splitter: builds a split tree from item lists.
pub struct SplitBuilder {
    pub settings: SplitSettings,
    pub monitor: Option<Box<dyn SplitMonitor>>,
    pub classifier: Box<dyn SplitClassifier>,
    pub tree_root: Option<usize>,
    pub planes: Vec<SplitPlane>,
    /// Number of candidate planes considered beyond the three axes.
    pub num_plane_candidates: i32,
    pub progress_counter_a: i32,
    pub progress_counter_b: i32,
    /// Free-list head for split nodes.
    pub free_list: Option<usize>,
    /// The cost-function search the candidate evaluation runs: the
    /// builder owns its candidate list, limits and scorer.
    pub cost_search: SequentialSearch,
}

impl SplitBuilder {
    /// Pops a split node from the free list.
    pub fn pop_node(&mut self, nodes: &mut [SplitNode]) -> usize {
        let node_index = self.free_list.expect("split node pool exhausted");
        self.free_list = nodes[node_index].parent;
        node_index
    }

    /// Allocates a terminal split node for a single-item list.
    pub fn allocate_node(
        &mut self,
        nodes: &mut [SplitNode],
        parent: Option<usize>,
        list: &SplitList,
    ) -> usize {
        let node_index = self.pop_node(nodes);
        nodes[node_index].parent = parent;
        nodes[node_index].item_count = list.count();
        nodes[node_index].child_min = None;
        nodes[node_index].child_max = None;
        node_index
    }

    /// Orders the axes for a parent node (see
    /// `order_axes_by_extent`); the parent is described by its float
    /// ranges and split direction.
    pub fn order_axes(
        &self,
        nodes: &[SplitNode],
        parent: Option<usize>,
        axes: &mut [i32; 3],
        weights: &mut [f32; 3],
    ) {
        let extent_node = parent.map(|index| ExtentNode {
            extents: nodes[index].range,
            direction_id: nodes[index].split_plane.unwrap_or(usize::MAX),
        });
        order_axes_by_extent(extent_node.as_ref(), [0, 1, 2], axes, weights);
    }

    /// Evaluates one candidate plane against the list with the
    /// builder's cost-function search: the search walks the items in
    /// order, scoring the plane against the candidates accumulated
    /// from the classified distribution, and the node keeps the
    /// outcome — the best cost found becomes its split offset, the
    /// sample and candidate values are stored beside it, and the
    /// plane is recorded as the node's picked plane when the search
    /// picked it.
    pub fn evaluate_split(
        &mut self,
        nodes: &mut [SplitNode],
        node_index: usize,
        plane_index: usize,
        list: &SplitList,
        range: &super::Extent,
        depth: i32,
    ) {
        let plane = self.planes[plane_index];
        let object = SeqObjectRef {
            fields: plane.fields,
            value10: plane.position,
        };
        let data: Vec<SeqItem> = list
            .items
            .iter()
            .map(|item| SeqItem {
                id: item.id as u32,
                field04: item.secondary_id,
                sample: item.extent.min,
                candidate_value: item.extent.max,
                field10: f32::from_bits(item.original_id as u32),
            })
            .collect();
        let span = ItemSpan {
            data: &data,
            window: list.cursor,
        };
        let range_pair = [range.min, range.max];
        let mut out = SeqOutRecord {
            fields: [0; 24],
            picked: nodes[node_index].split_plane,
            out64: f32::from_bits(nodes[node_index].field64 as u32),
            out68: f32::from_bits(nodes[node_index].field68 as u32),
            out6c: nodes[node_index].split_offset,
        };
        self.cost_search
            .search(&mut out, plane_index, &object, &span, &range_pair, depth);
        nodes[node_index].split_plane = out.picked;
        nodes[node_index].field64 = out.out64.to_bits() as i32;
        nodes[node_index].field68 = out.out68.to_bits() as i32;
        nodes[node_index].split_offset = out.out6c;
    }

    /// Accumulates the list's element range into the node: iterates
    /// the items, lets the classifier produce each item's output
    /// values, and stores the element count, the minimum and maximum
    /// item values, the largest per-item result count, and the
    /// per-result bounds into the node's accumulation fields.
    pub fn accumulate_list_into_node(
        &mut self,
        nodes: &mut [SplitNode],
        node_index: usize,
        list: &SplitList,
    ) {
        let mut minimum = list.items[0].id as u32;
        let mut maximum = minimum;
        let mut max_results = 0;
        let mut bounds = [0u32; 4];
        bounds[0] = !0u32;
        bounds[1] = 0;
        for item in &list.items {
            let value = item.id as u32;
            if value > maximum {
                maximum = value;
            }
            if value < minimum {
                minimum = value;
            }
            let mut output = [0u32; 16];
            let count = self.classifier.add_range_values(item, &mut output);
            if count > max_results {
                max_results = count;
            }
            for i in 0..count as usize {
                let result = output[i];
                if result < bounds[i] {
                    bounds[i] = result;
                }
                if result > bounds[i + 1] {
                    bounds[i + 1] = result;
                }
            }
        }
        let node = &mut nodes[node_index];
        node.field08 = list.count();
        node.fields24[0] = minimum as i32;
        node.fields24[1] = maximum as i32;
        node.fields24[2] = max_results;
        node.fields24[3] = bounds[0] as i32;
        node.fields24[4] = bounds[1] as i32;
        node.fields24[5] = bounds[2] as i32;
        node.fields24[6] = bounds[3] as i32;
    }

    /// Splits a list into the two child lists at the node's chosen
    /// plane: the items are partitioned in place by quadrant against
    /// the node centre (the two values the evaluation stored on the
    /// node), comparing each item's extent minimum and maximum
    /// against them; the tail is rebalanced, and the two child lists
    /// receive the low run and the high run with their proportional
    /// totals carried in their cursors.
    pub fn split_list(
        &mut self,
        nodes: &[SplitNode],
        node_index: usize,
        list: &SplitList,
        depth: i32,
        left: &mut SplitList,
        right: &mut SplitList,
    ) {
        if list.items.is_empty() {
            left.items.clear();
            right.items.clear();
            return;
        }
        let node = &nodes[node_index];
        let source = QuadSource {
            fields: [0; 24],
            vector: [
                node.split_plane.map(|plane| plane as i32).unwrap_or(0) as f32,
                f32::from_bits(node.field64 as u32),
                f32::from_bits(node.field68 as u32),
                node.split_offset,
            ],
            field64: f32::from_bits(node.child_min.unwrap_or(0) as u32),
            field68: f32::from_bits(node.child_max.unwrap_or(0) as u32),
        };
        let center = QuadCenter {
            fields: [0; 24],
            center_x: f32::from_bits(node.field64 as u32),
            center_y: f32::from_bits(node.field68 as u32),
            axis_extents: node.range,
            excluded_axis: node
                .split_plane
                .map(|plane| self.planes[plane].axis_endpoints)
                .unwrap_or(0),
        };
        let mut elements: Vec<QuadElement> = list
            .items
            .iter()
            .map(|item| QuadElement {
                primitive_id: item.id as u32,
                secondary_id: item.secondary_id as u32,
                extent: item.extent,
                original_id: item.original_id as u32,
            })
            .collect();
        let capacity = elements.len();
        let mut total = list.cursor;
        let mut counter = 0;
        let mut p0 = 0usize;
        let mut mid = capacity;
        let end = capacity;
        let mut p2 = end;
        let mut p3 = end;
        let mut p5 = end;
        let mut cur = 0usize;
        let mut sink = DiscardingPlaneSink;
        let mut handler = InertAxisPartitionHandler;

        while cur < mid {
            let element = elements[cur];
            let mut quadrant = 0;
            if element.extent.min < center.center_x {
                if element.extent.max <= center.center_y {
                    quadrant = 1;
                } else {
                    quadrant = 3;
                }
            } else if element.extent.max > center.center_y {
                quadrant = 2;
            }
            partition_step(
                &mut sink,
                quadrant,
                &source,
                depth,
                &mut total,
                &mut counter,
                &mut cur,
                &mut mid,
                &mut p2,
                &mut p3,
                &mut elements,
            );
        }

        let mut p4 = p3;
        rebalance_ranges(
            &mut handler,
            &center,
            &mut elements,
            &mut p0,
            &mut mid,
            &mut p2,
            &mut p4,
            &mut p3,
            &mut p5,
        );

        let capacity_a = mid - p0;
        // The original's conversion helper truncates toward zero.
        let total_a = (capacity_a as f32 * total as f32 / capacity as f32) as i32;
        let capacity_b = p4 - p2;
        let total_b = total - total_a;
        left.items = elements[p0..p0 + capacity_a]
            .iter()
            .map(|element| SplitItem {
                id: element.primitive_id as i32,
                secondary_id: element.secondary_id as i32,
                extent: element.extent,
                original_id: element.original_id as i32,
            })
            .collect();
        left.cursor = total_a;
        right.items = elements[p2..p2 + capacity_b]
            .iter()
            .map(|element| SplitItem {
                id: element.primitive_id as i32,
                secondary_id: element.secondary_id as i32,
                extent: element.extent,
                original_id: element.original_id as i32,
            })
            .collect();
        right.cursor = total_b;
    }

    /// Builds a split tree node for `list`: a single item becomes a
    /// terminal; otherwise the node evaluates the ordered axis planes
    /// and the remaining candidate planes, splits the list, and
    /// recurses on both halves (maximum side first).
    pub fn build_split_tree(
        &mut self,
        nodes: &mut [SplitNode],
        parent: Option<usize>,
        list: &mut SplitList,
        side: i32,
        depth: i32,
    ) -> usize {
        if list.count() == 1 {
            if self.settings.progress && self.progress_counter_b == 0 {
                let root = self.tree_root;
                if let Some(monitor) = &mut self.monitor {
                    monitor.step(root, 0x800);
                }
            }
            return self.allocate_node(nodes, parent, list);
        }

        if self.settings.progress && self.progress_counter_a == 0 {
            let root = self.tree_root;
            if let Some(monitor) = &mut self.monitor {
                monitor.step(root, 0x800);
            }
        }

        let node_index = self.pop_node(nodes);
        nodes[node_index].item_count = list.count();
        nodes[node_index].parent = parent;
        nodes[node_index].split_offset = f32::MAX;
        if parent.is_none() {
            self.tree_root = Some(node_index);
        } else {
            let parent_index = parent.unwrap();
            if side == 0 {
                nodes[parent_index].child_min = Some(node_index);
            } else {
                nodes[parent_index].child_max = Some(node_index);
            }
            nodes[node_index].range = nodes[parent_index].range;
        }

        let mut last_plane: Option<usize> = None;
        let mut axes = [0i32; 3];
        let mut offsets = [0.0f32; 3];
        self.order_axes(nodes, parent, &mut axes, &mut offsets);

        let mut i = 0;
        while i < 3 {
            let plane_index = axes[i] as usize;
            let plane = self.planes[plane_index];
            let cost = offsets[i] + plane.position;
            if cost > nodes[node_index].split_offset {
                break;
            }
            let mut range = nodes[node_index].range[axes[i] as usize];
            self.classifier.classify(
                &plane,
                axes[i],
                &list.items,
                &mut range.min,
                &mut range.max,
            );
            nodes[node_index].range[axes[i] as usize] = range;
            sort_split_items(&mut list.items);
            last_plane = Some(plane_index);
            self.evaluate_split(nodes, node_index, plane_index, list, &range, depth);
            i += 1;
        }
        while i < 3 {
            let axis = axes[i];
            let plane = self.planes[axis as usize];
            let mut range = nodes[node_index].range[axis as usize];
            self.classifier.skip(
                &plane,
                axis,
                &list.items,
                &mut range.min,
                &mut range.max,
            );
            nodes[node_index].range[axis as usize] = range;
            i += 1;
        }

        let mut j = 3;
        while j < self.num_plane_candidates {
            let plane = self.planes[j as usize];
            if plane.position > nodes[node_index].split_offset {
                break;
            }
            let mut range = super::Extent::default();
            self.classifier.classify(
                &plane,
                j,
                &list.items,
                &mut range.min,
                &mut range.max,
            );
            sort_split_items(&mut list.items);
            last_plane = Some(j as usize);
            self.evaluate_split(nodes, node_index, j as usize, list, &range, depth);
            j += 1;
        }

        self.accumulate_list_into_node(nodes, node_index, list);
        if last_plane != nodes[node_index].split_plane {
            if let Some(plane_index) = nodes[node_index].split_plane {
                let plane = self.planes[plane_index];
                let (mut lo, mut hi) = (0.0f32, 0.0f32);
                self.classifier.classify(
                    &plane,
                    plane.axis_endpoints,
                    &list.items,
                    &mut lo,
                    &mut hi,
                );
            }
        }

        let mut right = SplitList::default();
        let mut left = SplitList::default();
        self.split_list(nodes, node_index, list, depth, &mut left, &mut right);
        let right_child = self.build_split_tree(nodes, Some(node_index), &mut right, 1, depth + 1);
        nodes[node_index].child_max = Some(right_child);
        let left_child = self.build_split_tree(nodes, Some(node_index), &mut left, 0, depth + 1);
        nodes[node_index].child_min = Some(left_child);
        node_index
    }
}

/// Sorts split items by id (the splitter's item ordering).
pub fn sort_split_items(items: &mut [SplitItem]) {
    items.sort_by_key(|item| item.id);
}

/// One element of the quad partition: ids plus its extent along the
/// partition axis.
#[derive(Clone, Copy, Debug, Default)]
pub struct QuadElement {
    pub primitive_id: u32,
    pub secondary_id: u32,
    pub extent: super::Extent,
    pub original_id: u32,
}

/// A range of quad elements: capacity counts the low part, total the
/// whole range.
#[derive(Clone, Debug, Default)]
pub struct QuadRange {
    pub elements: Vec<QuadElement>,
    pub capacity: i32,
    pub num_total: i32,
}

/// The center data the quad partition compares against.
#[derive(Clone, Copy, Debug, Default)]
pub struct QuadCenter {
    pub fields: [i32; 24],
    pub center_x: f32,
    pub center_y: f32,
    /// The axis data the rebalance step reads (extents per axis and
    /// the excluded axis index).
    pub axis_extents: [super::Extent; 3],
    pub excluded_axis: i32,
}

/// The sink the partition step emits planes into.
pub trait PlaneSink {
    fn emit_plane(
        &mut self,
        entry: &QuadElement,
        vector: &[f32; 4],
        f: f32,
        context: i32,
        other: &QuadElement,
    );
}

/// One partition step over quad elements, switched by quadrant:
/// quadrant 1 advances the low cursor; quadrant 2 pulls the high
/// cursors down and swaps the mid element with the high one;
/// quadrant 3 emits both planes for the element through the sink;
/// quadrant 0 rotates three elements through the high end.
pub fn partition_step(
    sink: &mut dyn PlaneSink,
    quadrant: i32,
    source: &QuadSource,
    context: i32,
    total: &mut i32,
    counter: &mut i32,
    cur: &mut usize,
    mid: &mut usize,
    p2: &mut usize,
    p3: &mut usize,
    elements: &mut [QuadElement],
) {
    match quadrant {
        1 => {
            *cur += 1;
        }
        2 => {
            *p2 -= 1;
            *mid -= 1;
            let p = *mid;
            if *cur != *p2 {
                let t = elements[p];
                elements[*p2] = elements[*cur];
                elements[*cur] = t;
            }
        }
        3 => {
            *total -= 1;
            *counter += 1;
            *p2 -= 1;
            let v = source.vector;
            let f = (source.field68 + source.field64) * 0.5;
            let entry = elements[*cur];
            let other = elements[*p2];
            sink.emit_plane(&entry, &v, f, context, &other);
            let neg = [-v[0], -v[1], -v[2], -v[3]];
            let first = elements[*cur];
            sink.emit_plane(&first, &neg, -f, context, &first);
            *cur += 1;
        }
        0 => {
            *p2 -= 1;
            *p3 -= 1;
            *mid -= 1;
            let p = *mid;
            let q = *cur;
            let t1 = elements[q];
            let t2 = elements[p];
            elements[*p2] = elements[*p3];
            elements[*p3] = t1;
            if *cur != *mid {
                elements[*cur] = t2;
            }
        }
        _ => {}
    }
}

/// The source data the partition step reads its plane from.
#[derive(Clone, Copy, Debug, Default)]
pub struct QuadSource {
    pub fields: [i32; 24],
    pub vector: [f32; 4],
    pub field64: f32,
    pub field68: f32,
}

/// Sorts quad elements by extent minimum (the quad ordering).
pub fn sort_quad_elements(elements: &mut [QuadElement]) {
    elements.sort_by(|a, b| a.extent.min.partial_cmp(&b.extent.min).unwrap());
}

/// Sorts `elements[low..=high]` in place by extent minimum with the
/// same Hoare-style quicksort as `quick_sort_elements` (middle
/// element pivot, recurse on the left part, loop on the right part).
pub fn quick_sort_quad_elements(elements: &mut [QuadElement], mut low: i32, mut high: i32) {
    'restart: loop {
        let mut i = low;
        let mut j = high;
        let pivot = elements[((low + high) >> 1) as usize];
        loop {
            while elements[i as usize].extent.min < pivot.extent.min {
                i += 1;
            }
            while pivot.extent.min < elements[j as usize].extent.min {
                j -= 1;
            }
            if i <= j {
                if j != i {
                    elements.swap(i as usize, j as usize);
                }
                j -= 1;
                i += 1;
            }
            if i > j {
                break;
            }
        }
        if low < j {
            quick_sort_quad_elements(elements, low, j);
        }
        if i < high {
            low = i;
            continue 'restart;
        }
        break;
    }
}

/// Rebalances two ranges using a third range as scratch: picks the
/// widest axis of the center (skipping the excluded axis), partitions
/// the scratch range against it, sorts it, then moves elements
/// between the ranges so their sizes stay within a factor of four,
/// favoring the smaller side.
pub fn rebalance_ranges(
    handler: &mut dyn QuadPartitionHandler,
    center: &QuadCenter,
    elements: &mut [QuadElement],
    p0: &mut usize,
    p1: &mut usize,
    p2: &mut usize,
    p3: &mut usize,
    p4: &mut usize,
    p5: &mut usize,
) {
    let n = *p5 - *p4;
    if n == 0 {
        return;
    }
    let mut best = 0.0f32;
    let mut axis = 0;
    let excluded = center.excluded_axis;
    if excluded != 0 {
        let d = center.axis_extents[0].max - center.axis_extents[0].min;
        if d > best {
            best = d;
        }
    }
    if excluded != 1 {
        let d = center.axis_extents[1].max - center.axis_extents[1].min;
        if d > best {
            best = d;
            axis = 1;
        }
    }
    if excluded != 2 {
        let d = center.axis_extents[2].max - center.axis_extents[2].min;
        if d > best {
            axis = 2;
        }
    }
    let _ = best;
    let (mut out1, mut out2) = (0i32, 0i32);
    handler.partition(axis, &mut elements[*p4..*p4 + n], n as i32, &mut out1, &mut out2);
    if n > 1 {
        let high = *p4 + n - 1;
        quick_sort_quad_elements(elements, *p4 as i32, high as i32);
    }
    let mut left_smaller = (*p1 - *p0) < (*p3 - *p2);
    while *p4 < *p5 {
        let mut left = *p1 - *p0;
        let mut right = *p3 - *p2;
        if left_smaller {
            right *= 4;
        } else {
            left *= 4;
        }
        if left < right {
            let last = elements[*p5 - 1];
            elements[*p5 - 1] = elements[*p4];
            let right_head = elements[*p2];
            elements[*p1] = last;
            elements[*p4] = right_head;
            *p1 += 1;
            *p2 += 1;
            *p4 += 1;
            *p3 += 1;
            left_smaller = true;
        } else {
            *p3 += 1;
            *p4 += 1;
            left_smaller = false;
        }
    }
}

/// The same rebalance for `SortElement` ranges (the sort-element
/// form): the side counts come from the range lengths directly, and
/// the initial comparison uses those counts.
pub fn rebalance_sort_ranges(
    handler: &mut dyn SortPartitionHandler,
    center: &QuadCenter,
    elements: &mut [SortElement],
    p0: &mut usize,
    p1: &mut usize,
    p2: &mut usize,
    p3: &mut usize,
    p4: &mut usize,
    p5: &mut usize,
) {
    let n = *p5 - *p4;
    if n == 0 {
        return;
    }
    let mut best = 0.0f32;
    let mut axis = 0;
    let excluded = center.excluded_axis;
    if excluded != 0 {
        let d = center.axis_extents[0].max - center.axis_extents[0].min;
        if d > best {
            best = d;
        }
    }
    if excluded != 1 {
        let d = center.axis_extents[1].max - center.axis_extents[1].min;
        if d > best {
            best = d;
            axis = 1;
        }
    }
    if excluded != 2 {
        let d = center.axis_extents[2].max - center.axis_extents[2].min;
        if d > best {
            axis = 2;
        }
    }
    let _ = best;
    let (mut out1, mut out2) = (0i32, 0i32);
    handler.partition(axis, &mut elements[*p4..*p4 + n], n as i32, &mut out1, &mut out2);
    sort_elements(&mut elements[*p4..*p4 + n]);
    let count_a = *p1 - *p0;
    let count_b = *p3 - *p2;
    let mut flag = count_a < count_b;
    while *p4 < *p5 {
        let count_a = *p1 - *p0;
        let count_b = *p3 - *p2;
        let mut a = count_a;
        let mut b = count_b;
        if flag {
            b *= 4;
        } else {
            a *= 4;
        }
        if a < b {
            let tmp_a = elements[*p5 - 1];
            elements[*p5 - 1] = elements[*p4];
            let tmp_b = elements[*p2];
            elements[*p1] = tmp_a;
            elements[*p4] = tmp_b;
            *p1 += 1;
            *p2 += 1;
            *p4 += 1;
            *p3 += 1;
            flag = true;
        } else {
            *p3 += 1;
            *p4 += 1;
            flag = false;
        }
    }
}

/// Partitions a range against one axis table, reporting two outputs.
pub trait QuadPartitionHandler {
    fn partition(
        &mut self,
        axis: i32,
        elements: &mut [QuadElement],
        count: i32,
        out1: &mut i32,
        out2: &mut i32,
    );
}

/// Partitions a sort-element range against one axis table.
pub trait SortPartitionHandler {
    fn partition(
        &mut self,
        axis: i32,
        elements: &mut [SortElement],
        count: i32,
        out1: &mut i32,
        out2: &mut i32,
    );
}

/// Splits a quad range into two ranges by quadrant against the
/// center: elements are partitioned in place, the tail is rebalanced,
/// and the two output ranges share the storage with proportional
/// totals.
pub fn split_quad_range(
    sink: &mut dyn PlaneSink,
    handler: &mut dyn QuadPartitionHandler,
    input: &QuadRange,
    source: &QuadSource,
    center: &QuadCenter,
    context: i32,
) -> (QuadRange, QuadRange) {
    let mut elements = input.elements.clone();
    let total_in = input.num_total;
    let mut total = total_in;
    let mut counter = 0;
    let capacity = input.capacity as usize;
    let mut p0 = 0usize;
    let mut mid = capacity;
    let end = capacity + input.num_total as usize;
    let mut p2 = end;
    let mut p3 = end;
    let mut p5 = end;
    let mut cur = 0usize;

    while cur < mid {
        let element = elements[cur];
        let mut quadrant = 0;
        if element.extent.min < center.center_x {
            if element.extent.max <= center.center_y {
                quadrant = 1;
            } else {
                quadrant = 3;
            }
        } else if element.extent.max > center.center_y {
            quadrant = 2;
        }
        partition_step(
            sink,
            quadrant,
            source,
            context,
            &mut total,
            &mut counter,
            &mut cur,
            &mut mid,
            &mut p2,
            &mut p3,
            &mut elements,
        );
    }

    let mut p4 = p3;
    rebalance_ranges(
        handler, center, &mut elements, &mut p0, &mut mid, &mut p2, &mut p4, &mut p3, &mut p5,
    );

    let p_mid = mid;
    let mut out_a = QuadRange {
        elements: Vec::new(),
        capacity: (p_mid - p0) as i32,
        num_total: 0,
    };
    out_a.num_total =
        super::float_to_int_floor(out_a.capacity as f32 * total as f32 / input.capacity as f32);
    let mut out_b = QuadRange {
        elements: Vec::new(),
        capacity: (p4 - p2) as i32,
        num_total: total - out_a.num_total,
    };
    out_a.elements = elements[p0..p0 + out_a.capacity as usize].to_vec();
    if out_b.num_total != 0 {
        // The second range's elements are gathered from the p2..p4
        // run into its storage.
        out_b.elements = elements[p2..p4].to_vec();
    } else {
        let b_start = (p_mid + out_a.num_total as usize).min(elements.len());
        let b_end = (b_start + out_b.capacity as usize).min(elements.len());
        out_b.elements = elements[b_start..b_end].to_vec();
    }
    (out_a, out_b)
}

/// One item in the sequential candidate search.
#[derive(Clone, Copy, Debug, Default)]
pub struct SeqItem {
    pub id: u32,
    pub field04: i32,
    pub sample: f32,
    pub candidate_value: f32,
    pub field10: f32,
}

/// The object reference scored against in the sequential search.
#[derive(Clone, Copy, Debug, Default)]
pub struct SeqObjectRef {
    pub fields: [i32; 4],
    pub value10: f32,
}

/// The output record of the sequential search: the best (lowest
/// cost) candidate found.
#[derive(Clone, Debug, Default)]
pub struct SeqOutRecord {
    pub fields: [i32; 24],
    pub picked: Option<usize>,
    pub out64: f32,
    pub out68: f32,
    pub out6c: f32,
}

/// A span of items with a window limit.
pub struct ItemSpan<'a> {
    pub data: &'a [SeqItem],
    pub window: i32,
}

/// Search limits for the sequential search.
#[derive(Clone, Copy, Debug, Default)]
pub struct SearchLimits {
    pub max_window: i32,
    pub half_source: i32,
    pub enabled: i32,
}

/// The candidate list: indices into the current span, plus the most
/// recently expired entry.
#[derive(Default)]
pub struct CandidateList {
    pub data: Vec<Option<usize>>,
    pub count: i32,
    pub last: Option<usize>,
}

impl CandidateList {
    /// Removes the entries that expired before `value`: entries are
    /// kept in sample order, so expired entries leave from the front.
    pub fn remove_expired_entries(&mut self, span: &[SeqItem], value: f32) {
        while self.count > 0 {
            match self.data[0] {
                Some(index) if span[index].sample < value => {
                    self.last = Some(index);
                    self.data.remove(0);
                    self.count -= 1;
                }
                _ => break,
            }
        }
    }

    /// Adds an item to the candidate list.
    pub fn add_entry(&mut self, index: usize) {
        if self.count as usize >= self.data.len() {
            self.data.push(Some(index));
        } else {
            self.data[self.count as usize] = Some(index);
        }
        self.count += 1;
        self.last = Some(index);
    }
}

/// The scorer used by the sequential search.
#[derive(Clone, Copy, Debug, Default)]
pub struct SearchScorer {
    pub f08: f32,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
}

/// The search context assembled for each item.
#[derive(Clone, Copy, Debug, Default)]
pub struct SearchContext {
    pub tag: i32,
    pub copied38: i32,
    pub range0: f32,
    pub range1: f32,
    pub inv: f32,
    pub index: i32,
    pub count: i32,
    pub count_fraction: f32,
    pub sample: f32,
    pub min_id: u32,
    pub max_id: u32,
    pub half: i32,
    pub candidate_value: f32,
    pub pick: i32,
    pub pos: i32,
    pub response_a: f32,
    pub response_b: f32,
    pub term_a: f32,
    pub term_b: f32,
    pub object_value: f32,
    pub penalty: f32,
}

impl SearchScorer {
    /// The base response for the current sample (the response-curve
    /// evaluation over the search range).
    pub fn compute_response(&self, ctx: &SearchContext) -> f32 {
        let curve = ResponseCurve {
            magnitude: self.f14,
            maximum: self.f18,
        };
        let range = ResponseRange {
            begin: ctx.index,
            end: ctx.count,
            lower: ctx.range0,
            upper: ctx.range1,
            default_factor: self.f1c,
            value: ctx.sample,
        };
        curve.compute_response(&range)
    }

    /// The candidate response: an even polynomial in the candidate's
    /// scaled distance from the range center, zero when the scaled
    /// distance is positive.
    pub fn response_for_candidate(&self, ctx: &SearchContext) -> f32 {
        let center = (ctx.range0 + ctx.range1) * 0.5;
        let diff = ctx.candidate_value - center;
        let inv;
        if ctx.tag < ctx.copied38 {
            let span = ctx.range1 - ctx.range0;
            let cap = self.f1c;
            let v = if cap < span { cap } else { span };
            let denom = span + v;
            if denom > 0.0 {
                inv = 1.0 / denom;
            } else {
                inv = RESPONSE_FALLBACK_FACTOR;
            }
        } else {
            inv = ctx.inv;
        }
        let scaled = inv * diff;
        if scaled > 0.0 {
            return 0.0;
        }
        let square = scaled * scaled;
        let fourth = square * square;
        let eighth = fourth * fourth;
        let poly = fourth as f64 * RESPONSE_COEFF_FOURTH
            + square as f64 * RESPONSE_COEFF_SQUARE
            + eighth as f64 * RESPONSE_COEFF_EIGHTH;
        (poly as f32) * self.f14
    }

    /// The distance score: the normalized distance between the
    /// current index and the candidate position, adjusted when the
    /// tag predates the copied threshold, raised to the fourth power
    /// and weighted.
    pub fn distance_score(&self, ctx: &SearchContext) -> f32 {
        let mut d = (ctx.index - ctx.pos) as f32;
        d = d.abs();
        d *= ctx.count_fraction;
        if ctx.tag < ctx.copied38 {
            d = ((d as f64) - SCORE_DIFFERENCE_OFFSET) as f32;
            d = ((d as f64) * SCORE_DIFFERENCE_SCALE) as f32;
            if d < 0.0 {
                d = 0.0;
            }
        } else {
            d = d * d;
        }
        d = d * d * d * d;
        d * self.f10
    }
}

/// Computes the end of the candidate scan window: with the flag set,
/// the window is centered on the cursor and clamped to the list;
/// otherwise it is the whole list. Reports the window's low end
/// through `low`.
fn compute_end(flag: i32, half: i32, cursor: i32, list_count: i32, low: &mut i32) -> i32 {
    if flag > 0 {
        let mut e = half + cursor;
        if e > list_count {
            e = list_count;
        }
        let l = cursor - half;
        if l < 0 {
            *low = 0;
            return e;
        }
        *low = l;
        return e;
    }
    list_count
}

/// The sequential candidate search owner.
pub struct SequentialSearch {
    pub limits: SearchLimits,
    pub list: CandidateList,
    pub scorer: SearchScorer,
    pub field38: i32,
}

impl Default for SequentialSearch {
    fn default() -> Self {
        SequentialSearch {
            limits: SearchLimits::default(),
            list: CandidateList::default(),
            scorer: SearchScorer::default(),
            field38: 0,
        }
    }
}

/// The epsilon below which a range counts as degenerate in the
/// search (its reciprocal is then taken as 1).
///
/// Resolved from the original binary's read-only data: the f32
/// value at 0x00db7df0 is 0.001.
pub const SEARCH_RANGE_EPSILON: f32 = 0.001;
/// The initial best cost of the search.
///
/// Resolved from the original binary's read-only data: the f32
/// value at 0x00e85f90 is exactly 10000000.0, not the largest
/// finite f32.
pub const SEARCH_INITIAL_BEST: f32 = 10000000.0;
/// The double factor applied to the scorer's f18 for narrow id spans.
///
/// Resolved from the original binary's read-only data: the f64
/// value at 0x00e88638 is the f32 value -0.03 promoted to f64
/// (negative).
pub const SEARCH_NARROW_SPAN_FACTOR: f64 = -0.029999999329447746;

impl SequentialSearch {
    /// Runs the search over a span: for each item, expired candidates
    /// are dropped, the list is trimmed to the window, and the
    /// remaining candidates are scored; the output record keeps the
    /// lowest total cost found. The candidate list is emptied at the
    /// end.
    pub fn search(
        &mut self,
        out: &mut SeqOutRecord,
        object_index: usize,
        object: &SeqObjectRef,
        span: &ItemSpan,
        range: &[f32; 2],
        tag: i32,
    ) {
        let mut ctx = SearchContext::default();
        ctx.tag = tag;
        ctx.copied38 = self.field38;
        ctx.range0 = range[0];
        ctx.range1 = range[1];

        let mut cursor: i32 = 0;
        let mut window = span.window;
        let count = span.data.len() as i32;
        ctx.count = count;
        let first_id = span.data[0].id;
        ctx.count_fraction = 1.0f32 / count as f32;
        ctx.min_id = first_id;
        ctx.max_id = first_id;
        let delta = range[1] - range[0];
        if SEARCH_RANGE_EPSILON > delta {
            ctx.inv = 1.0;
        } else {
            ctx.inv = 1.0 / delta;
        }

        let cap = self.limits.max_window;
        if window > cap {
            window = cap;
        }

        for i in 0..span.data.len() {
            ctx.index = i as i32;
            ctx.sample = span.data[i].sample;
            let id = span.data[i].id;
            if ctx.min_id >= id {
                ctx.min_id = id;
            }
            if ctx.max_id <= id {
                ctx.max_id = id;
            }
            self.list.remove_expired_entries(span.data, ctx.sample);

            {
                let mut n = self.list.count - 1;
                if n > window {
                    loop {
                        let entry = self.list.data[n as usize];
                        self.list.last = entry;
                        self.list.data[n as usize] = None;
                        self.list.count -= 1;
                        n -= 1;
                        if n <= window {
                            break;
                        }
                    }
                }
            }

            let half_source = self.limits.half_source;
            let flag = self.limits.enabled;
            ctx.response_a = self.scorer.compute_response(&ctx);
            let span_width = (ctx.max_id as i64 - ctx.min_id as i64) as i32;
            ctx.object_value = object.value10;
            if span_width < 16 {
                ctx.penalty = (self.scorer.f18 as f64 * SEARCH_NARROW_SPAN_FACTOR) as f32;
            } else {
                ctx.penalty = 0.0;
            }
            let mut j: i32 = 0;
            let mut low: i32 = 0;
            let base = ctx.object_value + ctx.response_a + ctx.penalty;
            let list_count = self.list.count;
            ctx.half = half_source >> 1;
            let mut best = SEARCH_INITIAL_BEST;
            let mut cand: Option<usize> = None;
            let mut scored_directly = false;
            if list_count == 0 {
                cand = self.list.last;
                if cand.is_none() {
                    // No candidate at all: skip to adding this item.
                    self.list.add_entry(i);
                    continue;
                }
                scored_directly = true;
            } else {
                if base > out.out6c {
                    self.list.add_entry(i);
                    continue;
                }
                j = compute_end(flag, ctx.half, cursor, list_count, &mut low) - 1;
            }

            if scored_directly {
                let cand_index = cand.unwrap();
                Self::score_one(
                    &self.scorer,
                    &mut ctx,
                    span,
                    i,
                    cand_index,
                    j,
                    base,
                    &mut best,
                    &mut cursor,
                    &mut low,
                    out,
                    object_index,
                );
            } else {
                loop {
                    if j < low {
                        cursor -= 1;
                        break;
                    }
                    cand = if j <= self.list.count {
                        self.list.data.get(j as usize).copied().flatten()
                    } else {
                        None
                    };
                    if let Some(cand_index) = cand {
                        Self::score_one(
                            &self.scorer,
                            &mut ctx,
                            span,
                            i,
                            cand_index,
                            j,
                            base,
                            &mut best,
                            &mut cursor,
                            &mut low,
                            out,
                            object_index,
                        );
                    }
                    j -= 1;
                }
            }

            self.list.add_entry(i);
        }

        for n in (1..self.list.count).rev() {
            self.list.data[n as usize] = None;
        }
        self.list.last = None;
        self.list.count = 0;
    }

    #[allow(clippy::too_many_arguments)]
    fn score_one(
        scorer: &SearchScorer,
        ctx: &mut SearchContext,
        span: &ItemSpan,
        i: usize,
        cand_index: usize,
        j: i32,
        base: f32,
        best: &mut f32,
        cursor: &mut i32,
        low: &mut i32,
        out: &mut SeqOutRecord,
        object_index: usize,
    ) {
        let rem = span.data.len() as i32 - i as i32;
        ctx.candidate_value = span.data[cand_index].candidate_value;
        ctx.pick = j;
        ctx.pos = rem + j;
        ctx.response_b = scorer.response_for_candidate(ctx);
        let response_c = scorer.distance_score(ctx);
        let j_scaled = j as f32 * ctx.count_fraction;
        ctx.term_a = j_scaled * 5.0 * scorer.f08;
        let diff = ctx.candidate_value - ctx.sample;
        let diff_norm = diff * ctx.inv;
        ctx.term_b = diff_norm * scorer.f0c;
        let sum = response_c + ctx.response_b + ctx.term_a + ctx.term_b;
        let cost = sum + base;
        if cost < *best {
            *best = cost;
            *cursor = j;
            if out.out6c > cost {
                out.out6c = cost;
                out.out64 = ctx.sample;
                out.picked = Some(object_index);
                out.out68 = ctx.candidate_value;
                if j - ctx.half < *low {
                    *low = j - ctx.half;
                    if *low < 0 {
                        *low = 0;
                    }
                }
            }
        }
    }
}

/// Job input for the split processor.
pub trait JobInput {
    fn logical_size(&self) -> i32;
}

/// Job output for the split processor.
pub trait JobOutput {
    fn get_a(&self) -> i32;
    fn get_b(&self) -> i32;
    fn finish(&mut self, result: i32, size: i32);
}

/// Processor settings.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessorSettings {
    pub fields: [i32; 5],
    pub use_fixed_node_count: bool,
}

/// The buffers handed to the processor: a base value plus the two
/// node arenas.
pub struct ProcessorBuffers {
    pub base: i32,
    pub nodes_a: Vec<[i32; 32]>,
    pub nodes_b: Vec<[i32; 28]>,
}

/// The job handed to the tree-building entry.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessorJob {
    pub base: i32,
    pub element_count: i32,
    pub extra: i32,
}

/// The split job processor: configures itself from the input, output,
/// settings and buffers, builds free lists over both node arenas,
/// allocates a scan stack, runs the tree build on its own builder,
/// and finishes the output.
pub struct SplitProcessor {
    pub settings: ProcessorSettings,
    /// The argument handed to `process`, stored for the whole build.
    pub stored_arg: i32,
    pub free_a: Vec<usize>,
    pub free_b: Vec<usize>,
    pub num_bits: i32,
    pub output_a: i32,
    pub output_b: i32,
    /// The tree builder the processor drives (the processor and the
    /// builder are one object in the original).
    pub builder: SplitBuilder,
    /// The split-node arena the builder builds into, backed by the
    /// first buffer arena.
    pub nodes: Vec<SplitNode>,
}

impl SplitProcessor {
    /// Creates a processor driving the given builder.
    pub fn new(builder: SplitBuilder) -> Self {
        SplitProcessor {
            settings: ProcessorSettings::default(),
            stored_arg: 0,
            free_a: Vec::new(),
            free_b: Vec::new(),
            num_bits: 0,
            output_a: 0,
            output_b: 0,
            builder,
            nodes: Vec::new(),
        }
    }

    pub fn process(
        &mut self,
        input: &dyn JobInput,
        arg: i32,
        output: &mut dyn JobOutput,
        settings: &ProcessorSettings,
        buffers: &ProcessorBuffers,
    ) -> i32 {
        self.settings = *settings;
        self.stored_arg = arg;
        let mut job = ProcessorJob::default();
        let size = input.logical_size();
        job.element_count = size;
        job.extra = settings.fields[1];
        job.base = buffers.base;

        self.num_bits = 0;
        let mut n = job.element_count;
        if n != 0 {
            let mut bits = 0;
            while n != 0 {
                n >>= 1;
                bits += 1;
            }
            self.num_bits = bits;
        }

        let num_nodes = if settings.use_fixed_node_count {
            0x1000
        } else {
            job.element_count + job.extra
        };

        // The free lists are built by prepending each arena node in
        // order, so the head of each list is the last node added.
        self.free_a.clear();
        for i in (0..num_nodes).rev() {
            if (i as usize) < buffers.nodes_a.len() {
                self.free_a.push(i as usize);
            }
        }
        self.free_b.clear();
        for i in (0..num_nodes).rev() {
            if (i as usize) < buffers.nodes_b.len() {
                self.free_b.push(i as usize);
            }
        }

        self.output_a = output.get_a();
        self.output_b = output.get_b();
        let stack_capacity = settings.fields[2] + 2;
        let mut stack: Vec<i32> = vec![0; stack_capacity as usize];

        // The build runs on the processor's own builder over the
        // first arena: chain the arena nodes into the builder's free
        // list (head first, in free-list order), then build the tree
        // for the job's elements in input order.
        self.nodes = vec![SplitNode::default(); buffers.nodes_a.len()];
        for pair in self.free_a.windows(2) {
            self.nodes[pair[0]].parent = Some(pair[1]);
        }
        if let Some(last) = self.free_a.last() {
            self.nodes[*last].parent = None;
        }
        self.builder.free_list = self.free_a.first().copied();
        let mut list = SplitList {
            items: (0..job.element_count)
                .map(|id| SplitItem {
                    id,
                    ..Default::default()
                })
                .collect(),
            cursor: 0,
        };
        let root = self
            .builder
            .build_split_tree(&mut self.nodes, None, &mut list, 0, 0);
        let result = root as i32;
        output.finish(result, num_nodes * 2);
        stack.clear();
        result
    }
}
