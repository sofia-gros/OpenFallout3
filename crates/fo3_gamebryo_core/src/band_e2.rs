//! Band E2 drafts. Seams are closures; no values invented.
use crate::band_a::Point3;
use crate::band_c::{point_add, point_scale, point_sub};

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct SmoothNode {
    pub pos: Point3,
    pub smoothed: Point3,
    pub left: Point3,
    pub right: Point3,
}

fn average_window(
    nodes: &[SmoothNode],
    i: i32,
    offsets: &[i32],
    start: Point3,
    end: Point3,
) -> Point3 {
    let size = nodes.len() as i32;
    let mut avg = Point3::default();
    let mut count: u32 = 0;
    for &offset in offsets {
        let idx = i + offset;
        if idx == -1 {
            count += 1;
            avg = point_add(avg, start);
        } else if idx == size {
            count += 1;
            avg = point_add(avg, end);
        } else if idx >= 0 && idx < size {
            count += 1;
            avg = point_add(avg, nodes[idx as usize].pos);
        }
    }
    if count > 0 {
        let recip = 1.0f32 / count as f32;
        avg.x *= recip;
        avg.y *= recip;
        avg.z *= recip;
        avg
    } else if offsets[0] < 0 {
        start
    } else {
        end
    }
}

fn sqr_xy_length(a: Point3) -> f32 {
    a.x * a.x + a.y * a.y
}

/// Canon 0x00609b20: smooth every node against 4-neighbour window
/// averages, with the endpoint fix-ups and randomness drift.
pub fn smooth_path(
    nodes: &mut [SmoothNode],
    start: Point3,
    end: Point3,
    randomness: f32,
    closest: &mut dyn FnMut(Point3, Point3, Point3, Point3) -> Point3,
    unitize: &mut dyn FnMut(&mut Point3),
) {
    let size = nodes.len();
    for i in 0..size {
        let avg_before = average_window(nodes, i as i32, &[-4, -3, -2, -1], start, end);
        let avg_after = average_window(nodes, i as i32, &[1, 2, 3, 4], start, end);
        let left = nodes[i].left;
        let right = nodes[i].right;
        nodes[i].smoothed = closest(left, right, avg_before, avg_after);
        if nodes[i].smoothed == left || nodes[i].smoothed == right {
            let mut avg_delta = point_sub(avg_after, avg_before);
            unitize(&mut avg_delta);
            let mut seg_delta = point_sub(left, right);
            unitize(&mut seg_delta);
            let dot = avg_delta.x * seg_delta.x + avg_delta.y * seg_delta.y + avg_delta.z * seg_delta.z;
            if i > 0 && dot.abs() > 0.8 {
                let prev = nodes[i - 1].smoothed;
                let d_left = sqr_xy_length(point_sub(left, prev));
                let d_right = sqr_xy_length(point_sub(right, prev));
                nodes[i].smoothed = if d_left < d_right {
                    point_add(point_scale(left, 0.99), point_scale(right, 0.01))
                } else {
                    point_add(point_scale(left, 0.01), point_scale(right, 0.99))
                };
            } else if nodes[i].smoothed == left {
                let delta = point_sub(right, left);
                nodes[i].smoothed = point_add(nodes[i].smoothed, point_scale(delta, 0.01));
            } else if nodes[i].smoothed == right {
                let delta = point_sub(left, right);
                nodes[i].smoothed = point_add(nodes[i].smoothed, point_scale(delta, 0.01));
            }
        }
        let delta = if randomness > 0.0 {
            point_sub(nodes[i].right, nodes[i].smoothed)
        } else {
            point_sub(nodes[i].left, nodes[i].smoothed)
        };
        let magnitude = randomness.abs();
        nodes[i].smoothed = point_add(nodes[i].smoothed, point_scale(delta, magnitude * 0.5));
    }
}

/// Canon 0x0061e0b0: replace the managed object — close the old one with
/// argument 1, create a new one, open it.
pub fn replace_manager(
    current: &mut Option<usize>,
    close: &mut dyn FnMut(usize, i32),
    create: &mut dyn FnMut() -> usize,
    open: &mut dyn FnMut(usize),
) {
    if let Some(old) = *current {
        close(old, 1);
    }
    let new = create();
    *current = Some(new);
    open(new);
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FaceData {
    pub indices: [u16; 3],
    pub flags: u32,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct ManagerData {
    pub vertices: Vec<Point3>,
    pub faces: Vec<FaceData>,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Color4 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

/// Canon 0x00600070: build the debug geometry node. Colour channels are
/// normalised by the observed min/max of the signed-byte field array
/// (127 is the sentinel and is skipped everywhere).
#[allow(clippy::too_many_arguments)]
pub fn build_debug_node(
    values: &[i8],
    radius48: f32,
    center: Point3,
    alpha_const: f32,
    z_step: f64,
    box_const: f32,
    box_const2: f32,
    managers: &[ManagerData],
    create_node: &mut dyn FnMut(u16) -> usize,
    alpha_ctor_base: &mut dyn FnMut(),
    create_alpha: &mut dyn FnMut() -> usize,
    create_material: &mut dyn FnMut() -> usize,
    set_diffuse: &mut dyn FnMut(usize, Point3),
    set_opacity: &mut dyn FnMut(usize, f32),
    attach_property: &mut dyn FnMut(usize, usize),
    reserve_children: &mut dyn FnMut(usize),
    free_null: &mut dyn FnMut(),
    lookup: &mut dyn FnMut(u32) -> Option<(usize, u16)>,
    create_triangle: &mut dyn FnMut(Point3, Point3, Point3, Color4, i32) -> usize,
    attach: &mut dyn FnMut(usize, usize, i32),
    create_sphere: &mut dyn FnMut(f32, i32, Color4) -> usize,
    set_geom_pos: &mut dyn FnMut(usize, Point3),
    create_box: &mut dyn FnMut(f32, f32, f32, i32, i32, Color4) -> usize,
    prepare: &mut dyn FnMut(usize),
    add_to_system: &mut dyn FnMut(usize, i32, i32),
    finalize_a: &mut dyn FnMut(usize),
    finalize_b: &mut dyn FnMut(usize, f32),
) -> usize {
    let root = create_node(0);
    let alpha = create_alpha();
    alpha_ctor_base();
    let mut alpha_flags: u16 = 0xec;
    alpha_flags |= 1;
    let _ = alpha_flags;
    let material = create_material();
    set_diffuse(material, Point3 { x: 1.0, y: 1.0, z: 1.0 });
    set_opacity(material, 0.75);
    attach_property(root, alpha);
    attach_property(root, material);
    let count = values.len();
    let mut maximum: i8 = -127;
    let mut minimum: i8 = 127;
    for &value in values {
        if value != 127 {
            if maximum <= value {
                maximum = value;
            }
            if minimum >= value {
                minimum = value;
            }
        }
    }
    reserve_children(count + 10);
    for i in 0..count {
        free_null();
        let (mgr, id) = match lookup(i as u32) {
            Some(pair) => pair,
            None => continue,
        };
        let value = values[i];
        if value == 127 {
            continue;
        }
        let red = if value < 0 { 0.5 * (value as f32 / minimum as f32) + 0.5 } else { 0.0 };
        let green = if value > 0 { 0.5 * (value as f32 / maximum as f32) + 0.5 } else { 0.0 };
        let color = Color4 { r: red, g: green, b: 0.0, a: alpha_const };
        let manager = &managers[mgr];
        let face = &manager.faces[id as usize];
        if (face.flags >> 5) & 1 == 0 {
            let mut points = [Point3::default(); 3];
            let mut j = 0usize;
            loop {
                points[j] = manager.vertices[face.indices[j] as usize];
                points[j].z += 5.0;
                j += 1;
                if j >= 3 {
                    break;
                }
            }
            let geom = create_triangle(points[0], points[1], points[2], color, 1);
            attach(root, geom, 1);
        }
    }
    if radius48 != 0.0 {
        let extra = create_node(0);
        let color2 = Color4 { r: 1.0, g: 1.0, b: 0.0, a: 0.5 };
        for j in 0..5u32 {
            let geom = create_sphere(radius48, 0x24, color2);
            set_geom_pos(
                geom,
                Point3 {
                    x: center.x,
                    y: center.y,
                    z: (center.z as f64 + j as f32 as f64 * z_step) as f32,
                },
            );
            attach(extra, geom, 1);
        }
        let geom = create_box(box_const, box_const, box_const2, 10, 10, color2);
        set_geom_pos(geom, center);
        attach(extra, geom, 1);
        prepare(extra);
        add_to_system(extra, 0, 0);
        attach(root, extra, 1);
    }
    finalize_a(root);
    finalize_b(root, 0.0);
    root
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct ElemList {
    pub data: Option<Vec<usize>>,
    pub count: u32,
    pub cap: u32,
}

/// Canon 0x00615b90: focus-change handler — global handover, owner
/// movement calls, and the element re-validation sweep.
#[allow(clippy::too_many_arguments)]
pub fn focus_change(
    self_id: usize,
    owner: Option<usize>,
    list: &mut ElemList,
    pos: Point3,
    flags_in: u32,
    global_ready: bool,
    context_present: bool,
    current: &mut Option<usize>,
    other_owner: Option<usize>,
    global_other_present: bool,
    global68: bool,
    global54: bool,
    global_count: u32,
    convert: &mut dyn FnMut(f32),
    init_tmp: &mut dyn FnMut(),
    set_mode: &mut dyn FnMut(usize, i32),
    refresh_other: &mut dyn FnMut(),
    move_to: &mut dyn FnMut(usize, Point3, bool),
    after_move: &mut dyn FnMut(),
    move_alt: &mut dyn FnMut(usize, Point3, bool),
    finalize: &mut dyn FnMut(usize, Point3),
    elem_value: &mut dyn FnMut(usize) -> i32,
    elem_key: &mut dyn FnMut(usize) -> i32,
    find: &mut dyn FnMut(usize, i32) -> Option<usize>,
    apply_found: &mut dyn FnMut(usize, i32, i32),
    free_list: &mut dyn FnMut(),
    realloc_list: &mut dyn FnMut(u32, i32),
    list_destroy: &mut dyn FnMut(),
    flag28: &mut u8,
) {
    if global_ready && context_present {
        let pt = pos;
        convert(0.0);
        init_tmp();
        let flags = flags_in | 1;
        if let Some(cur) = *current {
            if cur != self_id {
                *current = Some(self_id);
                if let Some(other_owner_id) = other_owner {
                    set_mode(other_owner_id, 7);
                }
                if global_other_present {
                    refresh_other();
                }
            }
        }
        *current = Some(self_id);
        if let Some(owner_id) = owner {
            let a = flags & 1 != 0;
            let b = flags & 2 != 0;
            let c = flags & 4 != 0;
            let d = flags & 8 != 0;
            if a {
                move_to(owner_id, pt, c);
                after_move();
                if global68 {
                    move_alt(owner_id, pt, b);
                }
            }
            if d && global54 {
                finalize(owner_id, pt);
                if global_count > 0 {
                    let n = list.count;
                    if n > 0 {
                        let mut local: Vec<usize> = Vec::new();
                        for i in 0..n as usize {
                            let elem = list.data.as_ref().expect("list data")[i];
                            let value = elem_value(elem);
                            let key = elem_key(elem);
                            let found = find(owner_id, key);
                            match found {
                                Some(found_id) => apply_found(found_id, value, 1),
                                None => local.push(elem),
                            }
                        }
                        if list.data.is_some() {
                            free_list();
                            list.data = None;
                            list.cap = 0;
                            list.count = 0;
                        }
                        if !local.is_empty() {
                            let m = local.len() as u32;
                            realloc_list(m, 1);
                            list.data = Some(local.clone());
                            list.count = m;
                            list.cap = m;
                        }
                        list_destroy();
                    }
                }
            }
        }
    }
    *flag28 = 0;
}
