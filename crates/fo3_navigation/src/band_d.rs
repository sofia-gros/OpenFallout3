//! Band D drafts: fade slot, connection build, copy construction,
//! cell refresh variant B, terrain update, smoother finish.

use crate::band_b::HermitePoint;

// canon 0x00617fd0: release or deactivate one fade slot.
pub struct FadeSlot {
    pub active: bool,
    pub obj: Option<u32>,
    pub obj_owner: u32,
    pub fade: f32,
    pub model: Option<u32>,
}

pub fn fade_slot_release(
    slot: &mut FadeSlot,
    force: bool,
    busy: bool,
    fade_step: f32,
    owner_notify: &mut dyn FnMut(u32, u32),
    manager_call: &mut dyn FnMut(i32, i32),
) {
    if slot.obj.is_none() {
        return;
    }
    if !force && !busy {
        slot.active = false;
        if slot.fade == 1.0 {
            slot.fade = fade_step;
        }
        return;
    }
    let obj = slot.obj.unwrap();
    owner_notify(slot.obj_owner, obj);
    slot.fade = 0.0;
    slot.obj = None;
    slot.model = None;
    manager_call(0, 0);
}

// canon 0x0060bef0: build a connection at a triangle.
#[derive(Clone, Copy, Default)]
pub struct TriangleRec {
    pub mesh: u32,
    pub triangle: u16,
    pub edge: i32,
}

#[derive(Clone, Default)]
pub struct NavNode {
    pub key: u32,
    pub triangle: u16,
    pub point: HermitePoint,
    pub connections: Vec<usize>,
}

#[derive(Clone, Copy, Default)]
pub struct NavLink {
    pub previous: Option<usize>,
    pub node: usize,
    pub key: u32,
    pub triangle: u16,
    pub edge: i32,
    pub has_adjacency: bool,
    pub stack_depth: u32,
}

#[derive(Default)]
pub struct NavConnection {
    pub node: usize,
    pub previous: Option<usize>,
    pub key: u32,
    pub triangle: u16,
    pub edge: i32,
    pub stack_depth: u32,
    pub link: usize,
    pub context: u32,
    pub normal_dot: f32,
}

#[derive(Default)]
pub struct ConnectionBuilder {
    pub triangles: Vec<TriangleRec>,
    pub pair_triangles: Vec<TriangleRec>,
    pub nodes: Vec<NavNode>,
    pub node_connections: Vec<NavNode>,
    pub links: Vec<NavLink>,
    pub contexts: Vec<u32>,
    pub output: Vec<NavConnection>,
}

#[allow(clippy::too_many_arguments)]
pub fn build_connection(
    b: &mut ConnectionBuilder,
    point: HermitePoint,
    index: usize,
    adjacency: &[u16],
    alloc_tag: u32,
    make_node: &mut dyn FnMut() -> NavNode,
    mesh_key: &mut dyn FnMut(u32) -> u32,
    alloc: &mut dyn FnMut(u32, u32),
    link_size: u32,
    connection_size: u32,
    normal_of: &mut dyn FnMut(u32, u16) -> HermitePoint,
) {
    let mut node = make_node();
    let tri = b.triangles[index];
    node.key = mesh_key(tri.mesh);
    node.triangle = tri.triangle;
    node.point = point;
    b.nodes.push(node);
    let node_idx = b.nodes.len() - 1;

    alloc(link_size, alloc_tag);
    // Canon reads nodes.back() before the new node is appended; the push
    // above means that element is at len-2 here.
    let mut link = NavLink {
        previous: b.nodes.len().checked_sub(2),
        node: node_idx,
        ..Default::default()
    };
    link.key = mesh_key(tri.mesh);
    link.triangle = tri.triangle;
    link.edge = (tri.edge + 1) % 3;
    let adj_index = tri.triangle as usize * 8 + link.edge as usize + 3;
    link.has_adjacency = adjacency[adj_index] != 0xFFFF;
    link.stack_depth = b.links.len() as u32;
    b.links.push(link);
    let link_idx = b.links.len() - 1;

    alloc(connection_size, alloc_tag);
    let mut conn = NavConnection {
        node: node_idx,
        previous: b.node_connections.len().checked_sub(1),
        ..Default::default()
    };
    conn.key = mesh_key(tri.mesh);
    conn.triangle = tri.triangle;
    conn.edge = tri.edge;
    conn.stack_depth = b.output.len() as u32;
    conn.link = link_idx;
    conn.context = *b.contexts.last().unwrap_or(&0);

    let out_idx = b.output.len();
    b.nodes[node_idx].connections.push(out_idx);
    if let Some(back) = b.node_connections.last_mut() {
        back.connections.push(out_idx);
    }

    let pair_a = b.pair_triangles[index];
    let pair_b = b.pair_triangles[index + 1];
    let n1 = normal_of(pair_a.mesh, pair_a.triangle);
    let n2 = normal_of(pair_b.mesh, pair_b.triangle);
    conn.normal_dot = n1.x * n2.x + n2.y * n1.y + n2.z * n1.z;
    b.output.push(conn);
}

// canon 0x00602bb0: covered-move request copy construction.
// The body is exactly: base-class copy, then the shared copy helper.
pub fn covered_move_copy(
    base_copy: &mut dyn FnMut(),
    copy_helper: &mut dyn FnMut(),
) {
    base_copy();
    copy_helper();
}

// canon 0x00610de0: refresh the cell-load task (variant B).
#[allow(clippy::too_many_arguments)]
pub fn cell_refresh_b(
    owner: u32,
    slot_a: &mut Option<u32>,
    slot_c: &mut Option<u32>,
    task: &mut Option<u32>,
    flags: &mut [bool; 4],
    task_refs: &mut dyn FnMut(u32) -> i32,
    scope_enter: &mut dyn FnMut(i32),
    scope_exit: &mut dyn FnMut(),
    queue_remove: &mut dyn FnMut(u32, i32),
    destroy_task: &mut dyn FnMut(u32),
    make_task: &mut dyn FnMut(u32, u32, i32, i32, i32, u8, i32) -> u32,
    task_start: &mut dyn FnMut(u32),
    player_flag: &mut dyn FnMut() -> u8,
    world: u32,
    level: i32,
    x: i16,
    y: i16,
) {
    scope_enter(0x24);
    *slot_c = *slot_a;
    if let Some(t) = *task {
        queue_remove(t, 0);
        if task.is_some() {
            let n = task_refs(t);
            if n == 0 {
                destroy_task(t);
            }
            *task = None;
        }
    }
    let flag = player_flag();
    let new_task = make_task(owner, world, x as i32, y as i32, level, flag, 0);
    *task = Some(new_task);
    task_start(new_task);
    flags[0] = false;
    flags[1] = false;
    flags[3] = false;
    flags[2] = false;
    scope_exit();
}

// canon 0x00617340: update one terrain node against a query point.
pub struct TerrainNode {
    pub block: Option<u32>,
    pub flag1: bool,
    pub flag4: bool,
    pub flag5: bool,
}

pub struct TerrainOwner {
    pub level: u32,
    pub ref_level: u32,
    pub ref_world: u32,
    pub x: u16,
    pub y: u16,
    pub node: Option<TerrainNode>,
    pub children: [bool; 4],
}

#[allow(clippy::too_many_arguments)]
pub fn terrain_update(
    o: &mut TerrainOwner,
    force: bool,
    scope_enter: &mut dyn FnMut(i32),
    scope_exit: &mut dyn FnMut(),
    inside: &mut dyn FnMut() -> bool,
    visible: &mut dyn FnMut() -> bool,
    make_node: &mut dyn FnMut(u32, u16, u16, bool) -> TerrainNode,
    node_refresh: &mut dyn FnMut(&mut TerrainNode),
    owner_notify: &mut dyn FnMut(i32),
    node_reload_a: &mut dyn FnMut(&mut TerrainNode, u32, u32, u16, u16),
    node_reload_b: &mut dyn FnMut(&mut TerrainNode, u32, u32, u16, u16),
    node_step: &mut dyn FnMut(&mut TerrainNode),
    node_teardown: &mut dyn FnMut(&mut TerrainNode),
    free_node: &mut dyn FnMut(),
    child_update: &mut dyn FnMut(usize, bool),
) {
    scope_enter(0x24);
    if o.level == o.ref_level {
        if inside() {
            let vis = visible();
            if o.node.is_none() {
                o.node = Some(make_node(o.level, o.x, o.y, vis));
            } else if o.node.as_ref().map(|n| n.block.is_some()).unwrap_or(false) {
                let node = o.node.as_mut().unwrap();
                if node.flag1 {
                    node_refresh(node);
                }
                if force {
                    owner_notify(0);
                }
            }
            if let Some(node) = o.node.as_mut() {
                if node.flag4 && vis {
                    node_reload_a(node, o.ref_world, o.level, o.x, o.y);
                } else if !node.flag4 && !vis {
                    node_reload_b(node, o.ref_world, o.level, o.x, o.y);
                }
            }
            if let Some(node) = o.node.as_mut() {
                if node.flag5 {
                    node_step(node);
                }
            }
        } else if let Some(mut node) = o.node.take() {
            node_teardown(&mut node);
            free_node();
        }
    } else if o.level > o.ref_level {
        for i in 0..4 {
            if o.children[i] {
                child_update(i, force);
            }
        }
    }
    scope_exit();
}

// canon 0x0060b3e0: finish a smoothed path.
#[derive(Clone, Copy, Default)]
pub struct SmoothEdge {
    pub position: HermitePoint,
    pub weight: f32,
    pub mesh_info: u32,
    pub special: Option<u32>,
}

pub struct Smoother {
    pub start: HermitePoint,
    pub goal: HermitePoint,
    pub tri_first_mesh: u32,
    pub tri_last_mesh: u32,
    pub edges: Vec<SmoothEdge>,
    pub output: Vec<(HermitePoint, u32, bool)>, // (position, mesh, inline-grow flag)
}

pub fn smoother_finish(
    s: &mut Smoother,
    threshold: f64,
    clear_line: &mut dyn FnMut(i32, i32, HermitePoint, HermitePoint) -> bool,
) {
    // AddLocation(start, triangles[0]) uses the plain append.
    s.output.push((s.start, s.tri_first_mesh, false));
    let edge_count = s.edges.len() as i32;
    let mut accumulated = 0.0f32;
    let mut previous: i32 = -1;
    for index in 1..edge_count + 1 {
        let mut append = false;
        if index != edge_count {
            accumulated += 1.0 - s.edges[(index - 1) as usize].weight;
        }
        if accumulated as f64 > threshold
            || (index != edge_count && s.edges[index as usize].special.is_some())
        {
            append = true;
        } else {
            let prior = if previous == -1 {
                s.start
            } else {
                s.edges[previous as usize].position
            };
            let next = if index == edge_count {
                s.goal
            } else {
                s.edges[index as usize].position
            };
            if !clear_line(previous + 1, index - 1, prior, next) {
                append = true;
            }
        }
        if append {
            let e = s.edges[(index - 1) as usize];
            s.output.push((e.position, e.mesh_info, true));
            accumulated = 0.0;
            previous = index - 1;
        }
    }
    s.output.push((s.goal, s.tri_last_mesh, false));
}
