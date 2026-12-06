use crate::g1e::{branch_normals_9fe0, grid_strip_9c60, lod_strip_4cb0, VertexHost, StripHost, LodGridHost, GroupPoint, BuiltGroup};
// Group g1e2: group builder, pyramid driver, polyline finalizer, leaf bounds.
// Evidence: 0x00bb36a0, 0x00bbed60, 0x00bb4860, 0x00bb3f10.

pub trait RangeHost {
    fn selector_range(&self) -> (u32, u32); // seam: (base, count), canon defaults (0,1) then overwritten by the range getter
}

// 0x00bb36a0: skinning group builder. matrices are arena base offsets (floats).
pub fn build_groups_36a0<H: RangeHost>(
    host: &H,
    compact: bool,
    dynamic: bool,
    width: u16,
    matrices: Option<&[usize]>,
    has_range: bool,
    auxiliary: Option<usize>,
    inputs: Option<&[Vec<GroupPoint>]>,
    count: u16,
) -> Option<Vec<BuiltGroup>> {
    let (inputs, matrices, aux_base) = match (inputs, matrices, auxiliary) {
        (Some(i), Some(m), Some(a)) if has_range => (i, m, a),
        _ => return None,
    };
    let mut groups = Vec::new();
    for i in 0..count as usize {
        let pts = &inputs[i];
        let mut g = BuiltGroup { count: pts.len() as u16, ..Default::default() };
        for p in pts {
            g.transforms.push(matrices[i] + width as usize * 16 * p.kind as usize + 16 * p.index as usize);
        }
        if dynamic {
            for p in pts { g.original_positions.extend_from_slice(&p.position); }
            for p in pts { g.weights.push(1.0f32 - p.weight); }
            for p in pts {
                let (rb, rc) = host.selector_range();
                let sel = rb + (p.selector as u32 % rc as u8 as u32);
                g.selectors.push(sel as u8);
            }
        }
        for p in pts { g.positions.extend_from_slice(&p.position); }
        for p in pts { g.kinds.push(p.kind); }
        for p in pts { g.indices.push((width as u32 * p.kind as u32 + p.index as u32) as u8); }
        for p in pts { g.auxiliary.push(aux_base + 8 * p.kind as usize); }
        for p in pts { g.values.push(p.value); }
        if !compact {
            for p in pts { g.normals.extend_from_slice(&p.normal); }
        }
        if !compact {
            for p in pts {
                g.tangents.extend_from_slice(&p.tangent);
                g.bitangents.extend_from_slice(&p.bitangent);
            }
        }
        groups.push(g);
    }
    Some(groups)
}

pub type UIntVec = Vec<u32>;

pub trait PyramidHost {
    fn assign_vec(&self, dst: usize, src: &UIntVec); // seam: vector assign (values[i] = src)
    fn build_level(&self, max10: f32, parameter: f32, factor: f32, prev: &UIntVec) -> UIntVec; // seam: level builder
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DimRecord {
    pub x: f32,
    pub y: f32,
}

// 0x00bbed60: pyramid level builder driver.
pub fn pyramid_bed60<H: PyramidHost>(
    host: &H,
    records: &[DimRecord],
    scale: f32,
    values: Option<&mut Vec<UIntVec>>,
    initial: &UIntVec,
    count: i32,
    parameter: f32,
    step: f32,
) {
    let mut maximum = -1.0f32;
    for r in records {
        let dimension = if r.x > r.y { r.x } else { r.y };
        if maximum < dimension * scale {
            maximum = dimension * scale;
        }
    }
    if maximum == -1.0 {
        maximum = 10.0;
    }
    if let Some(values) = values {
        host.assign_vec(0, initial);
        if !values.is_empty() { values[0] = initial.clone(); }
        for iteration in 1..count {
            let step_factor = 1.0f32 + iteration as f32 * step;
            let built = host.build_level(maximum * 10.0, parameter, step_factor, &values[(iteration - 1) as usize]);
            host.assign_vec(iteration as usize, &built);
            values[iteration as usize] = built;
        }
    }
}

pub fn approx_sqrt(d: f32) -> f32 {
    let bits = (d.to_bits() >> 1) + 0x1fc0_0000;
    f32::from_bits(bits)
}

#[derive(Clone, Debug, Default)]
pub struct PolyRecord {
    pub points: Vec<[f32; 3]>,
    pub length: f32,
    pub half: f32,
    pub style: u8,
    pub offset: f32,
    pub scaled: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct StyleInfo {
    pub factor: f32,
    pub mult: f32,
    pub low: f32,
    pub high: f32,
}

pub trait PolyHost {
    fn point_count(&self, r: &PolyRecord) -> u32; // seam: record point-count helper
    fn rng_range(&mut self, lo: f32, hi: f32) -> f32; // seam: random range (fresh generator per call site in canon)
    fn style_modulus(&self) -> f32; // seam constant at 0x00e09708
}

// 0x00bb4860: polyline record finalizer. `records` len >= 1; works on the last.
pub fn polyline_4860<H: PolyHost>(host: &mut H, records: &mut [PolyRecord], styles: &[StyleInfo], scale: f32) {
    let n = records.len();
    let r_idx = n - 1;
    let total = host.point_count(&records[r_idx]);
    let mut i: u32 = 0;
    while i < total - 1 {
        let (a, b) = {
            let r = &records[r_idx];
            (r.points[i as usize], r.points[i as usize + 1])
        };
        let (dy, dx, dz) = ((b[1] - a[1]) as f64, (b[0] - a[0]) as f64, (b[2] - a[2]) as f64);
        let d = (dx * dx + dy * dy + dz * dz) as f32;
        let estimate = approx_sqrt(d);
        let prev = records[r_idx].length;
        records[r_idx].length = estimate + prev;
        i += 1;
    }
    if styles.is_empty() {
        records[i as usize].style = 0;
        records[r_idx].half = records[r_idx].length * 0.5;
        records[r_idx].offset = 0.0;
    } else {
        let pick = host.rng_range(0.0, host.style_modulus());
        records[r_idx].style = (pick as u32 % styles.len() as u32) as u8;
        let st = styles[records[r_idx].style as usize];
        records[r_idx].half = st.factor * records[r_idx].length * 0.5;
        records[r_idx].half *= st.mult;
        records[r_idx].offset = host.rng_range(st.low, st.high);
        if records.len() & 1 == 1 {
            let o = records[r_idx].offset;
            records[r_idx].offset = o * -1.0;
        }
    }
    let factor = scale;
    let len = records[r_idx].length;
    records[r_idx].scaled = factor * len;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct VHost {
        pts: Vec<[f32; 3]>,
        normals: Vec<[f32; 3]>,
    }
    impl VertexHost for VHost {
        fn vertex(&self, index: i32) -> [f32; 3] { self.pts[index as usize] }
        fn append_normal(&mut self, n: [f32; 3]) { self.normals.push(n); }
    }

    #[test]
    fn normals_first() {
        // rings of 4 (sides=3): ring0 y=0, ring1 y=1, x = column index
        let mut pts = vec![];
        for ring in 0..2 {
            for c in 0..4 {
                pts.push([c as f32, ring as f32, 0.0]);
            }
        }
        let mut h = VHost { pts, normals: vec![] };
        let v = branch_normals_9fe0(&mut h, 2, 3, 0, 0);
        assert_eq!(v, 8);
        assert_eq!(h.normals.len(), 8);
        assert_eq!(h.normals[0], [0.0, 0.0, -1.0]);
    }

    struct SH {
        submitted: Vec<u16>,
        bumps: usize,
    }
    impl StripHost for SH {
        fn submit_strip(&mut self, _indices: &[u16]) {}
        fn bump_counter(&mut self) { self.bumps += 1; }
    }

    #[test]
    fn strip_counter() {
        let mut h = SH { submitted: vec![], bumps: 0 };
        let idx = grid_strip_9c60(&mut h, 2, 2, 10);
        assert_eq!(idx, vec![13, 10, 14, 11, 15, 12, 13, 13]);
        assert_eq!(h.bumps, 1);
        assert!(grid_strip_9c60(&mut h, 2, 1, 10).is_empty());
        assert_eq!(h.bumps, 1); // cols<2 returns early
    }

    struct LH {
        submitted: Vec<u16>,
        count: usize,
        bumps: usize,
    }
    impl LodGridHost for LH {
        fn grid_len(&self) -> usize { 2 }
        fn submit_indices(&mut self, _level: u32, indices: &[u16], count: usize) {
            self.submitted = indices.to_vec();
            self.count = count;
        }
        fn bump_counter(&mut self) { self.bumps += 1; }
    }

    #[test]
    fn lod_strip_trace() {
        let mut h = LH { submitted: vec![], count: 0, bumps: 0 };
        lod_strip_4cb0(&mut h, true, 1, 0, 100, 2, 3, 0, 0);
        assert_eq!(h.submitted, vec![100, 103, 101, 104, 102, 105]);
        assert_eq!(h.count, 6);
        assert_eq!(h.bumps, 1);
    }

    struct RH;
    impl RangeHost for RH {
        fn selector_range(&self) -> (u32, u32) { (0, 1) }
    }

    #[test]
    fn group_builder_trace() {
        let p = GroupPoint { position: [1.0, 2.0, 3.0], index: 2, kind: 1, value: 77, ..Default::default() };
        let inputs = vec![vec![p]];
        let matrices = vec![0usize];
        let groups = build_groups_36a0(&RH, true, false, 4, Some(&matrices), true, Some(0), Some(&inputs), 1).unwrap();
        let g = &groups[0];
        assert_eq!(g.transforms, vec![4 * 16 * 1 + 16 * 2]);
        assert_eq!(g.indices, vec![4 * 1 + 2]);
        assert_eq!(g.values, vec![77]);
        assert_eq!(g.positions, vec![1.0, 2.0, 3.0]);
        assert!(g.normals.is_empty()); // compact
    }

    struct PH {
        log: std::cell::RefCell<Vec<String>>,
    }
    impl PyramidHost for PH {
        fn assign_vec(&self, dst: usize, _src: &UIntVec) { self.log.borrow_mut().push(format!("assign {dst}")); }
        fn build_level(&self, max10: f32, _p: f32, factor: f32, _prev: &UIntVec) -> UIntVec {
            self.log.borrow_mut().push(format!("build {max10} {factor}"));
            vec![42]
        }
    }

    #[test]
    fn pyramid_trace() {
        let h = PH { log: Default::default() };
        let records = vec![DimRecord { x: 3.0, y: 1.0 }, DimRecord { x: 1.0, y: 2.0 }];
        let mut values = vec![vec![], vec![]];
        pyramid_bed60(&h, &records, 2.0, Some(&mut values), &vec![9], 2, 0.25, 0.5);
        assert_eq!(values[0], vec![9]);
        assert_eq!(values[1], vec![42]);
        let log = h.log.borrow();
        assert!(log.iter().any(|s| s == "build 60 1.5"), "log: {log:?}");
    }

    struct PolyH;
    impl PolyHost for PolyH {
        fn point_count(&self, r: &PolyRecord) -> u32 { r.points.len() as u32 }
        fn rng_range(&mut self, lo: f32, _hi: f32) -> f32 { lo }
        fn style_modulus(&self) -> f32 { 100.0 }
    }

    #[test]
    fn polyline_length() {
        // canon indexes records[i] (loop-exit i = points-1 = 2) for the style
        // write, so the owner holds 3 records; the last carries the points.
        let mut recs = vec![
            PolyRecord::default(),
            PolyRecord::default(),
            PolyRecord {
                points: vec![[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [3.0, 4.0, 0.0]],
                ..Default::default()
            },
        ];
        polyline_4860(&mut PolyH, &mut recs, &[], 2.0);
        assert_eq!(recs[2].length, 7.125);
        assert_eq!(recs[2].half, 3.5625);
        assert_eq!(recs[2].scaled, 14.25);
        assert_eq!(recs[2].style, 0);
    }
}

// ---- 0x00bb3f10: leaf geometry bounds ----
pub fn approx_dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let dz = b[2] - a[2];
    let sq = dx * dx + dy * dy + dz * dz;
    f32::from_bits(((sq.to_bits() as i32) >> 1) as u32 + 0x1fc0_0000)
}

pub trait BoundsHost {
    fn expand(&self, bounds: u32, point: [f32; 3]) -> u32; // seam: bounds expand-by-point
    fn merge(&self, a: u32, b: u32) -> u32; // seam: bounds merge
    fn empty_bounds(&self) -> u32; // seam: default bounds value
}

pub struct LeafLod {
    pub vertex_count: u16,
    pub textures: Vec<u8>,
    pub vertices: Vec<f32>,
}

// 0x00bb3f10: compute leaf bounds. origins/sizes/lods are Option in canon
// (null-checked); modelled as Option slices.
pub fn leaf_bounds_3f10<H: BoundsHost>(
    host: &H,
    output: u32,
    origins: Option<&[[f32; 3]]>,
    sizes: Option<&[[f32; 3]]>,
    lods: Option<&[LeafLod]>,
    texture_count: u16,
) -> u32 {
    let (origins, sizes, lods) = match (origins, sizes, lods) {
        (Some(o), Some(s), Some(l)) => (o, s, l),
        _ => return output,
    };
    let mut radii: Vec<f32> = Vec::new();
    for i in 0..texture_count as usize {
        let center = [origins[i][0] * sizes[i][0], origins[i][1] * sizes[i][1], 0.0];
        let mut radius = 0.0f32;
        for corner in [
            [0.0, 0.0, 0.0],
            [sizes[i][0], 0.0, 0.0],
            [sizes[i][0], sizes[i][1], 0.0],
            [0.0, sizes[i][1], 0.0],
        ] {
            let d = approx_dist(center, corner);
            if d > radius {
                radius = d;
            }
        }
        radii.push(radius);
    }
    let mut output = output;
    for lod in lods {
        for k in 0..lod.vertex_count as usize {
            let pos = [lod.vertices[k * 3], lod.vertices[k * 3 + 1], lod.vertices[k * 3 + 2]];
            let radius = radii[(lod.textures[k] / 2) as usize];
            let mut bounds = host.empty_bounds();
            bounds = host.expand(bounds, [pos[0] + radius, pos[1], pos[2]]);
            bounds = host.expand(bounds, [pos[0] - radius, pos[1], pos[2]]);
            bounds = host.expand(bounds, [pos[0], pos[1] + radius, pos[2]]);
            bounds = host.expand(bounds, [pos[0], pos[1] - radius, pos[2]]);
            bounds = host.expand(bounds, [pos[0], pos[1], pos[2] + radius]);
            bounds = host.expand(bounds, [pos[0], pos[1], pos[2] - radius]);
            output = host.merge(output, bounds);
        }
    }
    output
}

#[cfg(test)]
mod bounds_tests {
    use super::*;
    use std::cell::RefCell;
    #[derive(Default)]
    struct BH {
        merges: RefCell<Vec<(u32, u32)>>,
        expands: RefCell<Vec<[f32; 3]>>,
    }
    impl BoundsHost for BH {
        fn expand(&self, bounds: u32, point: [f32; 3]) -> u32 {
            self.expands.borrow_mut().push(point);
            bounds + 1
        }
        fn merge(&self, a: u32, b: u32) -> u32 {
            self.merges.borrow_mut().push((a, b));
            a + b
        }
        fn empty_bounds(&self) -> u32 { 0 }
    }
    #[test]
    fn leaf_bounds_flow() {
        let h = BH::default();
        let origins = vec![[1.0, 1.0, 0.0]];
        let sizes = vec![[2.0, 2.0, 0.0]];
        let lods = vec![LeafLod { vertex_count: 1, textures: vec![0], vertices: vec![10.0, 0.0, 0.0] }];
        let out = leaf_bounds_3f10(&h, 100, Some(&origins), Some(&sizes), Some(&lods), 1);
        // center = (2,2,0); radius = approx_dist to farthest corner (0,0,0):
        // sq = 8 -> bits approx = 2.828-ish (bit hack) > others; expands = 6 points
        assert_eq!(h.expands.borrow().len(), 6);
        assert_eq!(h.merges.borrow().len(), 1);
        assert_eq!(out, 100 + 6);
        // null case: returns output untouched
        let out2 = leaf_bounds_3f10(&h, 55, None, Some(&sizes), Some(&lods), 1);
        assert_eq!(out2, 55);
    }
}
