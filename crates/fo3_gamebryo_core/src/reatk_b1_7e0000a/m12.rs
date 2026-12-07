//! Module m12: package done-check (007ef2a0), ray vs mesh query (007fbff0).
use super::Pt;

// ---- v007ef2a0: is this package finished? Pending permission flags clear
// against the cell flags (secondary needs bit1, primary bit0, special
// bit4); any clear stamps lastChange (clock seam) and returns true. A
// passed deadline (state != 4, deadline != -1) returns true. The guard
// seam (the inlined 007ef220 check) may veto with false. Complete,
// state -1, non-positive elapsed or zero startHour finish. An active
// activity (selection type != 3) finishes; the first check seam finishes;
// both later checks together compare state against the table seam entry.
// Otherwise the duration seam result > elapsed decides.
pub struct Pkg2a0 {
    pub state: i32, pub complete: bool, pub elapsed: f32, pub start_hour: f32,
    pub has_deadline: bool, pub deadline: u32, pub selection_type: i32,
    pub type_index: usize, pub pending_primary: bool, pub pending_special: bool,
    pub pending_secondary: bool, pub last_change: u32,
}
pub struct Pkg2a0In {
    pub cell_flags: Option<u8>, pub now: u32, pub guard_ok: bool,
    pub activity_active: bool, pub check1: bool, pub check2: bool, pub check3: bool,
    pub duration: f32, pub table: Vec<i32>,
}
pub fn v007ef2a0(st: &mut Pkg2a0, input: &Pkg2a0In) -> bool {
    if let Some(flags) = input.cell_flags {
        let mut changed = false;
        if st.pending_secondary {
            let permitted = flags >> 1;
            if (permitted & 1) != 0 { st.pending_secondary = false; changed = true; }
        }
        if st.pending_primary && (flags & 1) != 0 {
            st.pending_primary = false;
            changed = true;
        }
        if st.pending_special && ((flags >> 4) & 1) != 0 {
            st.pending_special = false;
            changed = true;
        }
        if changed {
            st.last_change = input.now;
            return true;
        }
    }
    if st.has_deadline && st.state != 4 && st.deadline != u32::MAX && input.now > st.deadline {
        return true;
    }
    if !input.guard_ok { return false; }
    if st.complete || st.state == -1 || st.elapsed <= 0.0 || st.start_hour == 0.0 {
        return true;
    }
    if st.selection_type != 3 && input.activity_active { return true; }
    if input.check1 { return true; }
    if input.check2 && input.check3 {
        return st.state != input.table[st.type_index];
    }
    input.duration > st.elapsed
}

// ---- v007fbff0: ray against a triangle-strip mesh. World -> local via
// the transposed rotation and 1/scale. Strip indexing: odd triangles swap
// a/b; c is always index+2; a==b or b==c skips. The intersection itself is
// a seam. Hits fill point/distance/indices, barycentric uv (weight =
// 1-(u+v)), interpolated or face-cross normals (normalized with the
// 1e-6 threshold from the canon helper), and color sums into the tangent
// field; coordinate mode 1 transforms point and normal back to world.
// Mode 1 + stopAtFirst returns after the first hit. Without an index or
// vertex buffer, a single result is produced whose distance is
// |translation - rayStart| (Euclidean length, despite the canon local
// name "squared"). Default attribute values are seams (zero here).
#[derive(Clone, Copy, Default)]
pub struct QueryOpts {
    pub mode: i32, pub stop_at_first: u8, pub coordinate_mode: i32,
    pub needs_uv: bool, pub needs_normal: bool, pub needs_color: bool,
    pub needs_tangent: bool, pub front_only: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct QueryHit {
    pub point: Pt, pub distance: f32, pub tri: u16, pub a: u16, pub b: u16, pub c: u16,
    pub uv: [f32; 2], pub normal: Pt, pub tangent: [f32; 4],
}
fn transpose_times(m: &[f32; 9], v: Pt) -> Pt {
    Pt::new(v.x * m[0] + v.y * m[3] + v.z * m[6],
            v.x * m[1] + v.y * m[4] + v.z * m[7],
            v.x * m[2] + v.y * m[5] + v.z * m[8])
}
fn rotate(m: &[f32; 9], v: Pt) -> Pt {
    Pt::new(m[0] * v.x + m[1] * v.y + m[2] * v.z,
            m[3] * v.x + m[4] * v.y + m[5] * v.z,
            m[6] * v.x + m[7] * v.y + m[8] * v.z)
}
fn normalize(v: Pt) -> Pt {
    let n = v.len();
    if n > 1e-6 { let r = 1.0 / n; Pt::new(v.x * r, v.y * r, v.z * r) } else { Pt::default() }
}
#[allow(clippy::too_many_arguments)]
pub fn v007fbff0(ray_start: Pt, ray_dir: Pt, translation: Pt, rotation: [f32; 9],
                 scale: f32, triangles: &[u16], tri_count: u16, vertices: &[Pt],
                 uvs: Option<&[[f32; 2]]>, normals: Option<&[Pt]>,
                 colors: Option<&[[f32; 4]]>, opts: &QueryOpts,
                 hit: &mut dyn FnMut(Pt, Pt, Pt, Pt, Pt, bool) -> Option<(Pt, f32, f32, f32)>)
                 -> (Vec<QueryHit>, bool) {
    let difference = ray_start.sub(translation);
    let inv_scale = 1.0 / scale;
    let ls = transpose_times(&rotation, difference);
    let local_start = Pt::new(ls.x * inv_scale, ls.y * inv_scale, ls.z * inv_scale);
    let ld = transpose_times(&rotation, ray_dir);
    let local_dir = Pt::new(ld.x * inv_scale, ld.y * inv_scale, ld.z * inv_scale);
    let mut results = Vec::new();
    if !triangles.is_empty() && !vertices.is_empty() {
        let mut any_hit = false;
        for tri in 0..tri_count {
            let (a, b) = if tri & 1 != 0 {
                (triangles[(tri + 1) as usize], triangles[tri as usize])
            } else {
                (triangles[tri as usize], triangles[(tri + 1) as usize])
            };
            let c = triangles[(tri + 2) as usize];
            if a == b || b == c { continue; }
            let (va, vb, vc) = (vertices[a as usize], vertices[b as usize], vertices[c as usize]);
            let Some((mut point, distance, u, v)) =
                hit(local_start, local_dir, va, vb, vc, opts.front_only) else { continue };
            any_hit = true;
            if opts.coordinate_mode == 1 {
                let rp = rotate(&rotation, point);
                point = Pt::new(rp.x * scale + translation.x, rp.y * scale + translation.y,
                                rp.z * scale + translation.z);
            }
            let weight = 1.0 - (u + v);
            let mut uv = [0.0f32; 2];
            if opts.needs_uv {
                if let Some(t) = uvs {
                    let (ta, tb, tc) = (t[a as usize], t[b as usize], t[c as usize]);
                    uv = [weight * ta[0] + u * tb[0] + v * tc[0],
                          weight * ta[1] + u * tb[1] + v * tc[1]];
                }
            }
            let mut normal = Pt::default();
            if opts.needs_normal {
                let mut n = if let Some(ns) = normals {
                    let (na, nb, nc) = (ns[a as usize], ns[b as usize], ns[c as usize]);
                    Pt::new(weight * na.x + u * nb.x + v * nc.x,
                            weight * na.y + u * nb.y + v * nc.y,
                            weight * na.z + u * nb.z + v * nc.z)
                } else {
                    let e1 = vb.sub(va);
                    let e2 = vc.sub(va);
                    Pt::new(e1.y * e2.z - e1.z * e2.y, e1.z * e2.x - e1.x * e2.z,
                            e1.x * e2.y - e1.y * e2.x)
                };
                n = normalize(n);
                if opts.coordinate_mode == 1 { n = rotate(&rotation, n); }
                normal = n;
            }
            let mut tangent = [0.0f32; 4];
            if opts.needs_color {
                if let Some(cs) = colors {
                    let (ca, cb, cc) = (cs[a as usize], cs[b as usize], cs[c as usize]);
                    for k in 0..4 { tangent[k] = weight * ca[k] + u * cb[k] + v * cc[k]; }
                }
            }
            results.push(QueryHit { point, distance, tri, a, b, c, uv, normal, tangent });
            if opts.mode == 1 && opts.stop_at_first == 1 { return (results, true); }
        }
        return (results, any_hit);
    }
    let delta = translation.sub(ray_start);
    let distance = ((delta.x * delta.x + delta.y * delta.y + delta.z * delta.z) as f64).sqrt() as f32;
    results.push(QueryHit { point: Pt::default(), distance, tri: 0, a: 0, b: 0, c: 0,
                            uv: [0.0; 2], normal: Pt::default(), tangent: [0.0; 4] });
    (results, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pkg() -> Pkg2a0 {
        Pkg2a0 { state: 0, complete: false, elapsed: 10.0, start_hour: 1.0,
                 has_deadline: false, deadline: 0, selection_type: 0, type_index: 0,
                 pending_primary: false, pending_special: false, pending_secondary: false,
                 last_change: 0 }
    }
    fn pin() -> Pkg2a0In {
        Pkg2a0In { cell_flags: None, now: 100, guard_ok: true, activity_active: false,
                   check1: false, check2: false, check3: false, duration: 0.0, table: vec![0] }
    }
    #[test]
    fn t_ef2a0_pending() {
        let mut st = pkg(); st.pending_secondary = true;
        let mut inp = pin(); inp.cell_flags = Some(0b10);
        assert!(v007ef2a0(&mut st, &inp));
        assert!(!st.pending_secondary);
        assert_eq!(st.last_change, 100);
    }
    #[test]
    fn t_ef2a0_deadline() {
        let mut st = pkg(); st.has_deadline = true; st.deadline = 10;
        let mut inp = pin(); inp.now = 11;
        assert!(v007ef2a0(&mut st, &inp));
    }
    #[test]
    fn t_fbff0_strip() {
        let verts = vec![Pt::default(); 8];
        let tris = [0u16, 1, 2, 3, 4, 5];
        let opts = QueryOpts::default();
        let mut seen: Vec<(u16, u16, u16)> = Vec::new();
        let mut hit = |_: Pt, _: Pt, va: Pt, vb: Pt, vc: Pt, _: bool| {
            let _ = (va, vb, vc); Some((Pt::default(), 1.0, 0.0, 0.0))
        };
        let (res, any) = v007fbff0(Pt::default(), Pt::new(1.0, 0.0, 0.0), Pt::default(),
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], 1.0, &tris, 2, &verts,
            None, None, None, &opts, &mut hit);
        assert!(any);
        for h in &res { seen.push((h.a, h.b, h.c)); }
        // tri0: a=0,b=1,c=2 ; tri1 (odd): a=tris[2]=2, b=tris[1]=1, c=tris[3]=3
        assert_eq!(seen, vec![(0, 1, 2), (2, 1, 3)]);
    }
    #[test]
    fn t_fbff0_fallback() {
        let opts = QueryOpts::default();
        let mut hit = |_: Pt, _: Pt, _: Pt, _: Pt, _: Pt, _: bool| None;
        let (res, ok) = v007fbff0(Pt::default(), Pt::new(1.0, 0.0, 0.0), Pt::new(3.0, 4.0, 0.0),
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], 1.0, &[], 0, &[],
            None, None, None, &opts, &mut hit);
        assert!(ok);
        assert_eq!(res[0].distance, 5.0);
    }
    #[test]
    fn t_fbff0_uv() {
        let verts = vec![Pt::default(); 4];
        let tris = [0u16, 1, 2];
        let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let mut opts = QueryOpts::default(); opts.needs_uv = true;
        let mut hit = |_: Pt, _: Pt, _: Pt, _: Pt, _: Pt, _: bool| Some((Pt::default(), 1.0, 0.25, 0.25));
        let (res, _) = v007fbff0(Pt::default(), Pt::new(1.0, 0.0, 0.0), Pt::default(),
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], 1.0, &tris, 1, &verts,
            Some(&uvs), None, None, &opts, &mut hit);
        // weight = 1-(0.25+0.25)=0.5; uv = 0.5*(0,0)+0.25*(1,0)+0.25*(0,1)
        assert_eq!(res[0].uv, [0.25, 0.25]);
    }
}
