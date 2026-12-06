//! Band E drafts: path query setup, signal, alpha propagation,
//! flag query, key repeat, A* search step.

use crate::band_b::HermitePoint;

// canon 0x0060fa90: set up and run a path query between two objects.
#[derive(Clone, Copy, Default)]
pub struct Target {
    pub is_ref: bool,
    pub reference: Option<u32>,
    pub base: Option<u32>,
}

#[derive(Default)]
pub struct QuerySetup {
    pub t1: Target,
    pub t2: Target,
    pub mode_field: i32,
    pub float_field: f32,
    pub field_i6: i32,
    pub field_i7: i32,
    pub thread_flag: bool,
    pub fallback: Option<u32>,
}

pub struct QueryObject {
    pub reference: Option<u32>,
    pub base: Option<u32>,
    pub position: HermitePoint,
}

#[allow(clippy::too_many_arguments)]
pub fn path_query_setup(
    q: &mut QuerySetup,
    a: &QueryObject,
    b: &QueryObject,
    out_pos: &mut (HermitePoint, HermitePoint),
    mode: i32,
    f: f32,
    i6: i32,
    i7: i32,
    member_copy: &mut dyn FnMut(u32),
    prepare: &mut dyn FnMut(u32, bool, Option<u32>, Option<u32>),
    manager_check: &mut dyn FnMut(u32) -> bool,
    thread_id: &mut dyn FnMut() -> u32,
    run_search: &mut dyn FnMut() -> Option<u32>,
    consume: &mut dyn FnMut(u32),
) -> bool {
    member_copy(0);
    let p;
    if let Some(r) = a.reference {
        q.t1.reference = Some(r);
        p = r;
        q.t1.is_ref = true;
        q.t1.base = None;
    } else if let Some(bs) = a.base {
        q.t1.base = Some(bs);
        p = bs;
        q.t1.is_ref = false;
        q.t1.reference = None;
    } else {
        return false;
    }
    q.mode_field = mode;
    if q.t1.reference.is_some() && mode == 2 {
        return false;
    }
    q.float_field = f;
    q.field_i7 = i7;
    if mode != 3 {
        if let Some(r) = b.reference {
            q.t2.reference = Some(r);
            q.t2.is_ref = true;
            q.t2.base = None;
        } else if let Some(bs) = b.base {
            q.t2.base = Some(bs);
            q.t2.is_ref = false;
            q.t2.reference = None;
        }
    }
    q.field_i6 = i6;
    out_pos.0 = a.position;
    out_pos.1 = b.position;
    prepare(p, q.t1.is_ref, q.t1.reference, q.t1.base);
    let id = thread_id();
    q.thread_flag = manager_check(id);
    let (r, ok) = match run_search() {
        Some(r) => (Some(r), true),
        None => (q.fallback, false),
    };
    if let Some(r) = r {
        consume(r);
    }
    ok
}

// canon 0x0061dd20: signal the global event manager.
pub fn signal_event(
    manager: Option<&mut (i32, u32)>, // (count, semaphore)
    release: &mut dyn FnMut(u32, i32),
) -> i32 {
    match manager {
        None => 0,
        Some((count, semaphore)) => {
            *count += 1;
            let new_count = *count;
            release(*semaphore, 1);
            new_count
        }
    }
}

// canon 0x0061ddc0: query the global flag.
pub fn flag_query(manager: Option<&u8>) -> bool {
    match manager {
        None => false,
        Some(flag) => *flag != 0,
    }
}

// canon 0x0061fcc0: propagate alpha through a scene graph node.
#[allow(clippy::too_many_arguments)]
pub fn alpha_apply(
    node: Option<u32>,
    value: f32,
    inherited_alpha: f32,
    epsilon: f64,
    scope_enter: &mut dyn FnMut(i32),
    scope_exit: &mut dyn FnMut(),
    as_node: &mut dyn FnMut(u32) -> Option<u32>,
    tile_for: &mut dyn FnMut(Option<u32>) -> Option<u32>,
    parent_of: &mut dyn FnMut(u32) -> Option<u32>,
    trait_nonzero: &mut dyn FnMut(u32, i32) -> bool,
    tile_float: &mut dyn FnMut(u32, i32) -> f32,
    tile_set_bool: &mut dyn FnMut(u32, i32, bool),
    as_geometry: &mut dyn FnMut(u32) -> Option<u32>,
    blend: &mut dyn FnMut(f32, f32) -> f32,
    property_of: &mut dyn FnMut(u32, u32) -> Option<u32>,
    set_alpha: &mut dyn FnMut(u32, f32),
    children_of: &mut dyn FnMut(u32) -> Vec<u32>,
) {
    scope_enter(13);
    if let Some(node) = node {
        alpha_apply_inner(
            node,
            value,
            inherited_alpha,
            epsilon,
            scope_enter,
            scope_exit,
            as_node,
            tile_for,
            parent_of,
            trait_nonzero,
            tile_float,
            tile_set_bool,
            as_geometry,
            blend,
            property_of,
            set_alpha,
            children_of,
        );
    }
    scope_exit();
}

#[allow(clippy::too_many_arguments)]
fn alpha_apply_inner(
    node: u32,
    value: f32,
    inherited_alpha: f32,
    epsilon: f64,
    _scope_enter: &mut dyn FnMut(i32),
    _scope_exit: &mut dyn FnMut(),
    as_node: &mut dyn FnMut(u32) -> Option<u32>,
    tile_for: &mut dyn FnMut(Option<u32>) -> Option<u32>,
    parent_of: &mut dyn FnMut(u32) -> Option<u32>,
    trait_nonzero: &mut dyn FnMut(u32, i32) -> bool,
    tile_float: &mut dyn FnMut(u32, i32) -> f32,
    tile_set_bool: &mut dyn FnMut(u32, i32, bool),
    as_geometry: &mut dyn FnMut(u32) -> Option<u32>,
    blend: &mut dyn FnMut(f32, f32) -> f32,
    property_of: &mut dyn FnMut(u32, u32) -> Option<u32>,
    set_alpha: &mut dyn FnMut(u32, f32),
    children_of: &mut dyn FnMut(u32) -> Vec<u32>,
) {
    let mut p_node = as_node(node);
    let mut current = tile_for(p_node);
    while current.is_none() && p_node.is_some() {
        p_node = parent_of(p_node.unwrap());
        current = tile_for(p_node);
    }
    let p_node = as_node(node);
    let mut scale = inherited_alpha;
    if let Some(tile) = current {
        if trait_nonzero(tile, 4011) {
            tile_set_bool(tile, 4003, !((value.abs()) < 1.0));
            return;
        }
        scale = tile_float(tile, 4009) / 255.0;
    }
    if let Some(geom) = as_geometry(node) {
        let alpha = if (value.abs() as f64) < epsilon {
            0.0
        } else {
            0.0f32.max(blend(value * scale, scale))
        };
        if let Some(prop) = property_of(geom, 3) {
            set_alpha(prop, alpha);
        }
    }
    if let Some(pn) = p_node {
        let recurse = match current {
            None => true,
            Some(tile) => tile_float(tile, 4010) != 9000.0,
        };
        if recurse {
            for child in children_of(pn) {
                // Canon recurses through the full entry point, including
                // its allocation-tag scope.
                alpha_apply(
                    Some(child),
                    value,
                    scale,
                    epsilon,
                    _scope_enter,
                    _scope_exit,
                    as_node,
                    tile_for,
                    parent_of,
                    trait_nonzero,
                    tile_float,
                    tile_set_bool,
                    as_geometry,
                    blend,
                    property_of,
                    set_alpha,
                    children_of,
                );
            }
        }
    }
}

// canon 0x0061e5b0: key-repeat timing check.
pub struct KeyRepeat {
    pub key: i32,
    pub start: u32,
    pub last: u32,
}

pub fn key_repeat(
    k: &mut KeyRepeat,
    rate: f32,
    now: u32,
    initial_delay: f32,
    repeat_interval: f32,
    pressed: &mut dyn FnMut(i32, i32) -> bool,
) -> i32 {
    if !(initial_delay < 0.0) {
        let cleared = (k.key == 0x8000_0001u32 as i32 && !pressed(0xcb, 0))
            || (k.key == 0x8000_0002u32 as i32 && !pressed(0xcd, 0))
            || (k.key == 0x8000_0003u32 as i32 && !pressed(0xc8, 0))
            || (k.key == 0x8000_0004u32 as i32 && !pressed(0xd0, 0));
        if cleared {
            k.key = 0;
        } else {
            let (elapsed, delay) = if k.last == 0 {
                ((now.wrapping_sub(k.start)) as f32, initial_delay)
            } else {
                (
                    (now.wrapping_sub(k.last)) as f32,
                    repeat_interval / rate,
                )
            };
            if !(elapsed < delay) {
                k.last = now;
                return k.key;
            }
        }
    }
    0
}

// canon 0x0060f3a0: one A*-style search run over the open set.
// Nodes live in an arena; links are modelled by open-list membership.
#[derive(Clone, Copy, Default)]
pub struct SearchNode {
    pub heuristic: f32,
    pub parent: Option<usize>,
    pub in_open: bool,
}

pub struct SearchState {
    pub nodes: Vec<SearchNode>,
    pub open: Vec<usize>,
    pub best: Option<usize>,
    pub current: Option<usize>,
    pub yield_flag: bool,
}

pub fn search_step(
    s: &mut SearchState,
    initial: &mut dyn FnMut(&mut SearchState) -> Option<usize>,
    is_goal: &mut dyn FnMut(usize) -> bool,
    neighbours: &mut dyn FnMut(usize, &mut Vec<usize>),
    insert_open: &mut dyn FnMut(&mut SearchState, usize),
    pop_open: &mut dyn FnMut(&mut SearchState) -> Option<usize>,
    sleep: &mut dyn FnMut(u32),
) -> Option<usize> {
    let mut neighbour_list: Vec<usize> = Vec::new();
    s.current = initial(s);
    if s.current.is_none() {
        return None;
    }
    s.best = s.current;
    let mut iterations = 0i32;
    let mut saved = s.current;
    while let Some(current) = s.current {
        if is_goal(current) {
            s.best = Some(current);
            return Some(current);
        }
        neighbour_list.clear();
        neighbours(current, &mut neighbour_list);
        for &node in neighbour_list.iter() {
            // Unlink the node from the open list (canon rewires the links).
            if s.nodes[node].in_open {
                s.nodes[node].in_open = false;
                if let Some(pos) = s.open.iter().position(|&n| n == node) {
                    s.open.remove(pos);
                }
            }
            if s.nodes[current].parent == Some(node) {
                return None;
            }
            s.nodes[node].parent = Some(current);
            insert_open(s, node);
            let candidate = s.nodes[node].heuristic;
            let best_value = s.nodes[s.best.unwrap()].heuristic;
            if candidate < best_value {
                s.best = Some(node);
            }
        }
        if s.yield_flag {
            iterations += 1;
            if iterations == 50 {
                iterations = 0;
                sleep(0);
            }
        }
        saved = s.current;
        s.current = pop_open(s);
    }
    s.current = saved;
    None
}
