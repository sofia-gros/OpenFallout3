// Group g1a: transform scale, projectile aim lead, side-try aim, combat ranges.
use crate::common::P3;

// 007bb9c0: transform constructor scales translation by the Havok scale constant.
pub fn transform_scale(x: f32, y: f32, z: f32) -> (f32, f32, f32, f32) {
    let s = 0.1428767293691635f64;
    ((x as f64 * s) as f32, (y as f64 * s) as f32, (z as f64 * s) as f32, 0.0)
}

// 007b8200: lead a moving target. solve_angle is the named seam for the
// canon ballistic angle solver callee.
pub fn aim_lead(
    target: P3,
    start: P3,
    velocity: P3,
    speed: f32,
    gravity: f32,
    arc: bool,
    iterations: i32,
    solve_angle: &dyn Fn(f32, f32, f32, f32, bool) -> f32,
) -> P3 {
    let mut iters = iterations;
    if velocity.x == 0.0 && velocity.y == 0.0 && velocity.z == 0.0 {
        iters = 1;
    }
    let mut ftime = 0.0f32;
    let mut pos = start;
    if gravity == 0.0 {
        for _ in 0..iters {
            let diff = pos.sub(target);
            let dist = diff.len();
            if dist < 1.0 || dist > 8192.0 {
                break;
            }
            ftime = dist / speed;
            pos = start.add(velocity.scale(ftime));
        }
    } else {
        let mut horiz = 0.0f32;
        let mut angle = 0.0f32;
        for _ in 0..iters {
            let mut delta = pos.sub(target);
            let height = delta.z;
            delta.z = 0.0;
            horiz = delta.len();
            if height > 8192.0 || horiz < 1.0 || horiz > 8192.0 {
                break;
            }
            angle = solve_angle(horiz, height, speed, gravity, arc);
            ftime = horiz / (angle.cos() * speed);
            pos = start.add(velocity.scale(ftime));
        }
        let mut flat = pos.sub(target);
        flat.z = 0.0;
        horiz = flat.len();
        pos.z = angle.tan() * horiz + target.z;
    }
    pos
}

// 007bac40: try aiming from one side, then the flipped side.
#[derive(Clone, Copy)]
pub struct SideSettings {
    pub factor_flag: bool,
    pub factor64: f32,
    pub factor68: f32,
    pub side_mult: f32,
}
impl SideSettings {
    pub fn factor(&self) -> f32 {
        if self.factor_flag {
            1.0
        } else {
            self.factor64
        }
    }
}
#[derive(Clone, Copy)]
pub struct AimTrace {
    // None = no hit; Some(0) = hit the target (id 0 in draft seam encoding);
    // Some(other) = hit something else.
    pub hit: Option<i32>,
    pub distance: f32,
    pub result: P3,
}
#[allow(clippy::too_many_arguments)]
pub fn try_side(
    from_present: bool,
    target_present: bool,
    settings: &SideSettings,
    factor_scale: f32,
    _direction: P3,
    _first: P3,
    _second: P3,
    side: &mut u8,
    out: &mut P3,
    range_in: f32,
    range_default: f32,
    trace: &dyn Fn(f32) -> AimTrace,
) -> bool {
    if !from_present || !target_present {
        return false;
    }
    let mut range = range_in;
    if range == -1.0f32 {
        range = range_default;
    }
    let factor = settings.factor() * factor_scale;
    if factor == 0.0 {
        let t = trace(settings.factor68);
        if t.hit.is_some() && t.hit != Some(0) && t.distance < range {
            return false;
        }
        *out = t.result;
        return true;
    }
    let saved = *side;
    for i in 0..2u32 {
        if i == 1 {
            *side = if *side == 0 { 1 } else { 0 };
        }
        let mult = if *side != 0 { settings.side_mult } else { 1.0 };
        let amount = settings.factor68 * mult;
        let t = trace(amount);
        if t.hit.is_none() || t.hit == Some(0) || t.distance > range {
            *out = t.result;
            return true;
        }
    }
    *side = saved;
    false
}

// 007b9530: near/middle/far combat ranges.
#[derive(Clone, Copy)]
pub struct AmmoRanges {
    pub flag_b14: bool,
    pub f7c: f32,
    pub scale: f32,
}
#[derive(Clone, Copy)]
pub struct ProjRanges {
    pub range_z: f32,
    pub mid_scale: f32,
    pub near_gap: f32,
    pub ammo: Option<AmmoRanges>,
}
#[derive(Clone, Copy)]
pub struct WeaponRanges {
    pub f120: f32,
    pub f124: f32,
    pub flag5: bool,
    pub proj: Option<ProjRanges>,
}
pub fn combat_ranges(
    weapon: Option<&WeaponRanges>,
    f38: f32,
    f44: f32,
    far_scale: f32,
    near0: f32,
    mid0: f32,
) -> (f32, f32, f32) {
    let mut near = near0;
    let mut middle = mid0;
    let far;
    if let Some(w) = weapon {
        near = w.f120;
        middle = w.f124;
        if !w.flag5 {
            near *= f38;
            middle = f44 * middle;
        }
        let mut f = far_scale * middle;
        if let Some(proj) = &w.proj {
            let z = proj.range_z;
            middle = middle.min(z * proj.mid_scale);
            f = f.min(z);
            if let Some(ammo) = &proj.ammo {
                let a = if ammo.flag_b14 { ammo.f7c } else { ammo.f7c * ammo.scale };
                near = near.max(a);
            }
            near = near.min(middle - proj.near_gap);
            near = near.max(0.0);
        }
        far = f;
    } else {
        near = f38 * near;
        middle *= f44;
        far = far_scale * middle;
    }
    (near, middle, far)
}
