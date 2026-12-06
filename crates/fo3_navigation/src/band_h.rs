//! Band H drafts (split from band F for the 400-line module rule):
//! height interpolation, quadtree node construction.

use crate::band_b::HermitePoint;

// canon 0x0060d6e0: interpolate node heights between grounded nodes.
#[derive(Clone, Copy, Default)]
pub struct HeightNode {
    pub pos: HermitePoint,
    pub parent: u32,
    pub index: u16,
    pub mark: i32,
}

fn find_flag(flags: &[u8], start: u32, value: u8) -> u32 {
    let mut i = start;
    while (i as usize) < flags.len() {
        if flags[i as usize] == value {
            return i;
        }
        i += 1;
    }
    u32::MAX
}

fn find_flag_n(flags: &[u8], n: u32, start: u32, value: u8) -> u32 {
    let mut i = start;
    while i < n {
        if flags[i as usize] == value {
            return i;
        }
        i += 1;
    }
    u32::MAX
}

fn length_xy(p: HermitePoint) -> f32 {
    (p.x * p.x + p.y * p.y).sqrt()
}

pub fn height_interpolate(
    nodes: &mut [HeightNode],
    start: HermitePoint,
    end: HermitePoint,
    load: &mut dyn FnMut(u32) -> Option<Vec<u32>>,
) {
    let n = nodes.len();
    let mut flags = vec![0u8; n];
    for i in 0..n {
        if let Some(entries) = load(nodes[i].parent) {
            flags[i] = ((entries[nodes[i].index as usize * 4 + 3] >> 9) & 1) as u8;
        }
        nodes[i].mark = 0;
    }
    let mut first = find_flag(&flags, 0, 1);
    while first != u32::MAX {
        let next = find_flag(&flags, first + 1, 0);
        let last = if next == u32::MAX {
            n as u32 - 1
        } else {
            next - 1
        };
        let left = if first == 0 {
            None
        } else {
            Some((first - 1) as usize)
        };
        let right = if last == n as u32 - 1 {
            None
        } else {
            Some((last + 1) as usize)
        };
        if let Some(l) = left {
            nodes[l].mark = 1;
        }
        if let Some(r) = right {
            nodes[r].mark = 2;
        }
        let a = left.map(|l| nodes[l].pos).unwrap_or(start);
        let b = right.map(|r| nodes[r].pos).unwrap_or(end);
        let dz = b.z - a.z;
        let total = length_xy(HermitePoint {
            x: b.x - a.x,
            y: b.y - a.y,
            z: b.z - a.z,
        });
        for j in first..=last {
            let p = nodes[j as usize].pos;
            let distance = length_xy(HermitePoint {
                x: p.x - a.x,
                y: p.y - a.y,
                z: p.z - a.z,
            });
            nodes[j as usize].pos.z = distance * dz / total + a.z;
        }
        if last == n as u32 - 1 {
            break;
        }
        first = find_flag_n(&flags, n as u32, last + 1, 1);
    }
}

// canon 0x00616490: construct a terrain quadtree node.
#[derive(Default)]
pub struct QuadNode {
    pub initialized: bool,
    pub chunk: Option<u32>,
    pub block: Option<u32>,
    pub trees: Option<u32>,
    pub level: u32,
    pub sx: u16,
    pub sy: u16,
    pub within_max: bool,
    pub center: HermitePoint,
    pub radius: f32,
    pub persistent: bool,
    pub children: [Option<Box<QuadNode>>; 4],
    pub split_distance: f32,
    pub morph_start: f32,
    pub morph_end: f32,
    pub parent_position: i32,
    pub state_flag: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn quad_node_new(
    size: u32,
    sx: u16,
    sy: u16,
    persistent: bool,
    parent_radius: Option<f32>,
    max_level: u32,
    min_level: u32,
    split_factor: f32,
    morph_start_factor: f32,
    morph_end_factor: f32,
    global_flag: bool,
    scope_enter: &mut dyn FnMut(i32),
    scope_exit: &mut dyn FnMut(),
    factory: &mut dyn FnMut(u16, u16, u32, bool) -> QuadNode,
) -> QuadNode {
    scope_enter(0x22);
    let mut node = QuadNode {
        initialized: true,
        level: size,
        sx,
        sy,
        persistent,
        ..Default::default()
    };
    node.within_max = size <= max_level;
    let f_size = (size << 12) as f32;
    // Canon promotes to double for the centre/corner computation.
    let center_x = ((sx as i16) as f64 * 4096.0 + f_size as f64 * 0.5) as f32;
    let center_y = ((sy as i16) as f64 * 4096.0 + f_size as f64 * 0.5) as f32;
    let corner_x = ((sx as i16) as f64 * 4096.0) as f32;
    let corner_y = ((sy as i16) as f64 * 4096.0) as f32;
    node.center = HermitePoint {
        x: center_x,
        y: center_y,
        z: 0.0,
    };
    let dx = center_x - corner_x;
    let dy = center_y - corner_y;
    node.radius = (dx * dx + dy * dy).sqrt();
    if size > min_level {
        let half = size >> 1;
        let mid_x = sx.wrapping_add(half as u16);
        let mid_y = sy.wrapping_add(half as u16);
        let child_persistent = global_flag && half == max_level;
        node.children[0] = Some(Box::new(factory(sx, sy, half, child_persistent)));
        node.children[1] = Some(Box::new(factory(sx, mid_y, half, child_persistent)));
        node.children[2] = Some(Box::new(factory(mid_x, sy, half, child_persistent)));
        node.children[3] = Some(Box::new(factory(mid_x, mid_y, half, child_persistent)));
        node.children[0].as_mut().unwrap().parent_position = 1;
        node.children[1].as_mut().unwrap().parent_position = 3;
        node.children[2].as_mut().unwrap().parent_position = 2;
        node.children[3].as_mut().unwrap().parent_position = 4;
        node.split_distance = node.radius * split_factor;
    } else {
        node.split_distance = 0.0;
    }
    match parent_radius {
        Some(pr) => {
            node.morph_start = pr * morph_start_factor;
            node.morph_end = pr * morph_end_factor;
        }
        None => {
            node.morph_start = 1.17549435e-38;
            node.parent_position = 0;
            node.morph_end = 3.402823466e+38;
        }
    }
    node.state_flag = false;
    scope_exit();
    node
}
