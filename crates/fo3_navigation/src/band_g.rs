//! Band G drafts: menu input transition, sphere detour insertion,
//! menu hiding, item release, raycast setup, request deserialisation.

use crate::band_b::HermitePoint;

// canon 0x0061f550: menu input-state transition.
pub struct InputRefs {
    pub first: u8,
    pub second: u8,
}

#[allow(clippy::too_many_arguments)]
pub fn menu_input_transition(
    state: &mut u32,
    input_held: &mut bool,
    closing: bool,
    show_movie: bool,
    movie_flags: &mut u32,
    pending: &mut u32,
    waiting: &mut bool,
    refs: &mut InputRefs,
    global_a: bool,
    global_b: bool,
    active_present: bool,
    active_check: bool,
    scope_enter: &mut dyn FnMut(i32),
    scope_exit: &mut dyn FnMut(),
    current_clip: &mut dyn FnMut() -> u32,
    pre_step: &mut dyn FnMut(),
    clip_reset: &mut dyn FnMut(u32),
    movie_float: &mut dyn FnMut(i32, f32, bool),
    movie_text: &mut dyn FnMut(i32, &str, bool),
    movie_enable: &mut dyn FnMut(bool),
    global_call: &mut dyn FnMut(i32, i32, i32),
    secondary: &mut dyn FnMut(bool) -> Option<u32>,
    secondary_call: &mut dyn FnMut(u32),
    group_acquire: &mut dyn FnMut(u32, bool),
    group_release: &mut dyn FnMut(u32, bool),
    clip_text: &str,
) {
    scope_enter(0xd);
    let current = current_clip();
    pre_step();
    if *state == 3 && !closing {
        clip_reset(current);
        *state = 5;
        if !global_a || global_b || show_movie {
            *movie_flags &= !1u32;
            movie_float(0xfa3, 1.0, true);
        }
        movie_text(0xfcc, clip_text, true);
        movie_enable(true);
        global_call(0, 0, 0);
        *pending = 0;
        if global_a && !global_b && !show_movie {
            *waiting = false;
        }
        if let Some(sec) = secondary(false) {
            secondary_call(sec);
        }
        refs.first = refs.first.wrapping_add(1);
        group_acquire(0x4000_0000, true);
        refs.second = refs.second.wrapping_add(1);
        group_acquire(6, true);
    } else if *state == 5 {
        *state = 2;
    }
    if *state == 1 {
        if active_present && active_check {
            if !*input_held {
                *input_held = true;
                refs.first = refs.first.wrapping_add(1);
                group_acquire(0x4000_0000, true);
                refs.second = refs.second.wrapping_add(1);
                group_acquire(6, true);
            }
        } else if *input_held {
            *input_held = false;
            if refs.second != 0 {
                refs.second -= 1;
                group_release(6, true);
            }
            if refs.first != 0 {
                refs.first -= 1;
                group_release(0x4000_0000, true);
            }
        }
    }
    scope_exit();
}

// canon 0x0060d9f0: insert sphere detour points into a path entry list.
#[derive(Clone, Copy, Default)]
pub struct DetourEntry {
    pub point: HermitePoint,
    pub parent: u32,
}

#[derive(Clone, Copy)]
pub struct Sphere {
    pub point: HermitePoint,
    pub radius: f32,
}

fn distance2(a: HermitePoint, b: HermitePoint) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    dx * dx + dy * dy + dz * dz
}

#[allow(clippy::too_many_arguments)]
pub fn sphere_detour(
    entries: &mut Vec<DetourEntry>,
    inputs: Option<&[Sphere]>,
    hit: &mut dyn FnMut(HermitePoint, HermitePoint, &Sphere) -> bool,
    tangents: &mut dyn FnMut(&Sphere, HermitePoint) -> Option<(HermitePoint, HermitePoint)>,
    check_a: &mut dyn FnMut(HermitePoint) -> bool,
    check_b: &mut dyn FnMut(HermitePoint, HermitePoint) -> bool,
) {
    let inputs = match inputs {
        Some(i) => i,
        None => return,
    };
    let spheres: Vec<Sphere> = inputs.to_vec();
    for sphere in &spheres {
        let mut j = 0usize;
        while j + 1 < entries.len() {
            // Canon iterates j in 0..len-1; insertions change the length.
            if j >= entries.len() - 1 {
                break;
            }
            let a = entries[j].point;
            let b = entries[j + 1].point;
            if !hit(a, b, sphere) {
                j += 1;
                continue;
            }
            let first_points = match tangents(sphere, a) {
                Some(pair) => [pair.0, pair.1],
                None => [a, a],
            };
            let mut check = |from: HermitePoint, to: HermitePoint| -> bool {
                check_a(to) && check_b(from, to)
            };
            let first_valid = [check(a, first_points[0]), check(a, first_points[1])];
            let mut k = j + 1;
            while k < entries.len() {
                let pt = entries[k].point;
                if !((distance2(pt, sphere.point) as f64) < (sphere.radius as f64 * sphere.radius as f64)) {
                    break;
                }
                k += 1;
            }
            if k >= entries.len() {
                j += 1;
                continue;
            }
            let second_points = match tangents(sphere, entries[k].point) {
                Some(pair) => [pair.0, pair.1],
                None => {
                    j += 1;
                    continue;
                }
            };
            let kv = entries[k].point;
            let second_valid = [check(kv, second_points[0]), check(kv, second_points[1])];
            let cross1 = first_valid[0] && second_valid[1];
            let cross2 = first_valid[1] && second_valid[0];
            if !cross1 && !cross2 {
                j = k;
                continue;
            }
            let (ib, ia) = if cross1 && cross2 {
                let dist1 = distance2(first_points[0], second_points[1]);
                let dist2 = distance2(first_points[1], second_points[0]);
                if dist1 < dist2 {
                    (0, 1)
                } else {
                    (1, 0)
                }
            } else if cross1 {
                (0, 1)
            } else {
                (1, 0)
            };
            let parent = entries[j].parent;
            if k > j + 1 {
                entries.drain((j + 1)..k);
            }
            entries.insert(
                j + 1,
                DetourEntry {
                    point: first_points[ib],
                    parent,
                },
            );
            entries.insert(
                j + 2,
                DetourEntry {
                    point: second_points[ia],
                    parent,
                },
            );
            break;
        }
    }
}

// canon 0x0061aef0: hide the four main menus.
#[allow(clippy::too_many_arguments)]
pub fn hide_menus(
    state: Option<(bool, u32)>, // (active, state handle)
    lookup: &mut dyn FnMut(i32) -> Option<u32>,
    hide: &mut dyn FnMut(u32),
    global_call: &mut dyn FnMut(),
    other: Option<(u32, u32)>, // (handle, flags)
    other_call: &mut dyn FnMut(i32),
    state_call: &mut dyn FnMut(u32, i32),
) {
    let (active, handle) = match state {
        Some((a, h)) if a => (a, h),
        _ => return,
    };
    let _ = active;
    for id in [1003, 1002, 1035, 1023] {
        if let Some(el) = lookup(id) {
            hide(el);
        }
    }
    if state.is_some() && state.unwrap().0 {
        global_call();
    }
    if let Some((_, flags)) = other {
        if flags & 1 != 0 {
            other_call(1);
        }
    }
    state_call(handle, 0);
}

// canon 0x00613be0: release an item's two resources.
pub struct ReleaseItem {
    pub inner_table: (u32, u32), // (slot00, slot0C as controller handle)
    pub guard_a: i32,
    pub guard_b: i32,
    pub resource_a: Option<u32>,
    pub target_a: Option<u32>,
    pub resource_b: Option<u32>,
    pub target_b: Option<u32>,
}

#[allow(clippy::too_many_arguments)]
pub fn item_release(
    item: &mut ReleaseItem,
    global_byte: u8,
    flag: bool,
    manager_sub: Option<u32>,
    notify: &mut dyn FnMut(u32, u32, u32, u32),
    controller_release: &mut dyn FnMut(u32, u32),
    resource_release: &mut dyn FnMut(u32, i32),
) {
    if global_byte == 0 && !flag {
        return;
    }
    if item.guard_a != 0 {
        if let Some(res) = item.resource_a {
            if let Some(sub) = manager_sub {
                notify(sub, res, item.inner_table.0, item.inner_table.1);
            }
            if let Some(target) = item.target_a {
                controller_release(item.inner_table.1, target);
            }
            resource_release(res, 1);
            item.resource_a = None;
        }
    }
    if item.guard_b != 0 {
        if let Some(res) = item.resource_b {
            if let Some(sub) = manager_sub {
                notify(sub, res, item.inner_table.0, item.inner_table.1);
            }
            if let Some(target) = item.target_b {
                controller_release(item.inner_table.1, target);
            }
            resource_release(res, 1);
            item.resource_b = None;
        }
    }
}

// canon 0x00603d70: set up a raycast query object.
pub struct RaycastSetup {
    pub field78: u32,
    pub field7c: Option<u32>,
    pub obj80_field24: i32,
    pub obj80_field_a0: u32,
    pub obj80_field_a4: Option<u32>,
    pub obj80_field_a8: Option<u32>,
}

pub fn raycast_setup(
    s: &mut RaycastSetup,
    inner: u32,
    global_ref: Option<u32>,
    resolve_res: &mut dyn FnMut(u32) -> Option<(u8, u32)>, // (flags, res handle)
    sub_ref: &mut dyn FnMut(u32) -> Option<u32>,
    init: &mut dyn FnMut(),
    create_a: &mut dyn FnMut() -> u32,
    create_b: &mut dyn FnMut() -> u32,
) -> bool {
    let (flags, res) = match resolve_res(inner) {
        Some(v) => v,
        None => return false,
    };
    let reference = if flags & 1 != 0 {
        sub_ref(res)
    } else {
        global_ref
    };
    s.field7c = reference;
    if reference.is_none() {
        return false;
    }
    init();
    let _a = create_a();
    s.obj80_field24 = 0x30026;
    s.obj80_field_a0 = s.field78;
    let b = create_b();
    s.obj80_field_a8 = None;
    s.obj80_field_a4 = Some(b);
    true
}

// canon 0x00601a10: read a pathing request from a load buffer.
// Reads are logged through the `read` seam as (field name, byte size).
#[allow(clippy::too_many_arguments)]
pub fn request_read(
    read_location: &mut dyn FnMut(&str),
    read: &mut dyn FnMut(&str, u32),
    version: &mut dyn FnMut() -> u8,
    read_count: &mut dyn FnMut() -> u32,
    create_array: &mut dyn FnMut(),
    resize_array: &mut dyn FnMut(u32, bool),
    read_node: &mut dyn FnMut(u32),
) {
    read_location("start");
    read_location("goal");
    for (name, size) in [
        ("f68", 4),
        ("f6c", 4),
        ("f70", 4),
        ("f74", 4),
        ("f78", 4),
        ("f88", 4),
        ("f8c", 4),
        ("f99", 1),
        ("f98", 1),
        ("f9a", 1),
        ("f9b", 1),
        ("f9c", 1),
        ("f9d", 1),
    ] {
        read(name, size);
    }
    if version() >= 13 {
        read("f9f", 1);
    }
    if version() >= 15 {
        read("f90", 4);
        read("fa0", 1);
        read("fa1", 1);
    }
    if version() >= 18 {
        read("avoid_center", 12);
        read("fa2", 1);
        read("fa3", 1);
        read("fa4", 1);
        read("fa8", 4);
    }
    if version() >= 20 {
        read("f9e", 1);
    }
    if version() >= 21 {
        read("fac", 1);
    }
    let count = read_count();
    if count > 0 {
        create_array();
        resize_array(count, true);
        for i in 0..count {
            read_node(i);
        }
    }
}
