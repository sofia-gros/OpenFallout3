//! Module m02: delta rotation (007e2bb0).
use super::Pt;

/// Row product as defined in the canon file: out = (x*m0+y*m3+z*m6,
/// x*m1+y*m4+z*m7, x*m2+y*m5+z*m8) for row-major m[0..9].
pub fn row_product(p: Pt, m: &[f32; 9]) -> Pt {
    Pt::new(p.x * m[0] + p.y * m[3] + p.z * m[6],
            p.x * m[1] + p.y * m[4] + p.z * m[7],
            p.x * m[2] + p.y * m[5] + p.z * m[8])
}

pub struct E2bb0In {
    pub special: bool,
    pub tether: Pt,
    pub delta: Pt,
    pub blocked: Pt,
    pub ignore_tether: bool,
    pub actor_pos: Pt,
    pub height: f64,       // ground-height query result; -f32::MAX marks none
    pub ground: f64,       // second height query result
    pub controller_scale: Option<f32>,
    pub move_mode: u32,
    pub move_flags: u32,
    pub heading: f32,
}

// ---- v007e2bb0: rotate the movement delta. Special branch: aim at the
// tether with a pitch built from the normalized direction (z clamped to
// [-1,1], angle = pi/2 - acos(z) signed); pitch sign flips when moving
// backwards (delta.y<0 and moveMode&2). Else branch: yaw by
// (direction angle - (heading + mode offset)). Rotation builders and the
// direction-angle / normalize helpers are seams. Returns (delta, tether).
pub fn v007e2bb0(input: &E2bb0In, normalize: &dyn Fn(Pt) -> Pt,
                 angle_of: &dyn Fn(Pt) -> f32,
                 pitch: &dyn Fn(f32) -> [f32; 9],
                 yaw: &dyn Fn(f32) -> [f32; 9]) -> (Pt, Pt) {
    let mut delta = input.delta;
    let mut tether = input.tether;
    if input.special {
        let mut direction = tether;
        if input.height != -3.4028234663852886e38 && tether.z > input.height as f32 {
            tether.z = (input.height - 5.0) as f32;
            direction.z = tether.z;
        }
        let mut position = input.actor_pos;
        if let Some(scale) = input.controller_scale {
            position.z = (input.ground * 0.5 * scale as f64 + position.z as f64) as f32;
            direction = direction.sub(position);
        } else {
            direction = direction.sub(input.actor_pos);
        }
        let target_z = tether.z as f64;
        let position_z = position.z as f64;
        if position_z - input.ground <= target_z && tether.z < position.z {
            direction.z = 0.0;
        }
        let mut direction = normalize(direction);
        if direction.z > 1.0 { direction.z = 1.0; }
        else if direction.z < -1.0 { direction.z = -1.0; }
        let angle = if direction.z >= 0.0 {
            (1.5707963267948966f64 - direction.z.acos() as f64) as f32
        } else {
            ((-direction.z).acos() as f64 - 1.5707963267948966f64) as f32
        };
        let rotation = if delta.y < 0.0 && (input.move_mode & 2) != 0 {
            pitch(-angle)
        } else { pitch(angle) };
        delta = row_product(delta, &rotation);
        return (delta, tether);
    }
    let mut direction = if input.ignore_tether { input.blocked } else { input.tether };
    direction = direction.sub(input.actor_pos);
    direction.z = 0.0;
    let angle = angle_of(direction);
    let offset = match input.move_flags & 15 {
        2 => 3.1415927410125732f32,
        4 => -1.5707963705062866f32,
        8 => 1.5707963705062866f32,
        _ => 0.0,
    };
    let heading = input.heading + offset;
    let delta_angle = (angle as f64 - heading as f64) as f32;
    let m = yaw(delta_angle);
    // Else branch multiplies with the transposed index order (canon text).
    delta = Pt::new(((delta.x as f64 * m[0] as f64) + (delta.y * m[1]) as f64 + (delta.z * m[2]) as f64) as f32,
                    delta.x * m[3] + delta.y * m[4] + delta.z * m[5],
                    delta.x * m[6] + delta.y * m[7] + delta.z * m[8]);
    (delta, tether)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn base() -> E2bb0In {
        E2bb0In { special: false, tether: Pt::new(1.0, 0.0, 0.0), delta: Pt::new(1.0, 0.0, 0.0),
                  blocked: Pt::default(), ignore_tether: false, actor_pos: Pt::default(),
                  height: 0.0, ground: 0.0, controller_scale: None, move_mode: 0,
                  move_flags: 0, heading: 0.0 }
    }
    #[test]
    fn t_e2bb0_offsets() {
        // yaw seam captures the delta angle: angle_of = 0, heading = 0, so
        // captured = -(offset). offset pi -> captured -pi approx.
        for (flags, expect) in [(2u32, -std::f32::consts::PI), (4, std::f32::consts::FRAC_PI_2),
                                (8, -std::f32::consts::FRAC_PI_2), (0, 0.0), (1, 0.0)] {
            let mut inp = base(); inp.move_flags = flags;
            let cap = std::cell::Cell::new(0.0f32);
            let yaw = |a: f32| { cap.set(a); [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
            v007e2bb0(&inp, &|p| p, &|_| 0.0, &|_| [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], &yaw);
            assert!((cap.get() - expect).abs() < 1e-6, "flags {flags}");
        }
    }
    #[test]
    fn t_e2bb0_row_product() {
        let m = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let o = row_product(Pt::new(1.0, 1.0, 1.0), &m);
        assert_eq!(o, Pt::new(12.0, 15.0, 18.0));
    }
}
