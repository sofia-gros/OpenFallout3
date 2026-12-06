//! Band F drafts: block attach, terrain chunk construction, door
//! expansion, record update, height interpolation, quadtree node ctor.

use crate::band_b::HermitePoint;

// canon 0x00611670: attach a terrain block to the scene.
pub struct AttachBlock {
    pub mesh: Option<u32>,
    pub node: Option<u32>,
    pub node_parent: Option<u32>,
    pub old_mesh: Option<u32>,
    pub attached: bool,
    pub high_priority: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn block_attach(
    b: &mut AttachBlock,
    counter_a: &mut i32,
    counter_b: &mut i32,
    remove_from_list: &mut dyn FnMut(),
    detach: &mut dyn FnMut(Option<u32>),
    attach: &mut dyn FnMut(Option<u32>, bool),
    prepare: &mut dyn FnMut(),
    in_list: &mut dyn FnMut() -> bool,
    add_to_list: &mut dyn FnMut(),
) {
    if b.attached {
        return;
    }
    if b.old_mesh.is_some() {
        if b.node.is_some() {
            remove_from_list();
            detach(b.node_parent);
            attach(b.node, true);
        } else {
            remove_from_list();
            detach(b.old_mesh);
            attach(b.mesh, true);
        }
    } else if b.node.is_some() {
        attach(b.node, true);
    } else {
        attach(b.mesh, true);
    }
    if b.high_priority {
        if b.old_mesh.is_some() {
            *counter_b -= 1;
        }
        *counter_a += 1;
    } else {
        if b.old_mesh.is_some() {
            *counter_a -= 1;
        }
        *counter_b += 1;
    }
    prepare();
    if !in_list() {
        add_to_list();
    }
    b.old_mesh = None;
    b.attached = true;
}

// canon 0x006143c0: construct a terrain chunk root.
#[derive(Default)]
pub struct TerrainChunk {
    pub root: u32,
    pub task: Option<u32>,
    pub slots: [Option<u32>; 7],
    pub counter_a: u32,
    pub counter_b: u32,
    pub flag1: bool,
    pub flag2: bool,
    pub flag3: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn terrain_chunk_new(
    root: u32,
    load_context: u32,
    x: i16,
    y: i16,
    scope_enter: &mut dyn FnMut(i32),
    scope_exit: &mut dyn FnMut(),
    root_world: &mut dyn FnMut(u32) -> u32,
    make_task: &mut dyn FnMut(u32, u32, i32, i32, u32) -> u32,
    task_run: &mut dyn FnMut(u32),
    owner: u32,
) -> TerrainChunk {
    scope_enter(0x23);
    let world = root_world(root);
    let task = make_task(owner, world, x as i32, y as i32, load_context);
    task_run(task);
    let c = TerrainChunk {
        root,
        task: Some(task),
        slots: [None; 7],
        counter_a: 0,
        counter_b: 0,
        flag1: false,
        flag2: false,
        flag3: false,
    };
    scope_exit();
    c
}

// canon 0x00615370: forward a source record update.
pub fn record_update(
    root: Option<u32>,
    source_key: &mut dyn FnMut() -> u32,
    source_index: &mut dyn FnMut() -> u32,
    lookup: &mut dyn FnMut(u32, u32) -> Option<u32>,
    apply: &mut dyn FnMut(u32, u32),
) {
    let key = source_key();
    let index = source_index();
    if let Some(root) = root {
        if let Some(record) = lookup(root, index) {
            apply(record, key);
        }
    }
}

// canon 0x0060f660: expand door neighbours for one entry.
#[derive(Clone, Copy, Default)]
pub struct DoorEntry {
    pub base: f32,
    pub weight: f32,
    pub owner: bool,
    pub first: u32,
    pub second: u32,
    pub reference: u32,
    pub position: HermitePoint,
    pub use_position: i32,
}

#[derive(Clone, Copy)]
pub struct DoorRef {
    pub id: u32,
    pub base_form: u32,
    pub position: HermitePoint,
    pub entry_position: HermitePoint,
}

pub struct DoorSearch {
    pub selected: Option<u32>,
    pub origin: HermitePoint,
    pub mode: i32,
    pub limit: f32,
    pub actor: Option<u32>,
    pub filter: i32,
    pub refs: Vec<DoorRef>,
    pub output: Vec<DoorEntry>,
}

#[allow(clippy::too_many_arguments)]
pub fn door_expand(
    s: &mut DoorSearch,
    input: &DoorEntry,
    collect_a: &mut dyn FnMut(u32, &mut Vec<DoorRef>),
    collect_b: &mut dyn FnMut(u32, &mut Vec<DoorRef>),
    disabled: &mut dyn FnMut(u32) -> bool,
    owner_a: &mut dyn FnMut(u32) -> Option<u32>,
    owner_b: &mut dyn FnMut(u32) -> Option<u32>,
    guard_new: &mut dyn FnMut(u32),
    guard_drop: &mut dyn FnMut(),
    access: &mut dyn FnMut(Option<u32>, u32, &mut bool) -> bool,
    door_form: &mut dyn FnMut(u32) -> bool,
    hash_lookup: &mut dyn FnMut(u32, f32, &mut Option<usize>) -> i32,
    entries: &mut Vec<DoorEntry>,
) -> bool {
    s.refs.clear();
    if input.owner {
        collect_a(input.first, &mut s.refs);
    } else {
        collect_b(input.second, &mut s.refs);
    }
    if s.filter != 1 && s.filter != 3 && s.actor.is_none() {
        return true;
    }
    let refs = std::mem::take(&mut s.refs);
    for r in &refs {
        if disabled(r.id) {
            continue;
        }
        // Canon evaluates the A-owner twice when present (condition + value).
        let a = owner_a(r.id);
        let o = if a.is_some() { owner_a(r.id) } else { owner_b(r.id) };
        match s.mode {
            2 => {
                if owner_a(r.id).is_some() {
                    continue;
                }
            }
            1 => {
                if owner_a(r.id).is_some() && owner_a(r.id) != s.selected {
                    continue;
                }
            }
            _ => {}
        }
        guard_new(r.id);
        let mut yes = false;
        let permitted = access(s.actor, r.id, &mut yes);
        let mut penalty = 0.0f32;
        if !permitted || yes {
            match s.filter {
                0 => {
                    guard_drop();
                    continue;
                }
                2 => penalty = 409600.0,
                _ => {}
            }
        }
        if door_form(r.base_form) && s.filter != 3 {
            penalty = 409600.0;
        }
        let pos = r.position;
        let from = if input.use_position != 0 {
            input.position
        } else {
            s.origin
        };
        let dx = from.x - pos.x;
        let dy = from.y - pos.y;
        let dz = from.z - pos.z;
        let distance = (dx * dx + dy * dy + dz * dz).sqrt();
        if s.limit != 0.0 && input.base + distance > s.limit {
            guard_drop();
            continue;
        }
        let score = distance + input.base + penalty;
        owner_b(r.id);
        let mut found: Option<usize> = None;
        let result = hash_lookup(o.unwrap_or(0) as u32, score, &mut found);
        if let Some(slot) = found {
            match result {
                0 => {
                    if owner_a(r.id).is_some() {
                        entries[slot].owner = true;
                        entries[slot].second = 0;
                        entries[slot].first = owner_a(r.id).unwrap_or(0);
                    } else {
                        entries[slot].owner = false;
                        entries[slot].first = 0;
                        entries[slot].second = owner_b(r.id).unwrap_or(0);
                    }
                    entries[slot].weight = 1.0;
                    entries[slot].reference = r.id;
                    entries[slot].position = r.entry_position;
                    s.output.push(entries[slot]);
                }
                1 => {
                    entries[slot].reference = r.id;
                    entries[slot].position = r.entry_position;
                    s.output.push(entries[slot]);
                }
                _ => {}
            }
        }
        guard_drop();
    }
    s.refs = refs;
    true
}
