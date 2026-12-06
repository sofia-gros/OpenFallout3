// Module m04: polygon ear-clipping triangulation (0x00aac8e0), callback
// state construction (0x00aad2a0), arrow mesh assembly (0x00ab3850),
// scissor property application (0x00ab5570).
use super::Pt;

// ---- 0x00aac8e0: ear-clipping triangulation ----
pub struct PolygonWork {
    pub points: Vec<(f32, f32)>,
    pub concave: Option<Vec<u16>>,
    pub triangles: Option<Vec<u16>>,
    pub triangle_count: i32,
    pub cleared: bool,
}

/// Index wrap helper exactly as traced: only for non-negative counts;
/// negative values wrap by remainder plus count, others by remainder.
pub fn wrap_index(value: i32, count: i32) -> i32 {
    if count >= 0 {
        if value < 0 {
            value % count + count
        } else {
            value % count
        }
    } else {
        value
    }
}

/// Cross-sign helper exactly as traced: (z < 0 || z == 0) && z != 0.
pub fn internal_angle(current: (f32, f32), previous: (f32, f32), next: (f32, f32)) -> i32 {
    let z = (current.0 - previous.0) * (next.1 - current.1)
        - (next.0 - current.0) * (current.1 - previous.1);
    if (z < 0.0 || z == 0.0) && z != 0.0 {
        1
    } else {
        0
    }
}

/// Point-in-triangle helper exactly as traced: three edge cross values,
/// any negative one rejects.
pub fn point_in_triangle(
    points: &[(f32, f32)],
    x: f32,
    y: f32,
    a: usize,
    b: usize,
    c: usize,
) -> bool {
    let pa = points[a];
    let pb = points[b];
    let pc = points[c];
    let d1 = (pb.0 - pa.0) * (y - pa.1) - (x - pa.0) * (pb.1 - pa.1);
    if d1 < 0.0 {
        return false;
    }
    let d2 = (pc.0 - pb.0) * (y - pb.1) - (x - pb.0) * (pc.1 - pb.1);
    if d2 < 0.0 {
        return false;
    }
    let d3 = (pa.0 - pc.0) * (y - pc.1) - (x - pc.0) * (pa.1 - pc.1);
    if d3 < 0.0 {
        return false;
    }
    true
}

impl PolygonWork {
    fn ear_test(&self, a: usize, b: usize, c: usize) -> bool {
        if let Some(list) = &self.concave {
            if !list.is_empty() {
                let count = list.len();
                let key = a as u16;
                if list.iter().any(|&v| v == key) {
                    return false;
                }
                for n in 0..count {
                    let v = list[n] as usize;
                    if v == b || v == c {
                        continue;
                    }
                    let q = self.points[v];
                    if point_in_triangle(&self.points, q.0, q.1, b, a, c) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Trace: seed the index list with all vertices; walk from index 2
    /// while the current point differs from the first point and more than
    /// three indices remain. An ear (tested via the concave list) appends
    /// (current, previous, before-previous) to the triangle list, removes
    /// the previous index, and re-checks the two neighboring concave
    /// entries; reaching index value 0 advances. Otherwise advance and
    /// reload the current point modulo the list size. A final triple is
    /// appended in reverse when exactly three remain. When any triangle
    /// was produced, the shape is built and attached under a fresh root
    /// (geometry/root creation and concave removal are seams) and the
    /// cached point fields are cleared when the shape exists.
    pub fn triangulate<G, Mk, At, Rm>(
        &mut self,
        mut build_geometry: G,
        mut make_root: Mk,
        mut attach: At,
        mut concave_remove: Rm,
    ) where
        G: FnMut() -> i32,
        Mk: FnMut(i32) -> i32,
        At: FnMut(i32, i32),
        Rm: FnMut(u32),
    {
        let mut indices: Vec<u32> = (0..self.points.len() as u32).collect();
        let mut current = self.points[2];
        let mut i: i32 = 2;
        let first = self.points[0];
        while current != first && indices.len() > 3 {
            let size = indices.len() as i32;
            let j = wrap_index(i - 2, size);
            let k = wrap_index(i - 1, size);
            let (kj, kk, ki) = (
                indices[j as usize] as usize,
                indices[k as usize] as usize,
                indices[i as usize] as usize,
            );
            if self.ear_test(kk, kj, ki) {
                if self.triangles.is_none() {
                    self.triangles = Some(Vec::new());
                }
                let item = indices[i as usize];
                let tris = self.triangles.as_mut().unwrap();
                tris.push(item as u16);
                tris.push(indices[k as usize] as u16);
                tris.push(indices[j as usize] as u16);
                self.triangle_count += 1;
                i -= 1;
                indices.remove(i as usize);
                if self.concave.is_some() {
                    let size = indices.len() as i32;
                    let mut a = wrap_index(i - 1, size);
                    let mut b = wrap_index(i + 1, size);
                    let target = indices[i as usize];
                    let found = self
                        .concave
                        .as_ref()
                        .unwrap()
                        .iter()
                        .position(|&v| v as u32 == target);
                    if let Some(found) = found {
                        let angle = internal_angle(
                            self.points[indices[i as usize] as usize],
                            self.points[indices[a as usize] as usize],
                            self.points[indices[b as usize] as usize],
                        );
                        if angle == 1 {
                            self.concave.as_mut().unwrap().remove(found);
                            concave_remove(found as u32);
                        }
                    }
                    a = wrap_index(i - 1, indices.len() as i32);
                    b = wrap_index(i - 2, indices.len() as i32);
                    let target = indices[a as usize];
                    let found = self
                        .concave
                        .as_ref()
                        .unwrap()
                        .iter()
                        .position(|&v| v as u32 == target);
                    if let Some(found) = found {
                        let angle = internal_angle(
                            self.points[indices[a as usize] as usize],
                            self.points[indices[b as usize] as usize],
                            self.points[indices[i as usize] as usize],
                        );
                        if angle == 1 {
                            self.concave.as_mut().unwrap().remove(found);
                            concave_remove(found as u32);
                        }
                    }
                }
                let size = indices.len() as i32;
                let a = wrap_index(i - 1, size);
                if indices[a as usize] == 0 {
                    i += 1;
                    let idx = indices[(i % size) as usize] as usize;
                    current = self.points[idx];
                }
            } else {
                i += 1;
                let size = indices.len() as i32;
                let idx = indices[(i % size) as usize] as usize;
                current = self.points[idx];
            }
        }
        if self.triangles.is_some() && indices.len() == 3 {
            let tris = self.triangles.as_mut().unwrap();
            tris.push(indices[2] as u16);
            tris.push(indices[1] as u16);
            tris.push(indices[0] as u16);
            self.triangle_count += 1;
        }
        if self.triangle_count > 0 {
            let shape = make_root(build_geometry());
            attach(0, shape);
            self.cleared = shape != 0;
        }
    }
}

// ---- 0x00aad2a0: state construction registering a callback ----
pub struct StateValue {
    pub value: u32,
    pub id: i32,
}

impl StateValue {
    /// Trace: value is zeroed, the global target is fetched (seam), its
    /// registration slot is called with (target, 9, this) — represented
    /// here by the register seam receiving code 9 and this state's id —
    /// and the state itself is returned.
    pub fn new<R: FnMut(i32, i32)>(id: i32, mut register: R) -> Self {
        let s = StateValue { value: 0, id };
        register(9, id);
        s
    }
}

// ---- 0x00ab3850: arrow assembly from shaft box plus tip ----
/// Trace: a root is created with 0; direction = end - start is normalized
/// with its length returned (threshold is a seam constant); the tip
/// length starts at width*6 and either the shaft length is the remainder
/// (when longer) or the tip takes the whole length. The near end is
/// start + direction*shaft_length; a shaft box (built by the shaft seam,
/// standing for the traced box builder with width/width/height/0 and the
/// shaft/tip colors) is attached only when the shaft length is positive.
/// The six tip vertices use side = direction cross (0,0,1) scaled by
/// width*4 and elevation (0,0,height) in the traced order; a missing tip
/// color falls back to the shaft color and colors are replicated six
/// times when present; the tip mesh is created with (6, vertices, 0,
/// colors, 0, 0, 0, 8, indices-from-seam), updated, attached, and the
/// root returned.
#[allow(clippy::too_many_arguments)]
pub fn make_arrow<T, R, S, M, U, A, I>(
    start: Pt,
    end: Pt,
    width: f32,
    height: f32,
    shaft_color: Option<[f32; 4]>,
    tip_color_in: Option<[f32; 4]>,
    threshold: f32,
    mut make_root: R,
    mut build_shaft: S,
    mut make_mesh: M,
    mut update_mesh: U,
    mut attach: A,
    index_pattern: I,
) -> T
where
    R: FnMut(i32) -> T,
    S: FnMut(Pt, Pt, f32, f32) -> T,
    M: FnMut(u16, &[Pt], &Option<Vec<[f32; 4]>>, u16, &[u16]) -> T,
    U: FnMut(&T),
    A: FnMut(&T, &T),
    I: Fn() -> Vec<u16>,
{
    let root = make_root(0);
    let mut direction = end.sub(start);
    let length_total = direction.normalize_return_len(threshold);
    let mut length = 0.0f32;
    let mut tip_length = width * 6.0;
    if length_total > tip_length {
        length = length_total - tip_length;
    } else {
        tip_length = length_total;
    }
    let _ = tip_length;
    let near_end = start.add(direction.scale(length));
    if length > 0.0 {
        let shaft = build_shaft(start, near_end, width, height);
        attach(&root, &shaft);
    }
    let mut vertices = vec![Pt::default(); 6];
    let up = Pt::new(0.0, 0.0, 1.0);
    let mut side = direction.cross(up);
    side = side.scale(width * 4.0);
    let elevation = Pt::new(0.0, 0.0, height);
    vertices[0] = elevation.add(end);
    vertices[1] = elevation.add(side.add(near_end));
    vertices[2] = end;
    vertices[3] = side.add(near_end);
    vertices[4] = elevation.add(near_end.sub(side));
    vertices[5] = near_end.sub(side);
    let mut tip_color = tip_color_in;
    if shaft_color.is_some() && tip_color.is_none() {
        tip_color = shaft_color;
    }
    let colors: Option<Vec<[f32; 4]>> = tip_color.map(|c| vec![c; 6]);
    let indices = index_pattern();
    let mesh = make_mesh(6, &vertices, &colors, 8, &indices);
    update_mesh(&mesh);
    attach(&root, &mesh);
    root
}

// ---- 0x00ab5570: scissor property application ----
#[derive(Clone, Copy, Debug, Default)]
pub struct ScissorRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Trace: when any rect component is nonzero and one of the four
/// out-of-range pairs holds (both left/right negative, both above 1, both
/// top/bottom negative, both above 1), render state 0xae is set to 1, the
/// scissor rect is applied, and the applied flag is set. The base
/// application then runs unconditionally (seam), and when the flag is set
/// the render state is restored to the saved value 0.
pub fn apply_scissor<S: FnMut(i32, u32), R: FnMut(ScissorRect), B: FnMut()>(
    rect: ScissorRect,
    mut set_render_state: S,
    mut set_scissor_rect: R,
    mut base_apply: B,
) {
    let old_value: u32 = 0;
    let mut applied = false;
    if rect.bottom != 0 || rect.top != 0 || rect.left != 0 || rect.right != 0 {
        if (rect.left < 0 && rect.right < 0)
            || (rect.left > 1 && rect.right > 1)
            || (rect.top < 0 && rect.bottom < 0)
            || (rect.top > 1 && rect.bottom > 1)
        {
            set_render_state(0xae, 1);
            set_scissor_rect(rect);
            applied = true;
        }
    }
    base_apply();
    if applied {
        set_render_state(0xae, old_value);
    }
}
