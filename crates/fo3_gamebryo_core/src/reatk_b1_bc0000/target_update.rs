//! Port of the canon function at 0x00bd8f90: per-frame update of a
//! position-driven sound target. Seam inputs: the two gate predicates,
//! the camera position, the position scale (unidentified f64 global),
//! and the curve fraction/gate constants (unidentified f64 globals).
//! Seam outputs: sound SetPosition (argument order x, z, y, 1), the
//! band-set helper, and the virtual value setter.

use crate::reatk_b1_bc0000::common::{attenuation, Atten, SeamLog, Vec3};

/// Unidentified f64 globals used by this function, as seam constants.
#[derive(Clone, Copy, Debug)]
pub struct CurveConsts {
    pub lo: f64,
    pub mid: f64,
    pub hi: f64,
    pub gate: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Target {
    pub flags8: u32,
    pub flags10: u32,
    /// Presence of the two driven sounds (canon fields 0x1d4 / 0x1d8).
    pub sound1: bool,
    pub sound2: bool,
    /// Canon field 0x218 (segment origin) and 0x17c (segment end).
    pub origin: Vec3,
    pub segment_end: Vec3,
    pub max: f32,
    pub min: f32,
    pub value24: f32,
    pub distance: f32,
    /// Canon field 0x1e (written on the non-curve paths).
    pub band_field: u16,
    /// Canon band fields 0x20c..0x214.
    pub band: [u16; 5],
    pub log: SeamLog,
}

fn drive_sounds(t: &mut Target, p: Vec3, scale: f64) {
    if t.sound1 {
        let y = (p.y as f64 * scale) as f32;
        let z = (p.z as f64 * scale) as f32;
        let x = (p.x as f64 * scale) as f32;
        t.log.push(format!("set_position:s1:{x},{z},{y},1"));
        if t.sound2 {
            t.log.push(format!("set_position:s2:{x},{z},{y},1"));
        }
    }
}

fn set_value(t: &mut Target) {
    let v = t.value24;
    t.log.push(format!("set_value:{v}"));
}

fn band_set(t: &mut Target, v: u16) {
    t.log.push(format!("band_set:{v}"));
}

/// The ported body. `zero` is the shared zero vector (seam value),
/// `camera` is the view position if a view exists.
pub fn update_target(t: &mut Target, gate_a: bool, gate_b: bool, camera: Option<Vec3>, zero: Vec3, scale: f64, cc: CurveConsts) {
    let mut selected = zero;
    if gate_a || gate_b {
        let camera_pos = match camera {
            Some(p) => p,
            None => return,
        };
        if t.flags8 & 0x40000 != 0 {
            if t.sound1 {
                let cp = camera_pos;
                let y = (cp.y as f64 * scale) as f32;
                let z = (cp.z as f64 * scale) as f32;
                let x = (cp.x as f64 * scale) as f32;
                t.log.push(format!("set_position:s1:{x},{z},{y},1"));
                if t.sound2 {
                    t.log.push(format!("set_position:s2:{x},{z},{y},1"));
                }
            }
        } else if ((t.flags8 >> 28) as u8 & 1) != 0 && ((t.flags10 >> 15) as u8 & 1) != 0 {
            let origin = t.origin;
            let direction = t.segment_end.sub(origin);
            let snapshot = direction;
            let displacement = camera_pos.sub(origin);
            let dot = displacement.dot(direction);
            if dot <= 0.0 {
                selected = origin;
            } else {
                let square = snapshot.dot(snapshot);
                if square <= dot {
                    selected = t.segment_end;
                } else {
                    selected = origin.add(snapshot.scale(dot / square));
                }
            }
            drive_sounds(t, selected, scale);
        }
        let mut distance = t.distance;
        let projected = ((t.flags8 >> 28) as u8 & 1) != 0 && ((t.flags10 >> 15) as u8 & 1) != 0;
        if projected {
            let delta = selected.sub(camera_pos);
            distance = delta.length();
            t.distance = distance;
        } else {
            let delta = t.origin.sub(camera_pos);
            let (dx, dy, dz) = (delta.x as f64, delta.y as f64, delta.z as f64);
            let square = (dx * dx + dy * dy + dz * dz) as f32;
            distance = (square as f64).sqrt() as f32;
            t.distance = distance;
        }
        // The span subtraction runs in f32 (both fields are f32) and is
        // only then widened to f64; the gate product stays in f64 for
        // the comparison (the distance is widened, the product is not
        // rounded back to f32).
        let span = (t.max - t.min) as f64;
        let absolute = (span as f32).abs();
        if absolute > 10.0 && (distance as f64) < t.max as f64 * cc.gate {
            let a = (span * cc.lo + t.min as f64) as f32;
            let b = (span * cc.mid + t.min as f64) as f32;
            let c = (span * cc.hi + t.min as f64) as f32;
            match attenuation(distance, t.max, t.min, a, b, c, t.band) {
                Atten::Max => {
                    t.band_field = 10000;
                    set_value(t);
                }
                Atten::Value(v) => band_set(t, v),
            }
        } else if t.max <= distance {
            t.band_field = 10000;
            set_value(t);
        } else {
            t.band_field = 0;
            set_value(t);
        }
        set_value(t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Target {
        Target { max: 100.0, min: 0.0, band: [0, 100, 200, 300, 400], ..Default::default() }
    }
    const CC: CurveConsts = CurveConsts { lo: 0.25, mid: 0.5, hi: 0.75, gate: 2.0 };

    // Precondition: neither gate set -> body does nothing at all.
    #[test]
    fn gates_closed_no_effects() {
        let mut t = base();
        update_target(&mut t, false, false, Some(Vec3::new(0.0, 0.0, 0.0)), Vec3::default(), 1.0, CC);
        assert!(t.log.0.is_empty());
    }

    // Precondition: gate open but no camera -> early return, no effects.
    #[test]
    fn no_camera_early_return() {
        let mut t = base();
        update_target(&mut t, true, false, None, Vec3::default(), 1.0, CC);
        assert!(t.log.0.is_empty());
    }

    // Precondition: flags8 bit 0x40000 set, both sounds present, scale 1.
    // Camera (10,20,30) -> SetPosition args (x, z, y) = (10, 30, 20).
    // Distance path: not projected, delta = origin(0,0,0)-camera ->
    // length = sqrt(100+400+900) = sqrt(1400) ~ 37.4166 < gate 200, and
    // span 100 > 10 -> curve: thresholds 25/50/75, d=37.4166 in segment 4
    // -> 100 + 100*((37.4166-25)/25) = 149 (truncated).
    #[test]
    fn follow_camera_branch() {
        let mut t = base();
        t.flags8 = 0x40000;
        t.sound1 = true;
        t.sound2 = true;
        update_target(&mut t, true, false, Some(Vec3::new(10.0, 20.0, 30.0)), Vec3::default(), 1.0, CC);
        assert_eq!(t.log.0[0], "set_position:s1:10,30,20,1");
        assert_eq!(t.log.0[1], "set_position:s2:10,30,20,1");
        assert_eq!(t.log.0[2], "band_set:149");
        assert_eq!(t.log.0[3], "set_value:0");
    }

    // Precondition: projected+line bits set; camera beyond segment end:
    // origin (0,0,0), end (10,0,0), camera (20,0,0): direction (10,0,0),
    // displacement (20,0,0), dot=200, square=100 <= dot -> selected=end.
    // Distance = |selected - camera| = 10 -> curve segment 5:
    // 0 + 100*(10/25) = 40.
    #[test]
    fn projected_beyond_end() {
        let mut t = base();
        t.flags8 = 0x1000_0000;
        t.flags10 = 0x8000;
        t.segment_end = Vec3::new(10.0, 0.0, 0.0);
        t.sound1 = true;
        update_target(&mut t, false, true, Some(Vec3::new(20.0, 0.0, 0.0)), Vec3::default(), 1.0, CC);
        assert_eq!(t.log.0[0], "set_position:s1:10,0,0,1");
        assert_eq!(t.log.0[1], "band_set:40");
    }

    // Precondition: projected, camera behind origin: dot <= 0 ->
    // selected = origin. Distance = |origin - camera| = 5 -> segment 5:
    // 0 + 100*(5/25) = 20.
    #[test]
    fn projected_behind_origin() {
        let mut t = base();
        t.flags8 = 0x1000_0000;
        t.flags10 = 0x8000;
        t.segment_end = Vec3::new(10.0, 0.0, 0.0);
        update_target(&mut t, true, false, Some(Vec3::new(-5.0, 0.0, 0.0)), Vec3::default(), 1.0, CC);
        assert_eq!(t.log.0[0], "band_set:20");
    }

    // Boundary: span exactly 10 -> NOT > 10 -> binary branch;
    // distance (5) < max (10) -> band_field 0 and two set_value calls.
    #[test]
    fn span_boundary_10_binary() {
        let mut t = base();
        t.max = 10.0;
        update_target(&mut t, true, false, Some(Vec3::new(3.0, 4.0, 0.0)), Vec3::default(), 1.0, CC);
        assert_eq!(t.band_field, 0);
        assert_eq!(t.log.count("set_value"), 2);
        assert_eq!(t.log.count("band_set"), 0);
    }

    // VV-84 (00bd8f90) gate precision: max*gate = 50.000001 in f64, so
    // distance 50 passes the gate when the product is kept in f64.
    // Rounded to f32 the product becomes 50.0 and the old shape failed
    // the gate, taking the binary branch (band_field 0, no band_set).
    // Curve thresholds are 25/50/75; distance 50 lands at the top of
    // the second segment -> 100 + 100 * (25/25) = 200.
    #[test]
    fn gate_product_stays_f64() {
        let mut t = base();
        let cc = CurveConsts { gate: 0.50000001, ..CC };
        update_target(&mut t, true, false, Some(Vec3::new(30.0, 40.0, 0.0)), Vec3::default(), 1.0, cc);
        assert_eq!(t.log.count("band_set:200"), 1);
    }

    // VV-84 (00bd8f90) span precision: with max/min below, the f32
    // subtraction (new) and the f64 subtraction (old) give spans that
    // differ in the last bits; the derived mid threshold moves enough
    // to change the truncated band value from 217 (old) to 216 (new).
    #[test]
    fn span_subtraction_in_f32() {
        let mut t = base();
        t.max = 81.68387603759766;
        t.min = -3.946897268295288;
        let cc = CurveConsts { lo: 0.25, mid: 0.5, hi: 0.75, gate: 1.876636266708374 };
        update_target(&mut t, true, false, Some(Vec3::new(-15.709172248840332, -39.495784759521484, 0.4665652811527252)), Vec3::default(), 1.0, cc);
        assert_eq!(t.log.count("band_set:216"), 1);
    }

    // Boundary: gate fails (distance >= max*gate) -> binary branch even
    // though span > 10; distance 37.4166 >= max 100 is false -> field 0.
    #[test]
    fn gate_blocks_curve() {
        let mut t = base();
        let cc = CurveConsts { gate: 0.3, ..CC };
        update_target(&mut t, true, false, Some(Vec3::new(10.0, 20.0, 30.0)), Vec3::default(), 1.0, cc);
        assert_eq!(t.log.count("band_set"), 0);
        assert_eq!(t.band_field, 0);
    }
}
