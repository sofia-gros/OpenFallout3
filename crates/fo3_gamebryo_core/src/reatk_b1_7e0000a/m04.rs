//! Module m04: area scan (007e6bd0).
use crate::Pt;

pub struct ScanConsts {
    pub scale: f32, pub range_scale: f32, pub far2: f64, pub gate_mul: f64,
    pub min_range: f32, pub mode_normal: f32, pub mode_flagged: f32,
}
pub struct Candidate {
    pub id: u32, pub pos: Pt, pub gate_value: f32, pub flags: u32,
    pub local_offset: Option<Pt>,
}

// ---- v007e6bd0: scan around source. transformed = rotation seam applied
// to the input vector; initialRange = len/scale*rangeScale. Mode switches
// when flags&0x200. Per candidate (global array = slice seam): skip self,
// XY distance2 > far2 seam skip, score gate `gate >= base*gate_mul`,
// projected offset when candidate flags&15, far candidates need a
// non-negative facing dot, range = max(base + len/scale*rangeScale,
// min_range). Hit-test seam appends (candidate, score). A final hit test
// runs against the world-object seam id with the unprojected vector.
#[allow(clippy::too_many_arguments)]
pub fn v007e6bd0(source_id: u32, source_pos: Pt, input: Pt, flags: u32, base: f32,
                 candidates: &[Candidate], world_id: u32, c: &ScanConsts,
                 transform: &dyn Fn(Pt) -> Pt,
                 hit_test: &mut dyn FnMut(u32, Pt, Pt, f32, f32) -> Option<f32>,
                 log: &mut Vec<&'static str>) -> Vec<(u32, f32)> {
    let transformed = transform(input);
    let direction = transformed;
    let initial_range = direction.len() / c.scale * c.range_scale;
    let origin = source_pos;
    let mut mode = c.mode_normal;
    log.push("prep_source");
    if flags & 0x200 != 0 { mode = c.mode_flagged; }
    log.push("prep_global");
    let mut out: Vec<(u32, f32)> = Vec::new();
    for cand in candidates {
        if cand.id == source_id { continue; }
        let mut delta = cand.pos;
        delta.x -= origin.x;
        delta.y -= origin.y;
        let distance2 = delta.x * delta.x + delta.y * delta.y;
        if distance2 as f64 > c.far2 { continue; }
        if !(cand.gate_value as f64 >= base as f64 * c.gate_mul) { continue; }
        let mut projected = transformed;
        if cand.flags & 15 != 0 {
            if let Some(off) = cand.local_offset {
                projected.x = transformed.x - off.x;
                projected.y -= off.y;
                projected.z -= off.z;
            }
        }
        let mut length = projected.len();
        if distance2 > c.min_range * c.min_range {
            let tmp = cand.pos.sub(origin);
            let n = tmp.len();
            let normal = if n != 0.0 { Pt::new(tmp.x / n, tmp.y / n, tmp.z / n) } else { tmp };
            let dot = normal.x * direction.x + direction.y * normal.y + direction.z * normal.z;
            if dot < 0.0 { continue; }
        }
        length /= c.scale;
        length *= c.range_scale;
        let mut range = base + length;
        if range < c.min_range { range = c.min_range; }
        if let Some(score) = hit_test(cand.id, origin, projected, range, mode) {
            out.push((cand.id, score));
        }
    }
    if let Some(score) = hit_test(world_id, origin, transformed, initial_range, mode) {
        out.push((world_id, score));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn consts() -> ScanConsts {
        ScanConsts { scale: 1.0, range_scale: 1.0, far2: 1000.0, gate_mul: 1.0,
                     min_range: 50.0, mode_normal: 1.0, mode_flagged: 2.0 }
    }
    fn cand(id: u32, x: f32) -> Candidate {
        Candidate { id, pos: Pt::new(x, 0.0, 0.0), gate_value: 10.0, flags: 0, local_offset: None }
    }
    #[test]
    fn t_e6bd0_skip_far() {
        let mut calls = 0;
        let mut hit = |_: u32, _: Pt, _: Pt, _: f32, _: f32| { calls += 1; Some(1.0) };
        let mut log = Vec::new();
        // candidate at x=100: dist2=10000 > far2=1000 -> skipped; only the
        // final world hit test runs.
        let out = v007e6bd0(1, Pt::default(), Pt::new(1.0, 0.0, 0.0), 0, 10.0,
                            &[cand(2, 100.0)], 99, &consts(), &|p| p, &mut hit, &mut log);
        assert_eq!(calls, 1);
        assert_eq!(out, vec![(99, 1.0)]);
    }
    #[test]
    fn t_e6bd0_range_floor() {
        let mut seen: Vec<f32> = Vec::new();
        let mut hit = |_: u32, _: Pt, _: Pt, r: f32, _: f32| { seen.push(r); Some(0.5) };
        let mut log = Vec::new();
        // base=10, projected len=1 -> range 11 < min 50 -> floored to 50.
        // (Second call is the world-object test with initialRange=1.)
        v007e6bd0(1, Pt::default(), Pt::new(1.0, 0.0, 0.0), 0, 10.0,
                  &[cand(2, 1.0)], 99, &consts(), &|p| p, &mut hit, &mut log);
        assert_eq!(seen[0], 50.0);
    }
}
