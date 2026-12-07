//! Port of the canon function at 0x00bd9640: set-position update with
//! listener-relative projection and the shared attenuation curve
//! (fractions are the in-body literals 0.25 / 0.5 / 0.75; the span
//! subtraction runs in f32 and is widened to f64 afterwards). Seam inputs: the two gate
//! predicates, the listener position, the presence flags. Seam outputs:
//! sound SetPosition (argument order x, z, y, 1) and the vtable update
//! call, which the band-set helper also performs.

use crate::reatk_b1_bc0000::common::{attenuation, Atten, SeamLog, Vec3};

/// In-body f64 scale literal from the canon body.
pub const SCALE: f64 = 0.014287755824625492;

#[derive(Clone, Debug, Default)]
pub struct PositionObject {
    pub flags8: u32,
    pub flags10: u32,
    /// Canon field 0x198, tested for nonzero.
    pub unk198: u32,
    pub position: Vec3,
    pub origin: Vec3,
    pub max: f32,
    pub min: f32,
    pub value24: f32,
    pub distance: f32,
    pub volume: u16,
    pub band: [u16; 5],
    pub dirty: bool,
    pub sound1: bool,
    pub sound2: bool,
    pub log: SeamLog,
}

impl PositionObject {
    fn is_projected(&self) -> bool {
        self.flags8 & 0x1000_0000 != 0
    }
    fn is_line(&self) -> bool {
        self.flags10 & 0x8000 != 0
    }
    fn vtable_update(&mut self) {
        let v = self.value24;
        self.log.push(format!("vtable_update:{v}"));
    }
    fn band_set(&mut self, v: u16) {
        self.volume = v;
        self.vtable_update();
    }
    fn drive(&mut self, p: Vec3) {
        let x = (p.x as f64 * SCALE) as f32;
        let z = (p.z as f64 * SCALE) as f32;
        let y = (p.y as f64 * SCALE) as f32;
        self.log.push(format!("set_position:s1:{x},{z},{y},1"));
        if self.sound2 {
            self.log.push(format!("set_position:s2:{x},{z},{y},1"));
        }
    }
}

/// The ported body: arguments are the new position components.
pub fn set_position_update(o: &mut PositionObject, mut x: f32, mut y: f32, mut z: f32, gate_a: bool, gate_b: bool, listener: Option<Vec3>, zero: Vec3) {
    let mut temp = zero;
    let mut output = zero;
    let mut changed = false;
    if (gate_a || gate_b) && o.unk198 != 0 {
        if let Some(lp) = listener {
            temp = lp;
            if o.flags8 & 0x40000 != 0 {
                x = temp.x;
                y = temp.y;
                z = temp.z;
            }
            if o.position.x != x || o.position.y != y || o.position.z != z {
                o.position = Vec3::new(x, y, z);
                changed = true;
            }
        }
        o.dirty = true;
        if o.sound1 {
            if (!o.is_projected() || !o.is_line()) && changed {
                let p = o.position;
                o.drive(p);
            } else if listener.is_some() && o.is_projected() && o.is_line() {
                let current = listener.unwrap();
                let delta = o.origin.sub(o.position);
                let to_listener = current.sub(o.position);
                let dot = to_listener.dot(delta);
                if dot <= 0.0 {
                    output = o.position;
                } else {
                    let sq = delta.dot(delta);
                    if sq <= dot {
                        output = o.origin;
                    } else {
                        output = o.position.add(delta.scale(dot / sq));
                    }
                }
                o.drive(output);
            }
        }
        o.distance = temp.sub(o.position).length();
        let mut distance = o.distance;
        if o.is_projected() && o.is_line() {
            if let Some(lp) = listener {
                distance = output.sub(lp).length();
            }
        }
        // The span test and the threshold bases subtract in f32 (both
        // fields are f32): the f32 difference is widened to f64 only
        // for the fabs comparison and the f64 fraction arithmetic.
        if ((o.max - o.min) as f64).abs() > 10.0 {
            let lo = ((o.max - o.min) as f64 * 0.25 + o.min as f64) as f32;
            let mid = ((o.max - o.min) as f64 * 0.5 + o.min as f64) as f32;
            let hi = ((o.max - o.min) as f64 * 0.75 + o.min as f64) as f32;
            match attenuation(distance, o.max, o.min, lo, mid, hi, o.band) {
                Atten::Max => o.band_set(10000),
                Atten::Value(v) => o.band_set(v),
            }
        } else if distance >= o.max {
            o.band_set(10000);
        } else {
            o.band_set(0);
        }
        o.vtable_update();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> PositionObject {
        PositionObject { unk198: 1, max: 100.0, min: 0.0, band: [0, 100, 200, 300, 400], ..Default::default() }
    }

    // Precondition: unk198 == 0 -> nothing happens, dirty stays false.
    #[test]
    fn blocked_by_unk198() {
        let mut o = base();
        o.unk198 = 0;
        set_position_update(&mut o, 1.0, 2.0, 3.0, true, false, Some(Vec3::new(0.0, 0.0, 0.0)), Vec3::default());
        assert!(!o.dirty);
        assert!(o.log.0.is_empty());
    }

    // Precondition: plain move to (10,0,0), listener at origin.
    // changed=true, not projected -> drive with position scaled:
    // 10 * 0.014287755824625492 = 0.14287755... (f32).
    // distance = |zero - position| = 10 -> curve segment 5 -> 40.
    // Log order: set_position, band vtable_update, final vtable_update.
    #[test]
    fn plain_move() {
        let mut o = base();
        o.sound1 = true;
        set_position_update(&mut o, 10.0, 0.0, 0.0, true, false, Some(Vec3::new(0.0, 0.0, 0.0)), Vec3::default());
        assert!(o.dirty);
        assert_eq!(o.log.0.len(), 3);
        assert!(o.log.0[0].starts_with("set_position:s1:0.14287756,0,0,1"));
        assert_eq!(o.volume, 40);
    }

    // Precondition: position unchanged and not projected -> no drive
    // call, but dirty is set and the curve still runs.
    // Listener at (30,40,0): distance = 50 -> segment 3 boundary -> 200.
    #[test]
    fn unchanged_position_no_drive() {
        let mut o = base();
        o.sound1 = true;
        set_position_update(&mut o, 0.0, 0.0, 0.0, true, false, Some(Vec3::new(30.0, 40.0, 0.0)), Vec3::default());
        assert_eq!(o.log.count("set_position"), 0);
        assert_eq!(o.volume, 200);
    }

    // Precondition: no listener: temp stays zero, position untouched,
    // distance measured from zero vector. Listener-less projected check
    // cannot run. distance = |(0,0,0)-(0,0,0)| = 0 -> band 0.
    #[test]
    fn no_listener() {
        let mut o = base();
        set_position_update(&mut o, 5.0, 0.0, 0.0, true, false, None, Vec3::default());
        assert!(o.dirty);
        assert_eq!(o.volume, 0);
        assert_eq!(o.position, Vec3::default());
    }

    // Precondition: projected+line, listener at (20,0,0), position
    // (0,0,0), origin (10,0,0): delta=(10,0,0), to_listener=(20,0,0),
    // dot=200, sq=100 <= dot -> output=origin=(10,0,0) -> drive.
    // distance = |output - listener| = 10 -> band 40.
    #[test]
    fn projected_line() {
        let mut o = base();
        o.flags8 = 0x1000_0000;
        o.flags10 = 0x8000;
        o.origin = Vec3::new(10.0, 0.0, 0.0);
        o.sound1 = true;
        set_position_update(&mut o, 0.0, 0.0, 0.0, false, true, Some(Vec3::new(20.0, 0.0, 0.0)), Vec3::default());
        assert_eq!(o.log.count("set_position"), 1);
        assert_eq!(o.volume, 40);
    }

    // VV-84 (00bd9640) span-test precision: min = -2^-23 makes the
    // exact difference 10.00000011920929, which is > 10 in f64 (the old
    // shape took the curve branch and produced volume 200 at distance
    // 5), but the f32 subtraction rounds it to exactly 10.0, which is
    // NOT > 10: the binary branch runs and, distance 5 < max 10,
    // yields volume 0.
    #[test]
    fn span_test_subtraction_in_f32() {
        let mut o = base();
        o.max = 10.0;
        o.min = -1.1920929e-7;
        set_position_update(&mut o, 0.0, 0.0, 0.0, true, false, Some(Vec3::new(5.0, 0.0, 0.0)), Vec3::default());
        assert_eq!(o.volume, 0);
    }

    // Boundary: span exactly 10 -> binary branch; distance 10 >= max 10
    // -> band 10000.
    #[test]
    fn span_10_distance_at_max() {
        let mut o = base();
        o.max = 10.0;
        set_position_update(&mut o, 0.0, 0.0, 0.0, true, false, Some(Vec3::new(10.0, 0.0, 0.0)), Vec3::default());
        assert_eq!(o.volume, 10000);
    }
}
