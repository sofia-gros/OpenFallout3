//! Band D drafts. Seams are closures; no values invented.
use crate::band_a::Point3;

/// Canon 0x006141b0: load a stream and distribute its roots into the
/// loader's smart-pointer fields, under heap context 0x23.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct MeshLoader {
    pub primary: Option<usize>,
    pub secondary: Option<usize>,
    pub third: Option<usize>,
    pub root_node: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
pub fn load_mesh(
    loader: &mut MeshLoader,
    global_flag: bool,
    set_context: &mut dyn FnMut(i32) -> i32,
    restore_context: &mut dyn FnMut(i32),
    provider: &mut dyn FnMut(bool, bool) -> u32,
    open_stream: &mut dyn FnMut(u32) -> bool,
    root: &mut dyn FnMut(u32) -> usize,
    root_count: &mut dyn FnMut() -> u32,
    is_node: &mut dyn FnMut(usize) -> bool,
    child: &mut dyn FnMut(usize, u32) -> usize,
    child_count: &mut dyn FnMut(usize) -> u32,
    convert: &mut dyn FnMut(usize) -> usize,
    resource_kind: &mut dyn FnMut(usize) -> Option<i32>,
    assign: &mut dyn FnMut(&str, usize),
    clear: &mut dyn FnMut(&str),
) {
    let previous = set_context(0x23);
    let provider = provider(false, true);
    if open_stream(provider) {
        let root0 = root(0);
        if is_node(root0) {
            assign("root", root0);
            loader.root_node = Some(root0);
            let primary = child(root0, 0);
            assign("primary", primary);
            loader.primary = Some(primary);
            if child_count(root0) > 1 && global_flag {
                let secondary = convert(child(root0, 1));
                assign("secondary", secondary);
                loader.secondary = Some(secondary);
                if let Some(kind) = resource_kind(secondary) {
                    if kind == 3 {
                        clear("secondary");
                        loader.secondary = None;
                    }
                }
            }
            if child_count(root0) > 2 && global_flag {
                let fin = convert(child(root0, 2));
                assign("third", fin);
                loader.third = Some(fin);
            }
        } else {
            assign("primary", root0);
            loader.primary = Some(root0);
            if root_count() > 1 {
                let fin = root(1);
                assign("secondary", fin);
                loader.secondary = Some(fin);
            }
        }
    }
    restore_context(previous);
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct BumpHeap {
    pub cur: u32,
    pub limit: u32,
}

impl BumpHeap {
    pub fn allocate(&mut self, size: u32, slow: &mut dyn FnMut(u32) -> u32) -> u32 {
        let aligned = size.wrapping_add(0x10) & 0xfffffff0;
        let new_cur = self.cur.wrapping_add(aligned);
        if new_cur <= self.limit {
            let res = self.cur;
            self.cur = new_cur;
            res
        } else {
            slow(aligned)
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct BuildOwner {
    pub fields: [f32; 6],
    pub buffer: Option<u32>,
}

/// Canon 0x00603c60: build a scaled box into a fresh heap allocation.
/// The reference is "touched" (virtual slot 0x98) four times in canon
/// order when present. A missing reference is canon UB (null deref);
/// the model expects in that case, as recorded in MAPPING.md.
#[allow(clippy::too_many_arguments)]
pub fn build_scaled_box(
    owner: &mut BuildOwner,
    heap: &mut BumpHeap,
    scale_const: f64,
    resource_flags: &mut dyn FnMut() -> u32,
    ref_from_resource: &mut dyn FnMut() -> Option<usize>,
    default_ref: &mut dyn FnMut() -> Option<usize>,
    touch: &mut dyn FnMut(usize),
    object_of: &mut dyn FnMut(Option<usize>) -> usize,
    sub_size: &mut dyn FnMut(usize) -> u32,
    slow_alloc: &mut dyn FnMut(u32) -> u32,
    sub_build: &mut dyn FnMut(usize, [f32; 6], u32),
) {
    let mut bx = [0f32; 6];
    for i in 0..6 {
        bx[i] = (owner.fields[i] as f64 * scale_const) as f32;
    }
    let flags = resource_flags();
    let reference = if flags & 1 != 0 { ref_from_resource() } else { default_ref() };
    if let Some(r) = reference {
        touch(r);
    }
    if let Some(r) = reference {
        touch(r);
    }
    let obj = object_of(reference);
    let size = sub_size(obj);
    let buffer = heap.allocate(size, slow_alloc);
    owner.buffer = Some(buffer);
    if let Some(r) = reference {
        touch(r);
    }
    let obj2 = object_of(reference);
    sub_build(obj2, bx, buffer);
    if let Some(r) = reference {
        touch(r);
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct NodeData {
    pub position: Point3,
    pub info: u32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LinkData {
    pub first: usize,
    pub second: usize,
    pub info: u32,
    pub flag: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ConnData {
    pub weight: f32,
    pub bound: u32,
    pub index: u32,
    pub first: usize,
    pub second: usize,
    pub left: Option<usize>,
    pub right: Option<usize>,
}

#[derive(Default)]
pub struct BuilderState {
    pub nodes: Vec<NodeData>,
    pub node_conns: Vec<Vec<usize>>,
    pub link_objs: Vec<LinkData>,
    pub conn_objs: Vec<ConnData>,
    pub links_a: Vec<usize>,
    pub links_b: Vec<usize>,
    pub nodes_a: Vec<usize>,
    pub nodes_b: Vec<usize>,
}

/// Canon 0x0060c850: split the link at `index` by inserting a new node
/// (copying the first endpoint's position/info) and rewiring one
/// connection. Node-list insertion matches canon InsertAt semantics
/// (append when index == size, otherwise shift right).
#[allow(clippy::too_many_arguments)]
pub fn insert_node_on_link(
    state: &mut BuilderState,
    index: usize,
    side: bool,
    create_node: &mut dyn FnMut(&mut Vec<NodeData>) -> usize,
    create_link: &mut dyn FnMut(&mut Vec<LinkData>) -> usize,
    create_connection: &mut dyn FnMut(&mut Vec<ConnData>) -> usize,
    register_link: &mut dyn FnMut(usize, usize, bool),
    insert_connection: &mut dyn FnMut(u32, usize),
) -> usize {
    let current_link = if side { state.links_a[index] } else { state.links_b[index] };
    let first = state.link_objs[current_link].first;
    let second = state.link_objs[current_link].second;
    let existing = if state.node_conns[first].is_empty() {
        state.node_conns[second][0]
    } else {
        *state.node_conns[first].last().expect("non-empty")
    };
    let node = create_node(&mut state.nodes);
    state.node_conns.push(Vec::new());
    state.nodes[node].position = state.nodes[first].position;
    state.nodes[node].info = state.nodes[first].info;
    if side {
        state.nodes_a.insert(index + 1, node);
    } else {
        state.nodes_b.insert(index + 1, node);
    }
    let link = create_link(&mut state.link_objs);
    state.link_objs[link].first = first;
    state.link_objs[link].second = node;
    state.link_objs[link].info = state.link_objs[current_link].info;
    state.link_objs[link].flag = state.link_objs[current_link].flag;
    state.link_objs[current_link].first = node;
    register_link(index, link, side);
    let connection = create_connection(&mut state.conn_objs);
    state.conn_objs[connection].weight = 1.0;
    state.conn_objs[connection].bound = state.conn_objs[existing].bound;
    if side {
        state.conn_objs[connection].first = node;
        state.conn_objs[connection].second = state.conn_objs[existing].second;
        state.conn_objs[connection].right = state.conn_objs[existing].right;
        state.conn_objs[connection].left = Some(link);
    } else {
        state.conn_objs[connection].first = state.conn_objs[existing].first;
        state.conn_objs[connection].left = state.conn_objs[existing].left;
        state.conn_objs[connection].second = node;
        state.conn_objs[connection].right = Some(link);
    }
    if state.node_conns[first].is_empty() {
        let at = state.conn_objs[state.node_conns[second][0]].index;
        insert_connection(at, connection);
    } else {
        let last = *state.node_conns[first].last().expect("non-empty");
        let at = state.conn_objs[last].index + 1;
        insert_connection(at, connection);
    }
    node
}

/// Canon 0x0061f260: lazily create the singleton under context 13.
pub fn get_singleton(
    slot: &mut Option<usize>,
    set_context: &mut dyn FnMut(i32) -> i32,
    restore_context: &mut dyn FnMut(i32),
    create: &mut dyn FnMut() -> usize,
) -> usize {
    if slot.is_none() {
        let previous = set_context(13);
        *slot = Some(create());
        restore_context(previous);
    }
    slot.expect("created or pre-existing")
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EdgeEntry {
    pub side_a: usize,
    pub side_b: usize,
    pub location: usize,
    pub identifier: u16,
    pub extra: i32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct NodePair {
    pub first_pos: Point3,
    pub second_pos: Point3,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct LocationData {
    pub disabled: bool,
    pub mesh: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ErrorRecord {
    pub handle: usize,
    pub identifier: u16,
    pub extra: i32,
}

fn report_edge(
    entry: &EdgeEntry,
    locations: &[LocationData],
    receiver: &mut Option<&mut Vec<ErrorRecord>>,
) {
    if let Some(records) = receiver.as_deref_mut() {
        let location = &locations[entry.location];
        if !location.disabled {
            if let Some(mesh) = location.mesh {
                records.push(ErrorRecord { handle: mesh, identifier: entry.identifier, extra: entry.extra });
            }
        }
    }
}

/// Canon 0x0060e7a0: validate a chain of edges; on the first failure,
/// optionally record the offending edge's mesh and return false.
pub fn check_edge_chain(
    entries: &[EdgeEntry],
    nodes: &[NodePair],
    locations: &[LocationData],
    receiver: &mut Option<&mut Vec<ErrorRecord>>,
    check_pair: &mut dyn FnMut(usize, usize, bool) -> bool,
    intersect: &mut dyn FnMut(Point3, Point3, Point3, Point3) -> bool,
) -> bool {
    let mut prev_a = entries[0].side_a;
    let mut prev_b = entries[0].side_b;
    for entry in entries.iter().skip(1) {
        let next_a = entry.side_a;
        let next_b = entry.side_b;
        if next_a == prev_a && !check_pair(next_b, next_a, false) {
            report_edge(entry, locations, receiver);
            return false;
        }
        if next_b == prev_b && !check_pair(next_a, next_b, true) {
            report_edge(entry, locations, receiver);
            return false;
        }
        prev_a = next_a;
        prev_b = next_b;
    }
    for entry in entries {
        let a = &nodes[entry.side_a];
        let b = &nodes[entry.side_b];
        if intersect(a.first_pos, a.second_pos, b.first_pos, b.second_pos) {
            report_edge(entry, locations, receiver);
            return false;
        }
    }
    true
}
