//! Band C drafts: path point evaluation, serialisation, search run,
//! tile sweep, cell refresh, fade reset.

use crate::band_b::{HermiteEndpoint, HermitePoint};

// canon 0x00605d50: evaluate the path point at parameter t.
pub struct PathKey {
    pub point: HermitePoint,
    pub tangent: HermitePoint,
}

pub fn path_point(keys: &[PathKey], t: f32) -> HermitePoint {
    let index = t as u32;
    let fraction = t - index as f32;
    let last_index = keys.len() as i64 - 1;
    if index as i64 >= last_index {
        return keys[last_index as usize].point;
    }
    let first = &keys[index as usize];
    let last = &keys[index as usize + 1];
    // Weights use the double constants 3.0 and -2.0 in canon.
    let t2 = fraction * fraction;
    let t3 = t2 * fraction;
    let end_w = (3.0f64 * t2 as f64 + -2.0f64 * t3 as f64) as f32;
    let start_w = 1.0f32 - end_w;
    let end_tan_w = t3 - t2;
    let start_tan_w = end_tan_w - t2 + fraction;
    HermitePoint {
        x: start_tan_w * first.tangent.x
            + start_w * first.point.x
            + last.point.x * end_w
            + last.tangent.x * end_tan_w,
        y: start_tan_w * first.tangent.y
            + start_w * first.point.y
            + last.point.y * end_w
            + last.tangent.y * end_tan_w,
        z: first.point.z * start_w
            + 0.0 * start_tan_w
            + last.point.z * end_w
            + 0.0 * end_tan_w,
    }
}

// canon 0x00606700: serialise the owner record to a stream.
#[allow(clippy::too_many_arguments)]
pub fn serialize_owner(
    flag_byte: u8,
    field_a: u32,
    field_b: u32,
    items_a: &[u32],
    items_b: &[u32],
    values: &[u32],
    write_bytes: &mut dyn FnMut(&[u8], i32),
    write_count: &mut dyn FnMut(u32),
    write_item_a: &mut dyn FnMut(u32),
    write_item_b: &mut dyn FnMut(u32),
    write_value: &mut dyn FnMut(u32, i32),
) {
    write_bytes(&flag_byte.to_le_bytes(), 0);
    write_bytes(&field_a.to_le_bytes(), 0);
    write_bytes(&field_b.to_le_bytes(), 0);
    write_count(items_a.len() as u32);
    for it in items_a {
        write_item_a(*it);
    }
    write_count(items_b.len() as u32);
    for it in items_b {
        write_item_b(*it);
    }
    // Canon constructs a fresh local array here whose count is 0.
    write_count(0);
    write_count(values.len() as u32);
    for v in values {
        write_value(*v, 0);
    }
}

// canon 0x0060ebd0: run a prepared search.
pub struct SearchRun {
    pub src_radius: f32,
    pub stored_src: u32,
    pub stored_start: HermitePoint,
    pub stored_goal: HermitePoint,
    pub stored_list_a: u32,
    pub stored_list_b: u32,
    pub stored_mode: i32,
    pub stored_out: u32,
}

#[allow(clippy::too_many_arguments)]
pub fn search_run(
    s: &mut SearchRun,
    src: u32,
    src_radius: f32,
    list_a_id: u32,
    list_b_id: u32,
    list_a_items: &[u32],
    list_a_count: u32,
    list_b_count: u32,
    start: HermitePoint,
    goal: HermitePoint,
    mode: i32,
    out_list: u32,
    out_count: u32,
    flag: bool,
    clone_node: &mut dyn FnMut(u32) -> u32,
    place: &mut dyn FnMut(&HermitePoint, u32),
    set_cap: &mut dyn FnMut(usize, u32),
    clear: &mut dyn FnMut(usize),
    phase1: &mut dyn FnMut(),
    phase2: &mut dyn FnMut(),
    phase3: &mut dyn FnMut() -> bool,
    cleanup: &mut dyn FnMut(),
    global_a: &mut dyn FnMut(),
    global_b: &mut dyn FnMut(),
    step_a: &mut dyn FnMut(),
    step_b: &mut dyn FnMut(),
    step_c: &mut dyn FnMut(),
    finish: &mut dyn FnMut(i32, i32),
    finish2: &mut dyn FnMut(),
) -> bool {
    s.stored_src = src;
    s.stored_start = start;
    s.stored_goal = goal;
    s.stored_list_a = list_a_id;
    s.stored_list_b = list_b_id;
    s.stored_mode = mode;
    s.stored_out = out_list;
    s.src_radius = src_radius;
    if list_a_count == 1 {
        let cloned = clone_node(list_a_items[0]);
        place(&start, cloned);
        let cloned = clone_node(list_a_items[0]);
        place(&goal, cloned);
        return true;
    }
    for i in 0..5 {
        set_cap(i, list_b_count * 2);
    }
    for i in 0..5 {
        clear(i);
    }
    phase1();
    phase2();
    let r = phase3();
    cleanup();
    global_a();
    global_b();
    step_a();
    step_b();
    step_c();
    if flag || out_count == 0 {
        finish(1, 1);
        finish2();
    }
    r
}

// canon 0x0061cfd0: sweep the tile list, deleting non-essential menus.
#[allow(clippy::too_many_arguments)]
pub fn tile_sweep(
    tiles: Vec<Option<u32>>,
    set_busy: &mut dyn FnMut(bool),
    root_of: &mut dyn FnMut(u32) -> Option<u32>,
    id_of: &mut dyn FnMut(u32) -> i32,
    cast_check: &mut dyn FnMut(u32) -> bool,
    global_call: &mut dyn FnMut(),
    keep_check: &mut dyn FnMut() -> bool,
    remove_value: &mut dyn FnMut(u32) -> u32,
    find_pos: &mut dyn FnMut(u32) -> Option<usize>,
    remove_at: &mut dyn FnMut(usize) -> u32,
    delete: &mut dyn FnMut(u32),
) {
    set_busy(true);
    for tile in tiles.into_iter().flatten() {
        let root = match root_of(tile) {
            Some(r) => r,
            None => continue,
        };
        match id_of(root) {
            1002 | 1003 | 1004 | 1007 | 1023 | 1035 => {}
            1060 => {
                if cast_check(root) {
                    global_call();
                }
                let removed = remove_value(tile);
                delete(removed);
            }
            1013 => {
                if keep_check() {
                    let removed = remove_value(tile);
                    delete(removed);
                }
            }
            _ => {
                let target = match find_pos(tile) {
                    Some(pos) => remove_at(pos),
                    None => tile,
                };
                delete(target);
            }
        }
    }
    set_busy(false);
}

// canon 0x00610f70: refresh the cell-load task (variant A).
#[allow(clippy::too_many_arguments)]
pub fn cell_refresh_a(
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
    make_task: &mut dyn FnMut(u32, u32, i32, i32, i32, bool, i32) -> u32,
    task_start: &mut dyn FnMut(u32),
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
    let new_task = make_task(owner, world, x as i32, y as i32, level, false, 1);
    *task = Some(new_task);
    task_start(new_task);
    flags[0] = false;
    flags[1] = false;
    flags[3] = true;
    flags[2] = false;
    scope_exit();
}

// canon 0x0061e9c0: reset the four fade resources once.
pub fn fade_reset(
    flag: &mut u8,
    resource_a: &mut dyn FnMut() -> Option<u32>,
    resource_b: &mut dyn FnMut() -> Option<u32>,
    resource_c: &mut dyn FnMut() -> Option<u32>,
    resource_d: &mut dyn FnMut() -> Option<u32>,
    float_set: &mut dyn FnMut(u32, i32, f32, i32),
    pair_call: &mut dyn FnMut(i32, i32, i32, i32),
    refresh: &mut dyn FnMut(),
) {
    if *flag == 0 {
        return;
    }
    if let Some(r) = resource_a() {
        float_set(r, 0xFA3, 0.0, 1);
    }
    if let Some(r) = resource_b() {
        float_set(r, 0xFA3, 0.0, 1);
    }
    if let Some(r) = resource_c() {
        float_set(r, 0xFA3, 0.0, 1);
    }
    if let Some(r) = resource_d() {
        float_set(r, 0xFA3, 0.0, 1);
    }
    pair_call(0, 0, 4, 0x3EB);
    refresh();
    *flag = 0;
}

pub type Endpoints = (HermiteEndpoint, HermiteEndpoint);
