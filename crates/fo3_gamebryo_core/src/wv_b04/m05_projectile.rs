//! Module m05: two projectile/physics bodies — the type-switched
//! projectile construction at 0x006b3610 and the impulse application
//! at 0x006b3c60.

use crate::{ev, Events, Point3};

// ---------------------------------------------------------------------
// 0x006b3610: construct one projectile of the kind the source projectile
// reports, then register it with the manager (four zero arguments) when
// construction produced an object. The start time is taken from the
// timer field only when the source projectile pointer is null; when it
// is non-null the original uses the pointer value itself (kept here as
// an input so the trace matches). The kind getter is called on the
// source projectile unconditionally in the original; with a null source
// that is undefined behaviour, not reproduced — the kind arrives as an
// input either way. Case order below follows the original switch
// (0, 1, 3, 2); kinds 0 and 3 receive the two extra unsigned arguments,
// kinds 1 and 2 do not.
pub struct ProjectileSpawnInput {
    /// First constructor argument (opaque owner id).
    pub owner: u32,
    pub extra_b: u32,
    pub extra_c: u32,
    pub field_d: i32,
    /// Opaque timer id, passed to every constructor.
    pub timer: u32,
    /// The timer's time field at 0x14.
    pub timer_time: u32,
    pub has_projectile: bool,
    /// The source projectile pointer's numeric value when non-null.
    pub projectile_bits: u32,
    /// The source projectile's kind (its type getter result).
    pub kind: i32,
    pub first: Point3,
    pub second: Point3,
}

pub fn spawn_projectile(input: &ProjectileSpawnInput, events: &mut Events) {
    let current_time = if input.has_projectile {
        input.projectile_bits
    } else {
        input.timer_time
    };
    let f = input.first;
    let s = input.second;
    let base = format!(
        "{},{},{},{},{},{},{},{},{},{}",
        input.owner, input.field_d, input.timer, current_time, f.x, f.y, f.z, s.x, s.y, s.z
    );
    let made = match input.kind {
        0 => {
            ev(events, &format!("new:kind0:{base},{},{}", input.extra_b, input.extra_c));
            true
        }
        1 => {
            ev(events, &format!("new:kind1:{base}"));
            true
        }
        3 => {
            ev(events, &format!("new:kind3:{base},{},{}", input.extra_b, input.extra_c));
            true
        }
        2 => {
            ev(events, &format!("new:kind2:{base}"));
            true
        }
        _ => false,
    };
    if made {
        ev(events, "register:0,0,0,0");
    }
}

// ---------------------------------------------------------------------
// 0x006b3c60: apply an impulse to a physics object. Strength comes from
// a settings value selected by the low 7 bits of the link flags
// (14 = current setting value, 8/29 and 2/10 = two fixed settings,
// anything else = the default setting), scaled by a double constant,
// reduced in proportion when the object mass is below the mass floor,
// and finally scaled by a global factor. The direction is converted
// (double scale factor, cast to float per component), normalized with
// the original inverse-square-root rule (zero length gives factor 0),
// and scaled by the strength; the position is converted the same way.
// The fourth vector component is uninitialized in the original before
// being scaled — undefined behaviour, not reproduced; it is modelled
// as 0 and only the three spatial components are recorded.
pub struct ImpulseInput {
    pub object_present: bool,
    /// Result of the object's ready check.
    pub ready: bool,
    /// Link flags, or None when the object has no link (flags read 0).
    pub link_flags: Option<u32>,
    /// Case 14: the current value of the selected setting.
    pub setting_current: f32,
    /// Cases 8 and 29: fixed setting value.
    pub const_2c: f32,
    /// Cases 2 and 10: fixed setting value.
    pub const_20: f32,
    /// Default case: fixed setting value.
    pub const_14: f32,
    /// Double scale constant applied to the selected value.
    pub scale_e0b860: f64,
    /// Object mass, or None when there is no link (mass reads 0).
    pub mass: Option<f32>,
    /// Mass floor constant.
    pub mass_floor: f32,
    /// Final global scale constant.
    pub global_scale: f32,
    /// Double point-conversion constant.
    pub point_scale: f64,
}

fn from_point(p: Point3, scale: f64) -> [f32; 4] {
    [
        (p.x as f64 * scale) as f32,
        (p.y as f64 * scale) as f32,
        (p.z as f64 * scale) as f32,
        0.0,
    ]
}

pub fn apply_impulse(
    position: Point3,
    direction: Point3,
    input: &ImpulseInput,
    events: &mut Events,
) {
    if !input.object_present {
        return;
    }
    ev(events, &format!("ready:{}", input.ready));
    if !input.ready {
        return;
    }
    let flags = input.link_flags.unwrap_or(0);
    let value: f64 = match flags & 0x7f {
        14 => input.setting_current as f64,
        8 | 29 => input.const_2c as f64,
        2 | 10 => input.const_20 as f64,
        _ => input.const_14 as f64,
    };
    let mut strength = (value * input.scale_e0b860) as f32;
    let mass = input.mass.unwrap_or(0.0);
    if mass < input.mass_floor {
        strength *= mass / input.mass_floor;
    }
    strength *= input.global_scale;
    let mut dir = from_point(direction, input.point_scale);
    let pos = from_point(position, input.point_scale);
    let len_sq = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    let inv = if len_sq != 0.0 { 1.0 / len_sq.sqrt() } else { 0.0 };
    for c in dir.iter_mut() {
        *c *= inv;
    }
    for c in dir.iter_mut() {
        *c *= strength;
    }
    ev(events, "link_setup");
    ev(
        events,
        &format!(
            "apply:{},{},{}|{},{},{}",
            dir[0], dir[1], dir[2], pos[0], pos[1], pos[2]
        ),
    );
}
