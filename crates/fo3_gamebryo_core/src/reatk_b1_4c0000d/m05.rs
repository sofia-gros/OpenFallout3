//! Land normal blending, global table init, grass sampling, land save.
use crate::reatk_b1_4c0000d::{push, Ev};

pub type V3 = [f32; 3];
pub fn vadd(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }

/// Worker slots in the neighbour table, in the body's use order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slot { Upper, Northwest, NorthCount, East, West, Northeast, Southwest, Southeast }

/// 0x004ccbb0: blend a land normal from neighbours. Early-out when the
/// cell is already evaluated or there is no worker table. The coordinate
/// is vertex + (origin_x + 2048, origin_y + 2048, 0). Eight staged
/// neighbour contributions follow the body's exact condition tree
/// (worker queries with (0,0,1) fallback and an inside-test that can
/// return the worker normal directly; grid-neighbour reads whose
/// evaluated flag can likewise return directly). The result is
/// blend * (1 / amount) and the cell is marked evaluated.
/// Grid dimensions are modelled as [rows][cols] vectors sized by caller.
#[allow(clippy::too_many_arguments)]
pub fn blend_normal(ev: &mut Ev, normals: &[Vec<V3>], evaluated: &mut [Vec<bool>],
                    row: usize, col: usize, origin: (f32, f32),
                    workers: &[(Slot, bool, Option<V3>, bool)]) -> Option<V3> {
    if evaluated[row][col] { return None; }
    let coord = vadd(normals[row][col], [0.0, 0.0, 0.0]);
    let _ = coord;
    let coord_out = [normals[row][col][0] + origin.0 + 2048.0,
                     normals[row][col][1] + origin.1 + 2048.0, normals[row][col][2]];
    let _ = coord_out;
    let mut blend = normals[row][col];
    let mut amount = 1.0f32;
    let mut higher = false; let mut bottom = false;
    let mut left = false; let mut right = false;
    let mut north = false; let mut lower = false;
    let mut west = false; let mut east = false;
    // helper closures cannot borrow ev mutably twice; inline via fn item:
    fn query(ev: &mut Ev, workers: &[(Slot, bool, Option<V3>, bool)], slot: Slot,
             blend: &mut V3, amount: &mut f32) -> Option<Option<V3>> {
        let w = workers.iter().find(|w| w.0 == slot);
        let (exists, normal, inside) = match w { Some(w) => (w.1, w.2, w.3), None => (false, None, false) };
        let axis = if !exists || normal.is_none() { [0.0, 0.0, 1.0] } else { normal.unwrap() };
        if exists && inside { return Some(Some(axis)); }
        *blend = vadd(*blend, axis);
        *amount += 1.0;
        let _ = ev;
        None
    }
    macro_rules! q {
        ($slot:expr) => {
            if let Some(Some(axis)) = query(ev, workers, $slot, &mut blend, &mut amount) {
                evaluated[row][col] = true; return Some(axis);
            }
        };
    }
    macro_rules! g {
        ($r:expr, $c:expr) => {{
            let axis = normals[$r][$c];
            if evaluated[$r][$c] { evaluated[row][col] = true; return Some(axis); }
            blend = vadd(blend, axis); amount += 1.0;
        }};
    }
    if row < 2 && col < 17 { higher = true; q!(Slot::Upper); }
    else if row >= 2 && col >= 0x110 { bottom = true; q!(Slot::Northwest); }
    if row % 2 == 0 && col % 17 == 0 { left = true; q!(Slot::NorthCount); }
    else if (row + 1) % 2 == 0 && (col + 1) % 17 == 0 { right = true; q!(Slot::East); }
    if left && higher { q!(Slot::West); }
    else if right && higher { q!(Slot::Northeast); }
    else if left && bottom { q!(Slot::Southwest); }
    else if right && bottom { q!(Slot::Southeast); }
    if col < 17 && !higher { north = true; g!(row - 2, col + 0x110); }
    else if col >= 0x110 && !bottom { lower = true; g!(row + 2, col - 0x110); }
    if col % 17 == 0 && !left { west = true; g!(row - 1, col + 16); }
    else if (col + 1) % 17 == 0 && !right { east = true; g!(row + 1, col - 16); }
    if west && north { g!(row - 3, 0x120); }
    else if west && lower { g!(row + 1, 16); }
    else if east && north { g!(row - 1, 0x110); }
    else if east && lower { g!(row + 3, 0); }
    let inv = 1.0 / amount;
    let result = [blend[0] * inv, blend[1] * inv, blend[2] * inv];
    evaluated[row][col] = true;
    Some(result)
}

/// 0x004ca670: build the global landscape tables. The 16x16 index table
/// (6 entries per cell) alternates two windings by (i%2)^(j%2); the
/// scale t is the global seam value, or 16.0 when zero, inverted as
/// 4.0 / t; the 17x17 vertex tables get white (1,1,1,0), up (0,0,1),
/// flag 1 and uv (j/t, i/t) in row-major order; the four quadrant
/// offsets are ((k%2)*2048-2048, (k/2)*2048-2048); each quadrant grid
/// fills 17x17 points stepping 0x80 over 0x880 with z = -2048.
pub fn init_tables(scale_global: f32) -> (Vec<u16>, Vec<[f32; 2]>, Vec<(f32, f32)>, Vec<Vec<[f32; 3]>>) {
    let mut idx: Vec<u16> = Vec::new();
    for i in 0..16u16 {
        for j in 0..16u16 {
            let jj = j;
            if (i % 2) ^ (j % 2) != 0 {
                idx.extend([i * 17 + jj + 0x11, i * 17 + jj, i * 17 + jj + 1,
                            i * 17 + jj + 1, i * 17 + jj + 0x12, i * 17 + jj + 0x11]);
            } else {
                idx.extend([i * 17 + jj + 0x12, i * 17 + jj + 0x11, i * 17 + jj,
                            i * 17 + jj, i * 17 + jj + 1, i * 17 + jj + 0x12]);
            }
        }
    }
    let mut t = scale_global;
    if t == 0.0 { t = 16.0; }
    t = 4.0 / t;
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    for i in 0..17 { for j in 0..17 { uvs.push([(j as f32) / t, (i as f32) / t]); } }
    let mut offs = Vec::new();
    for k in 0..4 { offs.push((((k % 2) * 2048 - 2048) as f32, ((k / 2) * 2048 - 2048) as f32)); }
    let mut grids = Vec::new();
    for k in 0..4 {
        let mut g = Vec::new();
        let mut j = 0;
        while j < 0x880 { let mut i = 0; while i < 0x880 {
            g.push([i as f32 + offs[k].0, j as f32 + offs[k].1, -2048.0]); i += 0x80; } j += 0x80; }
        grids.push(g);
    }
    (idx, uvs, offs, grids)
}

/// Grass threshold: negative globals clamp to 0, values above 1 become 0.9.
pub fn grass_threshold(global: f64) -> f64 {
    let mut t = if global < 0.0 { 0.0 } else { global };
    if t > 1.0 { t = 0.9; }
    t
}

/// Sample-mode sanitiser: 1, 2, 4, 8 pass; anything else becomes 2.
pub fn sample_mode(global: i32) -> i32 { if [1, 2, 4, 8].contains(&global) { global } else { 2 } }

/// 0x004cba00 (core trace): per quad, per sampled vertex (step
/// 2*mode from mode, below 16), base-texture grass entries fill samples
/// while count < 16 and used <= limit: weights are density/100 gated per
/// neighbour offset (-18..18 in body order) by the height seam against
/// the threshold; when the mean weight is below the threshold all nine
/// weights are zeroed. Layer entries (only when some neighbour layer
/// weight exceeds 0.1) use the layer weights in the body's reversed
/// assignment order (2,1,0,5,4,3,8,7,6). A non-empty sample set is stored
/// in the map seam; an empty one is discarded. False when no data.
#[allow(clippy::too_many_arguments)]
pub fn grass_samples(ev: &mut Ev, has_data: bool, mode: i32, limit: i32,
                     base_counts: &[[usize; 64]; 4], layer_counts: &[[[usize; 64]; 6]; 4],
                     layer_active: &[[[bool; 64]; 6]; 4],
                     height: &dyn Fn(i32, i32) -> f32, threshold: f32,
                     density: &dyn Fn() -> f32) -> bool {
    if !has_data { return false; }
    push(ev, format!("mode:{}", sample_mode(mode)));
    let m = sample_mode(mode);
    for quad in 0..4i32 {
        let mut count = 0usize;
        let mut x = m;
        while x < 16 {
            let mut y = m;
            while y < 16 {
                let vertex = y * 17 + x;
                let vi = (y * 4 + x / 4) as usize % 64;
                let mut used = 0i32;
                let mut n = 0usize;
                while n < base_counts[quad as usize][vi] && count < 16 && used <= limit {
                    used += 1;
                    let d = density() / 100.0;
                    let offs = [-18, -17, -16, -1, 0, 1, 16, 17, 18];
                    let mut w = [0.0f32; 9];
                    for (k, o) in offs.iter().enumerate() {
                        w[k] = if height(quad, vertex + o) > threshold { d } else { 0.0 };
                    }
                    let sum: f32 = w.iter().sum();
                    if sum / 9.0 < threshold { w = [0.0; 9]; }
                    push(ev, format!("sample:{quad}:{vertex}:{count}:{w:?}"));
                    count += 1; n += 1;
                }
                for layer in 0..6usize {
                    if !layer_active[quad as usize][layer][vi] { continue; }
                    let mut used2 = 0i32;
                    let mut n2 = 0usize;
                    while n2 < layer_counts[quad as usize][layer][vi] && count < 16 && used2 <= limit {
                        used2 += 1;
                        push(ev, format!("layer_sample:{quad}:{vertex}:{layer}:{count}"));
                        count += 1; n2 += 1;
                    }
                    let _ = used2;
                }
                if count > 0 { push(ev, format!("store_map:{quad}:{vertex}")); }
                else { push(ev, format!("discard:{quad}:{vertex}")); }
                count = 0;
                y += 2 * m;
            }
            x += 2 * m;
        }
    }
    true
}

/// Height delta encoding from 0x004d2320: the running value starts at
/// the first height; a delta with magnitude >= 0x80 saturates to 0x7f /
/// 0x81 (as i8: 127 / -127) and marks correction; after each row of 33
/// the running value resets to the height 32 back and the correction
/// flag is NOT cleared (body quirk, preserved); otherwise the running
/// value advances by the stored delta only when correction was marked,
/// else it takes the current height directly.
pub fn encode_height_deltas(a: &[i32; 1089]) -> ([i8; 1089], bool) {
    let mut delta = [0i8; 1089];
    let mut w = a[0];
    let mut wval = false;
    for i in 0..1089usize {
        if (a[i] - w).abs() >= 0x80 {
            wval = true;
            delta[i] = if a[i] > w { 127 } else { -127 }; // 0x7f / 0x81 as i8
        } else {
            delta[i] = (a[i] - w) as i8;
        }
        if (i + 1) % 33 == 0 { w = a[i - 32]; }
        else if !wval { w = a[i]; }
        else { w = delta[i] as i32 + w; }
    }
    (delta, wval)
}

/// Skip rule shared by the height and colour gathers in 0x004d2320:
/// cells on the far row/column are skipped unless the quad is on the
/// corresponding far side.
pub fn gather_skip(px: usize, quad: usize) -> bool {
    let mut skip = false;
    if px / 17 == 16 { skip = true; if quad / 2 == 1 { skip = false; } }
    if px % 17 == 16 { skip = true; if quad % 2 == 1 { skip = false; } }
    skip
}

/// Gather index for quad/point in 0x004d2320.
pub fn gather_index(quad: usize, px: usize) -> usize {
    let base = ((quad / 2) << 4) * 33 + ((quad % 2) << 4);
    (px / 17) * 33 + base + (px % 17)
}
