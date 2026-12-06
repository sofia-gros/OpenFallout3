//! Matrix/grid operations and manager-mediated accessors (addresses in
//! MAPPING.md).

/// Shared matrix shape for this module's grid bodies.
#[derive(Clone, PartialEq, Debug)]
pub struct Matrix { pub values: Vec<f32>, pub rows: usize, pub columns: usize }
impl Matrix {
    pub fn empty() -> Self {
        Matrix { values: Vec::new(), rows: 0, columns: 0 }
    }
    fn set_size(&mut self, r: usize, c: usize) {
        self.rows = r;
        self.columns = c;
        self.values = vec![0.0; r * c];
    }
    fn sum_squares(&self) -> f32 {
        self.values.iter().map(|v| v * v).sum()
    }
    fn scale_all(&mut self, factor: f32) {
        for v in &mut self.values {
            *v *= factor;
        }
    }
}

/// 0058d6e0 cell view.
pub struct Cell { pub f10: i32, pub f14: i32 }
/// 0058d6e0: the per-cell predicate is evaluated exactly as written in the
/// canon (group 0, or group 1 with skip, or not skip).
pub fn apply_to_cells(value: f32, rows: Option<&[[Cell; 2]; 2]>, skip: bool, mut apply: impl FnMut(usize, usize, f32)) {
    let rows = match rows {
        Some(r) => r,
        None => return,
    };
    if value < 0.0 {
        return;
    }
    if value > 1.0 {
        return;
    }
    for group in 0..2 {
        for column in 0..2 {
            let cell = &rows[group][column];
            if cell.f10 != 0 && cell.f14 != 0 && (group == 0 || (group == 1 && skip) || !skip) {
                apply(group, column, value);
            }
        }
    }
}

/// 0058de30: matrix product. A dimension mismatch reports through the error
/// seam with code 0x113 and the product is still computed, as in the canon.
pub fn matrix_multiply(a: &Matrix, b: &Matrix, mut error: impl FnMut(&str, u32)) -> Matrix {
    if a.columns != b.rows {
        error("dimension mismatch", 0x113);
    }
    let mut result = Matrix { values: vec![0.0; a.rows * b.columns], rows: a.rows, columns: b.columns };
    for i in 0..a.rows {
        for j in 0..b.columns {
            let mut acc = 0.0f32;
            result.values[i * b.columns + j] = 0.0;
            for k in 0..a.columns {
                acc += a.values[i * a.columns + k] * b.values[k * b.columns + j];
                result.values[i * b.columns + j] = acc;
            }
        }
    }
    result
}

/// 0058dfa0: transpose (result is built with swapped dimensions).
pub fn matrix_transpose(m: &Matrix) -> Matrix {
    let mut result = Matrix { values: vec![0.0; m.rows * m.columns], rows: m.columns, columns: m.rows };
    for r in 0..m.rows {
        for c in 0..m.columns {
            result.values[c * m.rows + r] = m.values[r * m.columns + c];
        }
    }
    result
}

/// 0058e100: initialise the three grids (rows 0x32 / 0x1e / 0x32, one
/// column, zero-filled).
pub fn init_grid_set(present: bool) -> Option<[Matrix; 3]> {
    if !present {
        return None;
    }
    let make = |rows: usize| Matrix { values: vec![0.0; rows], rows, columns: 1 };
    Some([make(0x32), make(0x1e), make(0x32)])
}

/// 0058e170: copy a 2x2 grid; the per-cell copy runs when (first and row 0)
/// or (second and row 1) or first == second.
pub fn copy_grid(source: Option<&[[Matrix; 2]; 2]>, destination: Option<&mut [[Matrix; 2]; 2]>, first: bool, second: bool) {
    let (source, destination) = match (source, destination) {
        (Some(s), Some(d)) => (s, d),
        _ => return,
    };
    for i in 0..2 {
        for j in 0..2 {
            let from = &source[i][j];
            let to = &mut destination[i][j];
            if from.rows != 0 && from.columns != 0 {
                let (r, c, vals) = (from.rows, from.columns, from.values.clone());
                to.set_size(r, c);
                if (first && i == 0) || (second && i == 1) || first == second {
                    to.values = vals;
                }
            } else {
                to.set_size(0, 0);
            }
        }
    }
}

fn rms_cap(m: &mut Matrix, max_rms: f32) {
    if max_rms > 0.0 {
        let rms = (m.sum_squares() / m.rows as f32).sqrt();
        if rms > max_rms {
            m.scale_all(max_rms / rms);
        }
    }
}

/// 0058e230: combine two grids (add, or copy row 1 of `a` when copy_first),
/// with the RMS cap applied per cell in both branches.
pub fn combine_grid(a: Option<&[[Matrix; 2]; 2]>, b: Option<&[[Matrix; 2]; 2]>, out: Option<&mut [[Matrix; 2]; 2]>, copy_first: bool, max_rms: f32) {
    let out = match out {
        Some(o) => o,
        None => return,
    };
    let a = match a {
        Some(a) => a,
        None => {
            if let Some(b) = b {
                copy_grid(Some(b), Some(out), false, false);
            }
            return;
        }
    };
    let b = match b {
        Some(b) => b,
        None => {
            copy_grid(Some(a), Some(out), false, false);
            return;
        }
    };
    for i in 0..2 {
        for j in 0..2 {
            let rows = a[i][j].rows;
            let columns = a[i][j].columns;
            if rows != 0 && columns != 0 {
                out[i][j].set_size(rows, columns);
                if i == 1 && copy_first {
                    out[i][j].values = a[i][j].values.clone();
                    let m = &mut out[i][j];
                    rms_cap(m, max_rms);
                } else {
                    let mut vals = Vec::new();
                    for k in 0..rows * columns {
                        let x = a[i][j].values[k];
                        vals.push(x + b[i][j].values[k]);
                    }
                    out[i][j].values = vals;
                    let m = &mut out[i][j];
                    rms_cap(m, max_rms);
                }
            } else {
                out[i][j].set_size(0, 0);
            }
        }
    }
}

/// 0058e510: per-cell difference of two grids; row 1 is copied from `a`
/// when `copy` is set.
pub fn diff_grid(a: Option<&[[Matrix; 2]; 2]>, b: Option<&[[Matrix; 2]; 2]>, out: Option<&mut [[Matrix; 2]; 2]>, copy: bool) {
    let (a, b, out) = match (a, b, out) {
        (Some(a), Some(b), Some(o)) => (a, b, o),
        _ => return,
    };
    for i in 0..2 {
        for j in 0..2 {
            let rows = a[i][j].rows;
            let cols = a[i][j].columns;
            if rows == 0 || cols == 0 {
                out[i][j].set_size(0, 0);
                continue;
            }
            out[i][j].set_size(rows, cols);
            let n = rows * cols;
            if i == 1 && copy {
                out[i][j].values = a[i][j].values.clone();
            } else {
                let mut vals = Vec::new();
                for k in 0..n {
                    let x = a[i][j].values[k];
                    let y = b[i][j].values[k];
                    vals.push(y - x);
                }
                out[i][j].values = vals;
            }
        }
    }
}

/// 0058f320: front sample of a manager table record. The fetch seam returns
/// (front value, buffer present); a present buffer is freed (event seam).
pub fn sample_front(owner_present: bool, table_sizes: &[usize], a: usize, b: usize, index: usize, mut fetch: impl FnMut(usize, usize) -> Option<(f32, bool)>, mut event: impl FnMut(String)) -> f32 {
    let mut result = 0.0f32;
    if owner_present {
        let slot = b + a * 2;
        if index < table_sizes[slot] {
            if let Some((sample, has_buffer)) = fetch(slot, index) {
                result = sample;
                if has_buffer {
                    event("free".to_string());
                }
            }
        }
    }
    result
}

/// 0058f420: set a sample by delta through the manager. The assign step
/// (transpose, scale by delta, store) is reported through the event seam.
pub fn set_sample_delta(owner_present: bool, a: usize, b: usize, index: usize, value: f32, mut table_size: impl FnMut(usize) -> usize, mut current: impl FnMut(usize, usize, usize) -> f32, mut event: impl FnMut(String)) {
    if owner_present {
        let slot = b + a * 2;
        if index < table_size(slot) {
            let cur = current(a, b, index);
            let delta = value - cur;
            event(format!("assign:{slot}:{}", delta as i64));
        }
    }
}

/// 0058f580: manager part call; the manager is initialised on absence
/// (seam). Argument order at the callee is (0, b, c, a).
pub fn manager_part_call(manager_present: bool, a: i32, b: i32, c: i32, mut init: impl FnMut(), mut call: impl FnMut(i32, i32, i32, i32) -> u32) -> u32 {
    if !manager_present {
        init();
    }
    call(0, b, c, a)
}

/// 00593b90 groups view: two lists of records, each record a list of items.
pub struct GrowthGroups { pub lists: [Vec<Vec<u32>>; 2] }
/// 00593b90: 0x24 plus 16 per record plus 6 per item, wrapping.
pub fn total_size(groups: Option<&GrowthGroups>) -> u32 {
    let mut total = 0u32;
    if let Some(g) = groups {
        total = 0x24;
        for i in 0..2 {
            total = total.wrapping_add((g.lists[i].len() as u32).wrapping_mul(16));
            for rec in &g.lists[i] {
                total = total.wrapping_add((rec.len() as u32).wrapping_mul(6));
            }
        }
    }
    total
}

/// 005970c0: morph blend over min(data count, own count) points.
pub fn morph_apply(data_count: Option<u16>, points: &mut [[f32; 3]], values: &[[f32; 3]], weight: f32) {
    let data_count = match data_count {
        Some(c) => c,
        None => return,
    };
    if weight <= 0.0 || weight > 1.0 {
        return;
    }
    let n = std::cmp::min(data_count as usize, values.len());
    for i in 0..n {
        let mut p = points[i];
        let t = [weight * values[i][0], weight * values[i][1], weight * values[i][2]];
        p = [p[0] + t[0], p[1] + t[1], p[2] + t[2]];
        points[i] = p;
    }
}

/// 005974a0: indexed morph delta. `geometry_present` models the geometry
/// pointer; the vertex view is the points slice.
pub fn morph_delta_apply(geometry_present: bool, vertices: Option<&[[f32; 3]]>, view: &mut [[f32; 3]], indices: &[u32], offset: usize, weight: f32) {
    if !geometry_present || weight <= 0.0 || weight > 1.0 {
        return;
    }
    let vertices = match vertices {
        Some(v) => v,
        None => return,
    };
    for i in 0..indices.len() {
        let index = indices[i] as usize;
        let mut current = view[index];
        let delta = [
            vertices[offset + i][0] - vertices[index][0],
            vertices[offset + i][1] - vertices[index][1],
            vertices[offset + i][2] - vertices[index][2],
        ];
        let weighted = [delta[0] * weight, delta[1] * weight, delta[2] * weight];
        current = [weighted[0] + current[0], current[1] + weighted[1], current[2] + weighted[2]];
        view[index] = current;
    }
}
